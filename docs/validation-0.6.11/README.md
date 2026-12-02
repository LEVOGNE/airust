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

## Web terminal: unknown paths answer only GET and HEAD (corrected)

From the same review observations. The router's fallback served the interface page for every method, so a POST, PUT or DELETE to a path without a route received the page with status 200. The fallback now answers only GET and HEAD and returns 405 for other methods; the public `StaticAsset::serve` is unchanged. The first router-level test starts the router on an ephemeral loopback port and checks GET and HEAD of an interface path, a static file, the 404 for an unknown `/api/` path and 405 for POST, PUT and DELETE; on 0.6.10 it receives 200 for the POST.

## Snapshots keep float values exactly (corrected)

Commit `7221c16`, work item `FLOAT1`, from the review observation that serde_json's `float_roundtrip` was enabled only by the `learned-ranking` feature.

- **Problem.** Without `float_roundtrip`, serde_json parses floats with a fast approximation that can be one unit in the last place off. A consumer of 0.6.10 from crates.io built `Engine` and `MemoryStore` snapshots with the metadata values `1.0 / 11.0`, `14.0.sqrt()` and `0.009099999999999999`; after `from_json` they read `0.09090909090909093`, `3.7416573867739418` and `0.0091`, and serializing the loaded store gave different bytes ([run](evidence-2026-12-02/float-roundtrip/consumer-0.6.10-run.txt)). In a probe of one million values per distribution, a JSON round trip changed 10.6 % of uniform values in [0, 1), 10.4 % in [0, 1000), 5.8 % of fractions `n / 7` and 23.9 % of sigmoid outputs, and none with the feature ([probe](evidence-2026-12-02/float-roundtrip/probe-main.rs.txt), [output](evidence-2026-12-02/float-roundtrip/probe-run.txt)).
- **Why no test saw it.** The dev-dependency `jsonschema` enables `float_roundtrip`, and Cargo unifies features, so every test build of the repository parsed exactly while normal builds of the library did not. Round-trip tests written for this change passed on the unchanged code for that reason.
- **Change.** `serde_json` is declared with `float_roundtrip`; the `learned-ranking` feature no longer requests it separately. `scripts/check_mcp_dependencies.py`, which inspects the normal dependency graph without dev-dependencies, now requires the feature; with the previous manifest it fails. Round-trip tests for `Engine`, `VersionedIndex` and `MemoryStore` record the expected behaviour. A consumer built against the change keeps all three values and reloads both snapshots byte-identically ([run](evidence-2026-12-02/float-roundtrip/consumer-fixed-run.txt)).
- **Effect on applications.** Formats and stored bytes are unchanged. Snapshots written by earlier versions contain the shortest decimal form of the original value, so loading them with 0.6.11 returns the value that was written. Because Cargo unifies features, an application that depends on AIRust also gets exact float parsing in its own serde_json calls.
- **Other test-only features.** A comparison of the normal and the test dependency graph, with no features and with all features, found no other feature that only test builds enable and that changes behaviour: the rest are `alloc` and `default` of support crates, allocator details of `hashbrown`, `std` of numeric crates, and additional search engines of `regex-automata` from a test dependency. The last could make the regular expressions of the legacy agent tokenizer and the PDF loader faster in test builds than in applications; that was not measured.
- **Cost, measured.** [Rule](evidence-2026-12-02/float-load-cost/RULE.md) frozen at 00:09:18 UTC, before the first sample; A = `f9254f2` (before the change), A2 = a byte-identical copy of A's program, B = `7221c16`. A separate consumer crate builds the same snapshots in every arm and times `Engine::from_json` and `MemoryStore::from_json`: one untimed and seven timed loads per process, nine rounds with rotated cells and arms, 108 processes between 05:20 and 05:27 Berlin time on 2026-12-02, on an otherwise idle host (1-minute load 0.01 to 1.11).

| Cell | A | B | B/A | A2/A |
| --- | ---: | ---: | ---: | ---: |
| 100,000 entries without floats | 388.2 ms | 399.8 ms | 1.030 | 0.988 |
| 100,000 entries, two floats each | 395.1 ms | 409.6 ms | 1.037 | 1.043 |
| 20,000 entries, 32 floats each | 146.1 ms | 146.7 ms | 1.004 | 1.009 |
| 50,000 memory records, two floats each | 299.1 ms | 296.6 ms | 0.991 | 1.007 |

Medians of the nine process medians. Every cell was decidable, and the expected bound for loads without floats (at most 1.10) held. The differences are within the spread that the byte-identical control arm shows, so the cost of exact parsing is not distinguishable from noise on this host. Only B reloaded the three snapshots with floats byte-identically, in every process ([summary](evidence-2026-12-02/float-load-cost/summary.json), [samples](evidence-2026-12-02/float-load-cost/runs.jsonl)). The runner's check for foreign measuring processes recorded the shell of its own start command, whose command line contains `measure.py`; no other agent's process ran.

## Long-running memory store with restarts (checked, no change)

Work item `SOAK1`, requested by the owner on 2026-12-01: run the memory store for hours with many write, search, delete, maintenance and restart cycles, and measure the additional heap of the claim index of 0.6.10. The analysis agent built and ran it; the review thread confirmed the rule before the run, and the lead developer recomputed the result. No time was measured.

