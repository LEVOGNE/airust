# AIRust 0.6.9 release verification

0.6.9 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.9) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.9) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.9-2026-11-30/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups (now 14, with `core` split into `core` and `core-heavy`), the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the one listed data file
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example, the three quickstart examples, and a consumer of the tracked-ID bound
  - snapshot compatibility in both directions: a versioned and a memory snapshot written by 0.6.9 after a purge are read by 0.6.8 from crates.io, and snapshots written by 0.6.8 are read by 0.6.9
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The cost of the tracked-ID bound was measured as the single commit `778bce2` against `9fede70` ([validation record](README.md)). The release commit adds the two web changes, documentation and the version number; the measurement is reused, not repeated. The web changes need no timed measurement: their insertion path already existed in `POST /api/training/data`.

## Result (2026-11-30)

All gates passed on the release commit, and 0.6.9 is published.

- **Source.** Release commit `9a2e2f9`; annotated tag `v0.6.9` (tag object `0453da6`). It contains the tracked-ID bound `778bce2`, the web commits `2f0b0f6` and `8b7f665`, the package rule `9fede70`, the Miri split `aa1057f` and documentation commits. After the first full profile on `f985075` two documentation commits followed (`6329f27`, `9a2e2f9`, the snapshot-size limits); the package, the consumers and the second full profile ran on `9a2e2f9`.
- **Package.** `airust-0.6.9.crate`, 5,120,294 bytes, 3,250 files, SHA-256 `2ccc94003bac9a7f440f7e17b847bd3c7b800bc439e25f23d2772f97b08f0cb0`, about 2.9 MB smaller than 0.6.8. The anonymous registry download and the GitHub release asset are byte-identical to the local package. No file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the one listed data file.
- **Quick candidate run** `20261130T060456Z-bcfb8534` on `f985075`: format, both Clippy sets, 270 default tests, 995 all-feature tests (1 ignored), contracts, controller, the concurrency suite and five short ASAN fuzz runs. Run `20261130T095500Z-937a9ba9` on `9a2e2f9` reused every quick check from the second full profile with identical inputs.
- **Full profiles.** Run `20261130T063047Z-29c31bc8` on `f985075` and run `20261130T080729Z-c1bad52f` on `9a2e2f9`, isolated worktrees, both passed. The second executed the fresh suite again on the release commit: the checks above, the controller tests, the PDF backend, the complete `test.sh` with 1,562 test passes, Rust 1.89 and 1.92, the backend ABI and provenance.
- **Deep checks.** All 14 Miri groups (143 tests; `core` 26 tests in 872 s, `core-heavy` 2 tests in 560 s, `memory` 12 tests in 561 s, each against a limit of 1,800 s), 25 repetitions of the concurrency suite (2,450 passes), the stress examples and worker-protocol fuzzing (908 s, 30,795,673 executions) ran on `f985075` and were reused on `9a2e2f9` with identical inputs. Knowledge fuzzing (1,208 s, 17,879 executions), lexical (1,203 s, 16,414) and memory (1,209 s, 155,933) ran on `9a2e2f9`, PDF fuzzing (1,557 s, 15,418) in nightly run `20261130T092818Z-6d2daf8c`. No run produced an artifact.
- **Consumers.** Twenty runs against the extracted package with Rust 1.89.0 and 1.92.0, including the memory guide, the quickstart examples, the supersession marker, the tracked-ID bound and exact semantic search. Snapshot compatibility: memory and versioned snapshots written by 0.6.9 after a purge were read by 0.6.8 from crates.io, and snapshots written by 0.6.8 were read and purged by 0.6.9. The native worker with Rust 1.92.0 completed 8 load, score and drop cycles with bit-identical scores and an empty snapshot directory after every drop. A registry consumer with Rust 1.89.0 built the normalization and relation examples from crates.io.
- **Audit.** `cargo-audit` 0.23.0, advisory database `05e4504` of 2026-11-29: no vulnerability in the three lock files (475, 202 and the backend lock); maintenance notices for `chrono`, `paste`, `ttf-parser`, and `anymap2` in the backend lock.
- **Hosted CI.** Branch run 46378533776, master run 46378534024 and tag run 46395008791: 6 of 6 jobs each, on Linux and macOS arm64.

## Limits

- **Memory cost criterion M5.2.** Still not met on the Linux host: 20.39 µs p95 in this release's series against a limit of 20 µs (baseline 20.45 µs). Optimizing the four-claim path is open (`MEMCOST1`).
- **Snapshot size.** The default import limits are reached long before the default record limit ([validation record](README.md#snapshot-size-against-the-default-import-limits-documented)); a size check on writing is open (`MEMLOAD1`).
- **Web changes.** Not timed: `POST /api/knowledge` now waits for a synchronous disk write, about 120 ms on the host's disk in an earlier series. Deleting a knowledge entry by index and loading a knowledge file stay session-only.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness. SQLite paths are outside the Miri scope.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention and purging run only when called. Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
