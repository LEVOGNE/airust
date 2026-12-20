# Optimization measurements of 2026-12-02

`OPT14`: scoring long queries from the posting merge, and `OPT03` stage 3: storage forms for postings. For `OPT14` two candidates, each measured once under a rule frozen before its first sample, with a control arm. Neither is adopted. The series also showed a measurement artifact of the method itself, which a third series without candidates examined (`MEAS1`).

The candidates and measuring programs were written by a second automated agent. The lead developer and a review thread read and confirmed each rule before its run and recomputed the deciding figures from the raw samples. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents; both series ran in windows without other measurements, at a 1-minute load below 1.2. The frozen rule texts are in German and kept as frozen (`rule-frozen.de.md`); host paths and internal thread names in the copies are replaced by placeholders, and the checksum lists refer to the original files. Relative links inside a frozen rule text point into the lab directory it was frozen in: in `postings-forms/rule-frozen.de.md` the driver, evaluation and program are here as `measure.py.txt`, `auswerten.py.txt` and `lab-main.rs.txt`, while the earlier rule `../postings/MESSREGEL.md`, the `correctness/` protocol and the Rust sources stayed in the lab; the frozen text is not changed, so that its checksum holds. Raw per-process files stay local, pinned by their SHA-256 sums.

## The question

In the MCP phase profile of 2026-12-01 the search itself took 0.41 ms for one query word and 21.4 ms for 32 words on 20,000 records. For 3 to 32 query terms the index merges the postings lists through a heap and keeps only the IDs; scoring then looks up every query term in every candidate's term table, 32 tree lookups per candidate for 32 terms, although the postings already hold each term frequency.

## Candidate B (rejected)

Directory: [candidate-b](long-query-scoring/candidate-b/). Rule `34c7ca70…`, version 2, frozen at 2026-12-02T01:41:14Z after the review thread asked for four changes before any sample; A = `1bfbdee`, A2 = a byte-identical copy of A's program, B = `16301c4`.

In OPT12 the search itself took 0.41 ms for one word and 21.4 ms for 32 words on 20,000 records. For 3 to 32 query terms, the search merges the postings lists through a heap and keeps only the IDs; scoring then looked up every query term in every candidate's term table, 32 tree lookups per candidate for 32 terms. Candidate B collects the term frequencies, which the postings already hold, during the merge from five known terms on and sums them in the same term order, so scores keep their bits. With three or four terms the merge stays exactly as before.

- Recomputed from the raw samples by the lead developer; the ranges match the frozen evaluation.
- Equality before timing: 1,088 reference records, 72 oracle cells and 16 boundary cases equal between A and B; four deliberately wrong variants detected.
- 54 timing and 4 heap processes, nine rounds, 05:27:19 to 05:31:39 Berlin time on 2026-12-02, on an idle host. Every cell passed the control band and the oracle.

| Cell | B/A, median of process medians |
| --- | ---: |
| 32 words, no filter (8 cells) | 0.118 to 0.136 |
| 16 words, no filter (8 cells) | 0.133 to 0.179 |
| 8 words, no filter (8 cells) | 0.172 to 0.285 |
| 1 and 3 words | 0.969 to 1.006 |
| rare terms with disjoint postings / shared postings | 0.448 to 0.648 / 0.985 to 1.020 |
| 8 words, context that rejects every candidate | 1.142 to 1.253 |
| 32 words, context that rejects every candidate | 1.203 to 1.255 |

- **Decision under the frozen rule: no go.** The 16 cells with a context that rejects every candidate exceeded the cost limit of 1.10. There the context is checked only in the scoring loop, so B paid for collecting frequencies of candidates that were then rejected; this is the least favourable path, which the review thread added to the rule before freezing. Peak heap per query stayed within its limits (32 words: at most ×2.39, up to 268,992 bytes).
- Not repeated. The result led to candidate B2, which collects frequencies only when no filter is active.

