use airust::evidence_freshness::SourceVersion;
use airust::memory::{ConflictPolicy, MemoryStore, RetentionPolicy, SourceCatalog};
use airust::reasoning::Statement;
use airust::versioning::{ChangeMetadata, ExpectedRevision, Revision};
use airust::KnowledgeEntry;
use std::collections::BTreeMap;

struct MarkerModel {
    policy: ConflictPolicy,
    claims: BTreeMap<String, Statement>,
}

impl MarkerModel {
    fn conflict(a: &Statement, b: &Statement) -> bool {
        a.subject() == b.subject()
            && a.predicate() == b.predicate()
            && if a.object() == b.object() {
                a.negative() != b.negative()
            } else {
                a.predicate() == "p0" && !a.negative() && !b.negative()
            }
    }

    fn check(&self, store: &MemoryStore) {
        for (id, claim) in &self.claims {
            let written = store.versioned().revision(id).expect("live record");
            let later = self.claims.iter().any(|(other, existing)| {
                store.versioned().revision(other).expect("live record") > written
                    && Self::conflict(claim, existing)
            });
            match store.superseded_by(id) {
                Some(other) => {
                    assert_eq!(self.policy, ConflictPolicy::SupersedeOlder);
                    let existing = self
                        .claims
                        .get(other)
                        .expect("a marker names a live record");
                    assert!(Self::conflict(claim, existing));
                    assert!(store.versioned().revision(other).expect("live record") > written);
                    assert!(store.superseded_records(other).any(|marked| marked == id));
                }
                None if self.policy == ConflictPolicy::SupersedeOlder => {
                    assert!(!later, "an unmarked record has no later conflicting record")
                }
                None => {}
            }
            for marked in store.superseded_records(id) {
                assert_eq!(store.superseded_by(marked), Some(id.as_str()));
            }
        }
    }
}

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
        let limit = data.first().copied().unwrap_or(0);
        if limit >= 192 {
            store = store.with_tracked_id_limit(6 + usize::from(limit % 8));
        }
        let mut model = MarkerModel {
            policy,
            claims: BTreeMap::new(),
        };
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
                    let tracked = store.versioned().tracked_ids();
                    let known = store.versioned().index().get(&id).is_some();
                    match store.remember(
                        KnowledgeEntry::new(&id, format!("text {b} {c}")),
                        vec![source],
                        vec![claim.clone()],
                        expected,
                        ChangeMetadata::default(),
                        now,
                    ) {
                        Ok(_) => {
                            assert_eq!(store.len(), before + usize::from(!known));
                            model.claims.insert(id, claim);
                        }
                        Err(_) => {
                            assert_eq!(store.len(), before);
                            assert_eq!(store.versioned().tracked_ids(), tracked);
                        }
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
                        model.claims.remove(&id);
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
                        for (removed, _) in &report.removed {
                            model.claims.remove(removed);
                        }
                        before - report.removed.len()
                    };
                    assert_eq!(store.len(), expected);
                }
            }
            if a >= 224 {
                if let Ok(through) = Revision::new(store.versioned().sequence()) {
                    let tracked = store.versioned().tracked_ids();
                    let purged = store.purge_forgotten(through);
                    assert_eq!(store.versioned().tracked_ids(), tracked - purged);
                    assert!(store.versioned().tracked_ids() <= store.len() + 1);
                }
            }
            assert_eq!(store.len(), store.versioned().index().len());
            assert_eq!(store.len(), model.claims.len());
            model.check(&store);
        }
        let catalog = SourceCatalog::new([SourceVersion::new("src0", "v0").expect("valid")])
            .expect("catalog");
        assert_eq!(store.freshness_report(&catalog).len(), store.len());
        let json = store.to_json().expect("serializes");
        let restored = MemoryStore::from_json(&json).expect("round trip");
        assert_eq!(restored.to_json().expect("serializes"), json);
    }
}
