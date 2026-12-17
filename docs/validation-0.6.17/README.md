# AIRust 0.6.17 validation record (in preparation)

0.6.17 follows 0.6.16. It collects changes from the read-only scan `RESTSCAN1` of the library modules that the earlier scans had not covered ([report](evidence-2026-12-04/restscan1/RESTSCAN1-50da046.md)), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, and no stored format changes.

## How the changes are supported

Each change needs a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), a test of its own contract that already passes on the base, and a deliberately wrong variant that the new test rejects. A candidate that makes any case worse in requested bytes or peak heap is closed without adoption.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Exact matching stops after the requested number of matches (`MATCHFIRST1`) | `0f91e4a` | 1,024 entries, match in the middle: 1,024 → 513 entries visited, 9,010 → 4,922 bytes requested for an answer; first match: 1 entry; last match and no match unchanged | [matchfirst1](evidence-2026-12-04/matchfirst1/handover.de.md), [contract](evidence-2026-12-04/matchfirst1/contract.de.md) |
| Lexical coverage builds its search options once from the intersected scope (`COVERSCOPE1`) | `72e558d` | base filter of 1,024 IDs: copied IDs 2,048 → 1,024, peak heap 116,666 → 59,937 bytes; base and request filters both set: 1,025 → 1 | [coverscope1](evidence-2026-12-04/coverscope1/handover.de.md) |
| Dataset fingerprints streamed into the hash, exports bounded while writing (`CURATEJSON1`) | `59c73b3` | dataset at the 16 MiB limit: fingerprint peak heap 33,440,832 → 64 bytes, export 50,278,072 → 33,484,864, curation 83,956,159 → 33,742,925; exact limit accepted and one byte more rejected as before | [curatejson1](evidence-2026-12-04/curatejson1/handover.de.md) |
| Ideal DCG accumulated from grade counts (`IDEALDCG1`) | `f6d6a9c` | 1,024 judgments, cutoff 10: 9 → 1 allocations, peak heap 1,216 → 192 bytes; nDCG bit-identical in all 72 cases | [idealdcg1](evidence-2026-12-05/idealdcg1/handover.de.md) |
| Source binding passes on the snapshot it found (`MCPBIND1`) | `582330e` | per bound source 2 allocations and 70 bytes fewer (64 bound sources: 5,953 → 5,825 allocations), peak unchanged; unbound and unavailable sources unchanged | [mcpbind1](evidence-2026-12-05/mcpbind1/handover.de.md) |
| Feedback event IDs borrowed until a row is accepted (`FEEDBACKIDS1`) | `3d692b6` | 1,024 votes on a rejected pair: 1,067 → 43 allocations, peak heap 307,153 → 287,697 bytes; accepted: 2,283 → 1,259 allocations | [feedbackids1](evidence-2026-12-05/feedbackids1/handover.de.md) |
| Hybrid search moves the semantic context into the lexical arm (`HYBRIDCTX3`) | `bca4c56` | both arms with a filter of 1,024 IDs: 2,520 → 1,325 allocations, 145,691 → 85,171 bytes requested, peak unchanged; single-arm searches unchanged | [hybridctx3](evidence-2026-12-05/hybridctx3/handover.de.md) |

The exact matcher already returned matches in training order (sort key distance 0, then position), so stopping after the requested number gives the same answers; the fuzzy matcher still sorts. A new test pins the winner by training position against a later entry with a higher weight, with `İ` and its decomposed lower case. The coverage change uses the helper that 0.6.15 introduced for the lexical and text sources; the existing scope test rejects the wrong variant. The dataset change keeps the checksum over exactly the serialized data, which a new test recomputes from the wire format.

Web terminal: `PUT /api/settings` and the chat `/settings` command write their changes in one transaction (`SETTX1`, `86af82a`): 256 keys need one commit instead of 256, a chat command with three changes one instead of three. With an error forced on the last key, both paths count no commit and one rollback, and every stored value equals the previous state after reopening, where the previous code kept 255 and 2 of the changes; `PUT` still answers HTTP 500 with the same text and the chat its unchanged reply ([settx1](evidence-2026-12-04/settx1/handover.de.md)).

