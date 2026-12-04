# AIRust 0.6.17 validation record (in preparation)

0.6.17 follows 0.6.16. It collects changes from the read-only scan `RESTSCAN1` of the library modules that the earlier scans had not covered ([report](evidence-2026-12-04/restscan1/RESTSCAN1-50da046.md)), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, and no stored format changes.

## How the changes are supported

Each change needs a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), a test of its own contract that already passes on the base, and a deliberately wrong variant that the new test rejects. A candidate that makes any case worse in requested bytes or peak heap is closed without adoption.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Exact matching stops after the requested number of matches (`MATCHFIRST1`) | `0f91e4a` | 1,024 entries, match in the middle: 1,024 → 513 entries visited, 9,010 → 4,922 bytes requested for an answer; first match: 1 entry; last match and no match unchanged | [matchfirst1](evidence-2026-12-04/matchfirst1/handover.de.md), [contract](evidence-2026-12-04/matchfirst1/contract.de.md) |
| Lexical coverage builds its search options once from the intersected scope (`COVERSCOPE1`) | `72e558d` | base filter of 1,024 IDs: copied IDs 2,048 → 1,024, peak heap 116,666 → 59,937 bytes; base and request filters both set: 1,025 → 1 | [coverscope1](evidence-2026-12-04/coverscope1/handover.de.md) |
| Dataset fingerprints streamed into the hash, exports bounded while writing (`CURATEJSON1`) | `59c73b3` | dataset at the 16 MiB limit: fingerprint peak heap 33,440,832 → 64 bytes, export 50,278,072 → 33,484,864, curation 83,956,159 → 33,742,925; exact limit accepted and one byte more rejected as before | [curatejson1](evidence-2026-12-04/curatejson1/handover.de.md) |

The exact matcher already returned matches in training order (sort key distance 0, then position), so stopping after the requested number gives the same answers; the fuzzy matcher still sorts. A new test pins the winner by training position against a later entry with a higher weight, with `İ` and its decomposed lower case. The coverage change uses the helper that 0.6.15 introduced for the lexical and text sources; the existing scope test rejects the wrong variant. The dataset change keeps the checksum over exactly the serialized data, which a new test recomputes from the wire format.

Web terminal: `PUT /api/settings` and the chat `/settings` command write their changes in one transaction (`SETTX1`, `86af82a`): 256 keys need one commit instead of 256, a chat command with three changes one instead of three. With an error forced on the last key, both paths count no commit and one rollback, and every stored value equals the previous state after reopening, where the previous code kept 255 and 2 of the changes; `PUT` still answers HTTP 500 with the same text and the chat its unchanged reply ([settx1](evidence-2026-12-04/settx1/handover.de.md)).

Assigned to the analysis agent and not yet adopted: `FUZZDATASET1` (a dataset mode in the knowledge fuzz target), `CTXFORMAT1` (rank 4), `IDEALDCG1` (rank 5), `MCPBIND1` (rank 6, the source lookup reuses the snapshot that the binding found), `FEEDBACKIDS1` (rank 7), `TOOLNAME1` (rank 8) and `BOTVECORDER1`. Rank 9 stays in the report.

## Test control

`TESTSCOPE1`: `src/web/**` is no longer an input of the 14 Miri groups and the six fuzz targets, because none of them can compile the web terminal (0.6.16 had to argue this by hand to skip its candidate deep checks). The new controller test passes, and two deliberately wrong variants fail it: a fuzz target that keeps `src/web/**` as input, and a Miri group that enables `web`. All 27 controller tests pass and the plan check reports the documentation in sync.

## Checks

The release gates run fresh on the release commit. On the branch so far:

- Quick candidate run `20261204T142257Z-5464f2c0` on `b82720a` (`TESTSCOPE1`): format, Clippy, 277 default and 1,085 all-feature tests, contracts, test control (27 tests) and PDF backend, every check executed in this fresh checkout.
- Quick candidate run `20261204T143231Z-8aa80036` on `4ad4bb7` (with `MATCHFIRST1`, `COVERSCOPE1`, `CURATEJSON1` and `SETTX1`): 278 default and 1,088 all-feature tests, format and Clippy, and `fuzz-lexical/short` without a finding, selected by the change to `src/retrieval/coverage.rs`; contracts, test control and PDF backend reused with identical inputs.
- Each change passed its own quick run on its own commit (hand-overs).
- Hosted CI on `4ad4bb7` (GitHub Actions run `47355041845`): `./test.sh` passed on Linux and on macOS arm64, and the minimum-Rust, local-embedding, native-worker and PDF-backend jobs passed. Only `cargo package --locked` failed in both check jobs, because `airust-pdf-backend` 0.3.6 is not yet on crates.io.

## Observed, not assigned

- **Bot vector rows are stored in a random order.** `VectorDB::rebuild_all` inserts the terms of each document in the iteration order of a `HashMap` with a random seed, so two runs of the same build store the same rows (source, term, score) under different row IDs. Searches and scores are unaffected; a release consumer of 0.6.16 compares these rows as a set. Sorting the terms would make the database reproducible at the cost of one sort per document; it is recorded as `BOTVECORDER1` and not scheduled.

## Known limits

- **One host.** All counts and tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
