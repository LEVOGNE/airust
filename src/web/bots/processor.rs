use sha2::{Digest, Sha256};
use std::sync::Arc;

use super::models::{BotConfig, RawData, RunOutcome};
use crate::web::db::Database;

pub struct ProcessorBot;

#[cfg(test)]
thread_local! {
    static SOURCE_OBSERVER: std::cell::RefCell<Option<SourceObserver>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
type SourceObserver = (ObservationPoint, Box<dyn FnOnce()>);

#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ObservationPoint {
    Claimed,
    StoredPair,
}

#[derive(Debug, Clone)]
pub struct QAPair {
    pub input: String,
    pub output: String,
}

impl ProcessorBot {
    pub fn process(db: &Arc<Database>, config: &BotConfig) -> Result<(i64, i64), String> {
        Self::process_until_stopped(db, config, || false).map(RunOutcome::counts)
    }

    pub(super) fn process_until_stopped(
        db: &Database,
        config: &BotConfig,
        should_stop: impl Fn() -> bool,
    ) -> Result<RunOutcome, String> {
        if should_stop() {
            return Ok(RunOutcome::Stopped(0, 0));
        }
        let Some(last) = db.last_raw_id()? else {
            return Ok(RunOutcome::Finished(0, 0));
        };
        let mut pending = Vec::new();
        let mut next = db.pending_page(last, |raw| pending.push(raw))?;
        let mut unchecked = next;
        while let Some(through) = unchecked {
            if should_stop() {
                return Ok(RunOutcome::Stopped(0, 0));
            }
            unchecked = db.pending_page(through, |_| {})?;
        }
        let mut items_found: i64 = 0;
        let mut items_added: i64 = 0;

        loop {
            for raw in pending.drain(..) {
                if should_stop() {
                    return Ok(RunOutcome::Stopped(items_found, items_added));
                }
                let (found, added) = Self::process_source(db, config, &raw)?;
                items_found += found;
                items_added += added;
            }

            let Some(through) = next else {
                break;
            };
            if should_stop() {
                return Ok(RunOutcome::Stopped(items_found, items_added));
            }
            next = db.pending_page(through, |raw| pending.push(raw))?;
        }
        Ok(RunOutcome::Finished(items_found, items_added))
    }

    fn process_source(
        db: &Database,
        config: &BotConfig,
        raw: &RawData,
    ) -> Result<(i64, i64), String> {
        if !db.claim_raw_data(raw.id)? {
            return Ok((0, 0));
        }
        #[cfg(test)]
        Self::observe(ObservationPoint::Claimed);
        if Self::is_binary_content(&raw.content) {
            eprintln!("Skipping binary content for raw_data id={}", raw.id);
            return Ok((0, 0));
        }
        let cleaned = Self::clean_content(&raw.content);
        if cleaned.is_empty() {
            return Ok((0, 0));
        }

        let mut pairs = match config.strategy.as_str() {
            "paragraph" => Self::strategy_paragraph(&cleaned, config.min_length),
            "sentence" => Self::strategy_sentence(&cleaned, config.min_length),
            _ => Self::strategy_heading_content(&cleaned, config.min_length),
        };
        if let Some(ref title) = raw.title {
            pairs.extend(Self::generate_page_summary_qa(title, &cleaned));
        }

        let found = pairs.len() as i64;
        let mut added = 0;
        for pair in pairs {
            let mut hasher = Sha256::new();
            hasher.update(pair.input.as_bytes());
            hasher.update(b":");
            hasher.update(pair.output.as_bytes());
            let hash = format!("{:x}", hasher.finalize());
            if db.store_processed_pair(raw, &pair.input, &pair.output, &hash)? {
                added += 1;
                #[cfg(test)]
                Self::observe(ObservationPoint::StoredPair);
            }
        }
        Ok((found, added))
    }

    #[cfg(test)]
    pub(super) fn observe_source(point: ObservationPoint, observer: impl FnOnce() + 'static) {
        SOURCE_OBSERVER.with(|slot| {
            assert!(slot
                .borrow_mut()
                .replace((point, Box::new(observer)))
                .is_none());
        });
    }

