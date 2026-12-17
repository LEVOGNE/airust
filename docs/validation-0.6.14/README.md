# AIRust 0.6.14 validation record (in preparation)

0.6.14 follows 0.6.13. It removes further avoidable work found by a read-only scan of the modules that no earlier scan had covered (`CORESCAN2`), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, no stored format changes, there is no new dependency, and default features are unchanged.

The scan and the implementations come from a second automated agent. A review thread read every diff and its evidence before acceptance, and the lead developer read every product diff before taking it over. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## How the changes are supported

None of these changes claims a speed gain. Each is supported by a deterministic count in separately built programs and by a test of its own contract: where a limit is involved, at the exact limit and one byte or item beyond it; otherwise the results, errors, returned values or index state that the change must keep (each hand-over names its case). Heap figures compare A (the base), A2 (a separately compiled copy of the base, which must count the same as A) and B (the change); `SQLITEPREP1` counts statement preparations on the base and the change with the same instrumented rusqlite. For every change a deliberately wrong variant fails the new test; which older tests were also run against the variant is stated in each hand-over. The scan report with all 13 candidates is in [corescan2](evidence-2026-12-03/corescan2/CORESCAN2-10c1493.md); the hand-overs with the counts and the checksums of the original files are below `evidence-2026-12-03/`, one folder per change.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Stored entries validated by counting their bytes (`STOREVAL1`) | `2a716d1` | 256 entries: memory snapshot 9,526 → 5,430 allocations, SQLite snapshot 10,047 → 5,951, disk-index export 7,179 → 5,131, integrity check 7,685 → 5,637 | [storeval1](evidence-2026-12-03/storeval1/handover.de.md) |
| Evidence scan stops after the key's votes (`FEEDBACKEV1`) | `a7686e5` | 128 events: unknown key 128 → 0 visited, two early votes 128 → 2, last vote at the end 128 → 128 | [feedbackev1](evidence-2026-12-03/feedbackev1/handover.de.md) |
| Query normalized once per feedback batch (`FEEDBACKQ1`) | `57ed516`, `241804a`, `1545285` | 128 documents: 128 → 1 normalizations and query hashes | [feedbackq1](evidence-2026-12-03/feedbackq1/handover.de.md) |
| SQLite statements prepared once per batch (`SQLITEPREP1`) | `45c50d8` | 256 puts (or deletes): 260 → 5 statement preparations; mixed batch of 256: 260 → 6 | [sqliteprep1](evidence-2026-12-03/sqliteprep1/handover.de.md) |
| Evidence receipts streamed and borrowed (`FRESHEXPORT1`) | `53ab0ce` | receipt over 64 sourced facts: export 661 → 13 allocations, peak 61,816 → 39,488 bytes | [freshexport1](evidence-2026-12-03/freshexport1/handover.de.md) |
| Feedback ledger exported without copies (`FEEDBACKJSON1`) | `2b377d7` | 1,000 events: 4,013 → 16 allocations, peak 512,144 → 262,144 bytes | [feedbackjson1](evidence-2026-12-03/feedbackjson1/handover.de.md) |
| Disk-index batches staged with borrowed IDs and texts (`DISKCLONE1`) | `d333918` | three allocations fewer per put; 256 long puts: peak heap 12,633,795 → 8,428,115 bytes | [diskclone1](evidence-2026-12-03/diskclone1/handover.de.md) |
| Worker requests serialized from borrowed text (`WORKERREQ1`) | `d0e35e9`, `e0e68b9` | 128 short documents: sender allocations 137 → 7; 31 long documents: 2,031,628 bytes of text copies fewer | [workerreq1](evidence-2026-12-03/workerreq1/handover.de.md) |
| Index removal borrows the removed document (`ENGINEREMOVE1`) | `c412cd9` | with a live sister clone: 257 copied term keys → 0; peak heap 9,901 → 2,381 bytes when removing, 10,248 → 3,456 when replacing | [engineremove1](evidence-2026-12-03/engineremove1/handover.de.md) |
| Graph node removal without a temporary edge set (`GRAPHRM1`) | `4a5e434` | 256 edges with 64 self-loops: 33 → 0 allocations | [graphrm1](evidence-2026-12-03/graphrm1/handover.de.md) |
| Code span columns checked in one line scan (`SPANVAL1`) | `65e3696` | both ends on line 512: 1,024 → 512 lines visited | [spanval1](evidence-2026-12-03/spanval1/handover.de.md) |
| Excerpt bounds found without collecting the matches (`EXCERPTBOUND1`) | `92db195` | full window: 725 → 717 allocations, 8,160 bytes less requested | [excerptbound1](evidence-2026-12-03/excerptbound1/handover.de.md) |
| Evaluation runs summarized through borrowed metrics (`QGMETRICS1`) | `ba97a96` | 1,000 cases: 448,522 → 352,522 bytes requested, one allocation fewer | [qgmetrics1](evidence-2026-12-03/qgmetrics1/handover.de.md) |

## Fixed outputs

The new tests of `FRESHEXPORT1` and `FEEDBACKJSON1` compared bytes with the same serde derivation. A further test pins the evidence receipt, its fingerprint and an empty and a filled feedback ledger to bytes produced by the revision before these changes (`47cd007`), for export, import and export again (`TESTPIN2`, [testpin2](evidence-2026-12-03/testpin2/handover.de.md)); a receipt envelope with swapped fields fails it.

## Small costs that remain

