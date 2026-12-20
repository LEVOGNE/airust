#![cfg(feature = "web")]

use airust::web::db::Database;
use airust::{ResponseFormat, TrainingExample};
use serde_json::json;

#[test]
fn product_text_migration_updates_defaults_and_preserves_custom_translations() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("test.db");
    let path = path.to_str().unwrap();
    drop(Database::open(path).unwrap());
    let connection = rusqlite::Connection::open(path).unwrap();
    connection.execute("UPDATE translations SET text = 'v0.1.7' WHERE key = 'landing.badge.version' AND language_code = 'en'", []).unwrap();
    connection.execute("UPDATE translations SET text = 'My custom description' WHERE key = 'agent.tfidf.desc' AND language_code = 'en'", []).unwrap();
    drop(connection);
    let database = Database::open(path).unwrap();
    let translations = database.get_translations("en").unwrap();
    assert!(translations
        .iter()
        .any(|(key, text)| key == "landing.badge.version"
            && text == &format!("v{}", airust::VERSION)));
    assert!(translations
        .iter()
        .any(|(key, text)| key == "agent.tfidf.desc" && text == "My custom description"));
}

#[test]
fn legacy_database_migration_keeps_rows_and_persists_metadata_after_restart() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.db");
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TABLE training_data (
        id INTEGER PRIMARY KEY AUTOINCREMENT, category_id INTEGER, input TEXT NOT NULL,
        output_text TEXT NOT NULL, output_format TEXT NOT NULL DEFAULT 'text',
        weight REAL NOT NULL DEFAULT 1.0, created_at TEXT NOT NULL DEFAULT (datetime('now'))
    ); INSERT INTO training_data (input, output_text, weight) VALUES ('old input', 'old answer', 2.0);").unwrap();
    drop(connection);
    let database = Database::open(path.to_str().unwrap()).unwrap();
    let original = database.get_all_training_data().unwrap().remove(0);
    assert_eq!(original.id, 1);
    assert_eq!(original.weight, 2.0);
    assert!(original.metadata.is_none());
    let example = TrainingExample {
        input: "PDF passage".to_owned(),
        output: ResponseFormat::Json(json!({"answer": "content"})),
        weight: 1.5,
        metadata: Some(json!({"source_file": "sample.pdf", "page_number": 3})),
    };
    database.add_training_example(None, &example).unwrap();
    drop(database);
    let database = Database::open(path.to_str().unwrap()).unwrap();
    let rows = database.get_all_training_data().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].input, "old input");
    let exported = serde_json::to_string(&rows).unwrap();
    let imported: Vec<airust::web::routes::TrainingImportItem> =
        serde_json::from_str(&exported).unwrap();
    assert_eq!(imported[0].format, "json");
    assert_eq!(imported[0].metadata, example.metadata);
    let restored = rows.into_iter().next().unwrap().into_example();
    assert_eq!(restored.metadata, example.metadata);
    assert_eq!(restored.output.to_string(), example.output.to_string());
}

#[test]
fn invalid_training_batches_cannot_partially_update_the_database() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("training.db");
    let database = Database::open(path.to_str().unwrap()).unwrap();
    database
        .add_training_data(None, "existing", "answer", "text", 1.0)
        .unwrap();
    let valid = TrainingExample {
        input: "valid".to_owned(),
        output: "answer".into(),
        weight: 1.0,
        metadata: None,
    };
    let mut invalid = valid.clone();
    invalid.weight = f32::NAN;
    assert!(database
        .add_training_batch(&[(None, valid.clone()), (None, invalid)])
        .is_err());
    assert_eq!(database.get_all_training_data().unwrap().len(), 1);
    assert!(database
        .add_training_data(None, "invalid", "answer", "text", f64::INFINITY)
        .is_err());
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection
        .execute(
            "CREATE UNIQUE INDEX unique_training_input ON training_data(input)",
            [],
        )
        .unwrap();
    drop(connection);
    assert!(database
        .add_training_batch(&[(None, valid.clone()), (None, valid)])
        .is_err());
    let rows = database.get_all_training_data().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].input, "existing");
}

