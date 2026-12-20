#![cfg(feature = "memory")]

use airust::evidence_freshness::SourceVersion;
use airust::memory::{
    ConflictKind, ConflictPolicy, Freshness, MemoryError, MemoryLimits, MemoryStore,
    RetentionPolicy, RetentionReason, SourceCatalog,
};
use airust::reasoning::Statement;
use airust::versioning::{ChangeMetadata, ExpectedRevision, Revision, VersionError};
use airust::KnowledgeEntry;
use std::collections::BTreeSet;

struct Fixture;

impl Fixture {
    fn source(id: &str, version: &str) -> SourceVersion {
        SourceVersion::new(id, version).unwrap()
    }

    fn claim(subject: &str, predicate: &str, object: &str) -> Statement {
        Statement::new(subject, predicate, object).unwrap()
    }

    fn remember(
        store: &mut MemoryStore,
        id: &str,
        provenance: Vec<SourceVersion>,
        claims: Vec<Statement>,
        now: u64,
    ) {
        store
            .remember(
                KnowledgeEntry::new(id, format!("memory record {id}")),
                provenance,
                claims,
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                now,
            )
            .unwrap();
    }

    fn retention_near_exhaustion(sequence: u64) -> MemoryStore {
        let mut store = MemoryStore::new().with_history_limit(0);
        Self::remember(&mut store, "a", vec![], vec![], 0);
        Self::remember(&mut store, "b", vec![], vec![], 1);
        let mut snapshot: serde_json::Value =
            serde_json::from_str(&store.to_json().unwrap()).unwrap();
        let mut versioned: serde_json::Value =
            serde_json::from_str(snapshot["versioned"].as_str().unwrap()).unwrap();
        versioned["sequence"] = serde_json::json!(sequence);
        let last = versioned["versions"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|head| head["id"] == "b")
            .unwrap();
        last["version"]["revision"] = serde_json::json!(sequence);
        snapshot["versioned"] = serde_json::Value::String(versioned.to_string());
        MemoryStore::from_json(&snapshot.to_string()).unwrap()
    }

    fn superseding() -> MemoryStore {
        MemoryStore::new()
            .with_policy(ConflictPolicy::SupersedeOlder)
            .with_single_valued(["capital"])
            .unwrap()
    }

    fn capital(store: &mut MemoryStore, id: &str, city: &str, now: u64) {
        Self::remember(
            store,
            id,
            vec![],
            vec![Self::claim("france", "capital", city)],
            now,
        );
    }

    fn rewrite(store: &mut MemoryStore, id: &str, claims: Vec<Statement>, now: u64) {
        let head = store.versioned().revision(id).unwrap();
        store
            .remember(
                KnowledgeEntry::new(id, format!("memory record {id} rewritten at {now}")),
                vec![],
                claims,
                ExpectedRevision::Exact(head),
                ChangeMetadata::default(),
                now,
            )
            .unwrap();
    }

    fn forget(store: &mut MemoryStore, id: &str) {
        let head = store.versioned().revision(id).unwrap();
        store
            .forget(id, ExpectedRevision::Exact(head), ChangeMetadata::default())
            .unwrap();
    }

