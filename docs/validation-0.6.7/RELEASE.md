# AIRust 0.6.7 release verification

0.6.7 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.7) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.7) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.7-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs. The agent harness ends a background command after two hours, so the deep checks are run in several commands; every run identity is in the release manifest
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The three accepted changes were measured as single commits against their predecessors ([validation record](README.md)). The release commit contains exactly these three commits, the version number, documentation and a reduction of the interpreter workload of two new tests; the measurements are reused, not repeated on the combined source.

## Limits

- **Synthetic workloads.** The stated gains were measured on generated data with the estimator named in the validation record. They are not application measurements.
- **Control difference.** The unchanged token-overlap control of the first series differed by 9.9 % in the median. Effects of that size can come from code layout alone.
- **Web vector search.** Only the scoring changed. The search still loads and tokenizes the whole collection on every query and runs under the read lock of the web state; insertion still stores a dense vector of the vocabulary size.
- **Not included.** Two candidates failed their cost rules and are not part of this release: stored vector norms computed on insertion, and chunked Unicode normalization.
- **Semantic search.** The norm of a stored vector is computed on its first use, so the first search on a new index does that work; a stored vector takes 24 bytes beside its buffer instead of 8 on 64-bit targets.
- **Memory cost criterion M5.2.** Unchanged from 0.6.6: not met on the Linux host under foreign load; a repetition on a quiet host is open.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures were measured on macOS arm64 for the 0.6.5 web terminal source and were not measured again.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness. No Miri group covers the web or the semantic module.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Deleted IDs keep a revision head (`OPT01` in the work program). Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
