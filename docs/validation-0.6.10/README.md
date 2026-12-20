# AIRust 0.6.10 validation record

0.6.10 follows 0.6.9 (`9a2e2f9`). Its changes optimize and harden what exists, under the owner's decision authority of 2026-11-30: every change keeps the public API compatible, keeps the stored formats, and every claimed gain is measured against a control.

The changes are the project's own work: the lead developer and a second automated agent implemented them, and the lead developer read every change before it was taken over. This is not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## Snapshot output limits and the safe purge horizon (new, additive)

Commits `d4df6a4` and `4377b73`, taken over from `c1f151f` and `43bd0cd` of the second agent's branch. Decided under the owner's decision authority after the 0.6.9 finding that a memory store can save a snapshot it cannot load after a restart ([0.6.9 record](../validation-0.6.9/README.md#snapshot-size-against-the-default-import-limits-documented)).

### Change

- `VersionedIndex::to_json_with_limit(max_bytes)` and `MemoryStore::to_json_with_limit(max_bytes)` write a snapshot of at most `max_bytes` bytes, or fail without any output: `VersionError::OutputLimit` (new variant; the enum is non-exhaustive) and `MemoryError::Limit("snapshot bytes")`, also when the embedded versioned snapshot is already too large. Exactly `max_bytes` is allowed, because loading refuses only longer input.
- `DEFAULT_SNAPSHOT_BYTES` on both types names the existing load limits of `from_json` (16 MiB and 64 MiB); the values are unchanged.
- `VersionedIndex::safe_purge_horizon()` returns the revision before the oldest journal record, or the current revision for an empty journal, and `None` when nothing lies before the journal. Because the journal is one ring over all IDs, purging through it removes no history the journal still shows.
- `to_json`, `purge_deleted`, `purge_forgotten`, snapshot format 1, `MemoryLimits` and the `MemoryError` variants are unchanged. The bounded writer that `retrieval` already used moved, crate-private, to the input module; the retrieval error texts are unchanged.

### Tests and checks

- New tests: the limit at the exact length, one byte less and one byte more; a round trip under the same limit with `from_json_with_limits`; an oversized embedded snapshot; the horizon with `history_limit` 0, 1, 3 and 8, including a deletion at the start of the journal and the cases that return `None`; and a large test that admits 100,000 records of the benchmark shape under the 64 MiB default and refuses 150,000. The large test is marked `#[ignore]` because it takes about 30 s in a debug build; it runs in the stress area of the test plan, and passed in 5.7 s in a release build on `4377b73`'s source.
- Quick candidate run `20261130T153216Z-84804d57` on `43bd0cd` by the second agent: format, both Clippy sets, 270 default tests, 1,001 all-feature tests (2 ignored), contracts, controller, the concurrency suite and five short fuzz runs, all passed. Clippy with `-D warnings` passed for six feature combinations, among them `versioning` and `memory` alone.
- Deliberately wrong variants, each in its own checkout and build directory: `>=` instead of `>` in the bounded writer, partial output instead of none, the horizon one revision too far, and the inner limit error leaking as a `Version` error were each detected by named tests.
- **Not detected, by design of the test:** writing the embedded snapshot without the limit. The result is the same, because the outer snapshot contains the inner one and fails the same limit; only the peak memory while writing differs. That property rests on reading the code, not on a test.
- In the Miri interpreter the two new memory tests took 30.9 s and 8.7 s. `tests/versioning.rs` belongs to no Miri group.

## Memory store: claims kept in the conflict index (optimized, measured)

Commits `03ebb47` and `ba7a0c6`, taken over from `35f72b4` and `a694f5c` of the second agent's branch; `src/memory.rs` and `tests/memory.rs` are blob-identical to the measured commit `a694f5c`. Work item `MEMCOST1`: on this host `remember` with four claims missed the 0.6.4 cost criterion M5.2 (at most 20 µs p95) on a quiet host by up to 0.75 µs (20.75 µs with 0.6.6, [0.6.8 record](../validation-0.6.8/README.md)) and in the 0.6.9 series with 20.39 µs ([0.6.9 record](../validation-0.6.9/README.md#cost-of-the-change-on-the-existing-write-paths)). The owner's delegated decision was to optimize that path and keep the limit.

### Problem

A phase measurement of a lab copy of `9a2e2f9` (rule `80310ed3`, with a control arm and an instrumented copy) found the conflict search to be the largest part of the slow operations: 8.56 µs in the median of the operations at and above the pooled p95. For every earlier record that shared a subject or predicate, `conflicts_for` looked up that record's metadata in a map to read its claims and its supersession state.

### Change

- The claim index maps every subject and predicate to the IDs that claim it, and now keeps each record's claims with the ID as a shared, immutable slice, or `None` while the record is superseded. `conflicts_for` reads the claims of earlier records from the index and skips superseded records by their `None` entry. Only `supersede` switches the entry, and only when a record becomes marked or unmarked; loading from JSON restores the stored marker.
- The second commit keys the index by `Arc<str>`: a write allocates the ID once and shares it across all subject and predicate pairs of the record, and only when the record has claims.
- Conflicts, their kinds, their order and the snapshot bytes are unchanged. No public item changed (the 42 public signatures of the module are identical), and no dependency was added.

### Tests

- A module test compares `conflicts_for` with a reference derived from the stored metadata, as the old search computed it, after every step of random sequences under all three conflict policies. It passes on `4377b73` and on the change, each in its own build directory. A compile-time test keeps `MemoryStore` `Send` and `Sync`.
- Six deliberately wrong variants, each built separately, fail the reference test; the unchanged control passes.
- Quick candidate run `20261130T171604Z-00bea835` on `a694f5c` by the second agent, and Clippy with `-D warnings` for the feature sets of the test plan, passed. The quick run on the taken-over commits is listed under [Checks](#checks).
- The code contains no `unsafe`. The new reference test is a module test and is not added to the Miri groups; the existing `memory` group covers the integration tests of the module.

### Measurement

The rule was frozen at 17:31:15 UTC, before any timed sample of the candidate, and confirmed by the lead developer's review thread: [rule](evidence-2026-11-30/memory-cost-h1b/MESSREGEL.md) (German, as frozen; SHA-256 of the checksum list `bac2418d…`), [checksums](evidence-2026-11-30/memory-cost-h1b/frozen.sha256).

- Arms: A = `4377b73` (this branch before the change), A2 = a byte-identical copy of A's program, B = `a694f5c`. Sources from `git archive`, built separately, release with thin LTO and one codegen unit.
- Program: a lab copy of `examples/memory_benchmark.rs` with two added modes, 100,000 operations per process. `memory4` is the benchmark's four-claim mode (50,000 subjects, policy `Report`); `memory4s` uses `SupersedeOlder`; `memory4u` gives every record its own subjects, so no record has an earlier one on the same pair.
- Before freezing, an untimed oracle mode showed A and B equal in seven checksums for every memory mode: snapshot and supersession list after building, every `remember` outcome, the freshness report, the retention reports, snapshot and supersession list after retention. Every timed process compared its final checksums with A's oracle.
- Five rounds; per round the five modes in rotated order, and per mode the three arms directly one after another, also rotated. 75 processes, one at a time, 18:42:47 to 18:45:58 Berlin time, on 2026-11-30. All 75 completed with their 100,000 operations and matched the oracle. No test-control lock existed; the 1-minute load before each process was 0.49 to 1.10.

| Cell | A | A2/A | B/A | B |
| --- | ---: | ---: | ---: | ---: |
| `remember` p95, four claims (`memory4`) | 20.86 µs | 0.981 | **0.792** | **16.52 µs** |
| `remember` p50, four claims (`memory4`) | 13.84 µs | 0.973 | 0.830 | 11.49 µs |
| `remember` p95, `SupersedeOlder` (`memory4s`) | 16.88 µs | 1.024 | 0.876 | 14.78 µs |
| `remember` p95, own subjects (`memory4u`) | 14.54 µs | 0.999 | 0.994 | 14.45 µs |
| `remember` p50, own subjects (`memory4u`) | 10.01 µs | 1.000 | 1.015 | 10.16 µs |
| `remember` p95, no claims (`memory0`) | 9.03 µs | 1.021 | 1.002 | 9.05 µs |
| `upsert` p95 (`versioned`) | 7.67 µs | 0.990 | 0.971 | 7.45 µs |
| Retention pass p95 (`memory4`) | 22.20 ms | 0.995 | 0.813 | 18.05 ms |
| Freshness pass p50 (`memory4`) | 41.74 ms | 0.994 | 1.064 | 44.43 ms |
| Freshness pass p95 (`memory4`) | 45.95 ms | 0.997 | 1.049 | 48.23 ms |
| RSS growth after building (`memory4u`) | 701.7 MiB | 1.000 | 1.039 | 729.3 MiB |
| RSS growth after building (`memory4`) | 369.2 MiB | 1.000 | 0.986 | 364.1 MiB |

Pooled percentiles over all 500,000 operations of an arm, or over the 100 passes of five processes; RSS as the median of five processes. The complete set of cells and quotients is in [summary.json](evidence-2026-11-30/memory-cost-h1b/summary.json).

- Process p95 of `memory4` per round, A: 21.02, 20.84, 20.72, 20.81, 20.85 µs; B: 16.66, 15.75, 16.67, 16.91, 16.55 µs. B is faster in every round; its slowest process is faster than the fastest process of A and A2 (19.84 µs).
- Control: A2/A lies between 0.972 and 1.024 in every controlled cell, inside the frozen band of 1/1.10 to 1.10.
- Costs, each within the frozen limit of 1.10: the largest are the freshness pass in `memory4` (p50 ×1.064, p95 ×1.049) and `remember` p50 in `memory4u` (×1.015). The freshness pass in `memory4s` became faster (×0.974). Memory, within the frozen limit of 1.05: about 289 bytes more per record (×1.039) in `memory4u`, where every claim pair is new; that is close to the 264 bytes estimated from the node layout before the run, and the cause was not measured separately. The other modes need slightly less.
- Product criteria with B: M5.1 1.215 (at most 1.25), M5.3 1.176 (at most 1.5), freshness and retention passes p95 at most 48.2 ms and 18.1 ms in `memory0` and `memory4` (at most 1,000 ms).
- **Decision under the frozen rule: accepted, and M5.2 met** (pooled p95 16.52 µs, at most 18 µs as the rule's margin below the 20 µs limit). `MEMCOST1` is closed. The evaluation of the frozen script was recomputed from the raw samples by the lead developer ([script](evidence-2026-11-30/memory-cost-h1b/lead-recompute.py.txt), [result](evidence-2026-11-30/memory-cost-h1b/lead-recompute.json)) and separately by the review thread; both match.
- **Limits.** Measured on this Linux host only; the earlier macOS arm64 result is not repeated. Replacing records and loading snapshots, which rebuild the index entries, were not timed. The 75 raw sample files (65 MB) are in [raw/](evidence-2026-11-30/memory-cost-h1b/raw/) and check with `sha256sum -c ../raw-runs.sha256` run inside that folder against [raw-runs.sha256](evidence-2026-11-30/memory-cost-h1b/raw-runs.sha256) (added in 0.6.25). The scripts carry a `.txt` suffix here; their content is the frozen one.

## Process pool: an idle worker that exited is replaced (corrected)

Commit `7b99683`.

### Problem

`ProcessPool` returned a healthy worker to an idle list after a lease and handed it out again without checking it. A worker process that ended while it waited in the pool, for example because it was killed or crashed, was handed to the next caller, whose first request then failed with a connection error. The pool only retired the worker after that failure, so one caller per dead worker paid for it.

### Change

- Before an idle worker is handed out, the pool asks the operating system whether its process has exited (`Child::try_wait`, which does not block).
- An exited worker is retired: its slot is freed, it is reaped and its private model snapshot removed outside the pool lock, and waiting callers are woken. The caller then gets the next healthy idle worker or a new one within `max_workers`.
- Healthy idle workers are handed out as before.
- No public item changed. A worker that hangs without exiting is still only detected by the request timeout.
- A worker that is still exiting counts as alive, because the operating system does not report it as exited yet. The lease taken in that window fails on its first request and retires the worker, as before.

### Tests

- `an_idle_worker_that_exited_is_replaced_before_it_is_handed_out`: one worker, killed while idle; the next lease gets a new process that scores, the old one is reaped, the slot count stays at one, the snapshot directory holds exactly one copy, and the limit still rejects a second lease.
- `a_healthy_idle_worker_is_preferred_and_exited_ones_free_their_slots`: three idle workers, two of them killed; the next lease gets the healthy one, both exited ones are reaped and their slots and snapshots freed, and two further leases start new processes up to the limit.
- Both tests fail on 0.6.9: the first lease after the kill receives the dead worker. Both pass on the change, together with the 16 earlier tests of the process worker.
- Four deliberately wrong variants are detected: no check, the slot of an exited worker kept, only the first exited worker retired, retired workers not reaped. A fifth candidate variant did not compile and is not counted.
- The tests start real processes, so they are outside the Miri scope, like the other process-worker tests.

### With the real model worker

A consumer built against the change with Rust 1.92.0 ran a pool of one real worker (pinned model and ONNX Runtime) through four cycles: score 80 results, return the worker, kill it with `SIGKILL`, wait until its process has fully ended, take a new lease. Each time the pool handed out a new process, the 80 scores were bit-identical to the first worker's, there was exactly one private snapshot, and the snapshot parent was empty after the pool was dropped.

A first run of that consumer asked for the next lease as soon as the killed worker showed as a zombie, and got the dying worker back: its main thread had ended, but other threads were still exiting (`ps` state `Zl`), so the operating system did not yet report the child as exited. Waiting until the process had fully ended took 119.6 ms to 124.1 ms in the four cycles. This is the window described above, not a failure of the check.

### Cost

Not timed. The added work is one non-blocking `waitpid` call for each idle worker handed out, under the pool lock, against a model request that takes milliseconds.

## Process worker: no signal to a child that was collected elsewhere (corrected)

Found by the lead developer's second review thread while reading the pool correction. When the operating system can no longer report a worker's status, typically because the host application collected it (for example with `SIGCHLD` ignored, or a `waitpid(-1)` of its own), `Transport::drop` and `Transport::abort` still sent `SIGKILL` to the worker's process ID, which may already belong to another process. The pool correction above makes this path more frequent, because such a worker is now retired and dropped.

- Both paths now signal and wait only while `try_wait` reports the child as running. A child whose status cannot be read is treated as gone.
- A new test runs in its own process with `SIGCHLD` ignored (started through `env --ignore-signal=CHLD`; an ignored signal survives `exec`. The inner test first checks the ignored-signal mask in `/proc/self/status` and fails if `SIGCHLD` is not ignored, so it cannot pass without testing anything. That check paid off at once: a first version used `/bin/sh` with `trap '' CHLD`, which dash does not turn into an ignored signal, and the inner test failed on its precondition). The kernel then collects exited children and `try_wait` reports an error, and the pool must replace an idle worker that was killed and collected this way. Linux only, like the other process-worker tests that read `/proc`. It fails with the variant that counts an unreadable status as alive: the pool then hands out the dead worker.
- What no test shows: that no foreign process is signalled. That would need a reused process ID, which a test cannot arrange without unsafe code. This property rests on reading the code.
- **Narrowed, not excluded.** Between `try_wait` reporting the child as running and the signal there is a short window. If the host application ignores `SIGCHLD`, the child can exit in that window, be collected at once and its process ID be reused. Closing that window would need a process file descriptor (`pidfd`), which the standard library does not offer in a stable form; no `libc` dependency is added for it.

## Pilot profile: an isolated reranker recovers from a dead worker (corrected)

`examples/reference_profiles`, used by the reference pilot. With `"isolated": true` the profile held one `ProcessReranker` for its whole lifetime. After that worker died, every later query failed with a rerank error, or fell back to lexical search under `lexical_fallback`, until the server was restarted.

- The profile now holds the worker in a `ProcessPool` of one and takes a lease for each scoring request, so a dead worker is retired and the next request starts a new one. The first worker still starts when the profile loads, so asset errors still appear at startup, and the scorer checks that a replacement reports the same recipe.
- **Checked with the real model**, release build, pinned model and ONNX Runtime, through the MCP server of the pilot with a local stand-in for the embedding service (the one the pilot tests use): first query, kill the worker, wait until it has fully ended (115 ms to 118 ms), query again, query once more.

| Pilot build | Query after the kill | Next query |
| --- | --- | --- |
| Before the change (`ef610db`) | error after 2.5 ms: worker connection closed | error after 1.7 ms: worker is stopped, and so on until restart |
| With the change | 3 hits, same IDs as the first query, 2,196 ms (starts the replacement) | 3 hits, 17.7 ms |

- **Limit: the recovering request pays for the worker start.** In a debug build the replacement start took longer than the MCP time budget of 10 s, so that request returned `deadline_exceeded` and the next one, which got the then-started worker, succeeded after 2.8 s. Starting a worker copies and hashes the 470,883,696-byte model twice (see the start-cost item in the work program).
- The change is in example code, not in the library API.

## Worker start cost (measured, no change)

Work item `OPT04`, start cost. Every new worker streams the 470,883,696-byte model into its own private snapshot, and every block passes through SHA-256 twice: once for the asset checksum and once for the recipe fingerprint. The question was whether the second pass is worth running in parallel with the first. The fingerprint itself stays, because the recipe identity depends on it.

- Rule frozen at 17:20:53 UTC, before the first timed sample: [rule](evidence-2026-11-30/worker-start-cost/RULE.md), [checksums](evidence-2026-11-30/worker-start-cost/frozen.sha256). The threshold of 0.25 was written in the [plan](evidence-2026-11-30/worker-start-cost/PLAN.md) (German) at 16:45, before a smoke run whose values are not used.
- Program: [probe](evidence-2026-11-30/worker-start-cost/probe-main.rs.txt), built from `git archive 77b0746` with Rust 1.92.0, release, thin LTO, one codegen unit. One mode per process: `copy` (`std::fs::copy` of the model into the snapshot parent), `hash1` and `hash2` (one or two SHA-256 states over the same 1 MiB reads, sha2 0.10.9), `memory` (`FastEmbedReranker` from memory, which also reads and hashes the model twice), `snapshot` (`FastEmbedReranker` from a private snapshot) and `worker` (`ProcessReranker` until it is ready).
- One untimed worker start, then 15 rounds of the six modes with the start position rotating; 90 processes, one at a time, finished between 18:46:44 and 18:49:52 Berlin time on 2026-11-30, warm page cache. Every process left the snapshot parent empty. The 1-minute load before a process was 0.64 to 2.51.

| Mode | Median | Maximum |
| --- | ---: | ---: |
| `copy` (`std::fs::copy`) | 4,683 ms | 5,995 ms |
| `hash1` | 245 ms | 259 ms |
| `hash2` | 453 ms | 477 ms |
| `memory` | 2,062 ms | 2,119 ms |
| `snapshot` | 2,086 ms | 2,208 ms |
| `worker` | 2,131 ms | 2,167 ms |

- **Decision under the frozen rule: no candidate.** The second hash pass is (453 − 245) / 2,131 = 0.097 of a worker start, below the threshold of 0.25. Parallel hashing is closed; the start cost is recorded as measured ([summary](evidence-2026-11-30/worker-start-cost/summary.json), [samples](evidence-2026-11-30/worker-start-cost/runs.jsonl)).
- **Reading beyond the decision, descriptive only.** Loading from a private snapshot took 23 ms more in the median than loading from memory, which reads and hashes the same bytes; writing the copy adds little. Reading and both hash passes take about 0.45 s; most of the remaining 1.6 s or so is native session setup, which a snapshot shared by the workers of a pool would not remove. Sharing one verified snapshot would also change the worker protocol and the copy-then-load safety argument, so it is not pursued now. `std::fs::copy` took longer than a whole worker start; the library does not use it (it writes the copy from the same 1 MiB reads it hashes), so that mode is not a part of the worker start and did not enter the decision.
- **Foreign load.** From 18:47:07 to 18:47:10 the review thread hashed 28 files and read 75 raw files for about 3 s on one core. That overlapped the `memory`, `snapshot` and `worker` processes of round 2; the `worker` process there is the series maximum (2,167 ms). No hash process was affected. Under the rule the series is not repeated; a slower worker start would only lower the share.

## Checks

- Quick candidate run `20261130T170428Z-d2143415` on `77b0746`, before the release commit: format, both Clippy sets, 270 default tests, 1,004 all-feature tests (3 ignored: the inner half of the collected-elsewhere test, the large memory test and one earlier test), contracts, controller, the concurrency suite and short fuzz runs of the lexical, knowledge and memory targets, all passed.
- Quick candidate run `20261130T175343Z-7ab8f63f` on `ba7a0c6`, after the conflict index change was taken over: format, both Clippy sets, 270 default tests, 1,006 all-feature tests (3 ignored, as above), contracts, controller and, triggered by the change of `src/memory.rs`, a short fuzz run of the memory target (no crash found within its budget, which is not a correctness proof), all passed. The PDF backend result was reused from run `20261130T080729Z-c1bad52f` with identical inputs. The Miri group `memory` is due after this change and runs with the release checks.

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md).