    fn superseded(store: &MemoryStore, id: &str) -> Vec<String> {
        store.superseded_records(id).map(str::to_owned).collect()
    }
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn m1_retention_never_loses_records_silently_and_dry_run_changes_nothing() {
    let mut store = MemoryStore::new().with_history_limit(20_000);
    for i in 0..10_000u64 {
        Fixture::remember(&mut store, &format!("r{i:05}"), vec![], vec![], i);
        if i % 10 == 0 {
            store.pin(&format!("r{i:05}"), true).unwrap();
        }
    }
    let policy = RetentionPolicy {
        max_records: Some(6_000),
        max_age_seconds: Some(8_000),
    };
    let before = store.to_json().unwrap();
    let dry = store.apply_retention(&policy, 10_000, true).unwrap();
    assert_eq!(
        store.to_json().unwrap(),
        before,
        "dry run must not change anything"
    );
    let report = store.apply_retention(&policy, 10_000, false).unwrap();
    assert_eq!(dry.removed, report.removed);
    assert_eq!(report.kept_pinned, 1_000);
    let removed: BTreeSet<_> = report.removed.iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(removed.len(), report.removed.len());
    assert!(report
        .removed
        .iter()
        .any(|(_, r)| *r == RetentionReason::Age));
    assert!(report
        .removed
        .iter()
        .any(|(_, r)| *r == RetentionReason::Capacity));
    assert_eq!(store.len(), 10_000 - removed.len());
    assert_eq!(store.len(), 6_000);
    for i in (0..10_000u64).step_by(10) {
        assert_eq!(store.is_pinned(&format!("r{i:05}")), Some(true));
    }
    for id in &removed {
        let last = store.versioned().history_for(id).last().unwrap();
        assert!(last.version().is_deleted());
        assert_eq!(last.version().change().reason(), Some("retention"));
        assert!(store.versioned().index().get(id).is_none());
    }
    for i in 0..10_000u64 {
        let id = format!("r{i:05}");
        assert!(removed.contains(&id) != store.versioned().index().get(&id).is_some());
    }
}

#[test]
fn retention_exhaustion_leaves_the_store_unchanged() {
    let mut store = Fixture::retention_near_exhaustion(u64::MAX - 1);
    let policy = RetentionPolicy {
        max_records: Some(0),
        max_age_seconds: None,
    };
    let before = store.to_json().unwrap();
    let dry = store.apply_retention(&policy, 2, true).unwrap();
    assert_eq!(
        dry.removed,
        [
            ("a".to_owned(), RetentionReason::Capacity),
            ("b".to_owned(), RetentionReason::Capacity),
        ]
    );
    assert_eq!(store.to_json().unwrap(), before);
    assert!(matches!(
        store.apply_retention(&policy, 2, false),
        Err(MemoryError::Version(VersionError::Exhausted))
    ));
    assert_eq!(store.to_json().unwrap(), before);
    assert_eq!(store.len(), 2);
}

#[test]
fn retention_can_use_the_last_two_revisions() {
    let mut store = Fixture::retention_near_exhaustion(u64::MAX - 2);
    let policy = RetentionPolicy {
        max_records: Some(0),
        max_age_seconds: None,
    };
    let report = store.apply_retention(&policy, 2, false).unwrap();
    assert_eq!(
        report.removed,
        [
            ("a".to_owned(), RetentionReason::Capacity),
            ("b".to_owned(), RetentionReason::Capacity),
        ]
    );
    assert!(store.is_empty());
    assert_eq!(store.versioned().sequence(), u64::MAX);
    assert_eq!(store.versioned().revision("a").unwrap().get(), u64::MAX - 1);
    assert_eq!(store.versioned().revision("b").unwrap().get(), u64::MAX);
    for id in ["a", "b"] {
        let head = store.versioned().version(id).unwrap();
        assert!(head.is_deleted());
        assert_eq!(head.change().reason(), Some("retention"));
    }
}

#[test]
fn retention_mixed_snapshot_oracle() {
    let mut store = Fixture::superseding().with_history_limit(8);
    Fixture::capital(&mut store, "pinned", "paris", 0);
    store.pin("pinned", true).unwrap();
    Fixture::capital(&mut store, "age", "lyon", 1);
    Fixture::remember(&mut store, "cap-a", vec![], vec![], 11);
    Fixture::remember(&mut store, "cap-b", vec![], vec![], 11);
    assert_eq!(store.superseded_by("pinned"), Some("age"));

    let policy = RetentionPolicy {
        max_records: Some(2),
        max_age_seconds: Some(5),
    };
    let before = store.to_json().unwrap();
    let dry = store.apply_retention(&policy, 15, true).unwrap();
    assert_eq!(store.to_json().unwrap(), before);
    let report = store.apply_retention(&policy, 15, false).unwrap();
    assert_eq!(report.removed, dry.removed);
    assert_eq!(
        report.removed,
        [
            ("age".to_owned(), RetentionReason::Age),
            ("cap-a".to_owned(), RetentionReason::Capacity),
        ]
    );
    assert_eq!(report.kept_pinned, 1);
    assert_eq!(store.is_pinned("pinned"), Some(true));
    assert_eq!(store.superseded_by("pinned"), None);
    assert!(store.versioned().index().get("cap-b").is_some());
    println!("RETPRE1_ORACLE {}", store.to_json().unwrap());
}

#[test]
fn m2_seeded_conflicts_are_all_reported_without_false_positives() {
    let mut store = MemoryStore::new().with_single_valued(["capital"]).unwrap();
    for i in 0..250 {
        Fixture::remember(
            &mut store,
            &format!("a{i}"),
            vec![],
            vec![Fixture::claim(&format!("country{i}"), "capital", "old")],
            0,
        );
        Fixture::remember(
            &mut store,
            &format!("o{i}"),
            vec![],
            vec![Fixture::claim(&format!("item{i}"), "colour", "red")],
            0,
        );
        Fixture::remember(
            &mut store,
            &format!("m{i}"),
            vec![],
            vec![Fixture::claim(&format!("person{i}"), "speaks", "german")],
            0,
        );
    }
    let mut reported = 0;
    for i in 0..250 {
        let outcome = store
            .remember(
                KnowledgeEntry::new(format!("b{i}"), "conflicting capital"),
                vec![],
                vec![Fixture::claim(&format!("country{i}"), "capital", "new")],
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                1,
            )
            .unwrap();
        assert_eq!(outcome.conflicts.len(), 1);
        assert_eq!(outcome.conflicts[0].kind, ConflictKind::SingleValued);
        reported += outcome.conflicts.len();
        let outcome = store
            .remember(
                KnowledgeEntry::new(format!("p{i}"), "explicit opposite"),
                vec![],
                vec![Fixture::claim(&format!("item{i}"), "colour", "red").with_negative(true)],
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                1,
            )
            .unwrap();
        assert_eq!(outcome.conflicts.len(), 1);
        assert_eq!(outcome.conflicts[0].kind, ConflictKind::Opposite);
        reported += outcome.conflicts.len();
    }
    assert_eq!(reported, 500);
    let mut false_positives = 0;
    for i in 0..250 {
        for (suffix, object) in [("x", "english"), ("y", "french")] {
            false_positives += store
                .remember(
                    KnowledgeEntry::new(format!("n{suffix}{i}"), "multi-valued"),
                    vec![],
                    vec![Fixture::claim(&format!("person{i}"), "speaks", object)],
                    ExpectedRevision::Absent,
                    ChangeMetadata::default(),
                    1,
                )
                .unwrap()
                .conflicts
                .len();
        }
    }
    assert_eq!(
        false_positives, 0,
        "500 multi-valued pairs must not conflict"
    );
}

#[test]
fn m2_reject_stores_nothing_and_supersede_keeps_history() {
    let mut reject = MemoryStore::new()
        .with_policy(ConflictPolicy::Reject)
        .with_single_valued(["capital"])
        .unwrap();
    Fixture::remember(
        &mut reject,
        "a",
        vec![],
        vec![Fixture::claim("france", "capital", "paris")],
        0,
    );
    let before = reject.to_json().unwrap();
    let error = reject
        .remember(
            KnowledgeEntry::new("b", "conflict"),
            vec![],
            vec![Fixture::claim("france", "capital", "lyon")],
            ExpectedRevision::Absent,
            ChangeMetadata::default(),
            1,
        )
        .unwrap_err();
    assert!(matches!(error, MemoryError::Rejected(ref c) if c.len() == 1));
    assert_eq!(reject.to_json().unwrap(), before);

    let mut supersede = MemoryStore::new()
        .with_policy(ConflictPolicy::SupersedeOlder)
        .with_single_valued(["capital"])
        .unwrap()
        .with_history_limit(16);
    Fixture::remember(
        &mut supersede,
        "a",
        vec![],
        vec![Fixture::claim("france", "capital", "lyon")],
        0,
    );
    let outcome = supersede
        .remember(
            KnowledgeEntry::new("b", "newer"),
            vec![],
            vec![Fixture::claim("france", "capital", "paris")],
            ExpectedRevision::Absent,
            ChangeMetadata::default(),
            1,
        )
        .unwrap();
    assert_eq!(outcome.superseded, vec!["a".to_owned()]);
    assert_eq!(supersede.superseded_by("a"), Some("b"));
    assert!(supersede.versioned().index().get("a").is_some());
    assert_eq!(supersede.versioned().history_for("a").count(), 1);
    let again = supersede.conflicts_for(&[Fixture::claim("france", "capital", "nice")], "c");
    assert_eq!(
        again.len(),
        1,
        "superseded records no longer raise conflicts"
    );
}

#[test]
fn m3_changed_and_removed_sources_are_all_detected_without_false_stale() {
    let mut store = MemoryStore::new();
    let mut catalog = Vec::new();
    for i in 0..10_000 {
        let source = format!("s{i:05}");
        Fixture::remember(
            &mut store,
            &format!("r{i:05}"),
            vec![Fixture::source(&source, "v1")],
            vec![],
            0,
        );
        if i < 1_000 {
            catalog.push(Fixture::source(&source, "v2"));
        } else if i >= 9_900 {
        } else {
            catalog.push(Fixture::source(&source, "v1"));
        }
    }
    Fixture::remember(&mut store, "no-provenance", vec![], vec![], 0);
    let catalog = SourceCatalog::new(catalog).unwrap();
    let report = store.freshness_report(&catalog);
    let (mut stale, mut missing, mut current, mut unverifiable) = (0, 0, 0, 0);
    for (id, freshness) in &report {
        match freshness {
            Freshness::Stale { changed } => {
                stale += 1;
                assert_eq!(changed.len(), 1);
                assert!(id.as_str() < "r01000");
            }
            Freshness::MissingSource { .. } => {
                missing += 1;
                assert!(id.as_str() >= "r09900");
            }
            Freshness::Current => current += 1,
            Freshness::Unverifiable => {
                unverifiable += 1;
                assert_eq!(id, "no-provenance");
            }
        }
    }
    assert_eq!(
        (stale, missing, current, unverifiable),
        (1_000, 100, 8_900, 1)
    );
    let hits = store.search_with_status("memory record r00005", 3, &catalog);
    assert!(!hits.is_empty());
    assert!(hits
        .iter()
        .all(|hit| store.freshness(&hit.entry.id, &catalog) == Some(hit.freshness.clone())));
}

#[test]
fn m4_random_operation_sequences_preserve_invariants_and_json_round_trips() {
    let mut rng = Lcg(0x5eed);
    let mut store = MemoryStore::new()
        .with_single_valued(["capital"])
        .unwrap()
        .with_history_limit(64);
    let mut alive = BTreeSet::new();
    for step in 0..3_000u64 {
        let id = format!("k{}", rng.next() % 200);
        match rng.next() % 5 {
            0..=2 => {
                let expected = store
                    .versioned()
                    .revision(&id)
                    .filter(|_| alive.contains(&id))
                    .map_or(ExpectedRevision::Absent, ExpectedRevision::Exact);
                let expected = if store.versioned().revision(&id).is_some() && !alive.contains(&id)
                {
                    ExpectedRevision::Exact(store.versioned().revision(&id).unwrap())
                } else {
                    expected
                };
                let claim = Fixture::claim(
                    &format!("c{}", rng.next() % 20),
                    "capital",
                    &format!("v{}", rng.next() % 3),
                );
                let source = Fixture::source(&format!("s{}", rng.next() % 10), "v1");
                store
                    .remember(
                        KnowledgeEntry::new(&id, format!("text {step}")),
                        vec![source],
                        vec![claim],
                        expected,
                        ChangeMetadata::default(),
                        step,
                    )
                    .unwrap();
                alive.insert(id);
            }
            3 if alive.contains(&id) => {
                let revision = store.versioned().revision(&id).unwrap();
                store
                    .forget(
                        &id,
                        ExpectedRevision::Exact(revision),
                        ChangeMetadata::default(),
                    )
                    .unwrap();
                alive.remove(&id);
            }
            _ => {
                let policy = RetentionPolicy {
                    max_records: Some(150),
                    max_age_seconds: None,
                };
                for (removed, _) in store.apply_retention(&policy, step, false).unwrap().removed {
                    alive.remove(&removed);
                }
            }
        }
        assert_eq!(store.len(), alive.len());
        assert_eq!(store.versioned().index().len(), alive.len());
    }
    let json = store.to_json().unwrap();
    let restored = MemoryStore::from_json(&json).unwrap();
    assert_eq!(restored.to_json().unwrap(), json);
    let probe = [Fixture::claim("c1", "capital", "v9")];
    assert_eq!(
        restored.conflicts_for(&probe, "none"),
        store.conflicts_for(&probe, "none")
    );
}

#[test]
fn m4_corrupted_or_oversized_snapshots_and_limits_are_rejected() {
    let mut store = MemoryStore::new();
    Fixture::remember(
        &mut store,
        "a",
        vec![Fixture::source("s", "v1")],
        vec![Fixture::claim("x", "p", "y")],
        5,
    );
    let json = store.to_json().unwrap();
    assert!(matches!(
        MemoryStore::from_json_with_limit(&json, 10),
        Err(MemoryError::InputLimit)
    ));
    assert!(MemoryStore::from_json(&json.replacen("\"format\":1", "\"format\":2", 1)).is_err());
    assert!(MemoryStore::from_json(&json.replacen(
        "\"pinned\":false",
        "\"pinned\":false,\"extra\":1",
        1
    ))
    .is_err());
    assert!(
        MemoryStore::from_json(&json.replacen("\"created_at\":5", "\"created_at\":9", 1)).is_err()
    );
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let mut orphan = value.clone();
    orphan["meta"]["ghost"] = orphan["meta"]["a"].clone();
    assert!(MemoryStore::from_json(&orphan.to_string()).is_err());
    let limited = MemoryStore::new()
        .with_limits(MemoryLimits {
            max_records: 1,
            max_provenance: 1,
            max_claims: 1,
            max_single_valued: 1,
        })
        .unwrap();
    let mut limited = limited;
    assert!(matches!(
        limited.remember(
            KnowledgeEntry::new("a", "t"),
            vec![Fixture::source("s", "1"), Fixture::source("t", "1")],
            vec![],
            ExpectedRevision::Absent,
            ChangeMetadata::default(),
            0
        ),
        Err(MemoryError::Limit(_))
    ));
    Fixture::remember(&mut limited, "a", vec![], vec![], 0);
    assert!(matches!(
        limited.remember(
            KnowledgeEntry::new("b", "t"),
            vec![],
            vec![],
            ExpectedRevision::Absent,
            ChangeMetadata::default(),
            0
        ),
        Err(MemoryError::Limit(_))
    ));
    assert!(matches!(
        store.remember(
            KnowledgeEntry::new("d", "t"),
            vec![Fixture::source("s", "1"), Fixture::source("s", "2")],
            vec![],
            ExpectedRevision::Absent,
            ChangeMetadata::default(),
            0
        ),
        Err(MemoryError::Invalid(_))
    ));
}

#[test]
fn restore_requires_exact_live_ids_before_enforcing_record_limits() {
    let mut store = MemoryStore::new();
    for id in ["z", "b", "a", "m"] {
        Fixture::remember(&mut store, id, vec![], vec![], 1);
    }
    Fixture::forget(&mut store, "b");
    let bytes = store.to_json().unwrap();
    assert_eq!(
        MemoryStore::from_json(&bytes).unwrap().to_json().unwrap(),
        bytes
    );
    let original: serde_json::Value = serde_json::from_str(&bytes).unwrap();
    let limits = MemoryLimits {
        max_records: 1,
        ..MemoryLimits::default()
    };
    assert!(matches!(
        MemoryStore::from_json_with_limits(&bytes, bytes.len(), limits),
        Err(MemoryError::Limit("records"))
    ));
    for replacement in [None, Some("b"), Some("n")] {
        let mut value = original.clone();
        let meta = value["meta"].as_object_mut().unwrap();
        let removed = meta.remove("m").unwrap();
        if let Some(id) = replacement {
            meta.insert(id.into(), removed);
        }
        let invalid = value.to_string();
        assert!(matches!(
            MemoryStore::from_json_with_limits(&invalid, invalid.len(), limits),
            Err(MemoryError::InvalidData("records and metadata disagree"))
        ));
    }
}

#[test]
fn snapshots_restore_under_the_limits_the_caller_declares() {
    let limits = MemoryLimits {
        max_records: 2,
        max_provenance: 20,
        max_claims: 40,
        max_single_valued: 2000,
    };
    let mut store = MemoryStore::new().with_limits(limits).unwrap();
    Fixture::remember(
        &mut store,
        "a",
        (0..20)
            .map(|i| Fixture::source(&format!("s{i}"), "v1"))
            .collect(),
        (0..40)
            .map(|i| Fixture::claim("x", &format!("p{i}"), "y"))
            .collect(),
        1,
    );
    let json = store.to_json().unwrap();
    assert!(
        matches!(
            MemoryStore::from_json(&json),
            Err(MemoryError::InvalidData(_))
        ),
        "the default limits still reject a larger record"
    );
    let mut restored = MemoryStore::from_json_with_limits(&json, 1 << 20, limits).unwrap();
    assert_eq!(restored.to_json().unwrap(), json);
    Fixture::remember(&mut restored, "b", vec![], vec![], 2);
    assert!(
        matches!(
            restored.remember(
                KnowledgeEntry::new("c", "t"),
                vec![],
                vec![],
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                3
            ),
            Err(MemoryError::Limit(_))
        ),
        "the restored store keeps the declared limits"
    );
    for tighter in [
        MemoryLimits {
            max_claims: 39,
            ..limits
        },
        MemoryLimits {
            max_provenance: 19,
            ..limits
        },
    ] {
        assert!(matches!(
            MemoryStore::from_json_with_limits(&json, 1 << 20, tighter),
            Err(MemoryError::InvalidData(_))
        ));
    }
    let two = restored.to_json().unwrap();
    assert!(matches!(
        MemoryStore::from_json_with_limits(
            &two,
            1 << 20,
            MemoryLimits {
                max_records: 1,
                ..limits
            }
        ),
        Err(MemoryError::Limit(_))
    ));
    assert!(matches!(
        MemoryStore::from_json_with_limits(
            &json,
            1 << 20,
            MemoryLimits {
                max_records: 0,
                ..limits
            }
        ),
        Err(MemoryError::Invalid(_))
    ));
    assert!(matches!(
        MemoryStore::from_json_with_limits(&json, 10, limits),
        Err(MemoryError::InputLimit)
    ));
}

#[test]
fn raised_limits_alone_do_not_make_a_small_snapshot_unreadable_with_defaults() {
    let limits = MemoryLimits {
        max_records: 2_000_000,
        max_provenance: 20,
        max_claims: 40,
        max_single_valued: 2000,
    };
    let mut store = MemoryStore::new().with_limits(limits).unwrap();
    Fixture::remember(
        &mut store,
        "a",
        vec![Fixture::source("s0", "v1")],
        vec![Fixture::claim("x", "p0", "y")],
        1,
    );
    let json = store.to_json().unwrap();
    let restored = MemoryStore::from_json(&json).unwrap();
    assert_eq!(restored.to_json().unwrap(), json);
}

#[test]
fn forgetting_the_superseding_record_clears_its_marker() {
    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);
    assert_eq!(store.superseded_by("x"), Some("y"));
    assert_eq!(Fixture::superseded(&store, "y"), ["x"]);
    assert!(Fixture::superseded(&store, "x").is_empty());

