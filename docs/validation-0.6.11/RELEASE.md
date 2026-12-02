# AIRust 0.6.11 release verification

0.6.11 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: no public API change, no change of stored formats. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.11) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.11) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.11-2026-12-02/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example, the three quickstart examples, the tracked-ID bound, and every new public item of this release
  - snapshot compatibility in both directions with 0.6.10 from crates.io, including float metadata that 0.6.10 itself changed on load
  - a consumer of the extracted package that saves and reloads float metadata through `Engine`, `VersionedIndex` and `MemoryStore` bit for bit, and the dependency check for `float_roundtrip` in the normal graph
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime, including a pool whose idle worker is killed and replaced and a lease that keeps its worker after a locally rejected request
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92, as in the DOC1 check
  - the Linux size and idle-memory figures of the README measured again on the release source under the frozen SIZE1 rule, because the web code changed after the first measurement
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** Every change that claims a gain is measured as a single commit against its predecessor with a control arm, under a rule frozen before the run ([validation record](README.md)). The release commit adds documentation and the version number; the measurements are reused, not repeated.


## Result (2026-12-02)

All gates passed on the release commit, and 0.6.11 is published.

- **Source.** Release commit `693b6d1`; annotated tag `v0.6.11` (tag object `9191806`). It contains the float correction (`7221c16`), the pool correction (`1a953ab`), the table listing (`2e6350a`), the web fallback (`c5b7343`), the corrected start guides (`9576878`, released for the first time), the version commit (`0407ea1`) and documentation.
- **Package.** `airust-0.6.11.crate`, 5,208,626 bytes, 3,275 files, SHA-256 `2025aea137719a59f8c099488fc11ebef23b3b6ebe6e75c1dddfc968a62bb2b0`. The anonymous registry download and the GitHub release asset are byte-identical to the local package. No file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the one listed data file (`scripts/check_package.py`: 3,275 intended files, 20,331,014 bytes before compression).
- **Quick candidate run** `20261202T075647Z-85ea8c5e` on `693b6d1`: format, both Clippy sets, 271 default and 1,012 all-feature tests (3 ignored), contracts, controller and short ASAN fuzz runs of all five targets, triggered by the version change in `fuzz/Cargo.lock`; the PDF backend was reused with identical inputs.
- **Full profile** `20261202T083558Z-7d47c27a` on `693b6d1`, isolated worktree, every check fresh: format, both Clippy sets, 271 and 1,012 tests, contracts, controller, the PDF backend, the complete `test.sh` with 1,580 test passes (3 ignored), Rust 1.89 and 1.92, the backend ABI and provenance; in its deep budget four fuzz targets, the stress examples and six Miri groups.
- **Deep checks.** Nightly runs on `693b6d1`: `20261202T101708Z-c517f537` the remaining eight Miri groups, so all 14 groups with 148 tests passed (`core` 27 tests in 879 s, `index` 41 in 929 s, `memory` 16 in 613 s, each against a limit of 1,800 s); `20261202T111218Z-d4395b12` the repeated concurrency suite (2,550 passes, 50 ignored); `20261202T111727Z-d29fc5bc` PDF fuzzing. Deep fuzzing: worker protocol 901 s (20,114,715 executions), knowledge 1,201 s (20,667), lexical 1,201 s (16,414), memory 1,201 s (148,786), PDF 1,502 s (13,290). No run produced an artifact.
- **Consumers.** 26 runs against the extracted package with Rust 1.89.0 and 1.92.0, including a new consumer that saves and reloads float metadata through `Engine`, `VersionedIndex` and `MemoryStore` bit for bit. The dependency check confirms `float_roundtrip` in the normal dependency graph.
- **Snapshot compatibility with 0.6.10** from crates.io in both directions: the random-operation stores with claims reloaded byte-identically and continued to the same results. 0.6.11 loaded a float snapshot written by 0.6.10 with 0 of 4 values changed; 0.6.10 loaded the same values written by 0.6.11 with 3 of 4 changed, which is the corrected bug, not a format difference.
- **Native worker.** With Rust 1.92.0, the pinned model and ONNX Runtime: 8 load, score and drop cycles with bit-identical scores; a pool of one whose idle worker was killed and replaced 4 times, and a lease that kept its worker after a whitespace-only document and an empty query were rejected locally, all with bit-identical scores; snapshot directories empty afterwards.
- **Start guides.** README, STARTUP and the quickstart of the package executed verbatim by the analysis agent with Rust 1.89.0 and 1.92.0: 48 of 48 steps each, including six MCP sessions over stdio. Before publication the two `cargo add airust@0.6.11` commands could not resolve and were replaced by the equivalent dependency entry.
- **Size.** Measured again on the release source under the frozen SIZE1 rule: 16,319,464 bytes stripped, 14,048 KiB idle; the README's rounded figures hold.
- **Audit.** `cargo-audit` with the advisory database `8b46c1a` of 2026-12-01: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser` and, in the backend lock, `anymap2`, as before.
- **Hosted CI.** Branch run 46841207828, master run 46845207703 and tag run 46874107657: 6 of 6 jobs each, on Linux and macOS arm64.
- **Registry.** `cargo publish --locked` from a clean clone at 2026-12-02T12:11:45Z. A registry consumer with Rust 1.89.0 built the normalization and relation examples and the README example from crates.io; the float consumer that showed the bug with 0.6.10 kept every value and byte-identical snapshots with 0.6.11 from crates.io. The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.11) carries the crate, `SHA256SUMS` and `release-manifest.json`, each byte-identical to the local files; docs.rs built the version.

## Limits

- **Measured on one host.** Measurements come from the Linux development host, shared with other agents. macOS arm64 runs in hosted CI only; Windows and Intel macOS are not covered.
- **Measuring method.** Separate program files of identical code differed by up to 8 % on this host (`MEAS1`); per-cell control bands remain mandatory, and future comparisons run their forms inside one process where possible.
- **Web terminal.** No browser end-to-end test; the host has no browser installed.
- **Search budgets.** Bounded fuzzing and Miri are finite searches; they found nothing within their budgets, which is not a proof of correctness.
- **Unchanged limits.** The independent quality gate stands at 0 of 50, and no independent timed onboarding exists; the start-guide check is the project's own.
