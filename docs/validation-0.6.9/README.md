# AIRust 0.6.9 validation record

0.6.9 follows 0.6.8 (`fbd9ff3`) with decisions the project owner delegated to the lead developer on 2026-11-30: a bound on the IDs a versioned index and a memory store track, a correction and a persistence change in the optional web terminal, and a smaller crate. Optimization candidates that were measured in the same days and not accepted are not part of this release; their records are in [measurements/optimization-2026-11-30](../measurements/optimization-2026-11-30/README.md).

The bound on tracked IDs was designed and implemented by the lead developer. The web changes were implemented by a second automated agent on separate branches and read by the lead developer before they were taken over. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During the timed series nothing else was started on the host; the load before each process is recorded with the samples.

## Bound on tracked IDs (new, opt-in)

Rule, measuring program, summaries and the scenario output: [evidence-2026-11-30/tracked-id-bound](evidence-2026-11-30/tracked-id-bound/). The raw per-process files stay local; their checksum is in that directory.

### Problem

A `VersionedIndex` keeps a head for every ID it has ever seen, deleted ones included, and a `MemoryStore` is built on it. A store that keeps receiving new IDs while retention holds the number of records constant therefore grew without bound in tracked IDs, in memory and in snapshot size. The analysis report of 2026-11-29 named this; how large the growth is had not been measured.

### Change

Commit `778bce2`. Two additive controls, both opt-in. Without them the behaviour is as before, and the snapshot formats are unchanged.

- **`VersionedIndex::purge_deleted(through)`** and **`MemoryStore::purge_forgotten(through)`** remove the head and the retained history of every ID whose deletion has a revision of at most `through`.
  - A purged ID is unknown again: `ExpectedRevision::Absent` creates it with a new, higher revision, and a stale `Exact` revision still fails with a conflict, because the sequence never rewinds.
  - Given up for a purged ID: the tombstone's protection against a writer that never saw the ID and creates it again.
  - The head of the latest change is always kept. The format 1 validation requires the highest head to equal the sequence, so a purged index still writes a snapshot that this and earlier releases read.
- **`with_tracked_id_limit(n)`** on both types rejects a new ID beyond `n` tracked IDs with `VersionError::TrackedIdLimit`, reported as `MemoryError::Limit("tracked IDs")` by the memory store, and changes nothing. IDs that are already tracked can still be written. The limit is a runtime policy and is not stored in a snapshot.
- **Not automatic.** Retention and `forget` do not purge by themselves, because a deletion head and its `retention` record are documented behaviour that callers may rely on.

### Scenario: 200,000 IDs held at 1,000 records

A program outside the repository writes 200 rounds of 1,000 new IDs and applies retention to 1,000 records after each round, once without and once with a purge after every retention pass. Counts and bytes are deterministic; the durations come from one process each and are informative.

| | Without purge | With purge |
| --- | --- | --- |
| Records at the end | 1,000 | 1,000 |
| Tracked IDs | 200,000 | 1,001 |
| Snapshot | 33,181,849 bytes | 332,905 bytes |
| Resident memory of the process | 59,280 KiB | 6,776 KiB |
| Export / import of the snapshot | 113.1 ms / 256.7 ms | 0.8 ms / 3.4 ms |
| Purge call (1,000 IDs each, 200 calls) | | median 90.6 µs, largest 101.1 µs |

- A deleted ID costs about 165 bytes in the snapshot and about 270 bytes of resident memory for these short IDs without change metadata.
- At that rate the default import limit of 64 MiB of `MemoryStore::from_json` is reached at roughly 400,000 deleted IDs; this figure is extrapolated, not measured.
- With a purge after every retention pass the store holds the records plus the one head of the latest change.

### Cost of the change on the existing write paths

Rule frozen at 2026-11-30T04:44:53Z, first sample at 04:48:00Z. Baseline `9fede70` (library source identical to 0.6.8), a byte-identical copy of the baseline program as control, candidate `778bce2`. The 0.6.6 memory cost design (100,000 records per process, three modes) with nine rounds instead of five and a control arm; 81 processes, one at a time. Deciding figures: the pooled nearest-rank p95 of the earlier records and the median over the nine processes of the process p95, for the three write modes, the retention pass and the freshness pass.

