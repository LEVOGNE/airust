#![cfg(feature = "snapshots")]
use airust::{
    snapshots::{DatasetConfig, DatasetError, DatasetManager, DatasetRecord},
    storage::{
        read_snapshot, MemoryStore, SnapshotOptions, StorageBackend, StorageError, StorageLimits,
        StoragePage, StoreChange, StoreCommit, StoreRevision,
    },
    KnowledgeEntry,
};

struct ReadOnlyProbe<'a> {
    inner: &'a mut dyn StorageBackend,
    writes: usize,
}

impl StorageBackend for ReadOnlyProbe<'_> {
    fn limits(&self) -> &StorageLimits {
        self.inner.limits()
    }
    fn revision(&mut self) -> Result<StoreRevision, StorageError> {
        self.inner.revision()
    }
    fn get(
        &mut self,
        expected: &StoreRevision,
        id: &str,
    ) -> Result<Option<KnowledgeEntry>, StorageError> {
        self.inner.get(expected, id)
    }
    fn page(
        &mut self,
        expected: &StoreRevision,
        after: Option<&str>,
        limit: usize,
    ) -> Result<StoragePage, StorageError> {
        self.inner.page(expected, after, limit)
    }
    fn apply(
        &mut self,
        _expected: &StoreRevision,
        _changes: &[StoreChange],
    ) -> Result<StoreCommit, StorageError> {
        self.writes += 1;
        Err(StorageError::Unsupported("write during reconciliation"))
    }
    fn renew_identity(&mut self, _expected: &StoreRevision) -> Result<StoreRevision, StorageError> {
        self.writes += 1;
        Err(StorageError::Unsupported(
            "identity renewal during reconciliation",
        ))
    }
}

struct Source {
    store: MemoryStore,
}

impl Source {
    fn new() -> Self {
        Self {
            store: MemoryStore::new("source").unwrap(),
        }
    }
    fn commit(&mut self, changes: &[StoreChange]) -> StoreRevision {
        let current = self.store.revision().unwrap();
        self.store.apply(&current, changes).unwrap().revision
    }
    fn put(id: &str, text: &str) -> StoreChange {
        StoreChange::Put(KnowledgeEntry::new(id, text))
    }
    fn image(&mut self) -> (StoreRevision, Vec<u8>) {
        let (revision, entries) = read_snapshot(&mut self.store, &SnapshotOptions::default())
            .unwrap()
            .into_parts();
        (revision, serde_json::to_vec(&entries).unwrap())
    }
    fn records(entries: &[KnowledgeEntry]) -> Vec<DatasetRecord> {
        entries.iter().cloned().map(DatasetRecord::new).collect()
    }
    fn read(&mut self) -> (StoreRevision, Vec<KnowledgeEntry>, usize) {
        let mut probe = ReadOnlyProbe {
            inner: &mut self.store,
            writes: 0,
        };
        let (revision, entries) = read_snapshot(&mut probe, &SnapshotOptions::default())
            .unwrap()
            .into_parts();
        (revision, entries, probe.writes)
    }
}

struct Restart;

impl Restart {
    fn manager() -> DatasetManager {
        DatasetManager::new("restart", DatasetConfig::default()).unwrap()
    }
    fn already_applied(manager: &DatasetManager, revision: &StoreRevision) -> bool {
        manager.snapshot().unwrap().source_revision() == Some(revision)
    }
}

#[test]
fn failed_reconciliation_never_writes_to_the_source() {
    let mut source = Source::new();
    source.commit(&[Source::put("a", "one"), Source::put("b", "two")]);
    let before = source.image();
    let manager = Restart::manager();
    let (revision, records, writes) = source.read();
    assert_eq!(writes, 0);
    let base = manager.snapshot().unwrap();
    let stale = manager
        .prepare_replace(
            base.revision(),
            Source::records(&records),
            Some(revision.clone()),
            None,
        )
        .unwrap();
    let first = manager
        .publish(
            manager
                .prepare_replace(
                    base.revision(),
                    Source::records(&records),
                    Some(revision.clone()),
                    None,
                )
                .unwrap(),
        )
        .unwrap();
    assert!(matches!(
        manager.publish(stale),
        Err(DatasetError::Conflict)
    ));
    assert!(matches!(
        manager.prepare_replace(
            first.revision(),
            Source::records(&records),
            Some(revision),
            None
        ),
        Err(DatasetError::SourceRevision)
    ));
    assert_eq!(source.image(), before);
}