    Fixture::forget(&mut store, "y");
    assert_eq!(store.superseded_by("x"), None);
    assert!(Fixture::superseded(&store, "y").is_empty());
    assert!(store.versioned().index().get("x").is_some());
    let conflicts = store.conflicts_for(&[Fixture::claim("france", "capital", "berlin")], "z");
    assert_eq!(conflicts.len(), 1, "the record raises conflicts again");
    assert_eq!(conflicts[0].existing_record, "x");
    let restored = MemoryStore::from_json(&store.to_json().unwrap()).unwrap();
    assert_eq!(restored.superseded_by("x"), None);

    Fixture::capital(&mut store, "z", "berlin", 2);
    assert_eq!(store.superseded_by("x"), Some("z"));
    assert_eq!(Fixture::superseded(&store, "z"), ["x"]);
}

#[test]
fn retention_of_the_superseding_record_clears_its_marker() {
    for policy in [
        RetentionPolicy {
            max_records: None,
            max_age_seconds: Some(5),
        },
        RetentionPolicy {
            max_records: Some(1),
            max_age_seconds: None,
        },
    ] {
        let mut store = Fixture::superseding();
        Fixture::capital(&mut store, "x", "paris", 0);
        store.pin("x", true).unwrap();
        Fixture::capital(&mut store, "y", "lyon", 1);
        assert_eq!(store.superseded_by("x"), Some("y"));

        let dry = store.apply_retention(&policy, 10, true).unwrap();
        assert_eq!(dry.removed.len(), 1);
        assert_eq!(dry.removed[0].0, "y");
        assert_eq!(
            store.superseded_by("x"),
            Some("y"),
            "a dry run changes no marker"
        );
        assert_eq!(Fixture::superseded(&store, "y"), ["x"]);

        let report = store.apply_retention(&policy, 10, false).unwrap();
        assert_eq!(report.removed, dry.removed);
        assert_eq!(store.len(), 1);
        assert_eq!(store.superseded_by("x"), None);
        assert!(Fixture::superseded(&store, "y").is_empty());
        assert_eq!(
            store
                .conflicts_for(&[Fixture::claim("france", "capital", "berlin")], "z")
                .len(),
            1
        );
    }

    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);
    Fixture::capital(&mut store, "z", "nice", 2);
    store.pin("z", true).unwrap();
    let report = store
        .apply_retention(
            &RetentionPolicy {
                max_records: None,
                max_age_seconds: Some(5),
            },
            10,
            false,
        )
        .unwrap();
    assert_eq!(
        report.removed.len(),
        2,
        "a record and its superseding record go together"
    );
    assert_eq!(store.len(), 1);
    assert_eq!(store.superseded_by("z"), None);
    for id in ["x", "y", "z"] {
        assert!(Fixture::superseded(&store, id).is_empty());
    }
}

