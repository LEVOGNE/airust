# AIRust 0.6.18 release verification (gate list, not yet released)

0.6.18 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: five counted changes with unchanged results, no stored format changes. It is published only after 0.6.17 and depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.18) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.18) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.18-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.17 from crates.io; the expected result is no item added, removed or changed, and any difference blocks until it is explained in the changelog
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.17
  - byte comparisons against 0.6.17 from crates.io for the changed paths: context bundles, errors, progress and cancellation of `ContextAssembler::query` in every mode with base and request filters; the excerpts chosen for shortened items; fuzzy `MatchAgent` distances, limits and rankings; in the web terminal the Tatoeba import (imported pairs, skipped counts, errors, row limit) and the console history frames, the frames in two builds, the default one and one with `serde_json/preserve_order` enabled, as in the candidate comparison
  - snapshot and cache compatibility in both directions with 0.6.17
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
  - the MCP Registry entry: `server.json` names this version, and `mcp-publisher publish` follows `cargo publish`
- **Measurements.** No change of this version claims a speed gain. The changes are supported by deterministic counts in separately built programs ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
