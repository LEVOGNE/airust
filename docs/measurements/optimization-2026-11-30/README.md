# Optimization measurements of 2026-11-30

Three measurement series on items of the analysis report of 2026-11-29. None of them changed the library: one candidate failed its frozen rule, one passed its rule and was still not accepted, and one is a memory breakdown without a code change. They are recorded here so that the negative results and their numbers are not lost.

The candidates and measuring programs were written by a second automated agent. The lead developer read the code and the rules before the measurements, recomputed the rule figures of the first series from the raw samples and decided. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During the timed series nothing else was started; the 1-minute load average is recorded with the samples. The series ran once each. Nothing was repeated. All workloads are synthetic.

Estimator of both timed series: pooled median and pooled p95 on ascending sorted samples with the 0-based rank `ceil((n-1)*f)`, not the nearest-rank estimator used in older records. With 35 samples per version and case the p95 is the second-largest value.

The frozen rule texts are in German and are kept as frozen (`rule-frozen.de.md`). The raw per-process files stay local; their checksums are in each directory.

## Disk index: load full texts after ranking (rejected)

Directory: [disk-index-late-body](disk-index-late-body/). Rule frozen at 2026-11-29T22:45:55Z, before the first timed sample.

`DiskIndex` search selects the full JSON body of every full-text hit and orders by BM25 and ID. An untimed inspection of the query plan and bytecode on bundled SQLite 3.54.1 showed that the body of every hit is carried through the sorter before the first row is returned. The compared variant (arm B) sorts ID and BM25 only and loads the body of each checked row with a second statement in the same read transaction. Both arms use the search logic of `a54eaf7`; the difference is in [arms.diff](disk-index-late-body/arms.diff). This was a measuring program, not a library branch.

Design: four databases (100,000 and 1,000,000 records, 64 and 800 text bytes), nine query cases each, seven process pairs per cell in alternating order, one untimed and five timed queries per process, so 35 samples per arm and cell. Results, order, score bits and the `ScanLimit` boundary were compared after every query and were identical in all 36 cells.

| Records / text bytes | Frequent term, median A → B | Change | Single hit, median A → B | Single hit, p95 ratio |
| --- | --- | --- | --- | --- |
| 100,000 / 64 | 88.08 ms → 70.48 ms | −20.0 % | 0.081 ms → 0.084 ms | **1.152** |
| 100,000 / 800 | 194.6 ms → 103.7 ms | −46.7 % | 0.083 ms → 0.087 ms | **1.161** |
| 1,000,000 / 64 | 918.6 ms → 740.3 ms | −19.4 % | 0.095 ms → 0.102 ms | **1.212** |
| 1,000,000 / 800 | 2,083 ms → 1,091 ms | −47.6 % | 0.102 ms → 0.104 ms | 1.044 |

- **Rule:** p95 of B at most 1.10 times p95 of A in every one of the 36 cells. **Failed** in three cells, all of them the query with a single hit. The variant is therefore not put up for implementation in this form.
- **Gains.** The six cases with many hits per database (frequent term, mixed, scoped and the three scan-limit cases) were 17 % to 50 % faster in the median, each in seven of seven pairs; the rare-term case 4 % to 30 %.
- **Other slower cells, within the limit.** The case without any hit was 1.8 % to 4.8 % slower in the median (p95 ratio at most 1.030).
- **I/O.** For the frequent term on 1,000,000 records with 800 text bytes the median of `write_bytes` per query fell from 889.4 MB to 25.1 MB, which is consistent with a temporary file of the sorter. `read_bytes` was zero in every sample; the database files were in the page cache.
- **Cause of the loss, derived from the code and not measured:** arm B prepares the second statement once per query and finds the body through the index on `id`. With one hit of about 0.1 ms that fixed cost is visible; the loss is 3 µs to 7 µs in the median.
- **Open.** A second variant that keeps the lookup statement prepared per connection and loads by `rowid` is not written. It needs the same rule and the same 36 cells.
- **Conditions.** The 1-minute load average was between 0.59 and 1.72.

## Lexical index: where the memory goes

Directory: [index-memory-breakdown](index-memory-breakdown/). No code change; source `a54eaf7`. Live heap attributed with DHAT on eight generated corpus shapes, resident memory measured in separate processes with the system allocator. Bytes and blocks were attributed completely in every shape.