    #[cfg(test)]
    fn observe(point: ObservationPoint) {
        let observer = SOURCE_OBSERVER.with(|slot| {
            let matches = slot.borrow().as_ref().is_some_and(|(at, _)| *at == point);
            if matches {
                slot.take()
            } else {
                None
            }
        });
        if let Some((_, observer)) = observer {
            observer();
        }
    }

    fn is_binary_content(text: &str) -> bool {
        let total = text.chars().count();
        if total == 0 {
            return true;
        }

        let non_printable = text
            .chars()
            .filter(|c| {
                !c.is_alphanumeric()
                    && !c.is_whitespace()
                    && !c.is_ascii_punctuation()
                    && *c != 'ä'
                    && *c != 'ö'
                    && *c != 'ü'
                    && *c != 'Ä'
                    && *c != 'Ö'
                    && *c != 'Ü'
                    && *c != 'ß'
                    && *c != 'é'
                    && *c != 'è'
                    && *c != 'à'
                    && *c != 'ñ'
            })
            .count();

        let replacements = text.chars().filter(|&c| c == '\u{FFFD}').count();
        non_printable as f64 / total as f64 > 0.10 || replacements as f64 / total as f64 > 0.10
    }

    fn clean_content(text: &str) -> String {
        let lines: Vec<String> = text
            .lines()
            .map(|line| {
                let mut result = String::new();
                let mut prev_space = false;
                for c in line.trim().chars() {
                    if c.is_whitespace() {
                        if !prev_space {
                            result.push(' ');
                            prev_space = true;
                        }
                    } else {
                        result.push(c);
                        prev_space = false;
                    }
                }
                result
            })
            .filter(|line| !line.trim().is_empty())
            .collect();

        lines.join("\n")
    }

    fn heading_to_question(heading: &str) -> String {
        let h = heading.trim();

        if h.ends_with('?') {
            return h.to_string();
        }

        let lower = h.to_lowercase();

        if lower.starts_with("über ") || lower == "über uns" {
            return format!(
                "What can be learned about {}?",
                h[5..].trim_end_matches(':')
            );
        }
        if lower.starts_with("about ") || lower == "about us" {
            return format!("What is {}?", h[6..].trim_end_matches(':'));
        }
        if lower.starts_with("how to") || lower.starts_with("wie ") {
            return format!("{}?", h.trim_end_matches(':'));
        }
        if lower.starts_with("warum") || lower.starts_with("why") {
            return format!("{}?", h.trim_end_matches(':'));
        }
        if lower.starts_with("kontakt") || lower.starts_with("contact") {
            return format!("How can {} be contacted?", h.trim_end_matches(':'));
        }
        if lower.starts_with("faq") || lower.starts_with("häufige fragen") {
            return format!(
                "What frequently asked questions concern {}?",
                h.trim_end_matches(':')
            );
        }

        format!("What is {}?", h.trim_end_matches(':'))
    }

    fn truncate_at_sentence(text: &str, max_len: usize) -> String {
        if text.len() <= max_len {
            return text.to_string();
        }

        let mut end = max_len;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let truncated = &text[..end];

        let last_period = truncated.rfind(". ");
        let last_excl = truncated.rfind("! ");
        let last_quest = truncated.rfind("? ");

        let best = [last_period, last_excl, last_quest]
            .iter()
            .filter_map(|&pos| pos)
            .max();

        match best {
            Some(pos) => text[..=pos].trim().to_string(),
            None => match truncated.rfind(' ') {
                Some(pos) => format!("{}...", text[..pos].trim()),
                None => format!("{}...", truncated),
            },
        }
    }