- [Rule](evidence-2026-12-02/soak/rule-frozen.de.md) (German, third version, frozen before the run): 0.6.9 (`9a2e2f9`) and 0.6.10 (`1cd5ac6`) run side by side in one program under a counting allocator, three store pairs (`Report`, `Reject`, `SupersedeOlder`), operations from a seeded generator. Every process loads both stores from the previous process's snapshots, compares every operation result and error between the versions and the snapshot bytes at the end, and checks the index against a fresh reload. The changes on this branch after 0.6.10 leave the memory store, versioning and the index unchanged; exact float parsing (`FLOAT1`) affects only float values, and the records of this workload carry no metadata.
- **Correctness:** 122 processes (98 short, 24 long) in 4.2 hours on 2026-12-02 between 00:56 and 05:07 Berlin time, all ended normally; no divergence between the versions in any operation, error or snapshot.
- **Leaks:** after the stores settled, live heap per record drifted by at most 0.16 % over the hours (limit 1 %), the plateau within long processes moved by at most 0.2 % (limit 2 %), and the heap left after dropping all stores was 0 bytes.
- **Cost of the claim index** (0.6.10 minus 0.6.9, live heap after building 100,000 records): no claims −15 B per record (×0.994); four claims, shared pairs +41 B per record (×1.013); four claims, `SupersedeOlder` +41 B (×1.012); four claims, every pair new +349 B (×1.054). In the settled stores of the run −3 to +24 B per record (×0.999 to ×1.005). The 289 bytes per record reported for 0.6.10 were resident memory of the workload with new pairs; the heap count here gives 349 bytes for that workload. All snapshots were equal between the versions.
- Evidence: [summary](evidence-2026-12-02/soak/summary.json), [processes](evidence-2026-12-02/soak/runs.jsonl), [heap cells](evidence-2026-12-02/soak/runs-b.jsonl), raw files pinned in [raw-runs.sha256](evidence-2026-12-02/soak/raw-runs.sha256). Bounded runs found nothing in their budget; that is not a proof of correctness.

## Long queries scored from the posting merge (measured, not adopted)

Work item `OPT14`. Two candidates scored 5 to 32 query terms from the frequencies that the posting merge already reads. Without a filter, 32-word searches took about an eighth of the previous time in every round. The first candidate missed its cost limit when a context rejected every candidate; the second, which collects only without a filter, kept every limit, but its series was not decidable because the byte-identical control arm left its band in 11 of 104 cells. Neither is in 0.6.11. The control arm showed a shift of identical code by up to 15 % that depends on the program file; a study without candidates confirmed it and found no start method that removes it reliably, so `OPT14` is closed. Details in the [measurement record](../measurements/optimization-2026-12-02/README.md).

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
- **Measured again on the release source** (`693b6d1`, after the web fallback correction), same frozen rule and script: stripped binary 16,319,464 bytes, resident memory 14,048 KiB median (13,988 to 14,420), five of five processes valid, at a 1-minute load of 9.7 to 14.7 from a full test run on the host ([summary](evidence-2026-12-02/size-linux/release-source/summary.json)). The rounded README figures stay.
- **Limits.** A fresh, empty database; memory grows with the knowledge base, sessions and trained agents. The figures belong to the measured commit and are measured again when the web code changes.

## Start guides (corrected)

An executable check of README, STARTUP and the quickstart against the published 0.6.10 crate (`DOC1`, analysis agent, every code block run verbatim in an empty directory) found four places that failed as written; commit `9576878` corrected them, and a second run passed 48 of 48 steps with Rust 1.89.0 and 1.100.1. This is the project's own check, not independent onboarding (`DX1`).

## Checks

Listed here as they run on the release candidate.

- Quick candidate run `20261201T232648Z-8e8b2dfd` on `96b0438`: format, both Clippy sets, 270 default tests, 1,008 all-feature tests (3 ignored), the short concurrency suite triggered by the process-worker change; contracts, controller and the PDF backend reused with identical inputs. All passed. A first run on the same changes failed its format check (one long line in the new test) and passed everything else; the commits were rebuilt with the formatted file.
- Nightly run `20261201T233403Z-da2a0f8a` on `96b0438`: eleven Miri groups including `model-worker` (6 tests) passed; `core`, `index` and `memory` did not fit the budget and stay due.
- Nightly run `20261202T002058Z-eb7f74e1` on `a7b4293` (with the float correction): twelve Miri groups passed, among them `core` (27 tests), `index` (41), `memory` (16) and `model-worker` (6); `mcp-response` and `pilot` did not fit the budget and stay due. Branch CI run 46777977389 on `a7b4293`: 6 of 6 jobs, Linux and macOS arm64.
- Nightly run `20261202T011629Z-668e84fe` on `d563bbd`: deep ASAN fuzzing of all five targets, worker protocol 909 s, knowledge 1,202 s, lexical 1,203 s, memory 1,210 s, PDF 1,586 s; no crash found within the budgets, which is not a correctness proof.
- Quick candidate run `20261202T025838Z-4c155c8a` on `95e68a0` (with the web fallback correction): format, both Clippy sets, 271 default tests, 1,012 all-feature tests (3 ignored), contracts; all passed.
- Nightly runs on `95e68a0`: `20261202T030344Z-015edeb6` repeated the concurrency suite (2,550 passes, 50 ignored); `20261202T030905Z-2a9d60a5` passed eleven groups (128 tests, among them `core`, `index`, `pilot`, `mcp-response` and `model-worker`); `20261202T034900Z-6fe329d8` ran the stress examples. Because the web fallback correction changed the crate after the deep fuzzing, the fuzz targets and three Miri groups are due again; the release commit runs every deep check afresh.
