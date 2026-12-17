use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use super::crawler::CrawlerBot;
use super::processor::ProcessorBot;
use crate::web::db::Database;

pub struct BotScheduler {
    running: Arc<Mutex<HashMap<i64, JoinHandle<()>>>>,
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
        let bot = self
            .db
            .get_bot(bot_id)?
            .ok_or_else(|| "Bot not found".to_string())?;

        let mut running_guard = self.running.lock().await;
        if running_guard.contains_key(&bot_id) {
            return Err("Bot is already running".to_owned());
        }
        let run_id = self.db.create_bot_run(bot_id)?;
        let db = self.db.clone();
        let running = self.running.clone();
        let config = bot.config.clone();
        let bot_type = bot.bot_type.clone();

        let handle = tokio::spawn(async move {
            let result = match bot_type.as_str() {
                "crawler" => CrawlerBot::run(&config, &db, run_id).await,
                "processor" => {
                    let db2 = db.clone();
                    let config2 = config.clone();
                    tokio::task::spawn_blocking(move || ProcessorBot::process(&db2, &config2))
                        .await
                        .map_err(|e| format!("Task error: {}", e))
                        .and_then(|r| r)
                }
                _ => Err(format!("Unknown bot type: {}", bot_type)),
            };

            let (status, found, added, run_error) = match result {
                Ok((found, added)) => ("success", found, added, None),
                Err(error) => ("error", 0, 0, Some(error)),
            };
            if let Err(error) =
                db.finish_bot_run_checked(run_id, status, found, added, run_error.as_deref())
            {
                let run_detail = run_error.as_deref().map_or_else(String::new, |error| {
                    format!(", run error: {}", Self::run_error_diagnostic(error))
                });
                let _ = writeln!(
                    std::io::stderr(),
                    "Bot {bot_id} run {run_id} could not record status {status}: {}{run_detail}",
                    error.diagnostic()
                );
            }

            let mut running = running.lock().await;
            running.remove(&bot_id);
        });

        running_guard.insert(bot_id, handle);

        Ok(())
    }

    fn run_error_diagnostic(error: &str) -> String {
        const MAX_CHARS: usize = 128;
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
        ];
        const ERROR_CONTEXTS: &[&str] = &[
            "DNS lookup failed",
            "Client error",
            "Fetch error",
            "Read error",
            "Crawler requires a successful response; redirects are disabled",
            "Task error",
            "Unknown bot type",
            "Lock error",
            "Query error",
            "Row error",
            "Insert raw data error",
            "Approve error",
            "Insert approved data error",
            "Pair transaction error",
            "Pair rollback error",
            "Pair commit error",
        ];
        let message = if FIXED_MESSAGES.contains(&error) {
            error
        } else {
            ERROR_CONTEXTS
                .iter()
                .copied()
                .find(|context| {
                    error
                        .strip_prefix(context)
                        .is_some_and(|suffix| suffix.starts_with(": ") || suffix.starts_with(" ("))
                })
                .unwrap_or("details omitted")
        };
        message.chars().take(MAX_CHARS).collect()
    }

    pub async fn stop_bot(&self, bot_id: i64) -> Result<(), String> {
        let mut running = self.running.lock().await;
        if let Some(handle) = running.remove(&bot_id) {
            handle.abort();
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
        tokio::time::timeout(Duration::from_secs(10), async {
            while scheduler.is_running(bot).await {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("bot did not finish");
        assert!(scheduler.running_bot_ids().await.is_empty());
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