#[test]
fn rewriting_the_superseding_record_keeps_a_marker_only_while_it_conflicts() {
    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);

    Fixture::rewrite(
        &mut store,
        "y",
        vec![Fixture::claim("france", "capital", "lyon")],
        2,
    );
    assert_eq!(store.superseded_by("x"), Some("y"), "unchanged claims");
    Fixture::rewrite(
        &mut store,
        "y",
        vec![Fixture::claim("france", "capital", "nice")],
        3,
    );
    assert_eq!(
        store.superseded_by("x"),
        Some("y"),
        "another conflicting value"
    );
    assert_eq!(Fixture::superseded(&store, "y"), ["x"]);

    Fixture::rewrite(
        &mut store,
        "y",
        vec![Fixture::claim("france", "capital", "paris")],
        4,
    );
    assert_eq!(store.superseded_by("x"), None, "the records agree now");
    assert_eq!(store.superseded_by("y"), None);
    assert!(Fixture::superseded(&store, "y").is_empty());

    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);
    Fixture::rewrite(&mut store, "y", vec![], 2);
    assert_eq!(store.superseded_by("x"), None, "no claims left");
    let restored = MemoryStore::from_json(&store.to_json().unwrap()).unwrap();
    assert_eq!(restored.superseded_by("x"), None);
    assert!(Fixture::superseded(&restored, "y").is_empty());
}

