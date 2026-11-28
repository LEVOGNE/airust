use airust::evidence_freshness::SourceVersion;
use airust::memory::{ConflictPolicy, MemoryStore, RetentionPolicy, SourceCatalog};
use airust::reasoning::Statement;
use airust::versioning::{ChangeMetadata, ExpectedRevision};
use airust::KnowledgeEntry;

pub struct MemoryCampaign;

impl MemoryCampaign {
    pub fn exercise(data: &[u8]) {
        let data = &data[..data.len().min(8192)];
        Self::snapshot(data);
        Self::operations(data);
    }

    fn snapshot(data: &[u8]) {
        let Ok(text) = std::str::from_utf8(data) else {
            return;
        };
        if let Ok(store) = MemoryStore::from_json_with_limit(text, 8192) {
            let json = store.to_json().expect("accepted snapshot serializes");
            let again = MemoryStore::from_json(&json).expect("own output is accepted");
            assert_eq!(again.to_json().expect("serializes"), json);
        }
    }

    fn operations(data: &[u8]) {
        let policy = match data.first().copied().unwrap_or(0) % 3 {
            0 => ConflictPolicy::Report,
            1 => ConflictPolicy::Reject,
            _ => ConflictPolicy::SupersedeOlder,
        };
        let mut store = MemoryStore::new()
            .with_policy(policy)
            .with_single_valued(["p0"])
            .expect("valid predicate")
            .with_history_limit(32);
        for (step, chunk) in data.chunks(4).enumerate().take(512) {
            let [op, a, b, c] = [
                chunk[0],
                *chunk.get(1).unwrap_or(&0),
                *chunk.get(2).unwrap_or(&0),
                *chunk.get(3).unwrap_or(&0),
            ];
            let id = format!("r{}", a % 16);
            let now = step as u64;
            match op % 4 {
                0 | 1 => {
                    let expected = store
                        .versioned()
                        .revision(&id)
                        .map_or(ExpectedRevision::Absent, ExpectedRevision::Exact);
                    let claim = Statement::new(
                        format!("s{}", b % 4),
                        format!("p{}", b % 2),
                        format!("o{}", c % 3),
                    )
                    .expect("valid statement")
                    .with_negative(c % 5 == 0);
                    let source = SourceVersion::new(format!("src{}", c % 4), format!("v{}", b % 2))
                        .expect("valid source");
                    let before = store.len();
                    let known = store.versioned().index().get(&id).is_some();
                    match store.remember(
                        KnowledgeEntry::new(&id, format!("text {b} {c}")),
                        vec![source],
                        vec![claim],
                        expected,
                        ChangeMetadata::default(),
                        now,
                    ) {
                        Ok(_) => assert_eq!(store.len(), before + usize::from(!known)),
                        Err(_) => assert_eq!(store.len(), before),
                    }
                }
                2 => {
                    if let Some(revision) = store
                        .versioned()
                        .index()
                        .get(&id)
                        .and_then(|_| store.versioned().revision(&id))
                    {
                        let before = store.len();
                        store
                            .forget(
                                &id,
                                ExpectedRevision::Exact(revision),
                                ChangeMetadata::default(),
                            )
                            .expect("forget live record");
                        assert_eq!(store.len(), before - 1);
                    }
                }
                _ => {
                    let policy = RetentionPolicy {
                        max_records: Some(usize::from(b % 12)),
                        max_age_seconds: (c % 2 == 0).then_some(u64::from(c)),
                    };
                    let before = store.len();
                    let report = store
                        .apply_retention(&policy, now, b % 3 == 0)
                        .expect("retention succeeds");
                    let expected = if report.dry_run {
                        before
                    } else {
                        before - report.removed.len()
                    };
                    assert_eq!(store.len(), expected);
                }
            }
            assert_eq!(store.len(), store.versioned().index().len());
        }
        let catalog = SourceCatalog::new([SourceVersion::new("src0", "v0").expect("valid")])
            .expect("catalog");
        assert_eq!(store.freshness_report(&catalog).len(), store.len());
        let json = store.to_json().expect("serializes");
        let restored = MemoryStore::from_json(&json).expect("round trip");
        assert_eq!(restored.to_json().expect("serializes"), json);
    }
}
