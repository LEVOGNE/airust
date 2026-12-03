# AIRust 0.6.13 validation record (in preparation)

0.6.13 follows 0.6.12 (`f95a6c0` as release candidate). It removes avoidable work from existing paths, under the owner's decision authority of 2026-11-30. One public item is new, `PdfLoader::pdf_to_knowledge_base_with_preview` (feature `pdf`); no public item was removed or changed, no stored format changed, there is no new dependency, and default features are unchanged.

The changes come from read-only scans of the web terminal, the bots, MCP, documents, snapshots, retrieval, training, cache, embeddings and learned ranking by a second automated agent, which also implemented them. The lead developer read every diff and its evidence before taking it over, and a review thread read the combined branch. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## How the changes are supported

None of these changes claims a speed gain. Each is supported by a deterministic count in separately built programs, usually A (the base), A2 (a separately compiled copy of the base, which must count the same as A) and B (the change), and by a test that compares the outputs with the previous code byte for byte or bit for bit. Every change has a deliberately wrong variant that passes the old tests and fails the new one, and a quick candidate run in its own target directory. The figures are in the [changelog](../../CHANGELOG.md); the hand-overs with the counts and the checksums of the original files are below `evidence-2026-12-03/`, one folder per change.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Knowledge files written through a buffer (`KBSAVE1`) | `e5f86dc` | extra heap per save of 2,048 examples 2,097,457 → 8,441 bytes; 1 → 137 writes | [kbsave1](evidence-2026-12-03/kbsave1/handover.de.md) |
| Cache load checks each document once (`CACHELOAD1`) | `c765d4c` | 29,610 character checks and 2,048 ID entries fewer per load | [cacheload1](evidence-2026-12-03/cacheload1/handover.de.md) |
| Bot search loads hits in groups (`BOTSEARCH1`) | `dbbf591` | 521 → 4 statements for 520 ranked hits | [botsearch1](evidence-2026-12-03/botsearch1/handover.de.md) |
| Processor bot: one transaction per pair, paged input (`PROCBOT1`) | `fb5539b` | peak heap 4,582,390 → 575,006 bytes for 2,048 pending rows; 128 → 64 commits for 64 pairs | [procbot1](evidence-2026-12-03/procbot1/handover.de.md) |
| Knowledge list pages from the slice, theme read only for settings (`WEBSMALL1`) | `8f4c974`, `c8c0c8a` | peak heap 65,981 → 445 bytes; 9 → 8 statements per question | [websmall1](evidence-2026-12-03/websmall1/handover.de.md) |
| MCP start counts metadata bytes (`MCPMETA1`) | `fedbde1` | 14,623 → 12,063 allocations, 3.44 → 1.81 MB requested for 512 entries | [mcpmeta1](evidence-2026-12-03/mcpmeta1/handover.de.md) |
| Exact ANN fallback counts while scoring (`ANNFALLBACK1`) | `0f100cf` | 200 → 100 filter checks for 100 vectors with a context | [annfallback1](evidence-2026-12-03/annfallback1/handover.de.md) |
| Context assembly keeps only used state (`CTXSEL1`) | `5e8397f`, `f72d931` | 261 → 4 allocations for 256 entries, no graph, no deduplication | [ctxsel1](evidence-2026-12-03/ctxsel1/handover.de.md) |
| Empty context requests return first (`CTXEMPTY1`) | `cda123b` | 151 allocations and 18,864 bytes fewer for 128 shared IDs | [ctxempty1](evidence-2026-12-03/ctxempty1/handover.de.md) |
| TF-IDF agents without input copies (`TFIDFDOCS1`) | `ccf7451` | 57,976 bytes fewer per full training of 64 examples | [tfidfdocs1](evidence-2026-12-03/tfidfdocs1/handover.de.md) |
| `Any` text search without a redundant token scan (`TEXTANY1`) | `89d5848` | 25,600 → 0 token visits for 100 candidates | [textany1](evidence-2026-12-03/textany1/handover.de.md) |
| Versioned snapshots without temporary vectors (`VEREXPORT1`) | `7d37efe` | extra peak 73,216 → 65,536 bytes for 192 entries and 256 heads | [verexport1](evidence-2026-12-03/verexport1/handover.de.md) |
| Rule fingerprint once per inference (`REASONFP1`) | `2058dcb` | 200 → 2 fingerprints for 100 facts and two rules | [reasonfp1](evidence-2026-12-03/reasonfp1/handover.de.md) |
| Page passages locate their page once (`DOCPAGE1`) | `16cf56f` | 22 → 11 comparisons for 1,024 pages | [docpage1](evidence-2026-12-03/docpage1/handover.de.md) |
| Semantic cache writes vectors without lookups (`CACHESEM1`) | `ee077a6` | one tree lookup per vector fewer; cache bytes identical | [cachesem1](evidence-2026-12-03/cachesem1/handover.de.md) |
| Semantic batch duplicate check borrows IDs (`SEMDUP1`) | `cb897ae` | 128 ID copies (896 bytes) fewer | [semdup1](evidence-2026-12-03/semdup1/handover.de.md) |
| Learned-ranking features borrow tokens (`LRFEAT1`) | `fa2af99` | 257 token copies and 255 bigram checks fewer for 1 query and 256 document tokens | [lrfeat1](evidence-2026-12-03/lrfeat1/handover.de.md) |
| Grouped split reads digest bytes (`LRSPLIT1`) | `e50f16a` | 120 hex formats and parses fewer for 120 examples | [lrsplit1](evidence-2026-12-03/lrsplit1/handover.de.md) |
| PDF preview and conversion from one open document (`PDF2KBONE1`) | `407df64`, `d496b11`, `25eebe5`, `ae705de` | `pdf2kb --verbose`: 2 → 1 opens, 1,828 → 914 bytes read | [pdf2kbone1](evidence-2026-12-03/pdf2kbone1/handover.de.md), [pdfpeak1](evidence-2026-12-03/pdfpeak1/handover.de.md) |

