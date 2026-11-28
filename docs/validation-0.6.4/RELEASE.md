# AIRust 0.6.4 release verification

On 2026-11-28 the user authorized committing, pushing and publishing **0.6.4**: the master branch, an annotated tag, crates.io and a GitHub Release. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.4) carries the exact crate, checksums and the release manifest.
- The [registry version](https://crates.io/crates/airust/0.6.4) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.4-2026-11-28/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92, including a `memory` consumer that runs the guide's example, and the real native worker
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - registry consumers
- **Feature criteria.** They come from [RESULTS.md](RESULTS.md) and were measured on the same source as the release commit, apart from the version and documentation text.

## Limits

- **M5.2 cost criterion.** It passed only after the user approved an absolute budget, at most 20 µs p95 per record with four claims (run 4: 7.67 µs). The original ratio criterion (at most 2× a plain `upsert`) failed in three runs (3.94, 2.81 and 2.75), and it would still fail at 2.67.
- **Conflicts.** Detection covers only caller-declared claims: explicit opposites and declared single-valued predicates. Free text is never compared, and no truth is decided.
- **Freshness.** A freshness result compares caller-supplied version labels. A matching label does not prove that a source is authentic or correct.
- **Retention.** It runs only when the caller invokes it. There is no background deletion.
- **Unchanged limits from 0.6.3.** Process-worker latency depends on host load. Each native worker needs more than 1 GiB. Windows and Intel are not covered. The independent quality gate stands at 0 of 50. The CSP is report-only.
