# AIRust 0.6.10 validation record

0.6.10 follows 0.6.9 (`9a2e2f9`). Its changes optimize and harden what exists, under the owner's decision authority of 2026-11-30: every change keeps the public API compatible, keeps the stored formats, and every claimed gain is measured against a control.

The changes are the project's own work: the lead developer and a second automated agent implemented them, and the lead developer read every change before it was taken over. This is not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## Snapshot output limits and the safe purge horizon (new, additive)

Commits `d4df6a4` and `4377b73`, taken over from `c1f151f` and `43bd0cd` of the second agent's branch. Decided under the owner's decision authority after the 0.6.9 finding that a memory store can save a snapshot it cannot load after a restart ([0.6.9 record](../validation-0.6.9/README.md#snapshot-size-against-the-default-import-limits)).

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

## Checks

- Quick candidate run `20261130T170428Z-d2143415` on `77b0746`, before the release commit: format, both Clippy sets, 270 default tests, 1,004 all-feature tests (3 ignored: the inner half of the collected-elsewhere test, the large memory test and one earlier test), contracts, controller, the concurrency suite and short fuzz runs of the lexical, knowledge and memory targets, all passed.

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md).