    fn split_sentences(text: &str) -> Vec<String> {
        let mut sentences = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len();
        let mut i = 0;

        let abbrevs = [
            "Dr.", "Mr.", "Mrs.", "Ms.", "Prof.", "Nr.", "St.", "Str.", "z.B.", "d.h.", "u.a.",
            "o.ä.", "etc.", "bzw.", "inkl.", "zzgl.", "ca.", "max.", "min.", "tel.", "Tel.",
            "Fax.", "Abs.", "e.V.", "i.d.R.", "u.U.", "z.T.",
        ];

        while i < len {
            current.push(chars[i]);

            if (chars[i] == '.' || chars[i] == '!' || chars[i] == '?')
                && i + 1 < len
                && chars[i + 1].is_whitespace()
            {
                let current_trimmed = current.trim();
                let is_abbrev = abbrevs.iter().any(|a| current_trimmed.ends_with(a));

                if !is_abbrev {
                    let sentence = current.trim().to_string();
                    if !sentence.is_empty() {
                        sentences.push(sentence);
                    }
                    current = String::new();
                }
            }
            i += 1;
        }

        let remainder = current.trim().to_string();
        if !remainder.is_empty() {
            sentences.push(remainder);
        }

        sentences
    }

    fn sentence_to_question(sentence: &str) -> String {
        let s = sentence
            .trim()
            .trim_end_matches('.')
            .trim_end_matches('!')
            .trim();
        if s.ends_with('?') {
            return s.to_string();
        }
        if s.is_empty() {
            return String::new();
        }

        let lower = s.to_lowercase();
        if lower.starts_with("wir ")
            || lower.starts_with("unser")
            || lower.starts_with("die ")
            || lower.starts_with("das ")
            || lower.starts_with("der ")
        {
            format!("What does this mean: {}?", s)
        } else {
            format!("What is {}?", s)
        }
    }

    fn strategy_heading_content(content: &str, min_length: usize) -> Vec<QAPair> {
        let mut pairs = Vec::new();
        let lines: Vec<&str> = content.lines().collect();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i].trim();

            let is_heading = !line.is_empty()
                && line.len() < 100
                && !line.ends_with('.')
                && (line
                    .chars()
                    .next()
                    .map(|c| c.is_uppercase())
                    .unwrap_or(false));

            if is_heading && i + 1 < lines.len() {
                let mut body = Vec::new();
                let mut j = i + 1;
                while j < lines.len() {
                    let next = lines[j].trim();
                    if next.is_empty() && !body.is_empty() {
                        break;
                    }
                    if !next.is_empty() {
                        body.push(next);
                    }
                    j += 1;
                }

                let full_answer = body.join(" ");
                let answer = Self::truncate_at_sentence(&full_answer, 500);

                if line.len() >= min_length && answer.len() >= min_length {
                    let question = Self::heading_to_question(line);
                    pairs.push(QAPair {
                        input: question,
                        output: answer,
                    });
                }
                i = j;
            } else {
                i += 1;
            }
        }

        pairs
    }

    fn strategy_paragraph(content: &str, min_length: usize) -> Vec<QAPair> {
        let mut pairs = Vec::new();
        let paragraphs: Vec<&str> = content.split("\n\n").collect();

        for para in paragraphs {
            let text = para.trim();
            if text.len() < min_length {
                continue;
            }

            let sentences = Self::split_sentences(text);
            if sentences.is_empty() {
                continue;
            }

            let first_sentence = sentences[0].trim();
            if first_sentence.len() >= min_length && text.len() > first_sentence.len() {
                let question = Self::sentence_to_question(first_sentence);
                let answer = Self::truncate_at_sentence(text, 500);
                if !question.is_empty() {
                    pairs.push(QAPair {
                        input: question,
                        output: answer,
                    });
                }
            }
        }

        pairs
    }

    fn strategy_sentence(content: &str, min_length: usize) -> Vec<QAPair> {
        let mut pairs = Vec::new();
        let sentences = Self::split_sentences(content);
        let filtered: Vec<&String> = sentences.iter().filter(|s| s.len() >= min_length).collect();

        for chunk in filtered.chunks(2) {
            if chunk.len() == 2 {
                let question = Self::sentence_to_question(chunk[0]);
                let answer = Self::truncate_at_sentence(chunk[1], 500);
                if !question.is_empty() {
                    pairs.push(QAPair {
                        input: question,
                        output: answer,
                    });
                }
            }
        }

        pairs
    }

    fn generate_page_summary_qa(title: &str, content: &str) -> Vec<QAPair> {
        let mut pairs = Vec::new();
        let title = title.trim();

        if title.is_empty() || title.len() < 3 || content.trim().is_empty() {
            return pairs;
        }

        let first_para = content.split("\n\n").next().unwrap_or(content).trim();

        let answer = if first_para.len() >= 20 {
            Self::truncate_at_sentence(first_para, 500)
        } else {
            Self::truncate_at_sentence(content, 500)
        };

        if answer.len() < 20 {
            return pairs;
        }

        pairs.push(QAPair {
            input: format!("What is {}?", title),
            output: answer.clone(),
        });

        if !title.ends_with('?') {
            pairs.push(QAPair {
                input: format!("{}?", title),
                output: answer,
            });
        }

        pairs
    }
}