## Robustness: bounded web knowledge files

A review of the inputs that no fuzzing target covers found that `POST /api/knowledge/load` read the named workspace file completely, without a size limit. It now loads through `KnowledgeBase::load_bounded` with 64 MiB, the default limit for memory snapshots, and refuses non-regular files with 400 (`8908203`). A module test checks a file at the limit, one byte over it and a directory. The save route had no such bound, so a compact file just below the limit could be saved again as larger pretty-printed JSON that the load route then refused. Found by the review thread before any release; the save route now writes through the same bound and refuses with 400 before the file is replaced (`3523c50`). Its test saves at the compact size, one byte below the pretty size and at the pretty size, and checks the old file, the absence of a temporary file and the reload; a route that saves without the bound fails it. The same review proposed new or wider fuzzing campaigns for text-search syntax, MCP sessions over stdio and raw knowledge JSON. Three test-only changes from it are included: free text queries in the lexical campaign with phrase spans compared against a brute-force search (`FUZZTEXT1`), the exact byte limit for every raw knowledge payload (`FUZZKB1`), and the short PDF fuzzing run triggered by changes of the backend source (`FUZZTRIG1`). Each new oracle has a deliberately wrong product variant that the earlier campaign accepts and the new one rejects: a `load_bounded` that validates only examples with metadata accepts a legacy example with weight −1 ([fuzzkb1](evidence-2026-12-03/fuzzkb1/handover.de.md)), and a phrase matcher that resets its state after a match loses an overlapping span, `[(6, 13)]` instead of `[(6, 13), (10, 17)]` ([fuzztext1](evidence-2026-12-03/fuzztext1/handover.de.md)). The knowledge oracle repeats the implementation's steps and anchors against regressions; the phrase oracle comes from a brute-force search. A sixth target fuzzes MCP sessions over an in-memory transport (`FUZZMCP1`, `4ac4f6e`, `aca7986`): every answerable request must get exactly one reply with its ID, discarded raw lines none, a line the server cannot read a `-32600` error without an ID, and the two served entries must be unchanged at the end. Two wrong variants (a reply with another ID, a frame limit one byte lower) fail it. A short run of 61 s executed 2,747 sessions without an artifact, and a leak-checking replay of its 426 corpus inputs reported no leak; both are bounded searches, not proofs.

## Faults found on the branch and corrected before any release

- **A test saved knowledge files under Miri.** The interpreter cannot synchronize a directory, so the Miri group `training-properties` failed on the combined branch. The successful saves of that test now run natively only, like the other training fixtures, and its validation and error paths run in both (`c68a080`).
- **The PDF parser stayed alive while training pairs were built.** Sharing the opened document between preview and conversion made conversion borrow it, which broke the documented promise that the parser is released before the training pairs are built and raised the peak heap of a 16-page conversion from 4,961,373 to 5,692,048 bytes. Conversion now takes the document and drops it after the page visit (`25eebe5`); a test-only observer checks the lifetime (`4906602`), and the peak is back at 4,961,373 bytes. Combined preview and conversion of a 3-page PDF peaks 18,402 bytes above the earlier two-step run, because the preview's page caches stay with the one opened document.
- **The new preview method lacked the regular-file check.** For a missing file or a directory it reported a parser or I/O error instead of `InvalidPath`, unlike `pdf_to_knowledge_base`. It now checks the path before opening, and the preview callback never runs for such inputs (`ae705de`). Found by the review thread.
- **Gated on the wrong feature.** The new method was first available only with `cli`, which library users of `pdf` would not see; it is now under `pdf` (`d496b11`).

