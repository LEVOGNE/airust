# AIRust 0.6.6 release verification

0.6.6 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.6) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.6) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.6-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The first-start comparison and the memory cost comparison ran on `0300c84` ([validation record](README.md)). The release commit adds the version number and documentation to that source and changes no measured code; the measurements are reused, not repeated.

## Result (2026-11-29)

All gates passed, and 0.6.6 is published.

- **Source.** Release commit `0d426c7`; annotated tag `v0.6.6` (tag object `5d7f138`).
- **Package.** `airust-0.6.6.crate`, 7,724,408 bytes, 4,248 files, SHA-256 `1caa5f2ac0b40d0fb9cc84e19a4fe6e3caf2a630c5e43c00507b2441412c513a`. The anonymous registry download and the GitHub release asset are byte-identical to the local package.
- **Quick candidate run** `20261129T065753Z-2579870c`: format, both Clippy sets, 266 default tests, 976 all-feature tests (1 ignored), contracts and five short ASAN fuzz runs without an artifact.
- **Full profile**, run `20261129T071306Z-00530c6b`, isolated worktree. Its fresh suite executed and passed completely: the checks above, the controller tests, the PDF backend, the complete `test.sh` with 1,539 test passes, Rust 1.89 and 1.92, the backend ABI and provenance. Its deep phase passed 17 checks: all 13 Miri groups (138 tests), 25 repetitions of the concurrency suite (2,450 passes), the stress examples, and deep fuzzing of the worker protocol (901 s, 27,516,630 executions) and of knowledge input (1,201 s, 18,165 executions).
- **Interrupted.** That run was stopped by an operator time limit of two hours while `fuzz-lexical/deep` was running. It wrote no run report; its results are the per-check entries of the status store. The interrupted fuzz run counts as not executed.
- **Completion run** `20261129T092400Z-18c0d7c5` (`nightly --focus fuzz`) executed the three outstanding deep fuzz runs completely: lexical 1,201 s with 12,657 executions, memory 1,201 s with 216,675 and PDF 1,502 s with 16,683. No run produced an artifact. Other workloads ran on the host during these runs.
- **Consumers.** Twelve runs against the extracted package with Rust 1.89.0 and 1.92.0, including an example of the new marker behaviour; the native worker with Rust 1.92.0 completed 8 load, score and drop cycles of 80 scored results each with bit-identical scores and an empty snapshot directory after every drop; a registry consumer with Rust 1.89.0 built the marker example from crates.io.
- **Audit.** `cargo-audit` 0.23.0, advisory database `3eebb90`, still the newest commit on 2026-11-29: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser`, and `anymap2` in the backend lock.
- **Hosted CI.** Branch run 46231500977, master run 46236966776 and tag run 46252707694: 6 of 6 jobs each, on Linux and macOS arm64.

## Limits

- **Behaviour change in `memory`.** A supersession marker no longer survives the removal of its superseding record. A snapshot written by 0.6.4 or 0.6.5 keeps such a marker until the marked record is stored again ([guide](../MEMORY.md#lifetime-of-a-supersession-marker)).
- **Memory cost criterion M5.2.** On the Linux host `remember` with four claims measured 20.85 µs p95 for 0.6.5 and 20.57 µs for this version, above the limit of 20 µs that was set and passed on macOS arm64. Foreign load was present; a repetition on a quiet host is open.
- **First-start figures.** They hold for the measured rotational disk under foreign load. Other disks were not measured.
- **Marker evaluation cost.** Evaluating a marker compares one record with the records that share a subject and predicate with one of its claims. That cost was not measured.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures were measured on macOS arm64 for the 0.6.5 web terminal source and were not measured again.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Deleted IDs keep a revision head (`OPT01` in the work program). Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
