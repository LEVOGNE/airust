# AIRust 0.6.8 release verification

0.6.8 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.8) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.8) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.8-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, a normalization example with non-ASCII text, the relation and semantic examples, the memory guide example, the marker example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The change was measured as the single commit `29d0490` against `a54eaf7` ([validation record](README.md)). The release commit adds the version number and documentation to that commit; the measurement is reused, not repeated.

## Result (2026-11-30)

All gates passed on the release commit, and 0.6.8 is published.

- **Source.** Release commit `fbd9ff3`; annotated tag `v0.6.8` (tag object `6e8a6ed`). It contains the measured change `29d0490` and the version and documentation commit.
- **Package.** `airust-0.6.8.crate`, 7,997,035 bytes, 4,327 files, SHA-256 `b8e6966f040b2d00c8f3d9d9383715a4ec866082ae9a51e993b519a4df5abd26`. The anonymous registry download and the GitHub release asset are byte-identical to the local package.
- **Quick candidate run** `20261129T211502Z-4b196b95`: format, both Clippy sets, 270 default tests, 984 all-feature tests (1 ignored), contracts and five short ASAN fuzz runs without an artifact.
- **Full profile**, run `20261129T213505Z-906914ec`, isolated worktree, deep budget 85 minutes, completed with result passed. Fresh suite: the checks above, the controller tests, the PDF backend, the complete `test.sh` with 1,551 test passes, Rust 1.89 and 1.92, the backend ABI and provenance. Deep checks: worker-protocol fuzzing (901 s, 24,784,644 executions, no artifact), all 13 Miri groups (141 tests; the group `core` passed 28 tests in 1,513 s of its limit of 1,800 s), 25 repetitions of the concurrency suite (2,450 passes) and the stress examples.
- **Fuzz run** `20261129T231304Z-e62fd863` (`nightly --focus fuzz`): knowledge 1,201 s with 17,733 executions, lexical 1,201 s with 16,751, memory 1,201 s with 179,277 and PDF 1,515 s with 16,769. No run produced an artifact. Other workloads ran on the host during these runs.
- **Consumers.** Eighteen runs against the extracted package with Rust 1.89.0 and 1.92.0. A normalization example with non-ASCII text, ligatures, fullwidth letters and a decomposed umlaut passed unchanged against 0.6.7 from crates.io first and then against 0.6.8. The native worker with Rust 1.92.0 completed 8 load, score and drop cycles with bit-identical scores and an empty snapshot directory after every drop. Two registry consumers with Rust 1.89.0 built the normalization and the relation example from crates.io.
- **Audit.** `cargo-audit` 0.23.0, advisory database `05e4504` of 2026-11-29: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser`, and `anymap2` in the backend lock.
- **Hosted CI.** Branch run 46311091669, master run 46312939169 and tag run 46330271590: 6 of 6 jobs each, on Linux and macOS arm64.

## Limits

- **Synthetic corpora.** The stated gains were measured on generated text with the estimator named in the validation record. They are not application measurements.
- **Where there is no gain.** Pure ASCII text, texts shorter than 16 bytes, texts without ASCII spaces (for example text in scripts that do not separate words with spaces) and everything after the first piece that fails the check take the previous path.
- **Slower cases.** Text whose first piece is exactly a sixteenth of its length and fails the check at its end was up to 6.5 % slower in the normalization median and 6.9 % in the index build median, within the frozen limit.
- **Control difference.** The unchanged pure-ASCII path differed by 6.4 % in the median between the two builds.
- **Test cost.** The new reference test adds about 21 s to a native test run and about 60 s to the Miri group `core`, which then needs about 1,450 s of its job limit of 1,800 s.
- **Memory cost criterion M5.2.** Not met by the current memory code on the Linux host: 20.75 µs p95 on a quiet host against a limit of 20 µs ([validation record](README.md#memory-cost-comparison-repeated-on-a-quiet-host)). The limit was not changed.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures were measured on macOS arm64 for the 0.6.5 web terminal source and were not measured again.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Deleted IDs keep a revision head (`OPT01` in the work program). Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
