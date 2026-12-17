# AIRust 0.6.15 validation record (in preparation)

0.6.15 follows 0.6.14. It continues the removal of avoidable work found by read-only scans (`CALLSCAN1`, [`BINSCAN1`](evidence-2026-12-04/binscan1/BINSCAN1.md)), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed so far, and no stored format changes.

## How the changes are supported

None of these changes claims a speed gain. The six product changes are supported by deterministic counts in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), by a test of their own contract and by a deliberately wrong variant that the new test rejects; where older tests were also run against the variant, the hand-over names them. The test-only `FUZZRATE2` counts the paths of the frozen seed corpus statically.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Internal index updates discard the removed entry instead of copying it (`REMOVEDROP1`) | `918be1c` | with `shared-index`: versioned delete with a held clone 16 → 9 allocations, 3,479 → 970 bytes; lexical snapshot batch 130 → 102, 36,536 → 19,380; semantic snapshot batch 150 → 122, 38,451 → 21,295; without `shared-index` allocations and requested bytes unchanged | [removedrop1](evidence-2026-12-04/removedrop1/handover.de.md) |
| Versioned writes with identical text keep the analysis (`VERSAMETEXT1`) | `1e25d9b` | same text, changed metadata, held clone: 295 → 18 allocations, peak heap 28,454 → 3,398 bytes | [versametext1](evidence-2026-12-04/versametext1/handover.de.md) |
| Retrieval hits and details collected directly in the response (`COLLECTHITS1`) | `39eb9f3` | ten prefix hits: peak heap 9,784 → 8,328 bytes, 5,768 when cut at the output limit; one allocation more when the second hit fails excerpt selection (bytes and peak unchanged) | [collecthits1](evidence-2026-12-04/collecthits1/handover.de.md) |
| Scalar metadata accepted before building the traversal stack (`METASAFE1`) | `8d65f21` | one 16-byte allocation fewer per scalar root; arrays and objects unchanged | [metasafe1](evidence-2026-12-04/metasafe1/handover.de.md) |
| Lexical and text sources build their search options from the intersected scope (`CTXCOPY1`) | `929df3c` | filters of 1,024 IDs: base filter only, copied IDs 2,048 → 1,024 (lexical) and 3,072 → 1,024 (text); one shared ID 1,025 → 1 and 2,049 → 1; disjoint IDs 1,024 → 0 | [ctxcopy1](evidence-2026-12-04/ctxcopy1/handover.de.md) |
| Retrieval hits materialized only after distinct excerpt selection (`DUPEXCERPT1`) | `54fd1db` | 16 identical excerpts: 287 → 122 allocations, 26,004 → 10,182 bytes requested, peak 7,662 → 6,862 bytes (with details 658 → 478, 54,482 → 38,594, 8,279 → 8,138); 16 distinct excerpts unchanged | [dupexcerpt1](evidence-2026-12-04/dupexcerpt1/handover.de.md) |

Tests only: the lexical fuzzing campaign publishes a durable cache only for four selector values (5 instead of 802 of the 973 frozen seeds) and checks, for every input in the regular corpus mode, loading and one kind of damage chosen by a salt byte, the save selectors with the generated index and all others with a reference cache written once per process (`FUZZRATE2`, `4c81528`, [fuzzrate2](evidence-2026-12-04/fuzzrate2/handover.de.md)).

## Checks

The release gates run fresh on the release commit ([release verification](RELEASE.md)). On the branch so far:

- Quick candidate run `20261204T064928Z-d301dddc` on `375b626` (`REMOVEDROP1`): 277 default and 1,068 all-feature tests, Clippy, contracts, test control and PDF backend. The checkout had no earlier run record, so no risk-triggered short run was selected.
- Quick candidate run `20261204T093850Z-535a69ed` on `024377d` (with `VERSAMETEXT1` and `FUZZRATE2`): 277 default and 1,070 all-feature tests, Clippy, the short concurrency suite and the short lexical and memory fuzz runs without a finding; contracts, test control and PDF backend reused. Miri `memory`, `index`, `core`, `core-heavy` and `stability-state` were due after this quick run; `VERSAMETEXT1` passed `index` and `memory` on its own commit.
- Quick candidate run `20261204T105110Z-9e8c5fef` on `40d7406` (the complete 0.6.15 content): 277 default and 1,074 all-feature tests, Clippy, contracts and `fuzz-lexical/short` without a finding; test control and PDF backend reused. Miri `index` is due after `CTXCOPY1` touched `src/text_search.rs`.
- On `8803fe3` (the complete content) the 13 Miri groups whose inputs changed after `8e61a56` passed again (nightly run `20261204T105804Z-ccd8133a`, isolated worktree); `pilot` was also due but did not fit the budget of that run and passed in the next run `20261204T120436Z-e3f96c34` on `93dde4d` (with `UTF8TRUNC1` merged), together with `core-heavy`, `core`, `input`, `model-assets`, `model-worker`, `profile-config` and `training-knowledge` again.
- All 14 Miri groups passed on `8e61a56` (with `REMOVEDROP1`, `VERSAMETEXT1` and `FUZZRATE2`; nightly run `20261204T094637Z-c7681bd5`, isolated worktree).
- `REMOVEDROP1` passed its own quick run and Miri `index` (43 tests) and `memory` (17 tests) on its own commit (hand-over).
- Public API of the candidate `2ef4037` against the 0.6.14 candidate `549622f` (rustdoc JSON with all features, nightly, from `git archive`; paths, fields, variants, trait implementations and method signatures): 3,876 items on both sides, none added, removed or changed. The release gate repeats this against 0.6.14 from crates.io.
- Example programs of the candidate `2ef4037` against the 0.6.14 candidate `549622f`, built from both sources: the 43 examples that need neither a local model nor a timing loop. 38 run without inputs; 34 of them print byte-identical output, and 4 differ only in fields that report elapsed time and are identical once those fields are masked (a second run of the 0.6.16 candidate varies in the same fields). The other 5 stop with their usage message because they need a dataset.
- Hosted CI on commit `6b00a19` (GitHub Actions run `47352565451`): `./test.sh` passed on Linux and on macOS arm64, and the minimum-Rust, local-embedding, native-worker and PDF-backend jobs passed. Only `cargo package --locked` failed in both check jobs, because it resolves `airust-pdf-backend = "=0.3.6"` from crates.io, where that version is not yet published. The release gates require all jobs green on the release commit.

## Short fuzz runs: search or corpus replay (added 2026-12-17)

A short fuzz run is a search only when its area log shows more executions at the end than at `INITED`; equal counts mean that it replayed its corpus and did not search. The counts below (at `INITED` → at the end) were read from the area logs by a review session, not by the lead developer, and take precedence over any wording above that calls a replay-only run a search "without a finding". The raw logs and run reports are unchanged.

- `535a69ed`: lexical 974 → 2,015 and memory 2 → 65,525, searched.
- `9e8c5fef`: lexical 1,024 → 3,066, searched.

## Known limits

- **One host.** All counts and tests ran on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
