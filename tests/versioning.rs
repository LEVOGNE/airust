#![cfg(feature = "versioning")]

use airust::{
    versioning::{
        ChangeMetadata, EntryVersion, ExpectedRevision as Expected, Revision, RevisionAction,
        RevisionRecord, VersionError, VersionedIndex,
    },
    Engine, KnowledgeEntry,
};
use serde_json::{json, Value};

fn change(reason: &str) -> ChangeMetadata {
    ChangeMetadata::default()
        .with_actor("tester")
        .unwrap()
        .with_reason(reason)
        .unwrap()
}
fn entry(text: &str) -> KnowledgeEntry {
    KnowledgeEntry::new("a", text)
}

#[test]
fn default_revision_tracking_retains_no_text_history_and_preserves_source_json() {
    let mut index = VersionedIndex::new();
    let first = index
        .upsert(entry("Rust Grüße 世界"), Expected::Absent, change("create"))
        .unwrap();
    let second = index
        .upsert(
            entry("Rust updated"),
            Expected::Exact(first),
            change("update"),
        )
        .unwrap();
    assert_eq!(first.get(), 1);
    assert_eq!(second.get(), 2);
    assert_eq!(index.history_len(), 0);
    assert!(matches!(
        index.at("a", first),
        Err(VersionError::Unavailable { .. })
    ));
    assert_eq!(
        index.version("a").unwrap().action(),
        RevisionAction::Replace
    );
    assert_eq!(
        index.version("a").unwrap().change().reason(),
        Some("update")
    );
    assert_eq!(index.index().search("updated", 1)[0].entry.id, "a");
    assert_eq!(
        index.index().to_json().unwrap(),
        Engine::from_entries([entry("Rust updated")])
            .unwrap()
            .to_json()
            .unwrap()
    );
    assert!(VersionedIndex::from_json(&index.index().to_json().unwrap()).is_err());
}
#[test]
fn importing_an_engine_moves_original_text_and_shares_bulk_change_metadata() {
    let engine = Engine::from_entries([entry("Rust"), KnowledgeEntry::new("b", "Python")]).unwrap();
    let pointer = engine.get("a").unwrap().text.as_ptr();
    let index = VersionedIndex::from_index(engine, change("import")).unwrap();
    assert_eq!(index.index().get("a").unwrap().text.as_ptr(), pointer);
    assert!(std::ptr::eq(
        index.version("a").unwrap().change(),
        index.version("b").unwrap().change()
    ));
    assert_eq!(index.revision("a").unwrap().get(), 1);
    assert_eq!(index.revision("b").unwrap().get(), 2);
    assert_eq!(index.history_len(), 0);
}
#[test]
fn stale_writes_and_invalid_inputs_leave_every_observable_state_unchanged() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let revision = index
        .upsert(entry("original"), Expected::Absent, change("create"))
        .unwrap();
    let before = index.to_json().unwrap();
    assert!(matches!(
        index.upsert(entry("wrong"), Expected::Absent, change("stale")),
        Err(VersionError::Conflict { .. })
    ));
    assert!(index
        .upsert(entry(" "), Expected::Exact(revision), change("invalid"))
        .is_err());
    assert!(index
        .delete("missing", Expected::Absent, change("delete"))
        .is_err());
    assert!(index
        .restore(
            "a",
            Revision::new(99).unwrap(),
            Expected::Exact(revision),
            change("restore")
        )
        .is_err());
    assert_eq!(index.to_json().unwrap(), before);
}
#[test]
fn deleting_and_recreating_ids_preserves_tombstone_conflict_checks() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let first = index
        .upsert(entry("before"), Expected::Absent, change("create"))
        .unwrap();
    let deleted = index
        .delete("a", Expected::Exact(first), change("delete"))
        .unwrap();
    assert!(index.index().get("a").is_none());
    assert!(index.version("a").unwrap().is_deleted());
    let before = index.to_json().unwrap();
    assert!(matches!(
        index.upsert(entry("stale"), Expected::Exact(first), change("stale")),
        Err(VersionError::Conflict { .. })
    ));
    assert!(matches!(
        index.upsert(entry("absent"), Expected::Absent, change("stale")),
        Err(VersionError::Conflict { .. })
    ));
    assert!(matches!(
        index.delete("a", Expected::Exact(deleted), change("again")),
        Err(VersionError::AlreadyDeleted(_))
    ));
    assert_eq!(index.to_json().unwrap(), before);
    let recreated = index
        .upsert(entry("new"), Expected::Exact(deleted), change("recreate"))
        .unwrap();
    assert!(recreated > deleted);
    assert_eq!(index.version("a").unwrap().action(), RevisionAction::Insert);
    assert_eq!(index.tracked_ids(), 1);
}
#[test]
fn restores_create_new_revisions_for_live_and_deleted_states_with_distinct_metadata() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let first = index
        .upsert(entry("Grüße 世界"), Expected::Absent, change("create"))
        .unwrap();
    let second = index
        .upsert(entry("changed"), Expected::Exact(first), change("replace"))
        .unwrap();
    let restored = index
        .restore("a", first, Expected::Exact(second), change("restore first"))
        .unwrap();
    assert!(restored > second);
    assert_eq!(index.index().get("a").unwrap().text, "Grüße 世界");
    assert_eq!(
        index.version("a").unwrap().action(),
        RevisionAction::Restore
    );
    assert_eq!(
        index.at("a", first).unwrap().version().change().reason(),
        Some("create")
    );
    assert_eq!(
        index.version("a").unwrap().change().reason(),
        Some("restore first")
    );
    let deleted = index
        .delete("a", Expected::Exact(restored), change("delete"))
        .unwrap();
    let live = index
        .restore("a", first, Expected::Exact(deleted), change("restore live"))
        .unwrap();
    let tombstone = index
        .restore(
            "a",
            deleted,
            Expected::Exact(live),
            change("restore deletion"),
        )
        .unwrap();
    assert!(tombstone > live);
    assert!(index.at("a", tombstone).unwrap().entry().is_none());
    assert_eq!(
        index.version("a").unwrap().action(),
        RevisionAction::Restore
    );
}
#[test]
fn global_history_quota_prunes_oldest_commits_and_never_invents_unrecorded_history() {
    let mut index = VersionedIndex::new();
    let first = index
        .upsert(entry("unrecorded"), Expected::Absent, change("create"))
        .unwrap();
    let mut index = index.with_history_limit(2);
    let second = index
        .upsert(entry("recorded"), Expected::Exact(first), change("update"))
        .unwrap();
    let other = index
        .upsert(
            KnowledgeEntry::new("b", "other"),
            Expected::Absent,
            change("other"),
        )
        .unwrap();
    let latest = index
        .upsert(entry("latest"), Expected::Exact(second), change("update"))
        .unwrap();
    assert_eq!(
        index
            .history()
            .map(|r| r.version().revision())
            .collect::<Vec<_>>(),
        [other, latest]
    );
    assert!(index.at("a", first).is_err());
    assert!(index.at("a", second).is_err());
    assert_eq!(index.history_for("a").count(), 1);
    let index = index.with_history_limit(0);
    assert_eq!(index.history_len(), 0);
    assert!(index.at("a", latest).is_ok());
}
#[test]
fn comparisons_distinguish_text_metadata_and_entry_existence() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let a = index
        .upsert(entry("same"), Expected::Absent, change("a"))
        .unwrap();
    let b = index
        .upsert(
            entry("same").with_metadata(json!({"tag":"b"})),
            Expected::Exact(a),
            change("b"),
        )
        .unwrap();
    let c = index
        .upsert(
            entry("different").with_metadata(json!({"tag":"b"})),
            Expected::Exact(b),
            change("c"),
        )
        .unwrap();
    let d = index.delete("a", Expected::Exact(c), change("d")).unwrap();
    let ab = index.compare("a", a, b).unwrap();
    assert!(!ab.text_changed() && ab.metadata_changed() && !ab.existence_changed());
    let bc = index.compare("a", b, c).unwrap();
    assert!(bc.text_changed() && !bc.metadata_changed());
    let cd = index.compare("a", c, d).unwrap();
    assert!(cd.existence_changed() && cd.text_changed() && cd.metadata_changed());
    let aa = index.compare("a", a, a).unwrap();
    assert!(!aa.text_changed() && !aa.metadata_changed() && !aa.existence_changed());
    assert_eq!(ab.id(), "a");
    assert_eq!(ab.from(), a);
    assert_eq!(ab.to(), b);
}
#[test]
fn two_concurrent_callers_with_the_same_expected_revision_have_one_winner() {
    use std::sync::{Arc, Barrier, Mutex};
    let mut index = VersionedIndex::new();
    let revision = index
        .upsert(entry("start"), Expected::Absent, change("start"))
        .unwrap();
    let index = Arc::new(Mutex::new(index));
    let barrier = Arc::new(Barrier::new(2));
    let threads: Vec<_> = (0..2)
        .map(|n| {
            let index = Arc::clone(&index);
            let barrier = Arc::clone(&barrier);
            std::thread::spawn(move || {
                barrier.wait();
                index.lock().unwrap().upsert(
                    entry(&format!("writer {n}")),
                    Expected::Exact(revision),
                    change("concurrent"),
                )
            })
        })
        .collect();
    let results: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Err(VersionError::Conflict { .. })))
            .count(),
        1
    );
    assert_eq!(index.lock().unwrap().sequence(), 2);
}
#[test]
fn repeated_changes_serialization_and_restores_match_an_independent_current_state_map() {
    use std::collections::BTreeMap;
    let mut index = VersionedIndex::new().with_history_limit(19);
    let mut oracle = BTreeMap::new();
    for step in 0..300 {
        let id = format!("entry-{}", step * 17 % 37);
        if step % 5 == 0 {
            if oracle.remove(&id).is_some() {
                index
                    .delete(
                        &id,
                        Expected::Exact(index.revision(&id).unwrap()),
                        change("delete"),
                    )
                    .unwrap();
            }
        } else {
            let expected = index
                .revision(&id)
                .map_or(Expected::Absent, Expected::Exact);
            let entry =
                KnowledgeEntry::new(&id, format!("Rust Grüße bucket{} revision{step}", step % 7))
                    .with_metadata(json!({"step":step}));
            index
                .upsert(entry.clone(), expected, change("update"))
                .unwrap();
            oracle.insert(id, entry);
        }
        assert!(index.history_len() <= 19);
        if step % 11 == 0 {
            let encoded = index.to_json().unwrap();
            index = VersionedIndex::from_json(&encoded).unwrap();
            assert_eq!(index.to_json().unwrap(), encoded);
            let fresh = Engine::from_entries(oracle.values().cloned()).unwrap();
            assert_eq!(fresh.to_json().unwrap(), index.index().to_json().unwrap());
            for query in ["Rust", "Grüße", "bucket3", "missing"] {
                assert_eq!(
                    serde_json::to_value(fresh.search(query, 10)).unwrap(),
                    serde_json::to_value(index.index().search(query, 10)).unwrap()
                );
            }
        }
    }
}
#[test]
fn source_ownership_history_and_tombstones_survive_versioned_json_and_generic_serde() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let first = index
        .upsert(entry("original"), Expected::Absent, change("create"))
        .unwrap();
    index
        .delete("a", Expected::Exact(first), change("delete"))
        .unwrap();
    let encoded = index.to_json().unwrap();
    for restored in [
        VersionedIndex::from_json(&encoded).unwrap(),
        serde_json::from_str::<VersionedIndex>(&encoded).unwrap(),
    ] {
        assert_eq!(restored.to_json().unwrap(), encoded);
        assert!(restored.version("a").unwrap().is_deleted());
        assert_eq!(
            restored.at("a", first).unwrap().entry().unwrap().text,
            "original"
        );
    }
    assert!(matches!(
        VersionedIndex::from_json_with_limit(&encoded, encoded.len() - 1),
        Err(VersionError::InputLimit)
    ));
    assert!(VersionedIndex::from_json_with_limit(&encoded, encoded.len()).is_ok());
}
#[test]
fn malformed_snapshots_and_standalone_records_cannot_bypass_invariants() {
    let mut index = VersionedIndex::new().with_history_limit(10);
    let first = index
        .upsert(entry("one"), Expected::Absent, change("first"))
        .unwrap();
    index
        .upsert(entry("two"), Expected::Exact(first), change("second"))
        .unwrap();
    let base: Value = serde_json::from_str(&index.to_json().unwrap()).unwrap();
    let mutations: &[fn(&mut Value)] = &[
        |v| v["format_version"] = json!(99),
        |v| v["sequence"] = json!(0),
        |v| v["history_limit"] = json!(0),
        |v| v["extra"] = json!(true),
        |v| v["versions"][0]["version"]["revision"] = json!(0),
        |v| v["versions"][0]["version"]["deleted"] = json!(true),
        |v| v["versions"][0]["version"]["action"] = json!("Delete"),
        |v| v["versions"][0]["version"]["change"]["actor"] = json!("bad\nlabel"),
        |v| {
            let head = v["versions"][0].clone();
            v["versions"].as_array_mut().unwrap().push(head);
        },
        |v| v["versions"][0]["id"] = json!("unknown"),
        |v| v["entries"] = json!([]),
        |v| v["journal"][1]["entry"]["text"] = json!("inconsistent latest"),
        |v| v["journal"][0]["id"] = json!("unknown"),
        |v| v["journal"][0]["entry"]["id"] = json!("wrong"),
        |v| v["journal"][0]["entry"]["text"] = json!(" "),
        |v| v["journal"][0]["version"]["revision"] = json!(3),
        |v| v["journal"].as_array_mut().unwrap().reverse(),
        |v| v["versions"][0]["extra"] = json!(true),
    ];
    for mutate in mutations {
        let mut value = base.clone();
        mutate(&mut value);
        let encoded = value.to_string();
        assert!(
            VersionedIndex::from_json(&encoded).is_err(),
            "accepted {encoded}"
        );
        assert!(serde_json::from_str::<VersionedIndex>(&encoded).is_err());
    }
    let mut version = base["versions"][0]["version"].clone();
    version["deleted"] = json!(true);
    assert!(serde_json::from_value::<EntryVersion>(version).is_err());
    let mut record = base["journal"][0].clone();
    record["entry"] = Value::Null;
    assert!(serde_json::from_value::<RevisionRecord>(record).is_err());
}
#[test]
fn revision_exhaustion_is_checked_before_writes_and_numeric_boundaries_are_explicit() {
    assert!(Revision::new(0).is_err());
    assert!(serde_json::from_str::<Revision>("0").is_err());
    assert!(serde_json::from_str::<Revision>("-1").is_err());
    assert!(serde_json::from_str::<Revision>("18446744073709551616").is_err());
    let mut index = VersionedIndex::new();
    index
        .upsert(entry("last"), Expected::Absent, change("create"))
        .unwrap();
    let mut wire: Value = serde_json::from_str(&index.to_json().unwrap()).unwrap();
    wire["sequence"] = json!(u64::MAX);
    wire["versions"][0]["version"]["revision"] = json!(u64::MAX);
    let mut index = VersionedIndex::from_json(&wire.to_string()).unwrap();
    let before = index.to_json().unwrap();
    assert!(matches!(
        index.upsert(
            entry("overflow"),
            Expected::Exact(Revision::new(u64::MAX).unwrap()),
            change("overflow")
        ),
        Err(VersionError::Exhausted)
    ));
    assert_eq!(index.to_json().unwrap(), before);
}
#[test]
fn change_labels_validate_unicode_controls_limits_and_optional_metadata() {
    for label in [
        "".to_owned(),
        " ".to_owned(),
        "bad\nactor".to_owned(),
        "a".repeat(1025),
    ] {
        assert!(ChangeMetadata::default().with_actor(&label).is_err());
        assert!(ChangeMetadata::default().with_reason(&label).is_err());
    }
    let metadata = ChangeMetadata::default()
        .with_actor(" Grüße ")
        .unwrap()
        .with_reason("ä".repeat(1024))
        .unwrap()
        .with_metadata(json!({"custom":true}));
    assert_eq!(metadata.actor(), Some("Grüße"));
    assert_eq!(metadata.metadata(), Some(&json!({"custom":true})));
    assert_eq!(
        serde_json::from_str::<ChangeMetadata>(&serde_json::to_string(&metadata).unwrap()).unwrap(),
        metadata
    );
}

