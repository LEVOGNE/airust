# AIRust 0.6.12 validation record

0.6.12 follows 0.6.11 (`693b6d1`), under the owner's decision authority of 2026-11-30. Five changes remove avoidable work from the web terminal and its bots, three remove allocations from memory snapshots and PDF text cleaning, and one bounds the PDF backend's recovery from damaged content streams, a fault the release's own fuzzing gate found. No public item and no stored format changed, there is no new dependency, and default features are unchanged. The optional PDF backend is published as 0.3.6.

The changes are the project's own work: the lead developer and a second automated agent implemented them, and the lead developer read every change before it was taken over. The measuring rule was read before freezing by a second, read-only instance of the lead developer. This is not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. The data disk is a rotating disk.

## Web terminal: vector search and insertion skip the stored dense vectors (measured)

Commit `eb37994`, work item `OPT06` step 2.

- **Problem.** Every entry of a vector collection stores `embedding_json`, a dense TF-IDF vector over the vocabulary at the time of insertion. Scoring computes its vectors from the text and never reads it, and neither does the computation of a new entry's vector, but the search route and the insertion route loaded it for every entry of the collection, together with `created_at`, which follows it in the record. The fixture of 2,000 entries with 40 words each is a file of 102.7 MB; a probe on an identically generated file counted 100.7 MB of stored vectors and 0.5 MB of text.
- **Change.** Both routes read ID, collection, text and metadata through a crate-internal query. Stored bytes, public functions and the list route, which still returns every column, are unchanged.
- **Tests.** A route test adds ten entries (empty text, punctuation only, Unicode, repeated words, a duplicate), checks that the internal query returns the same rows without the two columns, and compares every search result (entry IDs, score bits, text, metadata) with the result computed from the full rows.

### Measurement

[Rule](evidence-2026-12-02/web-vector-read/RULE.md) frozen at 23:18:59 on 2026-12-02 (manifest `06c641b5…`, 15 files), before the first sample of the frozen programs. One release binary links three copies of the library from separate source identities: A = `e4dd54f` (before the change), A2 = the same commit compiled separately (control), B = `458baf9`. Each arm calls the public route functions on its own state. Four synthetic collections: 100, 500 and 2,000 entries of 40 words, and 500 entries of 300 words.

- **Search (8 cells):** two queries per collection, one with frequent words and one without any known word. Every sample is a complete route call that reads the collection from SQLite into new allocations. Five processes, 120 rounds each, the arms in all six orders equally often.
- **Insertion (4 cells):** one new entry per round into each arm's own copy of the collection; the call is timed with its commit, and reading the stored vector back and deleting the entry lie outside the clock. Five processes, 36 rounds each.
- **Decision values:** per process the median and p95 of each arm, per cell the median over the five processes of the ratios. Control band 0.92 to 1.08; limits for B/A: search median 1.03 and p95 1.08, insertion median 1.10; a gain is stated only at 0.80 (search) or 0.90 (insertion) and below. The two routes are decided separately.
- **Control pilot:** because an offset from code placement would be the same in every process of one binary, one process of the frozen programs ran first and only A and A2 were read (23:19 to 23:23). The control medians of the eight search cells lay between 0.9999 and 1.0061, and A and A2 allocated the same bytes. The main series ran unchanged from 23:23 to 23:54; 1-minute load before each process 1.1 to 1.9, which is the preceding process of the series itself.

Every search sample returned identical hits and score bits in all three arms, every inserted entry stored identical `embedding_json` bytes, and the fixture files had the same SHA-256 after every process.

| Search cell | A | B | B/A median | B/A p95 | A2/A median |
| --- | ---: | ---: | ---: | ---: | ---: |
| 100 entries, frequent words | 1.24 ms | 0.98 ms | 0.787 | 0.777 | 1.005 |
| 100 entries, unknown word | 1.20 ms | 0.93 ms | 0.781 | 0.781 | 1.008 |
| 500 entries, frequent words | 10.34 ms | 4.79 ms | 0.464 | 0.465 | 1.006 |
| 500 entries, unknown word | 10.32 ms | 4.75 ms | 0.461 | 0.463 | 1.005 |
| 2,000 entries, frequent words | 62.38 ms | 21.51 ms | 0.346 | 0.341 | 1.002 |
| 2,000 entries, unknown word | 63.05 ms | 21.66 ms | 0.344 | 0.340 | 1.002 |
| 500 long entries, frequent words | 50.62 ms | 37.61 ms | 0.746 | 0.746 | 1.002 |
| 500 long entries, unknown word | 50.21 ms | 37.35 ms | 0.743 | 0.742 | 1.002 |