- The export of an empty evidence receipt needs one more allocation (+49 requested bytes, +50 bytes peak), and the export of an empty feedback ledger needs 4 instead of 1 allocation (peak 128 → 64 bytes; with a limit one byte too small 8 instead of 1, peak 128 → 187 bytes), because the bounded writer starts with an empty buffer.
- Reusing fact and rule hashes within one evidence capture or verification (`EVIDHASH1`) was counted and closed without adoption under the same rule: with 16 unique facts and rules the verification would peak at 6,960 instead of 3,392 bytes, and even with repeated IDs (64 → 18 hashes) at 5,078 instead of 3,376 ([evidhash1](evidence-2026-12-03/evidhash1/handover.de.md)).
- A larger start capacity for that buffer (`BWCAP1`) was counted for all its users and closed without adoption under the rule fixed before the count: the empty feedback ledger would request 128 instead of 120 bytes and peak at 128 instead of 64.

## Checks

To be completed on the release commit. On the branch so far:

- Quick candidate run `20261203T220240Z-fd21e1ea` on `71faf5d` (`STOREVAL1`, `FEEDBACKEV1`, `FEEDBACKQ1`, `SQLITEPREP1`, `FRESHEXPORT1`, `FEEDBACKJSON1`): 275 default and 1,058 all-feature tests, Clippy, contracts, test control, PDF backend. The checkout had no earlier run record, so no risk-triggered fuzz short run was selected; `fuzz-knowledge/short` is due on the head.
- Quick candidate run `20261204T000137Z-1af028d4` on `5071b77` (the six changes of the previous run, `TESTPIN2` and the 0.6.13 head with `FUZZRATE1`; none of the later changes): 275 default and 1,059 all-feature tests, Clippy, contracts, and `fuzz-knowledge/short`, which searched after initialization without a finding (a bounded search, not a proof); test control and PDF backend reused with identical inputs. Miri `training-properties` is due.
- Quick candidate run `20261204T033451Z-c583fbda` on `de23a1d` (with `GRAPHRM1`, `SPANVAL1`, `EXCERPTBOUND1` and `QGMETRICS1`): 275 default and 1,063 all-feature tests, Clippy, contracts, and `fuzz-lexical/short` as corpus replay only (974 executions at `INITED` and at the end, no search after loading) (a bounded search, not a proof); test control and PDF backend reused with identical inputs.
- Quick candidate run `20261204T042431Z-a416308f` on `d4dcd2d` (with `DISKCLONE1` and `WORKERREQ1`): 275 default and 1,065 all-feature tests, Clippy, the short concurrency suite (104 passes) and `fuzz-model-worker/short`, which searched after initialization without a finding; contracts, test control and PDF backend reused with identical inputs. Miri `model-worker` is due on the stack; it passed 6 of 6 on the change's own commit.
- Quick candidate run `20261204T054343Z-cdcd2c3d` on `6949411` (the complete content with `ENGINEREMOVE1`): 276 default and 1,066 all-feature tests, Clippy, the short concurrency suite and `fuzz-lexical/short` as corpus replay only (974 executions at `INITED` and at the end, no search after loading); contracts, test control and PDF backend reused with identical inputs. Miri `index`, `core`, `core-heavy`, `stability-state` and `model-worker` were due on the stack.
- All 14 Miri groups passed on `a740367`, the complete 0.6.14 content (nightly run `20261204T060108Z-bd2d6711`, isolated worktree).
- Deep fuzzing of all six targets on `5a6b6ab` (code equal to `a740367`), no artifact in any (bounded searches, not proofs): knowledge 148,877 executions, lexical 15,112, memory 489,128 in 1,201 s each, MCP sessions 49,050 in 601 s, model worker 21,531,006 in 901 s (run `20261204T070611Z-8f48b00c`), PDF 32,724 in 1,501 s (`20261204T083210Z-0f6abe87`); peak RSS 358 to 780 MB. Builds of the analysis agent shared the host.
- Concurrency suite repeated 25 times: 2,600 test passes, none failed (`20261204T085837Z-4b7cbac2`); stress example passed (`20261204T090501Z-cf409283`).
- Each change passed its own quick candidate run on its own commit (run identities in the hand-overs).
- Public API of the candidate `549622f` against the 0.6.13 candidate `f4c768e` (rustdoc JSON with all features, nightly, from `git archive`; paths, fields, variants, trait implementations and method signatures): 3,876 items on both sides, none added, removed or changed. The release gate repeats this against 0.6.13 from crates.io.
- Example programs of the candidate `549622f` against the 0.6.13 candidate `f4c768e`, built from both sources: the 43 examples that need neither a local model nor a timing loop. 38 run without inputs; 34 of them print byte-identical output, and 4 differ only in fields that report elapsed time and are identical once those fields are masked (a second run of the 0.6.16 candidate varies in the same fields). The other 5 stop with their usage message because they need a dataset.
- Hosted CI on commit `09a5835` (GitHub Actions run `47352560208`): `./test.sh` passed on Linux and on macOS arm64, and the minimum-Rust, local-embedding, native-worker and PDF-backend jobs passed. Only `cargo package --locked` failed in both check jobs, because it resolves `airust-pdf-backend = "=0.3.6"` from crates.io, where that version is not yet published. The release gates require all jobs green on the release commit.

## Short fuzz runs: search or corpus replay (added 2026-12-17)

A short fuzz run is a search only when its area log shows more executions at the end than at `INITED`; equal counts mean that it replayed its corpus and did not search. The counts below (at `INITED` → at the end) were read from the area logs by a review session, not by the lead developer, and take precedence over any wording above that calls a replay-only run a search "without a finding". The raw logs and run reports are unchanged.

- `1af028d4`: knowledge 2 → 10,130, searched.
- `a416308f`: model worker 2 → 2,044,059, searched.
- `c583fbda` and `cdcd2c3d`: lexical 974 → 974 each, corpus replay only.

## Known limits

- **One host.** All counts and tests ran on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.** The changes remove allocations, copies, preparations and scans; their effect on wall time was not measured.
- **Independent review** stands at 0 of 50.