## Oracles fixed after the combined review

A read of the whole branch found no fault arising from the combination, but four tests whose expected value came from the code under test or was only printed. They now compare against fixed values taken from `f95a6c0`: the complete memory snapshot bytes, the SHA-256 of the empty and the filled semantic cache file, the fields of a known bot search hit, and the progress sequence of an exact ANN fallback (`73fb84b`, `c046ea6`, `56f7472`, `de81d4e`). Each new value passes on `f95a6c0` and on the combined branch, and a variant that the old test missed fails it. A test that hid the missing-directory case of `KnowledgeBase::save` behind an invalid example now checks that case on its own (`8767e40`).

## Checks

To be completed on the release commit. On the branch so far:

- Full profile `20261203T073148Z-48b387b9` on `de81d4e`, every check fresh: 275 default and 1,044 all-feature tests, the complete `test.sh` (1,621 test passes), Rust 1.89, the PDF backend checks, deep fuzzing of the knowledge, lexical, memory and model-worker targets, and seven Miri groups.
- Quick candidate run `20261203T091448Z-f1d9be29` on `fa35814`; all 14 Miri groups on `fa35814` (nightly runs `20261203T092826Z-a2014ec2` and `20261203T095835Z-271a4607`).
- Quick candidate run `20261203T200616Z-0ff4f06a` on `c46adc7` (the preview path check, the save test and the three fuzzing additions): 275 default and 1,049 all-feature tests, fuzz short runs of the lexical, knowledge and PDF targets.
- Quick candidate run `20261203T204738Z-2b4ab453` on `89811ed` (with `FUZZMCP1` and `WEBSAVE1`) failed in `fuzz-knowledge/short` with a libFuzzer timeout: a 3-byte input waited more than 10 seconds in `fsync` of a durable save while the shared disk was busy. Every other check of the run passed (275 and 1,052 tests, the short concurrency suite, five fuzz short runs). The repeat `20261203T214449Z-b73ff818` on `47cd007` (one Markdown file later) passed, including all six fuzz short runs; Miri `core-heavy`, `pilot` and `stability-state` passed on `47cd007` in `20261203T220139Z-f64be272`.
- `FUZZRATE1` (`99d6953`) was checked by the analysis agent in quick `20261203T221354Z-5dbb8b6f` and Miri `training-properties` on its own commit; the deep checks of the release head follow.
- Public API against `f95a6c0` (0.6.12 candidate), from the rustdoc JSON of both revisions with all features: 3,875 and 3,876 public items, exactly one added (`PdfLoader::pdf_to_knowledge_base_with_preview`), none removed or changed. The comparison renders paths, fields, variants, trait implementations and full method signatures; a copy with a renamed method and a changed parameter type was reported as one added, one removed and one changed item. The release commit repeats it against the registry package.
- Branch CI on Linux and macOS: every test passed; `cargo package` stops until `airust-pdf-backend` 0.3.6 is in the registry.

## Not part of this version

`OPT06` step 3, storing no dense vector for new web vector entries, is prepared on its own branch and waits for the owner's decision, because the stored bytes of new rows and one API output change.

## Known limits

- **One host.** All counts and tests ran on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.** The changes remove allocations, copies, statements and scans; their effect on wall time was not measured.
- **Web save status code.** The save route answers 400 for every `FileTooLarge` error, so a file-size limit of the operating system below 64 MiB (for example `RLIMIT_FSIZE`) is also reported as 400; the message that the existing file is unchanged stays correct. No second error path was added for this edge case.
- **Fuzzing on a busy disk.** The knowledge campaign saves durably for every valid input. On the shared host's rotating disk under load one input of 3 bytes took over 10 seconds in `fsync`, and the quick run `20261203T204738Z-2b4ab453` failed with a timeout in `fuzz-knowledge/short`. The repeat `20261203T214449Z-b73ff818` passed; the campaign is changed for this version so that the successful durable save runs only for a fixed share of inputs (`FUZZRATE1`).
- **Independent review** stands at 0 of 50.