#[test]
fn a_retry_with_the_applied_revision_is_recognized_before_it_fails() {
    let mut source = Source::new();
    source.commit(&[Source::put("a", "one")]);
    let manager = Restart::manager();
    let (revision, records, _) = source.read();
    assert!(!Restart::already_applied(&manager, &revision));
    let base = manager.snapshot().unwrap();
    let published = manager
        .publish(
            manager
                .prepare_replace(
                    base.revision(),
                    Source::records(&records),
                    Some(revision.clone()),
                    None,
                )
                .unwrap(),
        )
        .unwrap();
    assert!(Restart::already_applied(&manager, &revision));
    assert!(matches!(
        manager.prepare_replace(
            published.revision(),
            Source::records(&records),
            Some(revision),
            None
        ),
        Err(DatasetError::SourceRevision)
    ));
}

#[test]
fn a_fresh_manager_accepts_an_older_source_revision() {
    let mut source = Source::new();
    source.commit(&[Source::put("a", "one")]);
    let (older, older_records, _) = source.read();
    source.commit(&[Source::put("a", "two")]);
    let (newer, newer_records, _) = source.read();
    let manager = Restart::manager();
    let base = manager.snapshot().unwrap();
    let prepared_before_restart = manager
        .prepare_replace(
            base.revision(),
            Source::records(&newer_records),
            Some(newer.clone()),
            None,
        )
        .unwrap();
    let applied = manager
        .publish(
            manager
                .prepare_replace(
                    base.revision(),
                    Source::records(&newer_records),
                    Some(newer),
                    None,
                )
                .unwrap(),
        )
        .unwrap();
    assert!(matches!(
        manager.prepare_replace(
            applied.revision(),
            Source::records(&older_records),
            Some(older.clone()),
            None
        ),
        Err(DatasetError::SourceRevision)
    ));
    let restarted = Restart::manager();
    assert!(matches!(
        restarted.publish(prepared_before_restart),
        Err(DatasetError::Conflict)
    ));
    let fresh = restarted.snapshot().unwrap();
    let accepted = restarted
        .publish(
            restarted
                .prepare_replace(
                    fresh.revision(),
                    Source::records(&older_records),
                    Some(older.clone()),
                    None,
                )
                .unwrap(),
        )
        .unwrap();
    assert_eq!(accepted.source_revision(), Some(&older));
    assert_eq!(accepted.lexical().get("a").unwrap().text, "one");
}

#[cfg(feature = "sqlite-storage")]
mod sqlite {
    use super::*;
    use airust::storage::sqlite::SqliteStore;

    struct WriterDuringRead {
        reader: SqliteStore,
        writer: SqliteStore,
        pages: usize,
    }

    impl StorageBackend for WriterDuringRead {
        fn limits(&self) -> &StorageLimits {
            self.reader.limits()
        }
        fn revision(&mut self) -> Result<StoreRevision, StorageError> {
            self.reader.revision()
        }
        fn get(
            &mut self,
            expected: &StoreRevision,
            id: &str,
        ) -> Result<Option<KnowledgeEntry>, StorageError> {
            self.reader.get(expected, id)
        }
        fn page(
            &mut self,
            expected: &StoreRevision,
            after: Option<&str>,
            limit: usize,
        ) -> Result<StoragePage, StorageError> {
            let page = self.reader.page(expected, after, limit)?;
            self.pages += 1;
            if self.pages == 1 {
                let current = self.writer.revision()?;
                self.writer
                    .apply(&current, &[Source::put("b", "changed")])?;
            }
            Ok(page)
        }
        fn apply(
            &mut self,
            expected: &StoreRevision,
            changes: &[StoreChange],
        ) -> Result<StoreCommit, StorageError> {
            self.reader.apply(expected, changes)
        }
    }

    #[test]
    fn a_write_between_sqlite_pages_fails_the_read_instead_of_mixing_revisions() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("source.sqlite");
        let mut writer = SqliteStore::open(&path, "source").unwrap();
        let initial = writer.revision().unwrap();
        writer
            .apply(
                &initial,
                &[
                    Source::put("a", "one"),
                    Source::put("b", "two"),
                    Source::put("c", "three"),
                ],
            )
            .unwrap();
        let reader = SqliteStore::open(&path, "source").unwrap();
        let mut backend = WriterDuringRead {
            reader,
            writer,
            pages: 0,
        };
        let options = SnapshotOptions::new(1, 100, 10_000).unwrap();
        assert!(matches!(
            read_snapshot(&mut backend, &options),
            Err(StorageError::Conflict)
        ));
        let (revision, entries) = read_snapshot(&mut backend.reader, &options)
            .unwrap()
            .into_parts();
        assert_eq!(revision, backend.writer.revision().unwrap());
        assert_eq!(
            entries.iter().map(|e| e.text.as_str()).collect::<Vec<_>>(),
            ["one", "changed", "three"]
        );
    }
}