#[test]
fn a_marker_moves_to_the_latest_record_written_later_that_conflicts() {
    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);
    Fixture::capital(&mut store, "z", "nice", 2);
    assert_eq!(store.superseded_by("x"), Some("y"));
    assert_eq!(store.superseded_by("y"), Some("z"));
    Fixture::forget(&mut store, "y");
    assert_eq!(
        store.superseded_by("x"),
        Some("z"),
        "a later record still contradicts it"
    );
    assert_eq!(Fixture::superseded(&store, "z"), ["x"]);
    let restored = MemoryStore::from_json(&store.to_json().unwrap()).unwrap();
    assert_eq!(restored.superseded_by("x"), Some("z"));
    assert_eq!(Fixture::superseded(&restored, "z"), ["x"]);

    let mut store = Fixture::superseding();
    Fixture::capital(&mut store, "x", "paris", 0);
    Fixture::capital(&mut store, "y", "lyon", 1);
    Fixture::capital(&mut store, "z", "paris", 2);
    Fixture::forget(&mut store, "y");
    assert_eq!(
        store.superseded_by("x"),
        None,
        "the later record agrees with it"
    );

    let mut report = MemoryStore::new().with_single_valued(["capital"]).unwrap();
    Fixture::capital(&mut report, "a-later", "paris", 0);
    Fixture::capital(&mut report, "b-earlier", "rome", 0);
    Fixture::rewrite(
        &mut report,
        "a-later",
        vec![Fixture::claim("france", "capital", "paris")],
        1,
    );
    let mut store = MemoryStore::from_json(&report.to_json().unwrap())
        .unwrap()
        .with_policy(ConflictPolicy::SupersedeOlder);
    Fixture::capital(&mut store, "y", "lyon", 2);
    assert_eq!(store.superseded_by("a-later"), Some("y"));
    assert_eq!(store.superseded_by("b-earlier"), Some("y"));
    Fixture::forget(&mut store, "y");
    assert_eq!(
        store.superseded_by("b-earlier"),
        Some("a-later"),
        "only a record written later takes over"
    );
    assert_eq!(store.superseded_by("a-later"), None);
}