- **Base corpus** (20,000 documents, 792,179 term-document pairs): 87.32 MiB live heap, of which the postings take 36.59 MiB and the per-document term tables 28.53 MiB, together 74.6 %. Resident memory 94.07 MiB. That is about 48 bytes per pair in the postings and 38 bytes per pair in the document term tables.
- **All eight shapes:** postings and document term tables together take 40.3 % to 81.2 % of the live heap.

## Lexical index: document term table as a sorted slice (rule passed, not accepted)

Directory: [document-term-slice](document-term-slice/). Candidate `009f051` against `fbd9ff3` (the source of 0.6.8). Rule frozen at 2026-11-29T23:05:47Z, before the first sample.

The candidate stores the per-document term table as a sorted boxed slice instead of a `BTreeMap`; single lookups use a binary search. 3,792 frozen BM25 and TF-IDF reference cases were byte-identical on baseline and candidate, with and without `shared-index`, including replacement, removal and JSON restoration.

| Corpus shape | Live heap | Resident memory (median) | Build p95 ratio | BM25 p95 ratio | TF-IDF p95 ratio |
| --- | --- | --- | --- | --- | --- |
| base | −12.2 % | −12.1 % | 1.013 | 0.932 | 0.930 |
| metadata | −10.5 % | −10.3 % | 0.976 | 0.926 | 0.933 |
| wide vocabulary | −8.9 % | −8.8 % | 1.014 | 0.990 | 0.970 |
| repetitive | −9.9 % | −10.0 % | 0.986 | 1.074 | 1.086 |
| more documents | −3.7 % | −2.8 % | 1.017 | 1.006 | 0.980 |
| long words | −9.3 % | −9.4 % | 1.024 | 0.907 | 0.911 |
| long documents | −7.6 % | −8.3 % | 0.987 | 0.947 | 0.945 |
| single word | −38.4 % | −33.2 % | 0.979 | 0.810 | 0.805 |

- **Rule:** live heap lower, and the p95 of build, BM25 search and TF-IDF search each at most 1.10 times the baseline per shape. **Passed**: the heap fell in eight of eight shapes and all 24 cost limits held.
- **Not accepted all the same.** The search limits of the rule pool eight query cases whose durations range from 2 µs to 100 ms. The pooled p95 is therefore decided by the slowest case alone, the query with 320 terms, which became faster. Per query case the medians show a loss the rule could not see:

| Query case | Median ratio, range over 8 shapes and both rankers | Cells above 1.10 |
| --- | --- | --- |
| First term of the vocabulary | 0.72 to 1.27 | 10 of 16 |
| Last term | 0.71 to 1.10 | 0 |
| One term repeated three times | 0.73 to 1.16 | 2 |
| 3 terms | 0.86 to 1.32 | 4 |
| 32 terms | 0.76 to 1.36 | 12 |
| 320 terms | 0.81 to 1.09 | 0 |
| Missing term | 0.76 to 1.07 | 0 |
| Missing term and one term | 0.71 to 1.05 | 0 |

  In the base corpus a BM25 search for one frequent term went from 251.6 µs to 281.8 µs and one for 32 terms from 16.59 ms to 21.92 ms. Short queries are the common case, so the candidate was not accepted. The weakness was in the rule, which the lead developer had approved; later rules bound every query case separately.
- **Cause, derived from the code and not measured:** for up to 32 query terms the search looks up each term in the document's table. The binary search over 24-byte elements replaces a tree lookup that starts at the smallest keys; the 320-term case walks the table itself and gains.
- **Other cost.** The bytes allocated during a build rose by a factor of 1.01 to 1.17, because each table is collected into the slice once.
- **Open.** A further candidate with a compact table and a forward search for sorted query terms is being prepared, under a rule with a limit per corpus, ranker and query case.
- **Platform note.** The frozen reference file of these 3,792 cases has the SHA-256 `bf280075…` on this Linux host for the historical source, the baseline and the candidate alike, while the hash published for macOS arm64 was `22e4991a…`. The cause was not investigated; a different rounding of `f64::ln` in the two system libraries is a guess.
- **Conditions.** The 1-minute load average was between 0.13 and 1.18.
