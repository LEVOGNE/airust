# Memory lifecycle

Enable `memory`. It builds on [`versioning`](VERSIONING.md), [`reasoning`](REASONING.md) and [`evidence-freshness`](EVIDENCE-FRESHNESS.md). It adds no dependency, no model and no background work. The application decides what to remember, what counts as a contradiction and when to remove records. AIRust applies those decisions explicitly. The call that causes them reports conflicts, new supersession markers and removals; [re-evaluated markers](#lifetime-of-a-supersession-marker) are visible through two accessors.

```rust
use airust::{KnowledgeEntry, evidence_freshness::SourceVersion, reasoning::Statement,
    memory::{ConflictPolicy, Freshness, MemoryStore, RetentionPolicy, SourceCatalog},
    versioning::{ChangeMetadata, ExpectedRevision}};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut memory = MemoryStore::new()
    .with_policy(ConflictPolicy::Report)
    .with_single_valued(["capital"])?
    .with_history_limit(64);
memory.remember(KnowledgeEntry::new("a", "The capital of France is Paris."),
    vec![SourceVersion::new("atlas", "rev-1")?],
    vec![Statement::new("france", "capital", "paris")?],
    ExpectedRevision::Absent, ChangeMetadata::default(), 100)?;
let outcome = memory.remember(KnowledgeEntry::new("b", "The capital of France is Lyon."),
    vec![SourceVersion::new("notes", "rev-7")?],
    vec![Statement::new("france", "capital", "lyon")?],
    ExpectedRevision::Absent, ChangeMetadata::default(), 200)?;
assert_eq!(outcome.conflicts.len(), 1);

let catalog = SourceCatalog::new([SourceVersion::new("atlas", "rev-2")?,
    SourceVersion::new("notes", "rev-7")?])?;
assert!(matches!(memory.freshness("a", &catalog), Some(Freshness::Stale { .. })));
assert_eq!(memory.freshness("b", &catalog), Some(Freshness::Current));

let report = memory.apply_retention(&RetentionPolicy { max_records: Some(1), max_age_seconds: None }, 300, true)?;
assert_eq!(report.removed.len(), 1);
assert_eq!(memory.len(), 2);
# Ok(()) }
```

## What a memory record is

A record is a `KnowledgeEntry` in a `VersionedIndex`, plus:

- **Provenance.** Zero to 16 `SourceVersion` values, for example a document revision hash.
- **Claims.** Zero to 32 caller-supplied `reasoning::Statement` values (subject, predicate, object, negative). AIRust never extracts claims from text.
- **Times.** `created_at` and `updated_at`, from the caller-supplied `now` (seconds on any monotone caller clock). The library reads no system clock.
- **Flags.** `pinned` (exempt from retention) and `superseded_by` (set by `SupersedeOlder`).

`remember` takes the same `ExpectedRevision` as `versioning`, so concurrent writers detect stale expectations. `forget` is a versioned deletion; with a history limit, the deleted state stays in history until it leaves the history window; purging through `safe_purge_horizon()` never removes it earlier.

## Conflicts

Two claims conflict in either of two cases:

- They are **explicit opposites**: the same statement with opposite `negative`.
- The predicate is declared **single-valued** with `with_single_valued`, and the claims have the same subject and predicate but different objects.

Free text without claims is never compared. Records already superseded do not raise new conflicts.

| Policy | Behavior on conflict |
| --- | --- |
| `Report` (default) | Stores the record and returns all conflicts in `RememberOutcome` |
| `Reject` | Returns `MemoryError::Rejected` with the conflicts and changes nothing |
| `SupersedeOlder` | Stores the record and marks every conflicting older record `superseded_by` the new ID. The older records stay searchable and in history. |

No policy decides which statement is true.

### Lifetime of a supersession marker

A `superseded_by` marker follows its superseding record. When that record is forgotten, removed by retention or stored again, every record it had superseded is evaluated again:

- The marker stays while the superseding record exists and still conflicts with the marked record.
- Otherwise, under `SupersedeOlder`, the marker moves to the most recently written record that was written after the marked record and conflicts with it.
- Without such a record, and always under `Report` and `Reject`, the marker is cleared and the record raises conflicts again.

"Written after" is the order of the `versioning` revisions, not the caller-supplied time. Storing the marked record itself again also clears its marker, as before.

These changes are not part of a return value. `superseded_records(id)` lists the records currently marked as superseded by `id`: call it before `forget`, before storing `id` again, or for each ID of a retention dry run, to see which markers will be evaluated, and read `superseded_by` afterwards. An evaluation compares one record with the records that share a subject and predicate with one of its claims, so its cost grows with that number.

Versions 0.6.4 and 0.6.5 kept a marker when its superseding record was removed or stopped conflicting. A snapshot written by them can therefore contain a marker that names a missing record. It is restored unchanged, the marked record raises no conflicts, and `superseded_records` lists it under the missing ID. Store the marked record again to evaluate it.

## Retention

`apply_retention(&policy, now, dry_run)` removes records only when the caller calls it.

- **Order.** Records older than `max_age_seconds` (by `updated_at`) go first. If more than `max_records` remain, the oldest unpinned records go next, ordered by `updated_at`, then ID.
- **Pinned records** are never removed.
- **Every removal** is listed in the `RetentionReport` with reason `Age` or `Capacity`, and is recorded as a versioned deletion with change reason `retention`.
- **`dry_run`** reports the same list and changes nothing.
- **Removed IDs stay tracked.** A removed or forgotten record keeps a deletion head in the versioned index, so a store that keeps receiving new IDs grows in tracked IDs and in snapshot size even when retention holds the number of records constant. `purge_forgotten(through)` releases the IDs deleted up to revision `through`; `with_tracked_id_limit(n)` makes `remember` fail with `MemoryError::Limit("tracked IDs")` for a new ID beyond `n`, without changing the store. Both follow the rules in [versioning](VERSIONING.md#bounding-tracked-ids): a purged ID can be created again with `ExpectedRevision::Absent`, a stale `Exact` revision still conflicts, the most recent change is always kept, and the limit is not part of a snapshot. Neither runs by itself.
- **ID maintenance.** After a successful retention pass or a batch of `forget` calls, purge only if you no longer need deletion heads outside the retained journal. Use `memory.versioned().safe_purge_horizon()`, which returns the revision before the oldest journal entry or the current revision when the journal is empty. If it returns `None`, skip the purge. Use an earlier revision when delayed writers may still need the deletion head to prevent accidental recreation. Purging through this horizon keeps all journal revisions and all live records. The latest change is always kept.
- **Recovery after purge.** Purged deletion heads and their metadata are absent from later snapshots. Their revisions are unavailable from that store, and `ExpectedRevision::Absent` can create those IDs again. Keep older snapshots or a separate audit log if you need to recover or trace purged deletions. Reapply the tracked-ID limit after restore.

```rust
use airust::{KnowledgeEntry, memory::{MemoryStore, RetentionPolicy},
    versioning::{ChangeMetadata, ExpectedRevision}};
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut memory = MemoryStore::new().with_tracked_id_limit(10_000);
for (now, id) in ["a", "b", "c"].into_iter().enumerate() {
    memory.remember(KnowledgeEntry::new(id, "A note."), vec![], vec![],
        ExpectedRevision::Absent, ChangeMetadata::default(), now as u64)?;
}
memory.apply_retention(&RetentionPolicy { max_records: Some(1), max_age_seconds: None }, 10, false)?;
assert_eq!((memory.len(), memory.versioned().tracked_ids()), (1, 3));
let purged = memory.versioned().safe_purge_horizon()
    .map_or(0, |through| memory.purge_forgotten(through));
assert_eq!(purged, 1);
// The removal of "b" was the latest change, so its head stays until the next write.
assert_eq!(memory.versioned().tracked_ids(), 2);
# Ok(()) }
```

## Freshness

`freshness(id, &SourceCatalog)` compares a record's provenance with a caller-supplied current catalog and returns one of:

- `Current`
- `Stale { changed }`
- `MissingSource { missing, changed }`
- `Unverifiable` (a record without provenance is never current)

`freshness_report` returns the status for every record. `search_with_status` returns the ordinary lexical search hits, each with its freshness and `superseded_by` marker; ranking is unchanged.

Staleness is reported, never repaired. A matching version label is the caller's assertion, not proof that the source is authentic or true.

## Persistence and bounds

Pair a bounded export with the default import when saving a store for restart. Both operations then use the same 64 MiB byte budget:

```rust
use airust::memory::MemoryStore;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
# use airust::{KnowledgeEntry, versioning::{ChangeMetadata, ExpectedRevision}};
# let mut memory = MemoryStore::new();
# memory.remember(KnowledgeEntry::new("note", "A note."), vec![], vec![],
#     ExpectedRevision::Absent, ChangeMetadata::default(), 0)?;
let snapshot = memory.to_json_with_limit(MemoryStore::DEFAULT_SNAPSHOT_BYTES)?;
let restored = MemoryStore::from_json(&snapshot)?;
# assert_eq!(restored.versioned().index().get("note").unwrap().text, "A note.");
# Ok(()) }
```

The format 1 snapshot embeds the versioned snapshot plus provenance, claims, times, pins, supersession markers, the policy and the single-valued predicates. `to_json_with_limit(max_bytes)` (since 0.6.10) returns `MemoryError::Limit("snapshot bytes")` without output if the snapshot exceeds the limit. The embedded versioned snapshot is written under the same limit before building the outer snapshot. The serialized buffers are bounded by `max_bytes`, and the outer serializer borrows the record metadata.

A snapshot successfully written by `to_json_with_limit(max_bytes)` is never rejected because of the byte budget by `from_json_with_limit` or `from_json_with_limits` when called with the same `max_bytes`. Keep any custom `MemoryLimits` in the application and pass them again to `from_json_with_limits`. They are not written to the snapshot. Record and metadata validation still applies even when the byte budget is sufficient.

Import validates all of the following and rejects unknown fields:

- that records and metadata agree exactly;
- the provenance and claim limits;
- time order;
- statement labels;
- that no record supersedes itself.

Import does not change supersession markers; see [their lifetime](#lifetime-of-a-supersession-marker) for markers of earlier versions.

`MemoryLimits` bounds records (default 1,000,000), provenance items per record, claims per record and single-valued predicates. These bound the representation, not exact RAM use. All operations are synchronous.

`from_json` and `from_json_with_limit` validate against the default `MemoryLimits` and return a store with those limits. The default-limit import functions reject snapshots whose contents exceed the default record or per-record limits, including provenance and claims, or the default single-valued predicate limit. Configuring higher limits when building the store does not by itself cause rejection. A valid snapshot that exceeds the default limits remains readable through `from_json_with_limits(input, max_bytes, limits)` with sufficient limits and byte budget. The restored store keeps the supplied limits.

**Snapshot size against the default import limit.** `to_json` exports without a byte limit. The default `from_json` accepts at most 64 MiB. A store reaches that long before its default record limit of 1,000,000. Measured on 0.6.9 with records of about 50 characters of text, one source and four claims:

- **Per record:** about 660 bytes in the memory snapshot; 64 MiB were exceeded between 100,000 and 150,000 such records (by extrapolation at about 101,000).
- **Per removed ID that was not purged:** about 165 bytes. 400,000 written IDs held at 1,000 records by retention came to 63.4 MiB, just below the limit; with `purge_forgotten` after each retention pass the snapshot stayed at 0.8 MiB.
- **Nothing is lost:** with a sufficient limit every such snapshot loaded and serialized again byte for byte.

These figures belong to that record shape. Longer text, more claims or more provenance make records larger. Use the same save and restore budget sized for your data, and apply the [ID maintenance policy](#retention) to limit growth from deleted IDs. The measurement is in the [0.6.9 validation record](validation-0.6.9/README.md#snapshot-size-against-the-default-import-limits-documented).

## Scope

This is a record-level lifecycle, not a truth engine. The following remain application responsibilities:

- extracting claims from text;
- semantic contradiction detection;
- source synchronization, embedding refresh and database transactions.

Criteria, measurements and limits for this feature are in the [0.6.4 scope](validation-0.6.4/SCOPE.md).