#[test]
fn only_supersede_older_moves_a_marker() {
    for policy in [ConflictPolicy::Report, ConflictPolicy::Reject] {
        let mut marked = Fixture::superseding();
        Fixture::capital(&mut marked, "x", "paris", 0);
        Fixture::capital(&mut marked, "y", "lyon", 1);
        Fixture::capital(&mut marked, "z", "nice", 2);
        let mut store = MemoryStore::from_json(&marked.to_json().unwrap())
            .unwrap()
            .with_policy(policy);
        assert_eq!(store.superseded_by("x"), Some("y"));
        Fixture::forget(&mut store, "y");
        assert_eq!(
            store.superseded_by("x"),
            None,
            "{policy:?} clears the marker and sets none"
        );
        assert!(Fixture::superseded(&store, "z").is_empty());
    }
}

#[test]
fn restoring_keeps_a_marker_whose_superseding_record_is_gone() {
    let mut plain = Fixture::superseding();
    Fixture::capital(&mut plain, "x", "paris", 0);
    let json = plain.to_json().unwrap();
    let unmarked = "\"superseded_by\":null";
    assert_eq!(json.matches(unmarked).count(), 1);
    let earlier = json.replace(unmarked, "\"superseded_by\":\"y\"");

    let restored = MemoryStore::from_json(&earlier).unwrap();
    assert_eq!(
        restored.superseded_by("x"),
        Some("y"),
        "a snapshot of an earlier version is restored unchanged"
    );
    assert_eq!(restored.to_json().unwrap(), earlier);
    assert_eq!(Fixture::superseded(&restored, "y"), ["x"]);
    assert!(restored
        .conflicts_for(&[Fixture::claim("france", "capital", "berlin")], "z")
        .is_empty());

    let mut rewritten = MemoryStore::from_json(&earlier).unwrap();
    Fixture::rewrite(
        &mut rewritten,
        "x",
        vec![Fixture::claim("france", "capital", "paris")],
        1,
    );
    assert_eq!(rewritten.superseded_by("x"), None);
    assert!(Fixture::superseded(&rewritten, "y").is_empty());
    assert_eq!(
        rewritten
            .conflicts_for(&[Fixture::claim("france", "capital", "berlin")], "z")
            .len(),
        1
    );

    let mut agreeing = MemoryStore::from_json(&earlier).unwrap();
    Fixture::capital(&mut agreeing, "y", "paris", 1);
    assert_eq!(
        agreeing.superseded_by("x"),
        None,
        "a new record of that name that agrees supersedes nothing"
    );
    let mut conflicting = MemoryStore::from_json(&earlier).unwrap();
    Fixture::capital(&mut conflicting, "y", "lyon", 1);
    assert_eq!(conflicting.superseded_by("x"), Some("y"));
    assert_eq!(Fixture::superseded(&conflicting, "y"), ["x"]);
}

#[path = "support/fuzz_memory.rs"]
mod fuzz_memory;

#[test]
fn fuzz_campaign_inputs_preserve_invariants() {
    let mut rng = Lcg(42);
    for length in [0usize, 1, 3, 4, 64, 512, 2048, 8192] {
        let input: Vec<u8> = (0..length).map(|_| rng.next() as u8).collect();
        fuzz_memory::MemoryCampaign::exercise(&input);
    }
    let mut store = MemoryStore::new();
    Fixture::remember(
        &mut store,
        "a",
        vec![Fixture::source("s", "v")],
        vec![Fixture::claim("x", "p", "y")],
        1,
    );
    fuzz_memory::MemoryCampaign::exercise(store.to_json().unwrap().as_bytes());
}

#[test]
fn a_rolling_store_stays_bounded_when_forgotten_ids_are_purged() {
    let (rounds, batch) = if cfg!(miri) { (5, 12) } else { (200, 1000) };
    let policy = RetentionPolicy {
        max_records: Some(batch),
        max_age_seconds: None,
    };
    let write = |store: &mut MemoryStore, id: &str, expected, now| {
        store.remember(
            KnowledgeEntry::new(id, format!("memory record {id}")),
            vec![],
            vec![],
            expected,
            ChangeMetadata::default(),
            now,
        )
    };
    let mut store = MemoryStore::new().with_tracked_id_limit(3 * batch);
    let mut first = None;
    let mut steady = 0;
    for round in 0..rounds {
        for n in 0..batch {
            let now = (round * batch + n) as u64;
            let outcome = write(
                &mut store,
                &format!("r{round}-{n}"),
                ExpectedRevision::Absent,
                now,
            )
            .unwrap();
            first.get_or_insert(outcome.revision);
        }
        let now = ((round + 1) * batch) as u64;
        let report = store.apply_retention(&policy, now, false).unwrap();
        assert_eq!(report.removed.len(), if round == 0 { 0 } else { batch });
        let through = Revision::new(store.versioned().sequence()).unwrap();
        let purged = store.purge_forgotten(through);
        assert!(purged + 1 >= report.removed.len());
        assert_eq!(store.len(), batch);
        assert!(store.versioned().tracked_ids() <= batch + 1);
        if round == 1 {
            steady = store.to_json().unwrap().len();
        }
    }
    let json = store.to_json().unwrap();
    assert!(json.len() <= steady * 12 / 10);
    let mut restored = MemoryStore::from_json(&json).unwrap();
    assert_eq!(restored.to_json().unwrap(), json);
    let stale = first.unwrap();
    for store in [&mut store, &mut restored] {
        assert_eq!(store.versioned().revision("r0-0"), None);
        let before = store.to_json().unwrap();
        assert!(matches!(
            write(&mut *store, "r0-0", ExpectedRevision::Exact(stale), 0),
            Err(MemoryError::Version(VersionError::Conflict {
                current: None,
                ..
            }))
        ));
        assert_eq!(store.to_json().unwrap(), before);
        let sequence = store.versioned().sequence();
        let outcome = write(&mut *store, "r0-0", ExpectedRevision::Absent, 0).unwrap();
        assert!(outcome.revision.get() > sequence);
    }
}

