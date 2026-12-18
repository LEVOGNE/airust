use axum::http::StatusCode;
use std::collections::HashMap;
use std::future::Future;
use std::io::Write;
use std::sync::Arc;
use tokio::sync::{watch, Mutex};

use super::crawler::CrawlerBot;
use super::models::RunOutcome;
use super::processor::ProcessorBot;
use crate::web::db::Database;

struct RunningBot {
    run_id: i64,
    stop: watch::Sender<bool>,
}

pub struct BotScheduler {
    running: Arc<Mutex<HashMap<i64, RunningBot>>>,
    db: Arc<Database>,
}

impl BotScheduler {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            running: Arc::new(Mutex::new(HashMap::new())),
            db,
        }
    }

    pub async fn start_bot(&self, bot_id: i64) -> Result<(), String> {
        let db = self.db.clone();
        self.start_run(bot_id, move || {
            let bot = db
                .get_bot(bot_id)?
                .ok_or_else(|| "Bot not found".to_owned())?;
            Ok(move |run_id, mut stop: watch::Receiver<bool>| async move {
                match bot.bot_type.as_str() {
                    "crawler" => {
                        CrawlerBot::run_until_stopped(&bot.config, &db, run_id, &mut stop).await
                    }
                    "processor" => tokio::task::spawn_blocking(move || {
                        ProcessorBot::process_until_stopped(&db, &bot.config, || *stop.borrow())
                    })
                    .await
                    .map_err(|error| format!("Task error: {error}"))
                    .and_then(|result| result),
                    _ => Err(format!("Unknown bot type: {}", bot.bot_type)),
                }
            })
        })
        .await
    }

    pub(super) async fn start_run<Work, F>(
        &self,
        bot_id: i64,
        prepare: impl FnOnce() -> Result<Work, String>,
    ) -> Result<(), String>
    where
        Work: FnOnce(i64, watch::Receiver<bool>) -> F + Send + 'static,
        F: Future<Output = Result<RunOutcome, String>> + Send + 'static,
    {
        let mut running_guard = self.running.lock().await;
        if running_guard.contains_key(&bot_id) {
            return Err("Bot is already running".to_owned());
        }
        let work = prepare()?;
        let run_id = self.db.create_bot_run(bot_id)?;
        let db = self.db.clone();
        let running = self.running.clone();
        let (stop, receiver) = watch::channel(false);
        running_guard.insert(bot_id, RunningBot { run_id, stop });
        drop(tokio::spawn(async move {
            let outcome = tokio::spawn(async move { work(run_id, receiver).await })
                .await
                .unwrap_or_else(|_| Err("Task error: bot work did not complete".to_owned()));
            let (status, found, added, run_error) = match outcome {
                Ok(RunOutcome::Finished(found, added)) => ("success", found, added, None),
                Ok(RunOutcome::Stopped(found, added)) => {
                    ("error", found, added, Some("Stopped by request".to_owned()))
                }
                Err(error) => ("error", 0, 0, Some(Self::run_error_diagnostic(&error))),
            };
            if let Err(error) =
                db.finish_bot_run_checked(run_id, status, found, added, run_error.as_deref())
            {
                let run_detail = run_error
                    .as_deref()
                    .map_or_else(String::new, |error| format!(", run error: {error}"));
                let _ = writeln!(
                    std::io::stderr(),
                    "Bot {bot_id} run {run_id} could not record status {status}: {}{run_detail}",
                    error.diagnostic()
                );
            }

            let mut running = running.lock().await;
            Self::remove_run(&mut running, bot_id, run_id);
        }));

        Ok(())
    }

    fn remove_run(running: &mut HashMap<i64, RunningBot>, bot_id: i64, run_id: i64) {
        if running
            .get(&bot_id)
            .is_some_and(|entry| entry.run_id == run_id)
        {
            running.remove(&bot_id);
        }
    }

    pub(super) fn run_error_diagnostic(error: &str) -> String {
        const MAX_CHARS: usize = 128;
        const HTTP_CONTEXT: &str = "Crawler requires a successful response; redirects are disabled";
        const FIXED_MESSAGES: &[&str] = &[
            "Crawler depth is limited to 5",
            "Crawler URL must be an absolute HTTP or HTTPS URL",
            "Crawler URLs require HTTP or HTTPS without credentials",
            "Crawler URL requires a hostname",
            "Crawler cannot access local hosts",
            "Crawler cannot access private or special-purpose addresses",
            "Missing hostname",
            "Crawler DNS lookup timed out",
            "Crawler DNS result contains a private or special-purpose address",
            "Crawler only accepts HTML and plain text",
            "Crawler response exceeds 2 MiB",
            "Content empty after cleaning (likely binary data)",
            "Stopped by request",
            "Task error: bot work did not complete",
        ];
        const ERROR_CONTEXTS: &[&str] = &[
            "DNS lookup failed",
            "Client error",
            "Fetch error",
            "Read error",
            "Task error",
            "Unknown bot type",
            "Lock error",
            "Query error",
            "Row error",
            "Hash check error",
            "Insert raw data error",
            "Approve error",
            "Insert approved data error",
            "Pair transaction error",
            "Pair rollback error",
            "Pair commit error",
        ];
        if let Some(suffix) = error.strip_prefix(HTTP_CONTEXT) {
            if let Some(status_text) = suffix
                .strip_prefix(" (")
                .and_then(|text| text.strip_suffix(')'))
            {
                let status = status_text
                    .as_bytes()
                    .get(..3)
                    .and_then(|code| StatusCode::from_bytes(code).ok());
                if let Some(status) = status.filter(|status| {
                    status_text == status.as_str() || status_text == status.to_string()
                }) {
                    return format!("{HTTP_CONTEXT} ({})", status.as_str());
                }
            }
            return "details omitted".to_owned();
        }
        let message = if FIXED_MESSAGES.contains(&error) {
            error
        } else {
            ERROR_CONTEXTS
                .iter()
                .copied()
                .find(|context| {
                    error.strip_prefix(context).is_some_and(|suffix| {
                        suffix.is_empty() || suffix.starts_with(": ") || suffix.starts_with(" (")
                    })
                })
                .unwrap_or("details omitted")
        };
        message.chars().take(MAX_CHARS).collect()
    }

    pub async fn stop_bot(&self, bot_id: i64) -> Result<(), String> {
        let running = self.running.lock().await;
        if let Some(run) = running.get(&bot_id) {
            run.stop.send_replace(true);
            Ok(())
        } else {
            Err("Bot is not running".to_string())
        }
    }

    pub async fn is_running(&self, bot_id: i64) -> bool {
        let running = self.running.lock().await;
        running.contains_key(&bot_id)
    }

    pub async fn running_bot_ids(&self) -> Vec<i64> {
        let running = self.running.lock().await;
        running.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::web::bots::models::{BotConfig, BotRun};
    use crate::web::bots::processor::ObservationPoint;
    use std::io::Read;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    struct TestChild(Child);

    impl Drop for TestChild {
        fn drop(&mut self) {
            if !matches!(self.0.try_wait(), Ok(Some(_))) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
    }

    async fn run(scheduler: &BotScheduler, bot: i64) {
        scheduler.start_bot(bot).await.unwrap();
        wait_for_bot(scheduler, bot).await;
    }

    async fn wait_for_bot(scheduler: &BotScheduler, bot: i64) {
        tokio::time::timeout(Duration::from_secs(10), async {
            while scheduler.is_running(bot).await {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("bot did not finish");
        assert!(scheduler.running_bot_ids().await.is_empty());
    }

    #[tokio::test]
    async fn stopped_processor_finishes_the_claimed_source_before_restart() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        let config = BotConfig {
            strategy: "sentence".into(),
            min_length: 1,
            ..BotConfig::default()
        };
        let bot = db.create_bot("Processor", "processor", &config).unwrap();
        let seed_run = db.create_bot_run(bot).unwrap();
        let following = db
            .insert_raw_data(seed_run, None, None, "Third. Three.", "next")
            .unwrap();
        let first = db
            .insert_raw_data(seed_run, None, None, "First. One. Second. Two.", "first")
            .unwrap();
        let scheduler = BotScheduler::new(db.clone());
        let (entered, entered_fixture) = tokio::sync::oneshot::channel();
        let (release, release_fixture) = std::sync::mpsc::channel();
        let worker_db = db.clone();
        scheduler
            .start_run(bot, move || {
                Ok(move |_, stop: watch::Receiver<bool>| async move {
                    tokio::task::spawn_blocking(move || {
                        ProcessorBot::observe_source(ObservationPoint::StoredPair, move || {
                            entered.send(()).unwrap();
                            release_fixture
                                .recv_timeout(Duration::from_secs(10))
                                .unwrap();
                        });
                        ProcessorBot::process_until_stopped(&worker_db, &config, || *stop.borrow())
                    })
                    .await
                    .unwrap()
                })
            })
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(5), entered_fixture)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(db.get_approved_data().unwrap().len(), 1);
        scheduler.stop_bot(bot).await.unwrap();
        assert!(scheduler.is_running(bot).await);
        assert_eq!(
            scheduler.start_bot(bot).await.unwrap_err(),
            "Bot is already running"
        );
        assert_run(
            &db.get_bot_runs(bot).unwrap()[0],
            2,
            "running",
            (0, 0),
            None,
        );

        release.send(()).unwrap();
        wait_for_bot(&scheduler, bot).await;
        assert_run(
            &db.get_bot_runs(bot).unwrap()[0],
            2,
            "error",
            (2, 2),
            Some("Stopped by request"),
        );
        let pairs = db.get_approved_data().unwrap();
        assert_eq!(pairs.len(), 2);
        assert!(pairs.iter().all(|pair| pair.raw_data_id == Some(first)));
        let raw = db.get_raw_data_by_run_id(seed_run).unwrap();
        assert_eq!(
            raw.iter().find(|row| row.id == first).unwrap().status,
            "approved"
        );
        assert_eq!(
            raw.iter().find(|row| row.id == following).unwrap().status,
            "pending"
        );

        let (first_start, second_start) =
            tokio::join!(scheduler.start_bot(bot), scheduler.start_bot(bot));
        assert!(first_start.is_ok());
        assert_eq!(second_start.unwrap_err(), "Bot is already running");
        wait_for_bot(&scheduler, bot).await;
        let runs = db.get_bot_runs(bot).unwrap();
        assert_eq!(runs.len(), 3);
        assert_run(&runs[0], 3, "success", (1, 1), None);
        assert_run(&runs[1], 2, "error", (2, 2), Some("Stopped by request"));
        assert!(db
            .get_approved_data()
            .unwrap()
            .iter()
            .any(|pair| pair.raw_data_id == Some(following)));
    }

    #[tokio::test]
    async fn panic_in_bot_work_is_recorded_and_releases_the_run() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        let bot = db
            .create_bot("Processor", "processor", &BotConfig::default())
            .unwrap();
        let scheduler = BotScheduler::new(db.clone());
        scheduler
            .start_run(bot, || {
                Ok(|_, _| async {
                    panic!("bot work fixture panic");
                })
            })
            .await
            .unwrap();

        wait_for_bot(&scheduler, bot).await;
        assert!(!scheduler.is_running(bot).await);
        assert!(scheduler.running_bot_ids().await.is_empty());
        assert_run(
            &db.get_bot_runs(bot).unwrap()[0],
            1,
            "error",
            (0, 0),
            Some("Task error: bot work did not complete"),
        );

        scheduler.start_bot(bot).await.unwrap();
        wait_for_bot(&scheduler, bot).await;
        assert_run(
            &db.get_bot_runs(bot).unwrap()[0],
            2,
            "success",
            (0, 0),
            None,
        );
    }

    #[test]
    fn bot_error_diagnostic_accepts_only_exact_http_statuses() {
        let context = "Crawler requires a successful response; redirects are disabled";
        for (input, expected) in [
            ("404 Not Found", "404"),
            ("403 Forbidden", "403"),
            ("500 Internal Server Error", "500"),
            ("599 <unknown status code>", "599"),
            ("404", "404"),
        ] {
            let safe = BotScheduler::run_error_diagnostic(&format!("{context} ({input})"));
            assert_eq!(safe, format!("{context} ({expected})"));
            assert_eq!(BotScheduler::run_error_diagnostic(&safe), safe);
        }
        for input in ["099", "4040", "é04", "404 Not Found extra", "404 ", "404 X"] {
            let safe = BotScheduler::run_error_diagnostic(&format!("{context} ({input})"));
            assert_eq!(safe, "details omitted", "{input}");
            assert_eq!(BotScheduler::run_error_diagnostic(&safe), safe);
        }
        assert_eq!(
            BotScheduler::run_error_diagnostic(&format!("{context} (404) extra")),
            "details omitted"
        );
    }

    #[tokio::test]
    async fn bot_scheduler_persists_only_safe_run_errors() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        let scheduler = BotScheduler::new(db.clone());
        let processor = db
            .create_bot("Processor", "processor", &BotConfig::default())
            .unwrap();
        let source = db.create_bot_run(processor).unwrap();
        db.insert_raw_data(source, None, None, "First. Second.", "seed")
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER fail_approve BEFORE UPDATE ON raw_data
                 BEGIN SELECT RAISE(ABORT, '/private/fixture.sqlite'); END;",
            )
            .unwrap();
        run(&scheduler, processor).await;
        assert_run(
            &db.get_bot_runs(processor).unwrap()[0],
            2,
            "error",
            (0, 0),
            Some("Approve error"),
        );
        scheduler
            .start_run(processor, || {
                Ok(|_, _| async {
                    Err("Fetch error: https://example.invalid/path?secret=fixture".into())
                })
            })
            .await
            .unwrap();
        wait_for_bot(&scheduler, processor).await;
        assert_run(
            &db.get_bot_runs(processor).unwrap()[0],
            3,
            "error",
            (0, 0),
            Some("Fetch error"),
        );
        let unknown = db
            .create_bot("Unknown", "<fixture>", &BotConfig::default())
            .unwrap();
        run(&scheduler, unknown).await;
        assert_run(
            &db.get_bot_runs(unknown).unwrap()[0],
            4,
            "error",
            (0, 0),
            Some("Unknown bot type"),
        );
    }

    #[test]
    fn older_supervisor_cannot_remove_a_successor() {
        let (stop, _receiver) = watch::channel(false);
        let mut running = HashMap::from([(1, RunningBot { run_id: 3, stop })]);
        BotScheduler::remove_run(&mut running, 1, 2);
        assert_eq!(running[&1].run_id, 3);
        BotScheduler::remove_run(&mut running, 1, 3);
        assert!(running.is_empty());
    }

    fn assert_run(run: &BotRun, id: i64, status: &str, counts: (i64, i64), error: Option<&str>) {
        assert_eq!((run.id, run.status.as_str()), (id, status));
        assert_eq!(run.finished_at.is_some(), status != "running");
        assert_eq!((run.items_found, run.items_added), counts);
        assert_eq!(run.error_msg.as_deref(), error);
    }

    fn finish_fixture(close_stderr: bool) -> (std::process::ExitStatus, String) {
        let mut child = TestChild(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "web::bots::scheduler::tests::finish_failure_fixture",
                    "--nocapture",
                ])
                .env(
                    "AIRUST_BOT_FINISH_FIXTURE",
                    if close_stderr {
                        "closed-stderr"
                    } else {
                        "capture"
                    },
                )
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut stderr_pipe = child.0.stderr.take();
        if close_stderr {
            drop(stderr_pipe.take());
            child.0.stdin.take().unwrap().write_all(b"x").unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        let status = loop {
            if let Some(status) = child.0.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "bot finish fixture timed out");
            std::thread::sleep(Duration::from_millis(10));
        };
        let mut stderr = String::new();
        if let Some(mut pipe) = stderr_pipe {
            pipe.read_to_string(&mut stderr).unwrap();
        }
        (status, stderr)
    }

    #[cfg(unix)]
    #[test]
    fn bot_finish_failure_releases_handle_when_stderr_is_closed() {
        assert!(finish_fixture(true).0.success());
    }

    #[test]
    fn bot_finish_failure_reports_stderr_once_and_allows_restart() {
        let (status, stderr) = finish_fixture(false);
        assert!(status.success(), "{stderr}");
        assert_eq!(
            stderr.lines().filter(|line| line.starts_with("Bot ")).collect::<Vec<_>>(),
            [
                "Bot 1 run 2 could not record status success: SQLite update failed (ConstraintViolation, 1811)",
                "Bot 2 run 4 could not record status error: SQLite update failed (ConstraintViolation, 1811), run error: Crawler depth is limited to 5",
                "Bot 3 run 6 could not record status success: expected one updated row, got 0",
                "Bot 1 run 7 could not record status error: SQLite update failed (ConstraintViolation, 1811), run error: Approve error",
            ],
        );
        assert!(!stderr.contains("private fixture text"));
    }

    #[tokio::test]
    async fn finish_failure_fixture() {
        let Ok(mode) = std::env::var("AIRUST_BOT_FINISH_FIXTURE") else {
            return;
        };
        if mode == "closed-stderr" {
            std::io::stdin().read_exact(&mut [0]).unwrap();
        }
        let db = Arc::new(Database::open(":memory:").unwrap());
        let scheduler = BotScheduler::new(db.clone());
        let processor = db
            .create_bot(
                "Processor",
                "processor",
                &BotConfig {
                    strategy: "sentence".into(),
                    min_length: 1,
                    ..BotConfig::default()
                },
            )
            .unwrap();
        let seed_run = db.create_bot_run(processor).unwrap();
        db.insert_raw_data(seed_run, None, None, "First. One.", "first")
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER fail_finish BEFORE UPDATE ON bot_runs
             BEGIN SELECT RAISE(ABORT, 'private fixture text'); END;",
            )
            .unwrap();

        run(&scheduler, processor).await;
        assert_run(
            &db.get_bot_runs(processor).unwrap()[0],
            2,
            "running",
            (0, 0),
            None,
        );
        assert_eq!(db.get_approved_data().unwrap().len(), 1);
        db.conn
            .lock()
            .unwrap()
            .execute_batch("DROP TRIGGER fail_finish;")
            .unwrap();
        db.insert_raw_data(seed_run, None, None, "Second. Two.", "second")
            .unwrap();
        run(&scheduler, processor).await;
        let runs = db.get_bot_runs(processor).unwrap();
        assert_run(&runs[0], 3, "success", (1, 1), None);
        assert_run(&runs[1], 2, "running", (0, 0), None);
        assert_eq!(db.get_approved_data().unwrap().len(), 2);

        let crawler = db
            .create_bot(
                "Crawler",
                "crawler",
                &BotConfig {
                    max_depth: 6,
                    ..BotConfig::default()
                },
            )
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER fail_finish BEFORE UPDATE ON bot_runs
             BEGIN SELECT RAISE(ABORT, 'private fixture text'); END;",
            )
            .unwrap();
        run(&scheduler, crawler).await;
        assert_run(
            &db.get_bot_runs(crawler).unwrap()[0],
            4,
            "running",
            (0, 0),
            None,
        );
        db.conn
            .lock()
            .unwrap()
            .execute_batch("DROP TRIGGER fail_finish;")
            .unwrap();
        run(&scheduler, crawler).await;
        let runs = db.get_bot_runs(crawler).unwrap();
        assert_run(
            &runs[0],
            5,
            "error",
            (0, 0),
            Some("Crawler depth is limited to 5"),
        );
        assert_run(&runs[1], 4, "running", (0, 0), None);

        let missing = db
            .create_bot("Empty Processor", "processor", &BotConfig::default())
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER erase_run AFTER INSERT ON bot_runs
             BEGIN DELETE FROM bot_runs WHERE id = NEW.id; END;",
            )
            .unwrap();
        run(&scheduler, missing).await;
        assert!(db.get_bot_runs(missing).unwrap().is_empty());

        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "DROP TRIGGER erase_run;
             CREATE TEMP TRIGGER fail_approve BEFORE UPDATE ON raw_data
             BEGIN SELECT RAISE(ABORT, 'private fixture text'); END;
             CREATE TEMP TRIGGER fail_finish BEFORE UPDATE ON bot_runs
             BEGIN SELECT RAISE(ABORT, 'private fixture text'); END;",
            )
            .unwrap();
        db.insert_raw_data(seed_run, None, None, "Third. Three.", "third")
            .unwrap();
        run(&scheduler, processor).await;
        assert_run(
            &db.get_bot_runs(processor).unwrap()[0],
            7,
            "running",
            (0, 0),
            None,
        );
    }

    #[test]
    fn finish_bot_run_rejects_an_update_to_a_missing_row() {
        let db = Database::open(":memory:").unwrap();
        assert_eq!(
            db.finish_bot_run(1, "success", 1, 1, None),
            Err("Finish run error: expected one updated row, got 0".into())
        );
    }
}
