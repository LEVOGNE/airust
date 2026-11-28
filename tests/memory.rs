#![cfg(feature = "memory")]

use airust::evidence_freshness::SourceVersion;
use airust::memory::{
    ConflictKind, ConflictPolicy, Freshness, MemoryError, MemoryLimits, MemoryStore,
    RetentionPolicy, RetentionReason, SourceCatalog,
};
use airust::reasoning::Statement;
use airust::versioning::{ChangeMetadata, ExpectedRevision};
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
fn a_supersession_marker_outlives_its_forgotten_superseding_record() {
    let mut store = MemoryStore::new()
        .with_policy(ConflictPolicy::SupersedeOlder)
        .with_single_valued(["capital"])
        .unwrap();
    Fixture::remember(
        &mut store,
        "x",
        vec![],
        vec![Fixture::claim("france", "capital", "paris")],
        0,
    );
    Fixture::remember(
        &mut store,
        "y",
        vec![],
        vec![Fixture::claim("france", "capital", "lyon")],
        1,
    );
    let head = store.versioned().revision("y").unwrap();
    store
        .forget(
            "y",
            ExpectedRevision::Exact(head),
            ChangeMetadata::default(),
        )
        .unwrap();
    assert_eq!(
        store.superseded_by("x"),
        Some("y"),
        "documented limit: the marker is not cleared when its target is forgotten"
    );
    assert!(store.versioned().index().get("x").is_some());
    assert!(
        store
            .conflicts_for(&[Fixture::claim("france", "capital", "berlin")], "z")
            .is_empty(),
        "documented limit: the still-marked record raises no conflict"
    );
    let restored = MemoryStore::from_json(&store.to_json().unwrap()).unwrap();
    assert_eq!(restored.superseded_by("x"), Some("y"));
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
