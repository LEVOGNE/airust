# AIRust 0.6.11 validation record (in preparation)

0.6.11 follows 0.6.10 (`1cd5ac6`). Its changes harden what exists, under the owner's decision authority of 2026-11-30; the public API and the stored formats stay compatible.

The changes are the project's own work: the lead developer and a second automated agent implemented them, and the lead developer read every change before it was taken over. This is not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## Process pool: a locally rejected request keeps its worker (corrected)

Commit `1a953ab`. Found in the review observations (`OBS1`).

- **Problem.** A lease decided by the kind of error whether to retire its worker. `ProcessReranker::score` rejects a whitespace-only document before sending anything, with `RerankError::Output("empty document passed to local scorer")`, and the pool counted every output error as a worker failure. A caller that passed such a document directly to `score` therefore retired a healthy worker, and the next caller paid a new worker start (2.1 s in the median on this host, [measured for 0.6.10](../validation-0.6.10/README.md#worker-start-cost-measured-no-change)) and a new private model snapshot of 470,883,696 bytes. `rerank` rejects empty candidates earlier and was not affected.
- **Change.** A lease now asks whether its worker's transport has stopped. Every failure after a request was sent stops the transport (timeout, broken pipe, malformed, mismatched or non-finite reply, worker error); no local rejection does. Error kinds and messages are unchanged, and no public item changed.
- **Tests.** A new test keeps the same worker process through a whitespace-only document, an empty query and a document over the byte bound, and then scores with it; it fails on 0.6.10 because the next lease gets a new process. The existing failed-lease test now also checks that the dead worker's snapshot is removed as soon as the lease is dropped. Three deliberately wrong variants, each in its own checkout, are detected: the old error-kind rule, a transport that never reports stopped, and one that always does. The second was found only after the snapshot check was added: since 0.6.10 the pool also replaces a dead idle worker at the next acquire, so without that check a pool that never retired a failed worker passed every earlier test, while keeping the dead worker's snapshot on disk until the next caller came.
- Not timed: the change removes a worker start from a path that should never have had one.

## Web terminal: the database browser lists every user table (corrected)

Commit `2e6350a`, from the same review observations. The table listing excluded names `LIKE 'sqlite_%'`; in SQL `LIKE` the underscore matches any single character, so user tables such as `sqlite1` and `sqlitex` were hidden. The query now escapes the underscore and hides only SQLite's internal tables, whose names start with `sqlite_`. A module test creates `notes` with `AUTOINCREMENT` (which creates `sqlite_sequence`), `sqlite1` and `sqlitex`, and expects the three user tables; with the old pattern it receives only `notes`.

## Web binary size and idle memory on Linux (measured)

Work item `SIZE1`. The README stated size and idle memory of the web server for macOS arm64 only; one Linux observation on 0.6.5 had been taken under foreign load.

- [Rule](evidence-2026-12-02/size-linux/RULE.md), frozen before the first value: build `airust` with `--features web` from `git archive` of the commit in [identity.txt](evidence-2026-12-02/size-linux/identity.txt) in release mode, strip a copy, then start it five times, one at a time, in a new empty directory on port 21600; load `/` once, wait 30 s and read `VmRSS` from `/proc`.
- **Version 2 of the rule.** The first version's script created the server's runtime directory with default permissions; the server requires 0700 and refused to start, so no process answered and no value was recorded. Version 2 changes only that and keeps each process's standard error. Both versions and their checksums are kept ([version 1](evidence-2026-12-02/size-linux/version-1/)).
- **Result**, five of five processes valid, 2026-12-02 between 00:26 and 00:29 Berlin time, `rustc 1.100.1`:

| Figure | Value |
| --- | ---: |
| Stripped binary | 16,250,344 bytes (about 16 MB) |
| Resident memory 30 s after the first page load, median | 14,068 KiB (about 14 MB) |
| Range over five processes | 13,988 to 14,356 KiB |
| First answer after start | 0.21 to 2.07 s |

- The 1-minute load before a process was 2.34 to 19.21, from other agents' test runs; resident memory is not a time measurement, and the five values stay within 2.6 % of each other. The README now gives these Linux figures next to the macOS arm64 ones ([runs](evidence-2026-12-02/size-linux/runs.json), [summary](evidence-2026-12-02/size-linux/summary.json)).
- **Limits.** A fresh, empty database; memory grows with the knowledge base, sessions and trained agents. The figures belong to this commit and are measured again when the web code changes.

## Start guides (corrected)

An executable check of README, STARTUP and the quickstart against the published 0.6.10 crate (`DOC1`, analysis agent, every code block run verbatim in an empty directory) found four places that failed as written; commit `9576878` corrected them, and a second run passed 48 of 48 steps with Rust 1.89.0 and 1.100.1. This is the project's own check, not independent onboarding (`DX1`).

## Checks

Listed here as they run on the release candidate.

- Quick candidate run `20261201T232648Z-8e8b2dfd` on `96b0438`: format, both Clippy sets, 270 default tests, 1,008 all-feature tests (3 ignored), the short concurrency suite triggered by the process-worker change; contracts, controller and the PDF backend reused with identical inputs. All passed. A first run on the same changes failed its format check (one long line in the new test) and passed everything else; the commits were rebuilt with the formatted file.
- Nightly run `20261201T233403Z-da2a0f8a` on `96b0438`: eleven Miri groups including `model-worker` (6 tests) passed; `core`, `index` and `memory` did not fit the budget and stay due.