## Candidate B2 (not decidable)

Directory: [candidate-b2](long-query-scoring/candidate-b2/). Rule `a2b13ace…`, version 3, frozen at 2026-12-02T07:03:16Z (file time of its checksum list); A = `1bfbdee`, A2 = a byte-identical copy of A's program, B = `ff21778`.

B2 collects frequencies only when the search has neither a context nor an internal filter, so filtered searches run the previous path unchanged. The rule kept every limit of version 2 and added 32 cost cells: a context that admits about a tenth of the candidates, and the filtered text search, each with 8 and 32 words. 58 processes ran once from 08:06:52 to 08:17:37 Berlin time; all 104 cells matched the oracle.

- **Gain:** all eight unfiltered 32-word cells 0.121 to 0.129, faster in 9 of 9 rounds; 16 words 0.125 to 0.184; 8 words 0.159 to 0.285.
- **Costs:** no cost or heap limit was missed; the largest cost figure was 1.056. In the filtered and text cells heap per query was unchanged (×1.000).
- **Decision under the frozen rule: not decidable, not adopted, not repeated.** The byte-identical control arm left its band of 1/1.10 to 1.10 in 11 of 104 cells: all four 32-word cells with a rejecting context (1.10 to 1.12) and all four with a partial context (1.15) in the `base` corpus, two 8-word partial-context cells (1.11 to 1.12), and one 10-µs p95 cell in `long_documents` (0.886).

## What the control arm showed

The control arm is the same program file copied under another name. In both series it was shifted in the same direction, independent of its position in the rotated order: in `base` it was slower than A in 32 of 36 cells of version 2 and in 52 of 52 cells of version 3 (median 1.042, largest 1.154); in `long_documents` it tended to be faster (version 3: median 0.989, smallest 0.938). Such a shift of identical code points to the placement of the program in memory, for example through the length of the program path in the process arguments or the physical pages of the copy, rather than to noise. In the cells where it reached 15 %, this method cannot resolve a cost limit of 10 %; there B lay between A and A2.

This finding concerns the measuring method, not the candidates. Before any further series it was examined on its own.

## Placement of identical programs (`MEAS1`)

Directory: [measurement-placement](measurement-placement/). Rule `61b8a0be…`, frozen before the first sample. Three byte-identical copies of the version 3 baseline program, the same 104 cells, no candidate. M1 starts each copy from its fixed file, as both OPT14 series did; M2 starts every process from a fresh copy under one name and with a seeded random environment variable of 0 to 4,095 bytes. Nine rounds per method, methods interleaved, 108 processes between 08:25 and 08:47 Berlin time.

| Method | Control ratios (median of process medians) | Outside [0.97, 1.03] |
| --- | --- | --- |
| M1, fixed files | `base` 0.952 to 1.072, `long_documents` 0.920 to 1.017 | 97 of 208 |
| M2, fresh copy and random environment size | `base` 0.940 to 1.021, `long_documents` 0.994 to 1.013 | 22 of 208, all in `base` |

- **M1 confirms the bias** (criterion fixed before the run: a ratio outside [1/1.05, 1.05]). Copies of one program, started from fixed files, differ by up to 8 % in this program, in a direction that stays the same across rounds.
- **M2 fails its criterion** (every ratio within [0.97, 1.03]). Randomizing the start removes most of the shift in `long_documents`, but not in `base`. The study does not separate file placement, path length and environment.
- **Consequence, fixed before the run:** `OPT14` stays closed; candidate B2 gets no further series. For future comparisons of separate program files on this host, a cost limit of 1.10 per cell is close to what the method can resolve in such cells; rules must keep the per-cell control band and, where possible, compare the forms inside one process.

## Storage forms for postings, compared inside one process (`OPT03` stage 3, go for a design)

