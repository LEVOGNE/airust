# AIRust 0.6.19 release verification (gate list, not yet released)

0.6.19 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: four panics at input boundaries become errors and three imports keep at most one item above their limit while they are read; no stored format changes. It is published only after 0.6.18 and depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.19) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.19) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.19-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups (the two file-import tests of `mcp::response_tests` are compiled out under Miri and run natively only; their decoding is covered by `miri-input`, see the [validation record](README.md)), the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.18 from crates.io; the expected result is no item added, removed or changed, and any difference blocks until it is explained in the changelog
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.18
  - the changed behaviour checked by its tests: `SourceFingerprint::from_reader` with a reader that reports more bytes than its buffer holds, `SqliteStore::set_busy_timeout` above `i32::MAX` milliseconds, return errors where 0.6.18 panicked, and `airust`, `airust-mcp` and `merge_kb` accept file names that are not valid UTF-8 and report other invalid arguments as usage errors
  - byte comparisons against 0.6.18 from crates.io for inputs that both versions accept or reject without a panic: MCP knowledge files, evidence receipts and feedback ledgers below, at and above their limits, with every error and its precedence; the output of the three programs for valid arguments
  - snapshot and cache compatibility in both directions with 0.6.18
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
  - the MCP Registry entry: `server.json` names this version, and `mcp-publisher publish` follows `cargo publish`
- **Measurements.** No change of this version claims a speed gain. The peak-heap figures of the three imports are deterministic counts in separately built programs ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