The control's p95 ratios lay between 0.984 and 1.007. The search route keeps the change: all eight cells are decided, none regresses, and each is a gain under the rule. Bytes allocated by Rust code during one search, counted with dhat (A and A2 equal, both counts equal): 1.83 MB to 1.13 MB at 100 entries, 17.0 MB to 5.4 MB at 500, 120.6 MB to 19.9 MB at 2,000 and 69.2 MB to 36.0 MB for the long entries. Memory that SQLite allocates in C is not counted.

| Insertion cell | A | B | B/A median (five processes) | A2/A median (five processes) |
| --- | ---: | ---: | ---: | ---: |
| 100 entries | 123.5 ms | 133.7 ms | 1.080 (0.917 to 1.084) | 0.995 (0.910 to 1.089) |
| 500 entries | 156.1 ms | 133.8 ms | 0.906 (0.800 to 0.928) | 0.929 (0.868 to 1.000) |
| 2,000 entries | 223.1 ms | 178.3 ms | 0.824 (0.761 to 0.887) | 1.001 (0.953 to 1.109) |
| 500 long entries | 195.1 ms | 189.4 ms | 0.970 (0.941 to 1.000) | 1.000 (0.971 to 1.055) |

The insertion route keeps the change under the rule: the four control medians are inside the band and no cell exceeds 1.10. A gain is stated for 2,000 entries only (0.824; all five processes between 0.761 and 0.887).

**What the insertion cells cannot resolve.** The medians of an insertion move in steps of about 11.1 ms (122.7, 133.8, 144.9 ms and so on), one revolution of the disk: a commit waits for whole revolutions, and how many depends on where the arm's database file lies. That offset is the same for all 36 samples of a process, so the cell rests on five files per arm, not on 180 samples. The control shows the size of the effect: in the 100-entry cell the copy A2 lay between 0.910 and 1.089 of A across the five processes, the same span as B (0.917 to 1.084). The 1.080 of that cell is therefore one revolution in three of five processes and not a measured cost of the change, which there reads about 0.7 MB less than before; a difference below one revolution, about 9 % of such a call, is not decidable on this disk. For 500 entries the control median (0.929) lay 0.9 points inside the band. The rule estimated the spread of these cells from the samples and expected about 2.5 %; that estimate was wrong, and the lead developer's error. For a later rule the commit has to be kept out of the timed part or the number of fresh files raised.

**Which code the figures describe.** These insertion cells were measured on `458baf9`. `compute_embedding_for_storage` changed afterwards in `4cc55dd` (counted in the section below); the insertion route of the release was not timed. The search route is unchanged from `458baf9` up to the release commit, function by function (`vector_search`, `Database::vector_entries_for_scoring`, `Database::open`, `similarity_search` with `SparseTerms::new`, `dot` and `magnitude`, and the tokenizer), and that state was compiled with the same rustc 1.100.1 (`20ddd0171`) as the measurement; its figures are reused, not repeated. This comparison is repeated by `git diff 458baf9 <release commit>` over those functions before publication.

Evidence: [frozen manifest](evidence-2026-12-02/web-vector-read/frozen.sha256), [program](evidence-2026-12-02/web-vector-read/program-main.rs.txt), [evaluation under the rule](evidence-2026-12-02/web-vector-read/result.json), [pilot](evidence-2026-12-02/web-vector-read/pilot-result.json), [recomputation by the lead developer with per-process values](evidence-2026-12-02/web-vector-read/lead-recompute.json), [ledger](evidence-2026-12-02/web-vector-read/ledger.json). The raw sample files stay local, pinned by [their SHA-256 sums](evidence-2026-12-02/web-vector-read/raw.sha256).

Synthetic collections on one host; real collections differ in text length and vocabulary, and the gain grows with the size of the stored vectors, which grows with the vocabulary.

## Web terminal: the bot vector table is rebuilt in one transaction (corrected, measured)

