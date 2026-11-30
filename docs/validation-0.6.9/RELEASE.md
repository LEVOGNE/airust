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