| | Baseline | Control | Candidate | Candidate / baseline |
| --- | --- | --- | --- | --- |
| `upsert` p95, plain versioned index | 7.65 µs | 7.53 µs | 7.55 µs | 0.987 |
| `remember` p95 without claims | 9.21 µs | 8.98 µs | 8.93 µs | 0.970 |
| `remember` p95 with four claims | 20.45 µs | 20.62 µs | 20.39 µs | 0.997 |
| Retention pass p95 | 21.69 ms | 21.62 ms | 21.73 ms | 1.002 |
| Freshness pass p95 | 43.56 ms | 43.40 ms | 42.40 ms | 0.973 |

- **Control.** Valid: control over baseline between 0.973 and 1.013 for all ten figures.
- **Cost rule held.** Candidate over baseline between 0.968 and 1.002 for all ten figures, against a limit of 1.10. No cost of the change is measurable.
- **Criterion M5.2** (`remember` with four claims at most 20 µs p95) stays missed on this host by all three arms, as recorded with 0.6.8. It is the subject of a separate item and was not changed here.
- **Conditions.** The 1-minute load average fell from 1.96 to 1.12 during the series. It was the tail of a test run of the second agent that ended 21 seconds before the first sample; nothing ran beside the series.

### Tests

- **Limit.** A new ID beyond the limit is rejected and every observable state stays the same; a stale `Exact` expectation for an unknown ID is still reported as a conflict; live and deleted tracked IDs can still be written; the limit is absent after a snapshot round trip.
- **Purge.** The bound `through` is respected; the latest change is kept when it is a deletion; history of a purged ID is gone; the written snapshot has format 1 with its highest head equal to the sequence and survives a round trip; on the original and on the restored index a stale `Exact` conflicts, `restore` reports the revision as unavailable, `delete` reports an unknown entry, and `Absent` creates the ID with a later revision.
- **Memory store.** 200,000 IDs in 200 rounds with retention and purge stay at 1,000 records and at most 1,001 tracked IDs, the snapshot stops growing, and the checks above hold before and after export. A second test covers the limit error, the recovery through a purge and the limit after a restore.
- **Fuzz model.** The memory campaign now sets a limit for inputs whose first byte is at least 192, purges after some steps, and checks the counts after every step.
- **Deliberately wrong variants.** Each of five variants is detected by the tests of `tests/versioning.rs`; the diffs are in the evidence directory.

| Variant | Detected by |
| --- | --- |
| The head of the latest change is purged as well | purge test, rolling-store test, fuzz campaign |
| The limit also rejects IDs that are already tracked | both limit tests |
| The history of a purged ID is kept | purge test, fuzz campaign |
| The bound `through` is ignored | purge test |
| The limit is off by one | both limit tests |

- **Cost of the tests.** The rolling-store test takes 5.4 s natively in the test profile; the other three new tests take less than 10 ms together. In the Miri interpreter the rolling-store test runs a reduced size and took 48.6 s, the limit test 5.5 s; the group `memory` needed 662 s of its limit of 1,800 s before.

## Snapshot size against the default import limits (documented)

Evidence: [evidence-2026-11-30/snapshot-size](evidence-2026-11-30/snapshot-size/). Prompted by the owner's request of 2026-11-30 to examine the memory store under growing data and frequent changes. A program outside the repository, built against the 0.6.9 source `f985075` by the second automated agent, measured snapshot sizes and load results only; no timing. The lead developer recomputed the figures from the raw lines.

Records were built like those of `examples/memory_benchmark.rs` (about 50 characters of text, one source, four claims, two of them on single-valued predicates). Three workloads: only new records; rounds of 1,000 new IDs with retention to 1,000 records and no purge; the same with a purge after each round.

| Workload | IDs written | Records | Tracked IDs | Memory snapshot | Versioned snapshot | `MemoryStore::from_json` (64 MiB) | `VersionedIndex::from_json` (16 MiB) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| New records | 75,000 | 75,000 | 75,000 | 47.2 MiB | 14.7 MiB | accepted | accepted |
| New records | 100,000 | 100,000 | 100,000 | 63.0 MiB | 19.6 MiB | accepted | rejected |
| New records | 150,000 | 150,000 | 150,000 | 94.7 MiB | 29.6 MiB | rejected | rejected |
| Retention, no purge | 400,000 | 1,000 | 400,000 | 63.4 MiB | 53.8 MiB | accepted (just) | rejected |
| Retention with purge | 400,000 | 1,000 | 2,000 | 0.79 MiB | 0.33 MiB | accepted | accepted |