Commit `458baf9`, work item `BOTVEC1`.

- **Problem.** `VectorDB::rebuild_all` cleared the `vectors` table in one commit and then inserted every term row in a commit of its own. A failure in between left a partial table, and every row paid a write to disk.
- **Change.** The rows are computed first, outside the database lock, and the deletion and all insertions run in one immediate transaction. On failure the previous rows stay.
- **Tests.** One module test rebuilds the same data with the previous row-by-row procedure and compares the stored rows (source, term, score bits), the counts and the highest row ID. A second forces a failure on one term with a temporary trigger and expects the previous rows; on the previous code it fails, with 5 of 37 rows left.
- **Measured** in the same series, one process, six rebuilds per arm in the six orders, identical rows in all arms after every rebuild:

| Approved items (term rows) | A | B | B/A | A2/A |
| --- | ---: | ---: | ---: | ---: |
| 4 (125) | 16.2 s | 0.139 s | 0.0085 | 0.960 |
| 8 (251) | 33.2 s | 0.139 s | 0.0042 | 0.906 |

A pays about 130 ms per row on this host's rotating disk, B one commit for the table; on a disk with fast commits the ratio is smaller. The time grows with the number of term rows in A and stayed flat in B for these sizes.

## Web terminal: retraining without a copy of the knowledge base (counted)

Commit `f5b7442` (branch commit `f73f324` of the analysis agent), work item `WEBTRAIN1`.

After every change of the knowledge (adding, importing, deleting, loading, a PDF upload, approving bot data) nine call sites copied every training example before retraining the agents, while holding the write lock. They now lend the knowledge base's own examples to the agents; `AppState::train_all` keeps its signature. Counted with dhat in the development profile for 512 examples and four agents, in separately built programs: the peak live heap of the call is 6,140,378 bytes in A and in its copy A2 and 5,475,802 bytes in B, so the heap above the level before the call falls from 1,329,152 to 664,576 bytes. The transcripts of a route sequence (answers of the four agents with confidence bits and metadata, first chat answer, a duplicate question with different weights, a partial failure when approving bot data, deletion and restart) are identical between base and candidate. No time was measured. [Evidence](evidence-2026-12-02/web-scan/webtrain1-handover.de.md).

## Web terminal: a new vector entry tokenizes each stored text once (counted)

Commit `4cc55dd` (branch commit `00ebbaf`), work item `VECTOK1`.

`compute_embedding_for_storage` built the vocabulary and the document frequencies in two passes and tokenized the new text three times: 2N+3 tokenizer runs for N existing entries. It now needs N+1 (counted in lab copies for N = 0 to 9: 3, 5, … 21 against 1, 2, … 10). The stored vector keeps its term order and its floating-point operation order; ten stored values are byte-identical between base and candidate, and the route test now takes its expected value from the previous public functions, not from the changed one. A deliberately wrong variant, which adds the term count instead of one to the document frequency, fails on a text with a repeated word. No time was measured; the insertion measurement above was taken before this change. [Evidence](evidence-2026-12-02/web-scan/vectok1-handover.de.md).

## Crawler bot: one request per page (changed behaviour)

Commit `7e56e90` (branch commit `fbcd79f`), work item `CRAWL1`, with the lead developer's decision on the behaviour.

In `links_follow` mode the crawler requested every page below the depth limit twice: once for the text it stores and once more for the links, parsing the HTML both times. Links now come from the response whose text is stored. This is a change of behaviour for pages whose content differs between two requests: the crawler used to follow the links of a second response whose text it never stored, and when that second request failed it followed none. Unchanged: only links on the same host count, the first 100 of them are considered before the check for visited pages, pages are visited in the same order, the depth and page limits hold, and every requested URL passes the public-network check. The test seam that serves fixture pages exists only in test builds and sits behind that check. The new test fails on the previous code, which requests `/` twice and follows the link of the second response. [Evidence](evidence-2026-12-02/web-scan/crawl1-handover.de.md).

## PDF backend 0.3.6: linear bound on recovery from damaged content streams (found by fuzzing)

Commit `fdea804` (branch commit `aa1bd643` of the analysis agent), version commit `6676b0d`, work item `PDFSLOW1`.