Directory: [postings-forms](postings-forms/). Rule `fe3477e7…`, frozen at 2026-12-02T08:42:57Z, before the first sample of the main series; cells and limits come from the earlier rule text kept as [rule-cells-and-limits.de.md](postings-forms/rule-cells-and-limits.de.md). This is a lab study of data structures on synthetic corpora. It decides whether a product design is worth writing; it measures no product code and proves no product gain.

**Why inside one process.** After `MEAS1`, forms are no longer compared across program starts. One lab program builds every form from the same inputs and times them in rotation; each sample builds a fresh index of its form. Ratios are formed only within a process, against the present tree of the same process. The control is the same tree code run a second time in that process. A pilot of 97 seconds on nine control cells, whose values were not used for any limit, showed the control within 0.994 to 1.010. The main rule had been written before the pilot; afterwards, and before the first main sample, only the time limit per process and the waiting between processes were changed.

**Forms.** `tree` is today's postings list per term, a B-tree from document ID (`Arc<str>`) to frequency. `pairs` is a sorted vector of ID and frequency. `seq_tree` is a B-tree from a 32-bit ordinal to a 32-bit frequency, with one table from ordinal to document ID and a register from ID to ordinal for the whole index. `ordinal_pairs` is a read-only sorted array of ordinal and frequency.

**Run.** 15 timing processes (three corpora, five each) and three heap-counting processes, one at a time, 13:20 to 16:06 Berlin time on 2026-12-02; 31 samples per form, cell and process, 27,900 timed samples; every sample matched the oracle; 1-minute load before a process 0.16 to 1.06, no waiting.

| Cell (three corpora each) | Limit | `seq_tree` / `tree` | `pairs` / `tree` |
| --- | ---: | ---: | ---: |
| Append documents (2 cells) | 0.85 | 0.413 to 0.459 | 0.999 to 1.040 |
| Insert and remove in the middle, frequent terms (2 cells) | 1.10 | 0.353 to 0.379 | 1.540 to 3.326 |
| Replace documents | 1.10 | 0.491 to 0.535 | 1.689 to 2.917 |
| Walk one postings list, 1 to 10,000 documents (5 cells) | 1.05 | 0.589 to 0.853 | 0.585 to 0.786 |
| Collect candidates for 1 word | 1.05 | 0.746 to 0.965 | 0.628 to 0.715 |
| Collect candidates for 3 words | 1.05 | 0.628 to 0.658 | 0.801 to 0.823 |
| Collect candidates for 32 words | 1.05 | 0.268 to 0.332 | 0.768 to 0.810 |
| Live heap of the postings, `base` corpus | 0.70 | 0.434 | 0.645 |

- **Control:** the second run of the tree code lay between 0.9976 and 1.0020 of the first in all 39 cells (band 0.97 to 1.03), far tighter than between separate program files.
- **`seq_tree`: go.** All 39 timing cells and the heap limit hold; no cell was slower than the tree. Its heap figure includes the ordinal table and the register (38.7 MB for the tree, 16.8 MB for `seq_tree` on 803,290 postings of 20,000 documents; 0.408 and 0.524 on the two other corpora).
- **`pairs`: no go.** It misses all 15 write cells; appending is not faster than the tree and changes in the middle cost 1.5 to 3.3 times as much.
- **`ordinal_pairs`:** one read cell at 1.0548 against the limit of 1.05; as a read-only form it carries no design on its own.
- Recomputed from the raw samples by the lead developer ([script](postings-forms/lead-recompute.py.txt)) and by the review thread; both match the frozen evaluation ([result](postings-forms/ergebnis.json)).

**What the lab form leaves open, read from its code.** Ordinals are never reused: deleting and creating documents lets the ordinal table grow without bound, running out of 32-bit ordinals is a panic, and frequencies are narrowed to 32 bits without a check. The lab's read cells collect candidates and frequencies; they do not include looking up documents, scoring or the tie-break by ID. Candidates arrive in ordinal order instead of ID order; the product's top-k selection already breaks ties by ID, but every other place where that order could show has to be listed and tested. A product design, as text first, has to answer these points; product code and a product measurement, again inside one process with the previous version as its reference, follow only after that.