#[test]
fn the_tracked_id_limit_rejects_a_new_record_until_forgotten_ids_are_purged() {
    let write = |store: &mut MemoryStore, id: &str, expected| {
        store.remember(
            KnowledgeEntry::new(id, format!("memory record {id}")),
            vec![Fixture::source("doc", "v1")],
            vec![Fixture::claim(id, "is", "kept")],
            expected,
            ChangeMetadata::default(),
            1,
        )
    };
    let mut store = MemoryStore::new().with_tracked_id_limit(3);
    for id in ["a", "b", "c"] {
        write(&mut store, id, ExpectedRevision::Absent).unwrap();
    }
    Fixture::forget(&mut store, "a");
    Fixture::forget(&mut store, "b");
    assert_eq!(store.len(), 1);
    assert_eq!(store.versioned().tracked_ids(), 3);
    let before = store.to_json().unwrap();
    assert!(matches!(
        write(&mut store, "d", ExpectedRevision::Absent),
        Err(MemoryError::Limit("tracked IDs"))
    ));
    assert_eq!(store.to_json().unwrap(), before);
    let head = store.versioned().revision("c").unwrap();
    write(&mut store, "c", ExpectedRevision::Exact(head)).unwrap();
    let through = Revision::new(store.versioned().sequence()).unwrap();
    assert_eq!(store.purge_forgotten(through), 2);
    assert_eq!(store.versioned().tracked_ids(), 1);
    write(&mut store, "d", ExpectedRevision::Absent).unwrap();
    write(&mut store, "a", ExpectedRevision::Absent).unwrap();
    assert_eq!(store.len(), 3);
    let mut restored = MemoryStore::from_json(&store.to_json().unwrap())
        .unwrap()
        .with_tracked_id_limit(3);
    assert!(matches!(
        write(&mut restored, "e", ExpectedRevision::Absent),
        Err(MemoryError::Limit("tracked IDs"))
    ));
}

struct LimitedSnapshot;

impl LimitedSnapshot {
    fn churned(seed: u64, steps: u64) -> MemoryStore {
        let mut rng = Lcg(seed);
        let mut store = MemoryStore::new()
            .with_single_valued(["capital"])
            .unwrap()
            .with_history_limit(16);
        let mut latest = None;
        for step in 0..steps {
            let id = format!("k{}", rng.next() % 120);
            match rng.next() % 6 {
                0..=2 => {
                    let expected = store
                        .versioned()
                        .revision(&id)
                        .map_or(ExpectedRevision::Absent, ExpectedRevision::Exact);
                    let claims = (0..4)
                        .map(|k| {
                            Fixture::claim(
                                &format!("c{}", rng.next() % 30),
                                if k == 0 { "capital" } else { "near" },
                                &format!("v{}", rng.next() % 3),
                            )
                        })
                        .collect();
                    let source = Fixture::source(&format!("s{}", rng.next() % 10), "v1");
                    latest = Some(
                        store
                            .remember(
                                KnowledgeEntry::new(&id, format!("Größe {step} 世界")),
                                vec![source],
                                claims,
                                expected,
                                ChangeMetadata::default(),
                                step,
                            )
                            .unwrap()
                            .revision,
                    );
                }
                3 if store.is_pinned(&id).is_some() => {
                    let revision = store.versioned().revision(&id).unwrap();
                    latest = Some(
                        store
                            .forget(
                                &id,
                                ExpectedRevision::Exact(revision),
                                ChangeMetadata::default(),
                            )
                            .unwrap(),
                    );
                }
                4 => {
                    let policy = RetentionPolicy {
                        max_records: Some(80),
                        max_age_seconds: None,
                    };
                    store.apply_retention(&policy, step, false).unwrap();
                }
                _ => {
                    if let Some(through) = latest {
                        store.purge_forgotten(through);
                    }
                }
            }
        }
        store
    }

    fn assert_limits(store: &MemoryStore) {
        let json = store.to_json().unwrap();
        assert_eq!(store.to_json_with_limit(json.len()).unwrap(), json);
        let round_trips: &[usize] = if cfg!(miri) {
            &[json.len()]
        } else {
            &[json.len(), json.len() + 1, json.len() * 2]
        };
        for &limit in round_trips {
            let written = store.to_json_with_limit(limit).unwrap();
            let restored =
                MemoryStore::from_json_with_limits(&written, limit, MemoryLimits::default())
                    .unwrap();
            assert_eq!(restored.to_json().unwrap(), json);
        }
        let inner = store.versioned().to_json().unwrap().len();
        let mut limits: Vec<usize> = if cfg!(miri) {
            Vec::new()
        } else {
            (0..json.len()).step_by(json.len() / 64 + 1).collect()
        };
        limits.extend([inner.saturating_sub(1), json.len() - 1]);
        if !cfg!(miri) {
            limits.extend([inner, inner + 1]);
        }
        for limit in limits {
            match store.to_json_with_limit(limit) {
                Err(MemoryError::Limit("snapshot bytes")) => {}
                other => panic!("limit {limit} of {}: {other:?}", json.len()),
            }
        }
    }
}