- **Found.** The quick candidate run on the first version commit `66f45d1` (`20261202T230001Z-ea001c07`) failed in `fuzz-pdf/short` only, during the replay of the PDF corpus (5,217 executions at `INITED` and at the end; that run did not search after loading): libFuzzer retained a slow unit of 11,391 bytes with one page, 7.1 to 7.4 s per run under ASAN on a quiet host and about 160 ms per page call in a release build. The PDF path had not changed since v0.6.11, so 0.6.11 and earlier versions have the same fault. The release was stopped until it was fixed.
- **Cause.** After a scan for a closing delimiter failed, the content parser skipped one byte and tried again, and the fast parser and the general lexer each scanned to the end of the stream again; text-span extraction and character extraction repeat the parse. For the 16,384 decoded content bytes of the slow unit the analysis agent counted about 94 million failed-scan steps, against 32 for a harmless page of the same size. The existing limits (consecutive errors, operator count) do not bound the sum, so the work grows with the square of the stream length. The web terminal accepts PDF uploads of up to 8 MB.
- **Change.** Each content traversal, including a nested Form, gets an allowance of 16 times the stream length plus 65,536 steps of failed scans for literal and hex strings, arrays, dictionaries, inline images and operand runs. Successful scans spend nothing. Below the allowance the code behaves exactly as before; when it is spent, the next failed scan ends the stream regularly, and the operators already read are kept, without an error. The change is in the copied upstream backend, recorded in its patch and provenance manifest; the provenance check covers 381 upstream files and 7 maintained paths. A rejected alternative, an error once a work budget is spent, would have failed whole imports on text-rich valid pages if the budget was too low.
- **Equality.** All 17 page texts, exit codes and error outputs of the 14 reference PDFs in the repository are byte-identical between the previous and the new backend ([comparison](evidence-2026-12-03/pdf-literal-recovery/reference-comparison.json)). The only difference found is the fuzzing input itself: 50 instead of 57 bytes of text on its page, the same on a second call. The historical set of 134 malformed inputs and the large reference manuals used for earlier backend versions are not on this host and were not compared.
- **Bound, counted.** On constructed one-page PDFs with 2,000 to 32,000 unclosed parentheses (streams of 4 to 64 KB) the new backend reports its failed-scan steps; they grow linearly and end just above the allowance (136,306 steps at 4,088 bytes, 1,216,456 at 64,088 bytes), and the extracted text equals the previous backend's. For plausibility only, one call each in a release build: the previous backend took 6.2, 18.5, 60.1, 218.8 and 730.7 ms, four times as long per doubling; the new one 1.0 to 2.8 ms ([script](evidence-2026-12-03/pdf-literal-recovery/scale-make.py.txt), [result](evidence-2026-12-03/pdf-literal-recovery/scale-result.txt)). The slow unit needs 348,728 counted steps per text pass against an allowance of 327,680, and 1.65 ms instead of 157 ms.
- **Tests.** Two backend regressions use the step counter as their oracle: one on the fuzzing input, now a fixture of the backend's tests and an extra corpus source of the PDF fuzz target, and one on four stream lengths. A deliberately wrong variant that ends every stream at once fails the text test. The repaired input passed the PDF corpus replay of `fuzz-pdf/short` on the candidate; that short run did not search after loading its corpus. [Cause analysis](evidence-2026-12-03/pdf-literal-recovery/cause-analysis.de.md), [hand-over](evidence-2026-12-03/pdf-literal-recovery/pdflit1-handover.de.md).

The bound covers repeated scanning; it is no general time limit for layout, decompression or extraction. Untrusted PDFs still belong in the supervised worker jobs with a deadline that the documentation describes.

## Memory snapshots written and loaded with fewer allocations (counted)

Commits `b2e4bac` (`MEMSAVE1`) and `cbbc155` (`MEMLOADSET1`), branch commits `bcddc07d` and `c89c3322`.

