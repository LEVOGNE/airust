# AIRust 0.6.13 release verification

0.6.13 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: one additive public item (`PdfLoader::pdf_to_knowledge_base_with_preview`), no removed or changed public item, no change of stored formats. It is published only after 0.6.12, and it depends on `airust-pdf-backend` 0.3.6 from the registry; the backend itself does not change.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.13) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.13) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.13-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, including the new MCP session target with its memory recorded over time, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.12 from crates.io: exactly one added item, nothing removed or changed
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example, the three quickstart examples, the tracked-ID bound, float metadata bit for bit, and the new preview method from a consumer built with `pdf` only
  - snapshot compatibility in both directions with 0.6.12 from crates.io, because the memory and versioned snapshot writers changed: byte-identical snapshots for the same data
  - a cache consumer that saves lexical and semantic caches with 0.6.12 and 0.6.13 from the same index and compares the files, and loads each version's file with the other
  - a web consumer built once against the extracted package and once against 0.6.12 from crates.io, comparing knowledge-list answers, terminal answers and chat rows, vector search hits, bot search hits and the processor bot's stored pairs and row states on the same data, with more pending rows than one page
  - a PDF consumer comparing pages, training examples, raw previews and knowledge bases against 0.6.12 for the reference PDFs, the combined preview method against separate calls, and `pdf2kb` plain, verbose, bounded and supervised against 0.6.12: exit code, output file and console text byte for byte, with only the measured worker time of supervised runs replaced by a placeholder
  - the real native worker with Rust 1.92, as for 0.6.12
  - every documented step of the start guides (README, STARTUP, quickstart) against the extracted package with Rust 1.89 and 1.92; the steps that need the registry (`cargo add`, `cargo install`) run as local equivalents with the same version and features and are repeated verbatim against the registry after publication
  - the Linux size and idle-memory figures of the README measured again on the release source under the frozen SIZE1 rule, because the web code changed
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** No change of this version claims a speed gain. The changes are supported by deterministic counts of allocations, bytes, statements, scans and calls in separately built programs, with a separately compiled copy of the base that must count the same ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