#[tokio::test]
async fn scheduler_registers_tasks_before_they_can_finish() {
    use airust::web::{bots::models::BotConfig, bots::scheduler::BotScheduler};
    use std::sync::Arc;
    let temp = tempfile::tempdir().unwrap();
    let database = Arc::new(Database::open(temp.path().join("bots.db").to_str().unwrap()).unwrap());
    let id = database
        .create_bot("Processor", "processor", &BotConfig::default())
        .unwrap();
    let scheduler = BotScheduler::new(database);
    let (first, second) = tokio::join!(scheduler.start_bot(id), scheduler.start_bot(id));
    assert!(first.is_ok());
    assert!(second.is_err());
    for _ in 0..100 {
        if !scheduler.is_running(id).await {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    }
    panic!("completed processor remained registered as running");
}

#[test]
fn lookup_indexes_exist_only_for_newly_created_databases() {
    let temp = tempfile::tempdir().unwrap();
    let index_names = |path: &std::path::Path| -> Vec<String> {
        let connection = rusqlite::Connection::open(path).unwrap();
        let mut statement = connection
            .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND name IN ('idx_messages_chat', 'idx_training_data_category', 'idx_vector_entries_collection') ORDER BY name")
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let fresh = temp.path().join("fresh.db");
    drop(Database::open(fresh.to_str().unwrap()).unwrap());
    assert_eq!(
        index_names(&fresh),
        [
            "idx_messages_chat",
            "idx_training_data_category",
            "idx_vector_entries_collection"
        ]
    );
    let existing = temp.path().join("existing.db");
    rusqlite::Connection::open(&existing)
        .unwrap()
        .execute_batch("CREATE TABLE legacy_marker (id INTEGER)")
        .unwrap();
    drop(Database::open(existing.to_str().unwrap()).unwrap());
    assert!(index_names(&existing).is_empty());
}

#[test]
fn a_new_database_is_initialized_in_one_write_transaction() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("fresh.db");
    let committed_writes = |path: &std::path::Path| -> u32 {
        let header = std::fs::read(path).unwrap();
        u32::from_be_bytes(header[24..28].try_into().unwrap())
    };
    drop(Database::open(path.to_str().unwrap()).unwrap());
    let first = committed_writes(&path);
    assert_eq!(
        first, 1,
        "tables, lookup indexes and default rows are committed together"
    );
    drop(Database::open(path.to_str().unwrap()).unwrap());
    assert_eq!(
        committed_writes(&path),
        first,
        "opening an initialized database writes nothing"
    );
}

#[test]
fn a_failed_initialization_leaves_the_database_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("foreign.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE translations (key TEXT)")
        .unwrap();
    let objects = |path: &std::path::Path| -> Vec<String> {
        let connection = rusqlite::Connection::open(path).unwrap();
        let mut statement = connection
            .prepare("SELECT name FROM sqlite_master ORDER BY name")
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert!(Database::open(path.to_str().unwrap()).is_err());
    assert_eq!(
        objects(&path),
        ["translations"],
        "no table, index or row of the failed start remains"
    );
}

struct CompatDatabase;

impl CompatDatabase {
    const USER_KEYS: [&'static str; 8] = [
        "chats_all",
        "chats_active",
        "messages",
        "categories",
        "training_all",
        "training_none",
        "vector_collections",
        "vector_entries",
    ];

    fn read(db: &Database) -> serde_json::Value {
        let chats = db.list_chats(true).unwrap();
        let messages: Vec<serde_json::Value> = chats
            .iter()
            .map(|chat| json!({"chat_id": chat.id, "messages": db.get_messages(chat.id).unwrap()}))
            .collect();
        let collections = db.list_vector_collections().unwrap();
        let entries: Vec<serde_json::Value> = collections
            .iter()
            .map(|c| json!({"collection_id": c.id, "entries": db.list_vector_entries(c.id).unwrap(), "all": db.get_all_vector_entries_in_collection(c.id).unwrap()}))
            .collect();
        json!({
            "settings": db.get_all_settings().unwrap(),
            "translations_de": db.get_translations("de").unwrap(),
            "translations_en": db.get_translations("en").unwrap(),
            "chats_all": chats,
            "chats_active": db.list_chats(false).unwrap(),
            "messages": messages,
            "categories": db.list_categories().unwrap(),
            "training_all": db.get_all_training_data().unwrap(),
            "training_none": db.list_training_data(None).unwrap(),
            "vector_collections": collections,
            "vector_entries": entries,
        })
    }

    fn rows(path: &std::path::Path, sql: &str) -> Vec<Vec<String>> {
        let connection = rusqlite::Connection::open(path).unwrap();
        let mut statement = connection.prepare(sql).unwrap();
        let columns = statement.column_count();
        statement
            .query_map([], |row| {
                (0..columns)
                    .map(|i| {
                        row.get::<_, Option<String>>(i)
                            .map(|value| value.unwrap_or_default())
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    fn seeded(path: &std::path::Path) -> Vec<(String, Vec<Vec<String>>)> {
        [
            (
                "schema",
                "SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name",
            ),
            ("settings", "SELECT key, value FROM settings ORDER BY key"),
            (
                "translations",
                "SELECT key, language_code, text FROM translations ORDER BY key, language_code",
            ),
        ]
        .into_iter()
        .map(|(name, sql)| (name.to_owned(), Self::rows(path, sql)))
        .collect()
    }
}

#[test]
fn a_web_database_written_by_0_6_11_keeps_user_rows_and_seeded_rows_when_opened() {
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/compat-0.6.11/webdb-expected.json")).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("airust.db");
    std::fs::write(&path, include_bytes!("fixtures/compat-0.6.11/airust.db")).unwrap();
    let before = CompatDatabase::seeded(&path);
    let database = Database::open(path.to_str().unwrap()).unwrap();
    let actual = CompatDatabase::read(&database);
    drop(database);
    let after = CompatDatabase::seeded(&path);
    for key in CompatDatabase::USER_KEYS {
        assert_eq!(actual[key], expected[key], "user rows differ in {key}");
    }
    assert_eq!(before[0], after[0], "schema changed on open");
    for ((name, old), (_, new)) in before.iter().zip(&after).skip(1) {
        let width = old.first().map_or(0, |row| row.len() - 1);
        let lookup: std::collections::BTreeMap<_, _> = new
            .iter()
            .map(|row| (row[..width].to_vec(), row[width].clone()))
            .collect();
        for row in old {
            if name == "translations" && row[..width] == ["landing.badge.version", "en"] {
                assert_eq!(row[width], "v0.6.11");
                assert_eq!(
                    lookup.get(&row[..width]),
                    Some(&format!("v{}", env!("CARGO_PKG_VERSION"))),
                    "the version badge follows the package version"
                );
                continue;
            }
            assert_eq!(
                lookup.get(&row[..width]),
                Some(&row[width]),
                "{name}: existing row changed or removed: {row:?}"
            );
        }
        assert!(new.len() >= old.len(), "{name}: rows removed");
    }
    let settings = &after[1].1;
    for (key, value) in [
        ("language", "de"),
        ("compat.note", "Grüße \"zitiert\" \\ Rückstrich"),
        ("compat.source", "https://example.org/quelle"),
    ] {
        assert!(
            settings.iter().any(|row| row[0] == key && row[1] == value),
            "user setting {key} lost"
        );
    }
    assert_eq!(
        after[1].1.len() - before[1].1.len(),
        0,
        "settings added on open"
    );
    assert_eq!(
        after[2].1.len() - before[2].1.len(),
        0,
        "translations added on open"
    );
    let database = Database::open(path.to_str().unwrap()).unwrap();
    let chat = expected["chats_all"][0]["id"].as_i64().unwrap();
    database
        .add_message(chat, "user", "nach dem Öffnen", None)
        .unwrap();
    drop(database);
    let reopened = CompatDatabase::read(&Database::open(path.to_str().unwrap()).unwrap());
    assert_eq!(reopened["categories"], expected["categories"]);
    assert_eq!(
        reopened["messages"][0]["messages"]
            .as_array()
            .unwrap()
            .len(),
        expected["messages"][0]["messages"]
            .as_array()
            .unwrap()
            .len()
            + 1
    );
}

struct VersionBadge;

impl VersionBadge {
    fn set(path: &std::path::Path, text: &str) {
        let connection = rusqlite::Connection::open(path).unwrap();
        connection
            .execute(
                "UPDATE translations SET text = ?1 WHERE key = 'landing.badge.version' AND language_code = 'en'",
                [text],
            )
            .unwrap();
    }

    fn get(path: &std::path::Path) -> String {
        let connection = rusqlite::Connection::open(path).unwrap();
        connection
            .query_row(
                "SELECT text FROM translations WHERE key = 'landing.badge.version' AND language_code = 'en'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }
}

#[test]
fn the_version_badge_follows_the_package_version_and_keeps_other_texts() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("badge.db");
    let path_text = path.to_str().unwrap();
    drop(Database::open(path_text).unwrap());
    let current = format!("v{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(VersionBadge::get(&path), current);
    for seeded in ["v0.6.11", "v0.1.7", "v0.1.8", "v10.20.300"] {
        VersionBadge::set(&path, seeded);
        drop(Database::open(path_text).unwrap());
        assert_eq!(VersionBadge::get(&path), current, "{seeded}");
    }
    for kept in [
        "v0.6",
        "v0.6.11-rc1",
        "V0.6.11",
        "v0.6.11 ",
        "Version 0.6.11 (eigene)",
        "v.6.11",
        "v0..11",
    ] {
        VersionBadge::set(&path, kept);
        drop(Database::open(path_text).unwrap());
        assert_eq!(VersionBadge::get(&path), kept, "{kept:?}");
    }
    VersionBadge::set(&path, "v0.6.11");
    drop(Database::open(path_text).unwrap());
    let once = std::fs::read(&path).unwrap();
    drop(Database::open(path_text).unwrap());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        once,
        "a second open writes nothing"
    );
    assert_eq!(VersionBadge::get(&path), current);
}