#[test]
fn snapshots_written_within_a_limit_equal_to_json_and_restore_under_that_limit() {
    assert_eq!(MemoryStore::DEFAULT_SNAPSHOT_BYTES, 64 * 1024 * 1024);
    LimitedSnapshot::assert_limits(&MemoryStore::new());
    let cases: &[(u64, u64)] = if cfg!(miri) {
        &[(1, 10)]
    } else {
        &[(1, 10), (7, 200), (0x5eed, 1_500)]
    };
    for &(seed, steps) in cases {
        LimitedSnapshot::assert_limits(&LimitedSnapshot::churned(seed, steps));
    }
}

#[test]
fn an_oversized_inner_snapshot_reports_the_snapshot_limit_not_a_version_error() {
    let store = LimitedSnapshot::churned(3, if cfg!(miri) { 10 } else { 400 });
    let inner = store.versioned().to_json().unwrap();
    assert!(matches!(
        store.versioned().to_json_with_limit(inner.len() - 1),
        Err(VersionError::OutputLimit)
    ));
    assert!(matches!(
        store.to_json_with_limit(inner.len() - 1),
        Err(MemoryError::Limit("snapshot bytes"))
    ));
}

#[test]
#[ignore = "heavy: about 30 s in a debug build; run with --ignored in a heavy group"]
fn the_default_snapshot_limit_admits_100000_memory4_records_and_refuses_150000() {
    let mut store = MemoryStore::new().with_single_valued(["p0", "p1"]).unwrap();
    for i in 0..150_000usize {
        let claims = (0..4)
            .map(|k| {
                Fixture::claim(
                    &format!("subject{}", (i * 4 + k) % 50_000),
                    &format!("p{k}"),
                    &format!("o{}", i % 7),
                )
            })
            .collect();
        store
            .remember(
                KnowledgeEntry::new(
                    format!("r{i:06}"),
                    format!(
                        "memory record {i} about topic {} and area {}",
                        i % 97,
                        i % 13
                    ),
                ),
                vec![Fixture::source(&format!("s{}", i % 1000), "v1")],
                claims,
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                i as u64,
            )
            .unwrap();
        if i + 1 == 100_000 {
            let written = store
                .to_json_with_limit(MemoryStore::DEFAULT_SNAPSHOT_BYTES)
                .unwrap();
            assert_eq!(MemoryStore::from_json(&written).unwrap().len(), 100_000);
        }
    }
    assert!(matches!(
        store.to_json_with_limit(MemoryStore::DEFAULT_SNAPSHOT_BYTES),
        Err(MemoryError::Limit("snapshot bytes"))
    ));
}

struct ThreadBounds;

impl ThreadBounds {
    fn require<T: Send + Sync>() {}
}

#[test]
fn a_memory_store_can_be_shared_between_threads() {
    ThreadBounds::require::<MemoryStore>();
}

#[test]
fn memory_snapshots_keep_metadata_floats_bit_for_bit() {
    let values = [1.0 / 11.0, 14f64.sqrt(), 0.009099999999999999];
    let mut store = MemoryStore::new();
    for (now, value) in values.iter().enumerate() {
        store
            .remember(
                KnowledgeEntry::new(format!("f{now}"), "float metadata")
                    .with_metadata(serde_json::json!({"x": value})),
                vec![],
                vec![],
                ExpectedRevision::Absent,
                ChangeMetadata::default(),
                now as u64,
            )
            .unwrap();
    }
    let saved = store.to_json().unwrap();
    let restored = MemoryStore::from_json(&saved).unwrap();
    for (i, value) in values.iter().enumerate() {
        let entry = restored.versioned().index().get(&format!("f{i}")).unwrap();
        let loaded = entry.metadata.as_ref().unwrap()["x"].as_f64().unwrap();
        assert_eq!(
            loaded.to_bits(),
            value.to_bits(),
            "{value:?} became {loaded:?}"
        );
    }
    assert_eq!(restored.to_json().unwrap(), saved);
}

#[test]
fn a_memory_snapshot_written_by_0_6_11_is_rewritten_byte_for_byte() {
    let original = include_str!("fixtures/compat-0.6.11/memory-snapshot.json");
    let exact = MemoryLimits {
        max_records: 3,
        max_provenance: 2,
        max_claims: 2,
        max_single_valued: 2,
    };
    for (label, store) in [
        ("default limits", MemoryStore::from_json(original).unwrap()),
        (
            "limits at the stored content",
            MemoryStore::from_json_with_limits(original, original.len(), exact).unwrap(),
        ),
    ] {
        let rewritten = store.to_json().unwrap();
        let first = original
            .bytes()
            .zip(rewritten.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(original.len().min(rewritten.len()));
        assert!(
            rewritten == original,
            "{label}: first differing byte at {first}: {:?} != {:?}",
            String::from_utf8_lossy(
                &original.as_bytes()[first.min(original.len())..(first + 40).min(original.len())]
            ),
            String::from_utf8_lossy(
                &rewritten.as_bytes()
                    [first.min(rewritten.len())..(first + 40).min(rewritten.len())]
            )
        );
        assert_eq!(store.policy(), ConflictPolicy::SupersedeOlder, "{label}");
        assert_eq!(store.superseded_by("m1"), Some("m2"), "{label}");
        assert_eq!(store.is_pinned("m3"), Some(true), "{label}");
        assert_eq!(store.len(), 3, "{label}");
    }
}