#[cfg(test)]
mod pair_tests {
    use super::*;
    use rusqlite::Connection;

    fn setup() -> (Arc<Database>, BotConfig, i64) {
        let config = BotConfig {
            strategy: "sentence".into(),
            min_length: 1,
            ..BotConfig::default()
        };
        let db = Arc::new(Database::open(":memory:").unwrap());
        let bot = db.create_bot("reader", "processor", &config).unwrap();
        let run = db.create_bot_run(bot).unwrap();
        (db, config, run)
    }

    #[test]
    #[ignore = "manual stop latency observation"]
    fn processor_stop_source_latency() {
        use std::{
            sync::mpsc,
            time::{Duration, Instant},
        };
        use tokio::sync::watch;

        for pair_count in [2, 64, 256] {
            let source = (0..pair_count)
                .map(|pair| format!("Question number {pair:04}. Answer number {pair:04}. "))
                .collect::<String>();
            for repetition in 1..=7 {
                let directory = tempfile::tempdir().unwrap();
                let db =
                    Database::open(directory.path().join("bots.db").to_str().unwrap()).unwrap();
                let config = BotConfig {
                    strategy: "sentence".into(),
                    min_length: 1,
                    ..BotConfig::default()
                };
                let bot = db.create_bot("Fixture", "processor", &config).unwrap();
                let run = db.create_bot_run(bot).unwrap();
                let following = db
                    .insert_raw_data(run, None, None, "Following. Later.", "following")
                    .unwrap();
                let claimed = db
                    .insert_raw_data(run, None, None, &source, "claimed")
                    .unwrap();
                let (stop, receiver) = watch::channel(false);
                let (entered, wait_for_claim) = mpsc::sync_channel(0);
                let (release, wait_for_stop) = mpsc::sync_channel(0);
                let elapsed = std::thread::scope(|scope| {
                    let worker = scope.spawn(|| {
                        ProcessorBot::observe_source(ObservationPoint::Claimed, move || {
                            entered.send(()).unwrap();
                            wait_for_stop.recv_timeout(Duration::from_secs(10)).unwrap();
                        });
                        let outcome = ProcessorBot::process_until_stopped(&db, &config, || {
                            *receiver.borrow()
                        });
                        (Instant::now(), outcome.unwrap())
                    });
                    wait_for_claim
                        .recv_timeout(Duration::from_secs(10))
                        .unwrap();
                    let started = Instant::now();
                    stop.send(true).unwrap();
                    release.send(()).unwrap();
                    let (finished, outcome) = worker.join().unwrap();
                    assert!(
                        matches!(outcome, RunOutcome::Stopped(found, added) if (found, added) == (pair_count, pair_count))
                    );
                    finished.duration_since(started)
                });
                println!(
                    "BOT_STOP_LATENCY {pair_count} {} {repetition} {}",
                    source.len(),
                    elapsed.as_micros()
                );
                let rows = statuses(&db.conn.lock().unwrap());
                assert!(rows.contains(&(claimed, "approved".into())));
                assert!(rows.contains(&(following, "pending".into())));
            }
        }
    }