- **Writing.** `MemoryStore::to_json` and `to_json_with_limit` built an owned copy of every record's provenance and claims before serializing. They now serialize the records in place; `Statement` and the stored claim have the same fields in the same order, and a module test compares the bytes with the previous owned form, including float metadata, provenance, supersession, a pinned record and the limit errors at, one below and inside the inner snapshot. DHAT, 2,048 records, separately built programs, the previous code and its copy counting the same: allocations per write 8,414 to 29 without claims and 36,063 to 30 with four claims; heap above the level before the call 1,960,329 to 1,572,864 bytes and 3,827,542 to 2,621,440 bytes.
- **Loading.** The check that records and metadata name the same IDs compared every metadata key against a temporary set of the live IDs; it now compares the two ID sequences, which are both sorted by ID. A new test covers a removed, a replaced and an added ID with the record limit exceeded at the same time; errors and their order are unchanged. 191 fewer allocations (103,552 bytes) per load of 2,048 records; peak heap unchanged without claims and 38,016 bytes lower with four. The new test takes 11.5 s under Miri.
- A deliberately wrong variant of each fails its test (only the first claim written; only the number of IDs compared). [Hand-overs](evidence-2026-12-03/core-counts/).

## PDF text cleaning keeps unchanged text (counted)

Commit `943245e` (branch commit `7b676f62`, `PDFCLEAN1`). The two whitespace rules of the cleaning step copied the page into a new string even when they matched nothing; the copy is now made only when a rule matches. Cleaned text and serialized training examples are byte-identical, tested with ligatures, combining marks, hyphenation, CRLF, page numbers and chunk boundaries. DHAT per page of 4.4 KB: two allocations and 8,704 to 9,472 bytes less; where the line-break rule matches, the peak heap of the call is 256 bytes higher, because the regex result keeps its larger buffer.

## Set aside: postings keyed by ordinals (`OPT03` stage 3)

Not part of this release. The product branch is correct and accepted by the review, and a deterministic count puts the whole index on the base corpus at 0.79 (0.81 with `shared-index`) of today's heap, but two control pilots could not hold a band of 3 % for short operations on this host, so its time cost is not decidable. Record: [measurements of 2026-12-02](../measurements/optimization-2026-12-02/README.md).

## MCP Registry entry (prepared, not yet published)

The README carries the visible line `mcp-name: io.github.LEVOGNE/airust`, and `server.json` describes the entry for the official MCP Registry (schema 2025-12-11). The registry verifies a crate by reading the README that crates.io renders for the published version and searching it for this token followed by a boundary; crates.io removes HTML comments, so a hidden line would not count. This was read from the registry's documentation and validator source at commit `0a04a16817d4` (2026-12-01), and the same two requests were replayed against the published 0.6.11: they return the rendered README (24,255 bytes), which has no such line, so the entry needs a published 0.6.12.

`scripts/check_support.py` now fails when a version in `server.json` (server, package, pinned install commands, or the release tag of an MCPB package) differs from the crate version, when the README line is missing, hidden in a comment, written in another case or glued to further name characters, when the description exceeds the registry's 100 characters, or when no package is listed. Fourteen probes on copies of the repository gave the expected result: the unchanged state and an added MCPB package with this release tag pass, twelve wrong variants fail with their own message. `server.json` validates against the official schema without an error.

State of the registry on 2026-12-15, read from its public API at 20:00 and again at 22:52 UTC: a search for `airust` returned no server, and the direct lookup of `io.github.LEVOGNE/airust` answered 404 `Server not found`; a control search returned servers, so the empty result is not an outage. The entry does not exist yet, and every document says so in the future tense until a recorded lookup shows it ([evidence](evidence-2026-12-15/mcpreg/README.md)). The guard was tightened on the same day. It now also requires the fixed server name, a cargo package identifier equal to the crate name, at least one `cargo install` command, and for every install command it recognizes the pin `--version <crate version>` together with `--features mcp` and `--bin airust-mcp`. Its reach: it checks text patterns and substrings in `server.json`, not a parsed argument list; `docs/MCP.md` is not part of the install check; an MCPB package next to the cargo package passes when its URL holds the matching release tag, an entry with MCPB alone fails on the required `cargo install` command, and other package types get the general version check only. If the owner chooses MCPB alone, the guard has to change first. `tests/check_support_test.py` runs the guard on a copied tree with the suite (`test.sh`) and in the `contracts` area of the test plan: the current entry passes, and a wrong server name, cargo identifier, version, missing version pin, missing `mcp` feature, missing `airust-mcp` binary or missing visible README line fail. On the guard before the change five of the eight tests failed (name, identifier, pin, feature, binary), and version and README line were already checked; this red probe ran in a terminal and is not kept as a raw log. The demo recording in the README uses the tag URL like the logo, so the embedded crate documentation does not depend on `master`; until the tag `v0.6.12` exists, that image is not reachable, also on GitHub's own rendering of the branch. Quick candidate runs on the branch, both with exit code 0 and no entry in `gaps`: `20261215T200133Z-d1313f04` on `646f1e9` (271 default and 1,019 all-feature tests, format, Clippy and contracts executed) and `20261215T225235Z-7c9c7a62` on `eb9b53e` (contracts with the new tests and the controller executed, the rest reused from the first run with identical inputs); the controller of 0.6.12 selects no risk checks on a clean HEAD, and the branch is not merged into `work-0.6.12` yet.

