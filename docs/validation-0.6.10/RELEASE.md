# AIRust 0.6.10 release verification

0.6.10 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: additive public API only, no change of stored formats. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.10) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.10) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.10-2026-11-30/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example, the three quickstart examples, the tracked-ID bound, and every new public item of this release
  - snapshot compatibility in both directions with 0.6.9 from crates.io, including snapshots written with an output limit
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime, including a pool whose idle worker is killed and replaced
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** Every change that claims a gain is measured as a single commit against its predecessor with a control arm, under a rule frozen before the run ([validation record](README.md)). The release commit adds documentation and the version number; the measurements are reused, not repeated.

## Result (2026-12-01)

All gates passed on the release commit, and 0.6.10 is published.

- **Source.** Release commit `1cd5ac6`; annotated tag `v0.6.10` (tag object `a2c3d19`). It contains the snapshot output limits and the safe purge horizon (`d4df6a4`, `4377b73`), the conflict index change (`03ebb47`, `ba7a0c6`), the pool replacement of exited idle workers (`7b99683`), the transport correction (`ef610db`), the pilot correction (`82b462e`), documentation and the version number (`e8d7e29`), and `1cd5ac6`.
- **A gate that failed first.** The first branch CI run on `66b1dea` failed on macOS arm64: the name of the inner collected-elsewhere test was a constant outside the Linux condition of the only two tests that use it, so the library test build failed there under `-D warnings`. Local checks run on Linux only and could not see it. `1cd5ac6` puts the constant under the same condition; every check below ran on `1cd5ac6` or was reused from identical inputs.
- **Package.** `airust-0.6.10.crate`, 5,156,635 bytes, 3,257 files, SHA-256 `1173d4ec2aa7757da93e0fdadda9cfde0cc0aaa5d650cd3ef4100cd0dba31b26`. The anonymous registry download and the GitHub release asset are byte-identical to the local package. No file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the one listed data file (`scripts/check_package.py`: 3,257 intended files, 20,187,175 bytes before compression).
- **Quick candidate runs.** `20261130T175343Z-7ab8f63f` on `ba7a0c6` (the taken-over conflict index, with a short memory fuzz run), `20261201T133258Z-d953e271` on `66b1dea` (five short fuzz runs after the version change in `fuzz/Cargo.lock`) and `20261201T161519Z-15fc838b` on `1cd5ac6` (format, both Clippy sets, 270 default and 1,006 all-feature tests with 3 ignored, the short concurrency suite): all passed. Bounded fuzzing found nothing within its budgets, which is not a correctness proof.
- **Full profile.** Run `20261201T162655Z-90f55cdf` on `1cd5ac6`, isolated worktree, every check executed fresh: format, both Clippy sets, 270 and 1,006 tests, contracts, controller, the PDF backend, the complete `test.sh` with 1,573 test passes (3 ignored), Rust 1.89 and 1.92, and the backend ABI and provenance.
- **Deep checks.** In the same run: all 14 Miri groups with 146 tests (`core` 26 tests in 885 s, `index` 41 in 930 s, `core-heavy` 2 in 607 s, `memory` 15 in 597 s, each against a limit of 1,800 s), the repeated concurrency suite (2,525 passes, 50 ignored) and worker-protocol fuzzing (909 s). Nightly run `20261201T180533Z-f901d69f` ran the stress examples, including the large memory snapshot test. Nightly run `20261201T185056Z-6d59914b` ran deep fuzzing of the other four targets: knowledge (1,201 s, 16,684 executions), lexical (1,201 s, 16,003), memory (1,201 s, 145,045) and PDF (1,502 s, 13,569); worker-protocol fuzzing in the full profile ran 901 s with 29,423,442 executions. No run produced an artifact.
- **Consumers.** 22 runs against the extracted package with Rust 1.89.0 and 1.92.0: the README example, relations, normalization, the memory guide, records, search, sources, the supersession marker, the tracked-ID bound, the new snapshot output limits with `DEFAULT_SNAPSHOT_BYTES` and the safe purge horizon, and exact semantic search. A first attempt of the new limits consumer failed on its own wrong expectation: it expected `purge_forgotten` through the safe horizon to remove a deletion that the journal still showed; the library correctly kept it. The corrected consumer checks both, the kept deletion and its removal after the journal moved on. Both runs are kept.
- **Snapshot compatibility.** 0.6.9 from crates.io and 0.6.10 each built two stores of 300 random operations (new, replaced, revived and forgotten records with up to four claims, policies `Report` and `SupersedeOlder`, a single-valued predicate, a purge), and continued them for 100 more operations. Each read the other's snapshot, reproduced its bytes, answered 72 conflict probes and the supersession of every ID identically and continued to the same results. 0.6.10 wrote its snapshots through `to_json_with_limit`.
- **Native worker.** With Rust 1.92.0, the pinned model and ONNX Runtime: 8 load, score and drop cycles with bit-identical scores, and a pool of one whose idle worker was killed and replaced 4 times with bit-identical scores; the snapshot directories were empty afterwards.
- **Audit.** `cargo-audit` with the advisory database `de4a3c7` of 2026-12-01: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser` and, in the backend lock, `anymap2`, as with 0.6.9.
- **Hosted CI.** Branch run 46686862064 and master run 46691265445: 6 of 6 jobs each, on Linux and macOS arm64. In the tag run 46736098781 five jobs passed and the macOS job was cancelled because GitHub did not acquire a macOS arm64 runner ("capacity constraints"). The release token may not re-run jobs, and a pushed tag is not moved or pushed again, so the same commit `1cd5ac6` ran the whole workflow again through a temporary branch before publication: run 46739336669, 6 of 6. The temporary branch was deleted afterwards.
- **Registry.** `cargo publish --locked` from a clean clone at 2026-12-01T20:56:46Z. The crates.io checksum `1173d4ec…` equals the local package; a registry consumer with Rust 1.89.0 built and ran the normalization and relation examples and the README example from crates.io. The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.10) carries the crate, `SHA256SUMS` and `release-manifest.json`, each byte-identical to the local files.

## Limits

- **Measured on one host.** The memory cost and worker start figures come from the Linux development host, shared with other agents. macOS arm64 runs in hosted CI only and was not timed; Windows and Intel macOS are not covered.
- **Not timed.** Replacing records and loading snapshots after the conflict index change; the non-blocking liveness check of the pool.
- **Worker exit window.** A lease taken while a killed worker is still exiting fails once and retires it; a hanging worker is found only by the request timeout. Between the liveness check and a signal a short window remains when the host application ignores `SIGCHLD`.
- **Search budgets.** Bounded fuzzing and Miri are finite searches; they found nothing within their budgets, which is not a proof of correctness. Native ONNX and process execution are outside the Miri scope.
- **Unchanged limits.** The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