    fn statuses(conn: &Connection) -> Vec<(i64, String)> {
        conn.prepare("SELECT id,status FROM raw_data ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn pending_source(db: &Database, id: i64) -> RawData {
        let mut source = None;
        db.pending_page(id, |raw| {
            if raw.id == id {
                source = Some(raw);
            }
        })
        .unwrap();
        source.unwrap()
    }

    #[test]
    fn competing_processor_claims_publish_only_the_winners_pairs_and_counts() {
        for different_strategy in [false, true] {
            let (db, config, run) = setup();
            let other = BotConfig {
                strategy: if different_strategy {
                    "paragraph".into()
                } else {
                    config.strategy.clone()
                },
                ..config.clone()
            };
            let other_bot = db
                .create_bot("Other processor", "processor", &other)
                .unwrap();
            let other = db.get_bot(other_bot).unwrap().unwrap().config;
            let id = db
                .insert_raw_data(run, None, None, "First. One. Second. Two.", "compete")
                .unwrap();
            let first = pending_source(&db, id);
            let second = pending_source(&db, id);
            let barrier = std::sync::Barrier::new(2);
            let (first_result, second_result) = std::thread::scope(|scope| {
                let first_task = scope.spawn(|| {
                    barrier.wait();
                    ProcessorBot::process_source(&db, &config, &first).unwrap()
                });
                let second_task = scope.spawn(|| {
                    barrier.wait();
                    ProcessorBot::process_source(&db, &other, &second).unwrap()
                });
                (first_task.join().unwrap(), second_task.join().unwrap())
            });
            let second_wins = first_result == (0, 0);
            let paragraph_wins = different_strategy && second_wins;
            let expected_counts = if paragraph_wins { (1, 1) } else { (2, 2) };
            if second_wins {
                assert_eq!(second_result, expected_counts);
            } else {
                assert_eq!(first_result, expected_counts);
                assert_eq!(second_result, (0, 0));
            }
            let mut outputs = db
                .get_approved_data()
                .unwrap()
                .into_iter()
                .map(|pair| pair.output)
                .collect::<Vec<_>>();
            outputs.sort_unstable();
            let expected = if paragraph_wins {
                &["First. One. Second. Two."][..]
            } else {
                &["One.", "Two."][..]
            };
            assert_eq!(outputs, expected);
            assert_eq!(
                statuses(&db.conn.lock().unwrap())[0],
                (id, "approved".into())
            );
        }
    }

    #[test]
    fn processor_claim_keeps_a_manual_rejection_after_reading_the_source() {
        let (db, config, run) = setup();
        let id = db
            .insert_raw_data(run, None, None, "First. One.", "reject")
            .unwrap();
        let raw = pending_source(&db, id);
        db.reject_raw_data(id).unwrap();
        assert_eq!(
            ProcessorBot::process_source(&db, &config, &raw).unwrap(),
            (0, 0)
        );
        assert_eq!(
            statuses(&db.conn.lock().unwrap()),
            [(id, "rejected".into())]
        );
        assert!(db.get_approved_data().unwrap().is_empty());
    }

    #[test]
    fn processor_claim_single_run_oracle() {
        let (db, config, run) = setup();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER oracle_raw_time AFTER INSERT ON raw_data
                 BEGIN UPDATE raw_data SET created_at = '2026-01-01 00:00:00' WHERE id = NEW.id; END;
                 CREATE TEMP TRIGGER oracle_approved_time AFTER INSERT ON approved_data
                 BEGIN UPDATE approved_data SET created_at = '2026-01-01 00:00:00' WHERE id = NEW.id; END;",
            )
            .unwrap();
        db.insert_raw_data(run, Some("source"), None, "First. Größe.", "text")
            .unwrap();
        db.insert_raw_data(run, None, None, "\u{fffd}\u{fffd}", "binary")
            .unwrap();
        let counts = ProcessorBot::process(&db, &config).unwrap();
        let mut raw = db.get_raw_data_by_run_id(run).unwrap();
        raw.sort_unstable_by_key(|row| row.id);
        let pairs = db.get_approved_data().unwrap();
        assert_eq!(counts, (1, 1));
        assert_eq!(
            raw.iter()
                .map(|row| row.status.as_str())
                .collect::<Vec<_>>(),
            ["approved", "approved", "pending"]
        );
        assert_eq!(pairs[0].output, "Größe.");
        println!(
            "PROCESSOR_CLAIM_ORACLE {}",
            serde_json::to_string(&(counts, raw, pairs)).unwrap()
        );
    }

