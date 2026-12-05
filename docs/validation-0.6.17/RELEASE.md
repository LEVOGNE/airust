# AIRust 0.6.17 release verification

0.6.17 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: no public item is added, removed or changed, and no stored format changes. The web terminal writes a settings request and the chat settings command in one transaction each, a decided change of the behaviour after a write error. It is published only after 0.6.16 and depends on `airust-pdf-backend` 0.3.6 from the registry.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.17) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.17) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.17-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.16 from crates.io: no item added, removed or changed
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.16
  - byte comparisons against 0.6.16 from crates.io for the changed paths: exact and fuzzy `MatchAgent` answers, confidences and top-N lists; lexical coverage hits, progress and errors with base and request filters; curated training datasets, their exports, fingerprints and import errors up to the 16 MiB limit; quality metrics including nDCG bits; MCP search and match sources (bound, unavailable and unattached); and the web terminal's settings replies and stored values
  - the changed failure behaviour checked by its tests: with an error forced on the last key, a settings request and the chat settings command keep every previous value
  - bot vector rows: two rebuilds of the same data store identical rows under identical IDs, and searches and scores equal those of 0.6.16
  - snapshot and cache compatibility in both directions with 0.6.16
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** No change of this version claims a speed gain. The changes are supported by deterministic counts in separately built programs ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