- **Finding.** The default import limits are reached long before the default record limit of 1,000,000: the memory snapshot at about 101,000 records of this shape, the versioned snapshot alone at about 81,000. `to_json` writes such snapshots without a check, so an application that only uses the default functions can save a store that it cannot load after a restart.
- **No data loss.** With `from_json_with_limit` and a sufficient limit every snapshot loaded, and serializing it again gave the same bytes, record and ID counts.
- **Per unit:** about 660 bytes per record and 165 bytes per removed, unpurged ID in the memory snapshot; about 206 and 140 bytes in the versioned snapshot.
- **Not changed in 0.6.9.** The behaviour existed before and is documented now in [memory](../MEMORY.md#persistence-and-bounds) and [versioning](../VERSIONING.md#bounding-tracked-ids). A size check on writing or a byte limit in `MemoryLimits` would be API additions and are open (`MEMLOAD1` in the work program); raising the default limits would weaken the bounded-input rule.
- **Difference to the scenario above.** This program purged up to the revision before each retention pass and kept 2,000 tracked IDs; the scenario above purged up to the revision after it and kept 1,001.

## Web terminal: approved bot data and trained agents after a failed mark (corrected)

Commit `2f0b0f6`, taken over from `92dabcd`. The route that adds approved bot data to the knowledge base added an item before it marked the item as added. When the mark failed, the route returned an error without retraining: the item stayed in the knowledge base without a mark, the agents answered from the old state, and the next call added the item a second time.

Now an item is marked first and added afterwards, and the agents are retrained on what was accepted before the error is returned. A test fails the third of four marks with a SQLite trigger on a second connection and checks that the item is absent, that every item is in the knowledge base exactly when it is marked, and that all four agents answer as after a fresh training. On the previous code the test fails on both points; the second agent recorded that run with its own build directory.

## Web terminal: knowledge that survives a restart (changed)

Commit `8b7f665`, taken over from `eba8ef7`, read by the lead developer before it was taken over. No timed measurement: the insertion path is the one `POST /api/training/data` already had.

### Problem

`POST /api/knowledge` and the route that adds approved bot data changed only the knowledge base in memory. The database rebuild at server start and after `DELETE /api/training/data/:id` loads the embedded examples and the `training_data` table only, so those entries disappeared, and approved bot rows stayed marked as added and were never added again. The rebuild also read the newest rows first, so the answer to a duplicate question changed after a restart.

### Change

- Both routes store the example in `training_data` before they change the knowledge base. Approved bot data is stored in one `IMMEDIATE` transaction per row that claims an unmarked row, inserts it with its origin (`approved_data_id`, `source_url`) as metadata and commits; the example kept in memory is exactly the stored one. A failure keeps what was stored before it and retrains on it.
- The rebuild reads in insertion order; the training-data list keeps its newest-first order. Deleting a row and reading the remaining rows is one transaction.
- On the first start of this version, rows an earlier version marked as added are reset once, recorded by the setting `internal.bot_marks_repaired` in the same initialization transaction. A new database gets the setting in its first write, and a later start writes nothing.
- No new column, no new public item, no new dependency.

### Tests and checks

- Six tests: a sequence of all four writing routes with a duplicate question, a deletion and a restart, checked after every step against a rebuild and a fresh training of all four agents (answers, confidence bits, metadata); a failed knowledge write that changes nothing; a failed reload after a deletion that keeps the row and the knowledge; a failed mark and a failed store of approved data; the one-time repair across a second start.
- On `92dabcd` five of the six fail with the expected difference, each checkout with its own build directory; on the change all six pass. Seven deliberately wrong variants were detected. The web database test `a_new_database_is_initialized_in_one_write_transaction` of 0.6.6 passes unchanged.
- SQLite runs native C code, so these tests are outside the Miri scope.

### Limits

- `POST /api/knowledge` now waits for a synchronous disk write; on the host's disk that took about 120 ms in an earlier series (not measured for this change).
- Adding approved bot data commits once per row while it holds the state's write lock, as before; the number of open rows is not bounded.
- Deleting a knowledge entry by index and loading a knowledge file still change the session only.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md). Run identities and counts are in the release manifest on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.9).