    #[test]
    fn processed_pair_keeps_legacy_hash_with_colons_in_both_fields() {
        let (db, config, run) = setup();
        let text = "A::B? Größe: C::D.";
        db.insert_raw_data(run, None, None, text, "source").unwrap();
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (1, 1));
        let raw = db.get_raw_data_by_run_id(run).unwrap();
        let pair = &raw[1];
        assert_eq!(pair.title.as_deref(), Some("A::B?"));
        assert_eq!(pair.content, "Größe: C::D.");
        assert_eq!(
            pair.content_hash,
            "2277c01f2ba8bdbcb9b219d446c4b8fcefd0014f93deaa0ac91d2f56bf5f02aa"
        );
        db.approve_raw_data(pair.id).unwrap();
        db.insert_raw_data(run, None, None, text, "second-source")
            .unwrap();
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (1, 0));
        assert_eq!(db.get_approved_data().unwrap().len(), 1);
    }

    #[test]
    fn truncation_preserves_complete_characters_and_sentence_priority() {
        for character in ['é', '界', '🦀'] {
            let prefix = "a".repeat(499);
            let input = format!("{prefix}{character}rest");
            assert_eq!(
                ProcessorBot::truncate_at_sentence(&input, 500),
                format!("{prefix}...")
            );
            let input = format!("Done! {}{character}rest", "a".repeat(493));
            assert_eq!(ProcessorBot::truncate_at_sentence(&input, 500), "Done!");
        }
    }

    #[test]
    fn truncation_preserves_existing_boundaries() {
        for prefix in ["a".repeat(500), "é".repeat(250)] {
            assert_eq!(ProcessorBot::truncate_at_sentence(&prefix, 500), prefix);
            assert_eq!(
                ProcessorBot::truncate_at_sentence(&format!("{prefix}rest"), 500),
                format!("{prefix}...")
            );
        }
        let text = format!("First? Second. {}", "a".repeat(500));
        assert_eq!(
            ProcessorBot::truncate_at_sentence(&text, 500),
            "First? Second."
        );
        let text = format!("First {}", "a".repeat(500));
        assert_eq!(ProcessorBot::truncate_at_sentence(&text, 500), "First...");
    }

    #[test]
    fn processed_unicode_answer_keeps_the_pair_and_approves_the_source() {
        let (db, config, run) = setup();
        let prefix = "a".repeat(499);
        let text = format!("Frage? {prefix}界ende.");
        let source = db
            .insert_raw_data(run, None, None, &text, "unicode")
            .unwrap();
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (1, 1));
        let pairs = db.get_approved_data().unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].raw_data_id, Some(source));
        assert_eq!(pairs[0].input, "Frage?");
        assert_eq!(pairs[0].output, format!("{prefix}..."));
        assert_eq!(
            statuses(&db.conn.lock().unwrap()),
            [(source, "approved".into()), (source + 1, "pending".into())]
        );
    }

    #[test]
    fn second_approved_failure_preserves_only_complete_pairs_and_restart_state() {
        let (db, config, run) = setup();
        db.insert_raw_data(run, Some("url"), None, "First. One. Second. Two.", "seed")
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER fail_second BEFORE INSERT ON approved_data
            WHEN NEW.output = 'Two.' BEGIN SELECT RAISE(ABORT,'second pair'); END",
            )
            .unwrap();
        let error = ProcessorBot::process(&db, &config).unwrap_err();
        assert!(error.starts_with("Insert approved data error:") && error.contains("second pair"));
        {
            let conn = db.conn.lock().unwrap();
            assert_eq!(
                statuses(&conn),
                [(1, "approved".into()), (2, "pending".into())]
            );
            conn.execute_batch("DROP TRIGGER fail_second").unwrap();
        }
        let approved = db.get_approved_data().unwrap();
        assert_eq!(approved.len(), 1);
        assert_eq!(
            (
                approved[0].id,
                approved[0].raw_data_id,
                approved[0].output.as_str(),
                approved[0].source_url.as_deref()
            ),
            (1, Some(1), "One.", Some("url"))
        );
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (0, 0));
        assert_eq!(
            statuses(&db.conn.lock().unwrap()),
            [(1, "approved".into()), (2, "approved".into())]
        );
        assert_eq!(db.get_approved_data().unwrap().len(), 1);
    }

    #[test]
    fn descending_pages_exclude_new_pending_rows_and_preserve_ids_and_deduplication() {
        let (db, config, run) = setup();
        for n in 1..=257 {
            let body = if n == 1 || n == 257 {
                "First. Unique."
            } else {
                ""
            };
            db.insert_raw_data(run, None, None, body, &format!("seed-{n}"))
                .unwrap();
        }
        db.conn.lock().unwrap().execute_batch("CREATE TEMP TRIGGER inject AFTER UPDATE OF status ON raw_data
            WHEN OLD.id = 257 BEGIN INSERT INTO raw_data(bot_run_id,content,content_hash) VALUES(NEW.bot_run_id,'Next. Later.','external'); END").unwrap();
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (2, 1));
        let pending = db.get_pending_raw_data().unwrap();
        assert_eq!(
            pending
                .iter()
                .map(|r| (r.id, r.content.as_str()))
                .collect::<Vec<_>>(),
            [(259, "Unique."), (258, "Next. Later.")]
        );
        let approved = db.get_approved_data().unwrap();
        assert_eq!((approved[0].id, approved[0].raw_data_id), (1, Some(257)));
        assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (1, 1));
        let approved = db.get_approved_data().unwrap();
        assert_eq!(
            approved
                .iter()
                .map(|r| (r.id, r.raw_data_id, r.output.as_str()))
                .collect::<Vec<_>>(),
            [(2, Some(258), "Later."), (1, Some(257), "Unique.")]
        );
    }

    #[test]
    fn unreadable_later_page_precedes_any_status_change() {
        let (db, config, run) = setup();
        for n in 0..257 {
            db.insert_raw_data(run, None, None, "one", &n.to_string())
                .unwrap();
        }
        db.conn
            .lock()
            .unwrap()
            .execute_batch("UPDATE raw_data SET content=x'ff' WHERE id=1")
            .unwrap();
        assert!(ProcessorBot::process(&db, &config)
            .unwrap_err()
            .starts_with("Row error:"));
        assert!(statuses(&db.conn.lock().unwrap())
            .iter()
            .all(|(_, s)| s == "pending"));
    }

    #[test]
    fn processor_keeps_the_binary_threshold_and_cleans_accepted_text() {
        for (text, approved) in [
            ("A? Grüße.", true),
            ("A? Bbbbb🦀.", true),
            ("A? Bbbb🦀.", false),
            ("A? Bbbbb�.", true),
            ("A? Bbbb�.", false),
            ("", false),
        ] {
            let (db, config, run) = setup();
            let id = db.insert_raw_data(run, None, None, text, "seed").unwrap();
            let count = i64::from(approved);
            assert_eq!(ProcessorBot::process(&db, &config).unwrap(), (count, count));
            let pairs = db.get_approved_data().unwrap();
            assert_eq!(pairs.len(), count as usize);
            if approved {
                assert_eq!(pairs[0].input, "A?");
                assert_eq!(pairs[0].output, text.split_once(' ').unwrap().1);
            }
            let rows = statuses(&db.conn.lock().unwrap());
            assert_eq!(rows[0], (id, "approved".to_owned()));
        }
    }
}
