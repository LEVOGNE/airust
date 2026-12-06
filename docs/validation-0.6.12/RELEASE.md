# AIRust 0.6.12 release verification

0.6.12 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: no public API change, no change of stored formats. Earlier releases are unchanged. The PDF backend is published as 0.3.6 first, with its own exact-commit CI, extracted-package tests, dry run, registry byte comparison and tag `pdf-backend-v0.3.6`; AIRust 0.6.12 pins `=0.3.6`.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.12) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.12) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.12-2026-12-03/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - for the backend: its regressions from the extracted package, the provenance check, the `c-api` check, and Rust 1.89
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example, the three quickstart examples, the tracked-ID bound and float metadata bit for bit; this release adds no public item
  - a PDF consumer built once against the extracted package with the registry backend 0.3.6 and once against 0.6.11 from crates.io: the reference PDFs give the same text, and the constructed damaged page finishes
  - a web consumer built once against the extracted package and once against 0.6.11 from crates.io (the two pin different backend versions and cannot share one program), both with the `web` feature, comparing their outputs on the same data: vector search hits with score bits, the stored vector bytes of every inserted entry, and the rows of the rebuilt bot vector table, also on databases written by the other version
  - snapshot compatibility in both directions with 0.6.11 from crates.io, which also covers the changed snapshot writer
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime, as for 0.6.11; the reranking code is unchanged
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92, as in the DOC1 check
  - the Linux size and idle-memory figures of the README measured again on the release source under the frozen SIZE1 rule, because the web code changed
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
  - the MCP Registry entry, after the crate is published and with the owner's explicit approval for each step: the rendered README of the published version contains the `mcp-name:` line, `mcp-publisher publish` accepts `server.json`, and the registry lists `io.github.LEVOGNE/airust` with this version
- **Measurements.** The change that claims a speed gain was measured against its predecessor and a separately compiled copy of the predecessor, under a rule frozen before the first sample of the frozen programs and after a control pilot ([validation record](README.md)). Six changes taken over afterwards and the PDF backend bound are supported by deterministic counts, not by timing. The release commit adds documentation and the version number; the measurements are reused, not repeated.