## Product branch inside one process: cost not decidable, set aside (`OPT03` stage 3)

The product branch `opt/OPT03-S3` (`560c6fd` and `6b590d5` on `f0ff5b3`) answers the open points above: private `usize` ordinals reused through a free list, the slot table shrunk when fewer than a quarter of its slots live, `u32` frequencies with an exact fallback to the document's term table, and a differential test against the present structure with eight deliberately wrong variants. The review accepted the code. The product measurement was to compare A (`f0ff5b3`), a separately compiled copy A2 and B (the branch) inside one release binary, with 328 timing cells per run, and was to decide only if the copy A2 stayed within 0.97 to 1.03 of A in every cell. Two control pilots ran with A and A2 alone; B was linked but never built or queried in them, so no B timing value exists.

| Pilot | Method | Runs (Berlin time) | Cells outside 0.97 to 1.03 |
| --- | --- | --- | ---: |
| R4 (`0c4b7a2f…`) | each arm's index built once per process; 31 samples per cell | 19:18 to 19:37 | 192 of 328 |
| R5 (`139f56ed…`) | both arms rebuilt outside the clock in each of 18 rounds, order alternating; 300 single values per arm for cells below 1 ms, 45 otherwise | 20:05 to 20:30 and 20:30 to 20:56 | 74 of 328 |

- **What held:** cells with a fresh state per sample (full build 18 of 18, M5 10 of 10 in both pilots) and, in R5, fuzzy and AND text search (12 of 12 each).
- **What failed in R5:** very short operations (get by ID and exact text 12 of 12; 16 of 27 cells below 2 µs), mutations (23 of 54) and the first write to a clone (11 of 36); A2/A medians 0.826 to 1.228, p95 0.785 to 1.311. An empty timer pair costs 20 to 40 ns in the median, against 270 to 460 ns for a get.
- **Why no further method:** in R4 some minima were shifted too (owned W1 BM25 k20 on `base`: A 128.9 µs, A2 135.1 µs). In R5, 49 of 87 violated quantities have no common direction across the three corpora (a neighbouring ratio of exactly 1 counts as no direction under the frozen rule), for example owned get by ID 0.826, 1.039 and 0.882, and in most failing cells the direction flips between the two build orders. That points to heap placement and order, not to code placement, so the third rule R6 with several compiled copies per arm, fixed in advance for the case of one direction in all corpora, did not apply.
- **Heap, as evidence only:** a DHAT count on the checked R4 heap programs (A, A2 and B twice each in 144 cells; A2 equal to A and both counts byte-identical everywhere) puts the whole index on `base` at 0.787 of A without and 0.806 with `shared-index` (91.5 MB to 72.0 MB and 90.2 MB to 72.7 MB). After deleting 90 % of `base` it is 0.786 to 0.855; scattered deletion on `single_word`, the shape with the fewest postings per document, costs B 0.68 MB and 1.33 MB more than A, within the limit of 2.56 MB fixed in advance. B needs more heap than A in 4 of 144 cells, all of them `single_word` after deletion.
- **Decision under the rule fixed before the pilot:** set aside without a timing comparison. The branch is correct and accepted; its cost for short operations can be shown on this host neither positive nor negative. Restricting the gate to the families that held, after seeing the data, was rejected as a selection by the data. Both pilots were recomputed from the raw data by the lead developer and the review thread and match the frozen evaluations; the raw data, rules and receipts stay with the branch in the analysis agent's checkout and are not part of the crate.
- **Consequence for later rules:** on this host, timing comparisons can decide fresh-state cells, deterministic heap counts and effects well above 5 %; a change whose benefit is memory alone and whose time cost must stay within 3 % needs another cost argument, fixed before any sample.