#[test]
fn a_tracked_id_limit_rejects_new_ids_and_changes_nothing() {
    let put = |index: &mut VersionedIndex, id: &str, expected| {
        index.upsert(
            KnowledgeEntry::new(id, format!("text {id}")),
            expected,
            change("write"),
        )
    };
    let mut index = VersionedIndex::new()
        .with_history_limit(8)
        .with_tracked_id_limit(3);
    assert_eq!(index.tracked_id_limit(), Some(3));
    let a = put(&mut index, "a", Expected::Absent).unwrap();
    put(&mut index, "b", Expected::Absent).unwrap();
    put(&mut index, "c", Expected::Absent).unwrap();
    let deleted = index
        .delete("a", Expected::Exact(a), change("delete"))
        .unwrap();
    assert_eq!(index.tracked_ids(), 3);
    let before = index.to_json().unwrap();
    assert!(matches!(
        put(&mut index, "d", Expected::Absent),
        Err(VersionError::TrackedIdLimit(3))
    ));
    assert!(matches!(
        put(&mut index, "d", Expected::Exact(a)),
        Err(VersionError::Conflict { current: None, .. })
    ));
    assert_eq!(index.to_json().unwrap(), before);
    assert_eq!(index.sequence(), deleted.get());
    let b = index.revision("b").unwrap();
    put(&mut index, "b", Expected::Exact(b)).unwrap();
    put(&mut index, "a", Expected::Exact(deleted)).unwrap();
    assert_eq!(index.tracked_ids(), 3);
    let restored = VersionedIndex::from_json(&index.to_json().unwrap()).unwrap();
    assert_eq!(restored.tracked_id_limit(), None);
    let mut index = index.with_tracked_id_limit(4);
    put(&mut index, "d", Expected::Absent).unwrap();
    assert_eq!(index.tracked_ids(), 4);
    assert!(matches!(
        put(&mut index, "e", Expected::Absent),
        Err(VersionError::TrackedIdLimit(4))
    ));
}