Open and stated as such: the package type is not decided. A crate entry cannot express Cargo features, and `cargo install airust` without features builds the library, prints a warning and installs no executable (observed with 0.6.11, exit code 0); the executable is `airust-mcp` and needs `--features mcp`. The `packages` section in `server.json` is therefore a proposal. Nothing was sent to the registry, and no client was tested against an entry.

## Clippy of Rust 1.101 (source order and one closure)

The hosted CI installs the current stable toolchain, since 2026-12-22 rustc 1.101.0. Its clippy failed the jobs `checks` and `macos-checks` on the first release commit 676fbbf (run 52798539751) with `items_after_test_module` in `src/matching.rs`. The local test control uses rustc 1.100.1 and did not report it, so 676fbbf is not released and all gates run again on the new release commit.

- `src/matching.rs`: the test module `bounded_tests` moved to the end of the file; no other change.
- `src/quality.rs`: `recall_at_k` uses `bool::then_some` instead of `bool::then` with a closure (`unnecessary_lazy_evaluations`, reported only with the feature `quality-gates`). The eager `f64` division cannot panic, and its value is discarded when there are no relevant judgments, so the result is unchanged.

On 2026-12-31 all 15 `cargo clippy` invocations of `test.sh` were run with `cargo +1.101.0` in a clean worktree: 12 passed at once, the 3 with `quality-gates` (`--all-features`, `quality-gates`, `training-pipeline`) failed on `src/quality.rs` and passed after the change; `cargo fmt --package airust -- --check` passes. The CI is still not pinned to a toolchain (open as `CITOOL1`).

## Checks

The gates are listed in the [release verification](RELEASE.md); the run identities and counts of every gate will be in the release manifest on the release page once the version is published. Neither the tag `v0.6.12` nor `pdf-backend-v0.3.6` exists yet, and no gate has run on a release commit.

On the release candidate `f95a6c0`:

- Quick candidate run `20261203T010404Z-446e4871`: format, both Clippy sets, 271 default and 1,019 all-feature tests (3 ignored), contracts, the PDF backend (16 tests) and the short fuzz areas of all five targets, executed: PDF, lexical and knowledge replayed their corpora only (5,219, 2,377 and 1,005 executions at `INITED` and at the end), memory and model worker searched after initialization without a finding (4,534 to 7,623 and 15,529 to 1,819,880); the controller check reused with identical inputs. The first candidate `66f45d1` had failed this run in `fuzz-pdf/short` (`PDFSLOW1`); the second, `c50c679`, passed it before the dependency update.
- Full profile `20261203T021407Z-be1a5954` in an isolated checkout, every check fresh: the regular default areas of the quick run (the full profile runs no short configuration) plus the complete `test.sh` suite (1,587 test passes, 3 ignored), Rust 1.89, the backend's `c-api`, provenance and 1.89 checks, deep fuzzing of four targets (15 to 20 minutes each, no artifact within the budgets, not a correctness proof), the stress example and six Miri groups. A first full run was lost when the session that started it ended; it left no run record and is not counted.
- Nightly run `20261203T035514Z-0942f7b1` (focus Miri): the remaining eight Miri groups, among them `core` (27 tests), `core-heavy` (2), `index` (41) and `memory` (17); with the six groups of the full run all 14 groups passed on this commit.
- Nightly run `20261203T045435Z-45998e00` (focus fuzzing): deep fuzzing of the PDF target for 26 minutes with the slow unit of `PDFSLOW1` in its corpus, no artifact within the budget (not a correctness proof). Nightly run `20261203T052046Z-9fedb83c` (focus concurrency): the concurrency suite repeated, 2,550 test passes (50 ignored by design).
- RustSec with the advisory database of 2026-12-03: no known vulnerability in the three lock files; warnings for the unmaintained `chrono`, `paste`, `ttf-parser` and, in the backend, `anymap2`. Every earlier `pin-project-lite` version was yanked on 2026-12-02, so all three lock files use 0.2.19.
- PDF backend 0.3.6 from a clean clone of `f95a6c00b74660b69527e3b453f6900cd9ecf0f5` (the source commit recorded in the crate's `.cargo_vcs_info.json`): package built, its 16 regressions passed from the extracted package, the `c-api` check and Rust 1.89 passed, the provenance check passed, dry run passed. Branch CI on `f95a6c0`: the backend job passed; the AIRust jobs passed every test on Linux and macOS and stopped at `cargo package`, which needs the backend in the registry.
- Package checks before publication. Because the backend 0.3.6 could not yet be published (the registry token lacked the right for it), AIRust was packaged from the clean clone against a local copy of the registry that holds every locked dependency and the checked backend crate `eb7bcf2f…`; the package lockfile records the backend with that registry checksum. The package (`airust-0.6.12.crate`, 3,288 intended files, 20.5 MB before compression) passed `scripts/check_package.py` and its own verification build. The final package is built again from the release commit after the backend is published and compared with this one: the expected differences are listed one by one (so far the root `README.md`, which already changed between `f95a6c0` and `af68171`, the Markdown below `docs/`, the release date and the approved MCP Registry change), everything else is compared byte for byte, and every difference that is not listed blocks. In the comparison with 0.6.11 the known `PDFSLOW1` difference of the fuzzing input (50 instead of 57 bytes of text on its page) is an expected deviation, as in the advance receipt.
- Extracted-package consumers, with the consumer projects pointed at the checked backend crate: 38 steps passed, none failed. They cover the README, memory guide, marker and three quickstart examples, the tracked-ID bound, snapshot limits and float metadata with Rust 1.89 and 1.92; snapshot compatibility with 0.6.11 from crates.io in both directions (0 of 4 floats changed on load); the real native worker and pool with Rust 1.92; a web consumer built once against 0.6.11 and once against the package, whose outputs were byte-identical for 28 searches with score bits, the stored vectors of 46 entries and the rebuilt bot vector table, also when each version read the other's database; and a PDF consumer whose page texts and training examples were identical for 16 of 17 PDFs, the exception being the fuzzing input of `PDFSLOW1` (50 instead of 57 bytes on its page), and whose constructed damaged 64 KB page took 2.5 ms instead of 1,116 ms (one call each, plausibility only).
- Start guides (DOC1) executed verbatim against the extracted package by the analysis agent: 48 of 48 steps with Rust 1.89 and with 1.92. Five registry steps per toolchain (`cargo add airust@0.6.12` twice, `cargo install` three times) cannot run before publication; they ran with equivalent manifest entries and `cargo install --path --locked` and are repeated against the registry after publication.

## Web binary size and idle memory on Linux (measured)

Under the frozen SIZE1 rule of 0.6.11 (rule and script byte-identical), on `f95a6c0` from `git archive`: the stripped web binary has 16,327,272 bytes (0.6.11: 16,319,464), and five fresh server processes used 13,988 to 14,412 KiB when idle, median 14,252 KiB (0.6.11: 14,048 KiB); all five processes were valid, at a 1-minute load of 6.7 to 9.9 from other test runs. The README figures of about 16 MB and 14 MB stay.

## Known limits

- **One host, synthetic data.** The measurements come from the shared Linux x86_64 development host with a rotating data disk; macOS arm64 runs in hosted CI only and was not timed. Windows and Intel macOS are not covered.
- **Insertion.** A gain is shown for 2,000 entries only; below that the cells cannot resolve differences smaller than one disk revolution per call.
- **Web terminal.** No browser end-to-end test exists; the host has no browser installed. The crawler was tested against fixture pages, not against live sites.
- **PDF backend.** Byte equality was checked on the 14 reference PDFs of the repository only; the historical malformed set and the large manuals of earlier backend validations are not on this host. A damaged page can lose text after its first unclosed delimiter once the allowance is spent.
- **Independent review** stands at 0 of 50, and no independent timed onboarding exists.
