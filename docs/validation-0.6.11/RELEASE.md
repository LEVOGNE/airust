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