#[test]
fn purging_deleted_heads_frees_their_ids_and_keeps_the_latest_change() {
    let put = |index: &mut VersionedIndex, id: &str, expected| {
        index.upsert(
            KnowledgeEntry::new(id, format!("text {id}")),
            expected,
            change("write"),
        )
    };
    let mut index = VersionedIndex::new().with_history_limit(16);
    let a1 = put(&mut index, "a", Expected::Absent).unwrap();
    let b1 = put(&mut index, "b", Expected::Absent).unwrap();
    let c1 = put(&mut index, "c", Expected::Absent).unwrap();
    let a2 = index
        .delete("a", Expected::Exact(a1), change("delete"))
        .unwrap();
    let b2 = index
        .delete("b", Expected::Exact(b1), change("delete"))
        .unwrap();
    let c2 = put(&mut index, "c", Expected::Exact(c1)).unwrap();
    assert_eq!(index.history_len(), 6);
    assert_eq!(index.purge_deleted(a2), 1);
    assert_eq!(index.revision("a"), None);
    assert_eq!(index.revision("b"), Some(b2));
    assert_eq!(index.history_for("a").count(), 0);
    assert_eq!(index.history_for("b").count(), 2);
    assert_eq!(index.history_len(), 4);
    let c3 = index
        .delete("c", Expected::Exact(c2), change("delete"))
        .unwrap();
    assert_eq!(index.purge_deleted(c3), 1);
    assert_eq!(index.revision("b"), None);
    assert_eq!(index.revision("c"), Some(c3));
    assert_eq!(index.tracked_ids(), 1);
    let json = index.to_json().unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["format_version"], json!(1));
    let latest_head = value["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|head| head["version"]["revision"].as_u64().unwrap())
        .max();
    assert_eq!(latest_head, value["sequence"].as_u64());
    let mut restored = VersionedIndex::from_json(&json).unwrap();
    assert_eq!(restored.to_json().unwrap(), json);
    for index in [&mut index, &mut restored] {
        let before = index.to_json().unwrap();
        assert!(matches!(
            put(&mut *index, "a", Expected::Exact(a2)),
            Err(VersionError::Conflict { current: None, .. })
        ));
        assert!(matches!(
            index.restore("a", a1, Expected::Absent, change("restore")),
            Err(VersionError::Unavailable { .. })
        ));
        assert!(matches!(
            index.delete("a", Expected::Absent, change("delete")),
            Err(VersionError::UnknownEntry(_))
        ));
        assert_eq!(index.to_json().unwrap(), before);
        let again = put(&mut *index, "a", Expected::Absent).unwrap();
        assert!(again > c3);
        assert_eq!(index.version("a").unwrap().action(), RevisionAction::Insert);
        assert_eq!(index.purge_deleted(again), 1);
        assert_eq!(index.revision("c"), None);
        assert_eq!(index.tracked_ids(), 1);
        let json = index.to_json().unwrap();
        assert_eq!(
            VersionedIndex::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
    }
}

#[test]
fn a_snapshot_written_within_its_limit_equals_to_json_and_one_byte_less_is_refused() {
    assert_eq!(VersionedIndex::DEFAULT_SNAPSHOT_BYTES, 16 * 1024 * 1024);
    for size in [0usize, 1, 40, 400] {
        let mut index = VersionedIndex::new().with_history_limit(8);
        for n in 0..size {
            let id = format!("v{n}");
            index
                .upsert(
                    KnowledgeEntry::new(&id, format!("Grüße {n} 世界")),
                    Expected::Absent,
                    change("write"),
                )
                .unwrap();
            if n % 3 == 0 {
                let current = index.revision(&id).unwrap();
                index
                    .delete(&id, Expected::Exact(current), change("delete"))
                    .unwrap();
            }
        }
        let json = index.to_json().unwrap();
        assert_eq!(index.to_json_with_limit(json.len()).unwrap(), json);
        assert_eq!(index.to_json_with_limit(json.len() + 1).unwrap(), json);
        assert!(matches!(
            index.to_json_with_limit(json.len() - 1),
            Err(VersionError::OutputLimit)
        ));
        assert!(matches!(
            index.to_json_with_limit(0),
            Err(VersionError::OutputLimit)
        ));
        let written = index.to_json_with_limit(json.len()).unwrap();
        assert_eq!(
            VersionedIndex::from_json_with_limit(&written, json.len())
                .unwrap()
                .to_json()
                .unwrap(),
            json
        );
    }
}

struct Horizon;

impl Horizon {
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *state >> 33
    }

    fn advance(index: &mut VersionedIndex, state: &mut u64, steps: usize) {
        for _ in 0..steps {
            let id = format!("h{}", Self::next(state) % 24);
            let roll = Self::next(state) % 5;
            let head = index
                .version(&id)
                .map(|version| (version.revision(), version.is_deleted()));
            match (roll, head) {
                (0..=1, Some((current, false))) => {
                    index
                        .delete(&id, Expected::Exact(current), change("delete"))
                        .unwrap();
                }
                (2, _) => {
                    if let Some(through) = index.safe_purge_horizon() {
                        index.purge_deleted(through);
                    }
                }
                (3, Some((current, _))) => {
                    let target = index
                        .history_for(&id)
                        .map(|record| record.version().revision())
                        .find(|target| *target != current);
                    if let Some(target) = target {
                        index
                            .restore(&id, target, Expected::Exact(current), change("restore"))
                            .unwrap();
                    }
                }
                (_, head) => {
                    let expected =
                        head.map_or(Expected::Absent, |(current, _)| Expected::Exact(current));
                    let text = format!("Größe {} 世界", index.sequence());
                    index
                        .upsert(KnowledgeEntry::new(&id, text), expected, change("write"))
                        .unwrap();
                }
            }
        }
    }

    fn view(index: &VersionedIndex) -> String {
        let history: Vec<&RevisionRecord> = index.history().collect();
        let lookups: Vec<String> = history
            .iter()
            .map(|record| {
                let at = index.at(record.id(), record.version().revision()).unwrap();
                let own: Vec<&RevisionRecord> = index.history_for(record.id()).collect();
                format!("{}|{:?}|{:?}|{:?}", at.id(), at.version(), at.entry(), own)
            })
            .collect();
        let live: Vec<&KnowledgeEntry> = index.index().entries().collect();
        format!("{history:?}\n{lookups:?}\n{live:?}\n{}", index.sequence())
    }

    fn assert_safe(index: &VersionedIndex) {
        let Some(horizon) = index.safe_purge_horizon() else {
            return;
        };
        let before = Self::view(index);
        let mut purged = VersionedIndex::from_json(&index.to_json().unwrap()).unwrap();
        purged.purge_deleted(horizon);
        assert_eq!(Self::view(&purged), before, "purging through {horizon:?}");
        let json = purged.to_json().unwrap();
        assert_eq!(
            VersionedIndex::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
        for id in (0..24).map(|n| format!("h{n}")) {
            if index.version(&id).is_some() && purged.version(&id).is_none() {
                assert_eq!(
                    index.history_for(&id).count(),
                    0,
                    "{id} had journal history"
                );
            }
        }
    }
}

#[test]
fn the_safe_purge_horizon_is_none_until_something_lies_before_the_journal() {
    assert_eq!(VersionedIndex::new().safe_purge_horizon(), None);
    let mut index = VersionedIndex::new().with_history_limit(4);
    index
        .upsert(entry("eins"), Expected::Absent, change("write"))
        .unwrap();
    assert_eq!(index.safe_purge_horizon(), None);
    let mut unjournaled = VersionedIndex::new();
    unjournaled
        .upsert(entry("eins"), Expected::Absent, change("write"))
        .unwrap();
    assert_eq!(
        unjournaled.safe_purge_horizon(),
        Some(Revision::new(1).unwrap())
    );
}

#[test]
fn purging_through_the_safe_horizon_keeps_a_deletion_at_the_start_of_the_journal() {
    let mut index = VersionedIndex::new().with_history_limit(3);
    for id in ["a", "b", "c"] {
        index
            .upsert(
                KnowledgeEntry::new(id, format!("text {id}")),
                Expected::Absent,
                change("write"),
            )
            .unwrap();
    }
    let deleted = index
        .delete(
            "a",
            Expected::Exact(index.revision("a").unwrap()),
            change("delete"),
        )
        .unwrap();
    for (n, id) in ["b", "c"].into_iter().enumerate() {
        index
            .upsert(
                KnowledgeEntry::new(id, format!("again {n}")),
                Expected::Exact(index.revision(id).unwrap()),
                change("write"),
            )
            .unwrap();
    }
    assert_eq!(
        index.history().next().unwrap().version().revision(),
        deleted
    );
    assert_eq!(
        index.safe_purge_horizon(),
        Some(Revision::new(deleted.get() - 1).unwrap())
    );
    Horizon::assert_safe(&index);
    let mut purged = VersionedIndex::from_json(&index.to_json().unwrap()).unwrap();
    assert_eq!(purged.purge_deleted(index.safe_purge_horizon().unwrap()), 0);
    assert_eq!(purged.history_for("a").count(), 1);
}

#[test]
fn purging_through_the_safe_horizon_keeps_every_journal_view() {
    let steps = if cfg!(miri) { 4 } else { 60 };
    for history_limit in [0, 1, 3, 8] {
        for seed in [1u64, 7, 0x5eed] {
            let mut state = seed;
            let mut index = VersionedIndex::new().with_history_limit(history_limit);
            for _ in 0..10 {
                Horizon::advance(&mut index, &mut state, steps);
                Horizon::assert_safe(&index);
            }
        }
    }
}

#[test]
fn versioned_snapshots_keep_metadata_floats_bit_for_bit() {
    let values = [1.0 / 11.0, 14f64.sqrt(), 0.009099999999999999];
    let mut index = VersionedIndex::new().with_history_limit(4);
    for (i, value) in values.iter().enumerate() {
        index
            .upsert(
                KnowledgeEntry::new(format!("f{i}"), "float metadata")
                    .with_metadata(json!({"x": value})),
                Expected::Absent,
                change("float"),
            )
            .unwrap();
    }
    let saved = index.to_json().unwrap();
    let restored = VersionedIndex::from_json(&saved).unwrap();
    for (i, value) in values.iter().enumerate() {
        let entry = restored.index().get(&format!("f{i}")).unwrap();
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
fn snapshot_sequences_preserve_head_order_tombstones_and_float_bytes() {
    let mut ix = VersionedIndex::new().with_history_limit(10);
    let values = [1.0 / 11.0, 14f64.sqrt(), 0.009099999999999999, 0.1 + 0.2];
    let meta = json!(values);
    for id in ["z", "元", "a"] {
        ix.upsert(
            KnowledgeEntry::new(id, "text").with_metadata(meta.clone()),
            Expected::Absent,
            change("create"),
        )
        .unwrap();
    }
    ix.delete(
        "z",
        Expected::Exact(ix.revision("z").unwrap()),
        change("gone"),
    )
    .unwrap();
    let bytes = ix.to_json().unwrap();
    let wire: Value = serde_json::from_str(&bytes).unwrap();
    for (field, ids) in [
        ("entries", vec!["a", "元"]),
        ("versions", vec!["a", "z", "元"]),
    ] {
        assert_eq!(
            wire[field]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| row["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ids
        );
    }
    assert_eq!(ix.to_json_with_limit(bytes.len()).unwrap(), bytes);
    assert!(matches!(
        ix.to_json_with_limit(bytes.len() - 1),
        Err(VersionError::OutputLimit)
    ));
    let restored = VersionedIndex::from_json(&bytes).unwrap();
    assert_eq!(restored.to_json().unwrap(), bytes);
    for (i, v) in values.iter().enumerate() {
        assert_eq!(
            restored
                .index()
                .get("a")
                .unwrap()
                .metadata
                .as_ref()
                .unwrap()[i]
                .as_f64()
                .unwrap()
                .to_bits(),
            v.to_bits()
        );
    }
}

#[test]
fn retained_index_keeps_entries_and_journal_across_replace_delete_and_restore() {
    let mut index = VersionedIndex::new().with_history_limit(8);
    let initial = index
        .upsert(
            entry("Erste Fassung 📚"),
            Expected::Absent,
            change("create"),
        )
        .unwrap();
    let mut sister = index.clone();
    let original_bytes = sister.to_json().unwrap();
    let second = index
        .upsert(
            entry("Änderung"),
            Expected::Exact(initial),
            change("update"),
        )
        .unwrap();
    let deleted = index
        .delete("a", Expected::Exact(second), change("delete"))
        .unwrap();
    let restored = index
        .restore("a", initial, Expected::Exact(deleted), change("restore"))
        .unwrap();
    assert_eq!(restored.get(), 4);
    let journal: Vec<_> = index
        .history()
        .map(|r| r.entry().map(|e| e.text.as_str()))
        .collect();
    assert_eq!(
        journal,
        [
            Some("Erste Fassung 📚"),
            Some("Änderung"),
            None,
            Some("Erste Fassung 📚")
        ]
    );
    let final_bytes = index.to_json().unwrap();
    assert_eq!(sister.to_json().unwrap(), original_bytes);
    assert!(matches!(
        sister.delete("a", Expected::Exact(second), change("stale")),
        Err(VersionError::Conflict { .. })
    ));
    assert_eq!(sister.to_json().unwrap(), original_bytes);
    sister
        .upsert(entry("Schwester"), Expected::Exact(initial), change("fork"))
        .unwrap();
    assert_eq!(sister.index().get("a").unwrap().text, "Schwester");
    assert_eq!(index.to_json().unwrap(), final_bytes);
}

#[test]
fn same_text_writes_refresh_search_metadata_and_record_every_revision() {
    let mut index = VersionedIndex::new().with_history_limit(8);
    let before = entry("Übung Rust").with_metadata(json!({"value": -0.0}));
    let after = entry("Übung Rust").with_metadata(json!({"value": 0.0}));
    let first = index
        .upsert(before.clone(), Expected::Absent, change("insert"))
        .unwrap();
    let sister = index.clone();
    let saved = sister.to_json().unwrap();
    let update = index
        .upsert(after.clone(), Expected::Exact(first), change("replace"))
        .unwrap();
    let repeat = index
        .upsert(after.clone(), Expected::Exact(update), change("repeat"))
        .unwrap();
    let check = |index: &VersionedIndex, expected: &KnowledgeEntry| {
        let hits = index.index().search("rust", 1);
        let bytes = serde_json::to_vec(expected).unwrap();
        assert_eq!(
            serde_json::to_vec(index.index().get("a").unwrap()).unwrap(),
            bytes
        );
        assert_eq!(serde_json::to_vec(hits[0].entry).unwrap(), bytes);
    };
    check(&index, &after);
    let restored = index
        .restore("a", first, Expected::Exact(repeat), change("restore"))
        .unwrap();
    check(&index, &before);
    check(&sister, &before);
    assert_eq!(sister.to_json().unwrap(), saved);
    assert_eq!(restored.get(), 4);
    for (record, (expected, reason)) in index.history().zip([
        (&before, "insert"),
        (&after, "replace"),
        (&after, "repeat"),
        (&before, "restore"),
    ]) {
        assert_eq!(
            serde_json::to_vec(record.entry().unwrap()).unwrap(),
            serde_json::to_vec(expected).unwrap()
        );
        assert_eq!(record.version().change().reason(), Some(reason));
    }
    assert_eq!(index.history_len(), 4);
}

#[test]
fn a_versioned_index_written_by_0_6_11_is_rewritten_byte_for_byte() {
    let original = include_str!("fixtures/compat-0.6.11/versioned-index.json");
    let index = VersionedIndex::from_json(original).unwrap();
    let rewritten = index.to_json().unwrap();
    let first_difference = original
        .bytes()
        .zip(rewritten.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(original.len().min(rewritten.len()));
    assert!(
        rewritten == original,
        "first differing byte at {first_difference}: {:?} != {:?}",
        String::from_utf8_lossy(
            &original.as_bytes()
                [first_difference.min(original.len())..(first_difference + 40).min(original.len())]
        ),
        String::from_utf8_lossy(
            &rewritten.as_bytes()[first_difference.min(rewritten.len())
                ..(first_difference + 40).min(rewritten.len())]
        )
    );
    assert_eq!(index.sequence(), 5);
    assert_eq!(
        index.index().get("a/größe").unwrap().text,
        "Zweite Fassung, ersetzt die erste."
    );
    assert!(index.index().get("b").is_none());
    assert!(index.version("b").unwrap().is_deleted());
    assert_eq!(
        index.version("a/größe").unwrap().change().reason(),
        Some("Ersetzen \"mit Zitat\"")
    );
}