The analysis agent stopped on 2026-12-04 at about 16:00 because its workspace ran out of credits. Its committed branches `IDEALDCG1`, `CTXFORMAT1` and `FUZZDATASET1` were counted and checked by the lead developer with the agent's unchanged lab scripts; `MCPBIND1`, `FEEDBACKIDS1` and `BOTVECORDER1` were written, counted and checked by the lead developer. `MCPBIND1` rests on a precondition shown from the code: the snapshot table is keyed by each snapshot's own document ID and revision, and `passage_from_json` rejects a passage of another identity, so the removed second lookup could not fail.

Bot vector rows in a reproducible order (`BOTVECORDER1`, `6cd03d8`): `compute_tf` collects term frequencies in a `BTreeMap`, so two rebuilds of the same data store identical rows under identical IDs; before, the order followed a `HashMap` with a random seed. Scores and searches are unchanged. The counts are mixed, and this was decided before counting rather than by the no-regression rule: documents with one or two distinct terms cost 220 bytes more each (peak +220 bytes), documents with many terms less (64 documents of 64 terms: 1,909,724 → 1,613,020 bytes requested, peak 652,614 → 650,064). Adopted for reproducible databases ([botvecorder1](evidence-2026-12-05/botvecorder1/handover.de.md)).

Tests only: the knowledge fuzz target has a training-dataset mode (`FUZZDATASET1`, `a88f166`, `54845f7`), selected by the prefix `dataset:` and enabled by the fuzz feature `dataset`, which the test plan turns on for both fuzz configurations. The six versioned seeds are the same bytes that the deterministic test `dataset_import_campaign_checks_seeds_and_error_order` runs in every suite; a CI step that replayed them through the fuzz binary was dropped because the repository's GitHub token may not change workflow files. It feeds `TrainingDataset::from_json` with arbitrary text, mutated and re-signed exports and fixed seeds, and requires every accepted import to export and load again with identical bytes, fingerprint and examples; a seed with a wrong checksum and invalid metadata checks that the checksum error comes first. A deterministic test accepts an export padded to exactly 16 MiB and rejects one byte more (0.22 s, at most about 66 MB resident). The quick run on `54845f7` reached the dataset mode in `fuzz-knowledge/short`.

`HYBRIDCTX3` comes from the lead developer's own read-only pass over modules that no scan had named (hybrid fusion, retrieval citations and query analysis, rank explanations, index cursors, MCP transport); the other modules showed no candidate worth a count. Its predecessors `HYBRIDCTX1` and `HYBRIDCTX2` were closed under the no-regression rule: both kept the moved context alive until the end of the call when no lexical arm followed, which raised the peak heap of semantic-only searches (up to 61,272 → 68,960 bytes); the second failed because shadowing a variable does not drop its value.

Closed without adoption: `CTXFORMAT1` (rank 4, context formatting into one string): fewer bytes requested in every case, but the peak heap rose in three of 36 cases, up to 115,515 → 144,528 bytes for 32 long answers in sentence format, because the string grows by doubling where `join` allocated the exact length ([ctxformat1](evidence-2026-12-05/ctxformat1/handover.de.md)). `TOOLNAME1` (rank 8): the tool clone it would remove allocates nothing (static name and description, shared schemas), so there is nothing to gain. Rank 9 stays in the report.

## Test control

`TESTSCOPE1`: `src/web/**` is no longer an input of the 14 Miri groups and the six fuzz targets, because none of them can compile the web terminal (0.6.16 had to argue this by hand to skip its candidate deep checks). The new controller test passes, and two deliberately wrong variants fail it: a fuzz target that keeps `src/web/**` as input, and a Miri group that enables `web`. All 27 controller tests pass and the plan check reports the documentation in sync.

## Checks

The release gates run fresh on the release commit ([release verification](RELEASE.md)). On the branch so far:

- Quick candidate run `20261204T142257Z-5464f2c0` on `b82720a` (`TESTSCOPE1`): format, Clippy, 277 default and 1,085 all-feature tests, contracts, test control (27 tests) and PDF backend, every check executed in this fresh checkout.
- Quick candidate run `20261204T143231Z-8aa80036` on `4ad4bb7` (with `MATCHFIRST1`, `COVERSCOPE1`, `CURATEJSON1` and `SETTX1`): 278 default and 1,088 all-feature tests, format and Clippy, and `fuzz-lexical/short`, which searched after initialization without a finding, selected by the change to `src/retrieval/coverage.rs`; contracts, test control and PDF backend reused with identical inputs.
- Quick candidate run `20261205T142417Z-3808f6e1` on `54845f7` (with `IDEALDCG1` and `FUZZDATASET1`): 278 default and 1,091 all-feature tests, format, Clippy, contracts, test control, and the short areas of all six fuzz targets, all passed (PDF replayed its corpus only, the other five searched after initialization without a finding), selected by the change below `fuzz/`; PDF backend reused.
- Quick candidate run `20261205T144350Z-aa82acad` on the complete content (with `BOTVECORDER1`, `MCPBIND1` and `FEEDBACKIDS1`; recorded on the commit before the history was rebuilt without the CI step, the product code and tests are identical): 278 default and 1,094 all-feature tests, format, Clippy, the short concurrency suite and `fuzz-knowledge/short` and `fuzz-mcp/short` without a finding, selected by the changes to `src/training_pipeline.rs` and `src/mcp.rs`; contracts, test control and PDF backend reused.
- Quick candidate run `20261205T145120Z-5870d9fc` on `865a8d8` (the pushed head after the rebuild): every check reused from the run above with identical inputs; the removed CI step is not an input of any check.
- Quick candidate run `20261205T150314Z-cfac1163` on `a8fb7c2` (the complete content with `HYBRIDCTX3`): 278 default and 1,095 all-feature tests, format, Clippy and contracts; test control and PDF backend reused.
- Deep checks on `a8fb7c2`, each in an isolated worktree, all passed: all 14 Miri groups with 153 tests (`20261205T150747Z-0593eaf1`); deep fuzzing of all six targets without a crash or artifact within the budgets, which is not a correctness proof (`20261205T160930Z-57643929`: knowledge 1,201 s with 143,539 executions including the new dataset mode, lexical 1,201 s with 53,012, MCP 601 s with 49,465, memory 1,201 s with 412,017, model worker 901 s with 21,535,304; `20261205T173536Z-dcdb962f`: PDF 1,501 s with 32,998); the repeated concurrency suite (`20261205T180216Z-386a5fd0`) and the stress example (`20261205T180915Z-34ab0dba`). A first start of the chain on `865a8d8` was stopped after 70 minutes inside the Miri groups because `HYBRIDCTX3` changed the content; nothing of it is counted.
- The changes of the analysis agent up to `SETTX1` passed their own quick runs on their own commits (hand-overs); the later ones were checked by their own tests, red probes and the quick runs on the branch.
- Hosted CI on `4ad4bb7` (GitHub Actions run `47355041845`): `./test.sh` passed on Linux and on macOS arm64, and the minimum-Rust, local-embedding, native-worker and PDF-backend jobs passed. Only `cargo package --locked` failed in both check jobs, because `airust-pdf-backend` 0.3.6 is not yet on crates.io.

## Short fuzz runs: search or corpus replay (added 2026-12-17)

A short fuzz run is a search only when its area log shows more executions at the end than at `INITED`; equal counts mean that it replayed its corpus and did not search. The counts below (at `INITED` → at the end) were read from the area logs by a review session, not by the lead developer, and take precedence over any wording above that calls a replay-only run a search "without a finding". The raw logs and run reports are unchanged.

- `3808f6e1`: PDF 1,519 → 1,519, corpus replay only; the other five searched, knowledge 7 → 8,762.
- `8aa80036`: lexical 974 → 3,303, searched.
- `aa82acad`: knowledge 247 → 4,473 and MCP 429 → 4,543, searched.

## Known limits

- **One host.** All counts and tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
