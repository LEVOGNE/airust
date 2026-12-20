# Optimization measurements of 2026-11-30

Measurements on items of the analysis report of 2026-11-29: two lab variants of one disk-index idea that failed their frozen rules and the acceptance series of its library branch, which closed the idea as a negative result, a memory breakdown of the lexical index, a candidate for it that passed its rule and was still not accepted, two lookup micro-benchmarks that closed that candidate's line, and one item closed from samples that were already published. None of them changed the library. They are recorded here so that the negative results and their numbers are not lost.

The candidates and measuring programs were written by a second automated agent. The lead developer read the code and the rules before the measurements, recomputed the deciding figures of the disk-index series and of the second micro-benchmark from the raw samples and decided. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During the timed series nothing else was started; the 1-minute load average is recorded with the samples. The series ran once each. Nothing was repeated. All workloads are synthetic.

Estimator of the timed series: pooled median and pooled p95 on ascending sorted samples with the 0-based rank `ceil((n-1)*f)`, not the nearest-rank estimator used in older records. With 35 samples per version and case the p95 is the second-largest value, with 210 samples the eleventh-largest.

The frozen rule texts are in German and are kept as frozen (`rule-frozen.de.md`). The raw files of the document-term slice, the index memory breakdown and the term-lookup micro-benchmark are in a `raw/` folder next to their checksum list and check with `sha256sum -c ../raw-files.sha256` run inside that folder (added in 0.6.25); the logs and DHAT files among them contain absolute paths of the measuring host. The raw files of the other series stay local and cannot be obtained. Those of the two web-incremental-training series also contain process lists of the measuring host; their checksums are in each directory. `disk-index-late-body-acceptance/raw-tree.sha256` is the SHA-256 of the output of `find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum` run inside the local `results/` folder of that series.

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
- **Follow-up.** A second variant that keeps the lookup statement prepared per connection and loads by `rowid` was measured afterwards; see the next section.
- **Conditions.** The 1-minute load average was between 0.59 and 1.72.

## Disk index: second variant with a cached lookup by `rowid` (rule failed; the estimator could not decide)

Directory: [disk-index-late-body-v2](disk-index-late-body-v2/). Rule frozen at 2026-11-30T01:45:41Z; the earliest time stamp in the raw files is 49 ms later.

Arm B projects ID, BM25 and `rowid`, and loads the body of each checked row by `rowid` with a statement taken from the connection's statement cache ([arms.diff](disk-index-late-body-v2/arms.diff)). Same databases, cases and pairing as the first series. Changed before the first sample: the two cases that take less than a millisecond, the single hit and the query without a hit, got 30 timed queries per process instead of 5, so 210 samples per arm and cell. The first call of every connection is untimed in both arms, so the one-time preparation of the lookup statement is not in the figures. Results were identical in all 36 cells.

| Records / text bytes | Frequent term, median A → B | Change | Single hit, median ratio | Single hit, p95 ratio | No hit, median ratio | No hit, p95 ratio |
| --- | --- | --- | --- | --- | --- | --- |
| 100,000 / 64 | 87.31 ms → 72.75 ms | −16.7 % | 1.005 | **1.671** | 0.992 | 0.690 |
| 100,000 / 800 | 199.3 ms → 106.7 ms | −46.5 % | 0.998 | **1.104** | 1.010 | **1.530** |
| 1,000,000 / 64 | 913.6 ms → 770.3 ms | −15.7 % | 0.993 | 0.997 | 0.994 | **1.571** |
| 1,000,000 / 800 | 2,034 ms → 1,071 ms | −47.4 % | 1.003 | 0.640 | 1.009 | 0.959 |

- **Rule:** p95 of B at most 1.10 times p95 of A in every one of the 36 cells. **Failed** in four cells, all of them short queries. Under the rule the variant is not put up for implementation, and this series was not repeated.
- **Gains.** The 24 cells with many hits were 13 % to 50 % faster in the median, each in seven of seven pairs, with p95 ratios of 0.52 to 0.85. The rare-term case was 1.6 % to 28 % faster.
- **Medians of the short queries.** 0.992 to 1.010 in all eight cells. The median loss of the first variant is gone.
- **Why the p95 figures of the short queries decide nothing.** A process of these cells runs for 3 ms to 6 ms. In each of the four failed cells the excess comes from exactly one process with 7 to 15 slow samples in a row. Such processes occur in the baseline just as often: 5 of 56 processes in either arm had at least six samples above 1.25 times the cell median. Where the disturbed process is a baseline process, the ratio is 0.640 and 0.690; with the arms exchanged, the baseline would fail against the variant in two cells. The first timed sample of a process is, in the median over the 56 processes of an arm, 25 % above the cell median in the baseline and 22 % in the variant, so one untimed call does not warm a process up.
- **Error in the rule.** The lead developer had raised the samples per process and not the number of processes. With 30 of 210 samples from one process, a single disturbed process decides the pooled p95.
- **I/O.** For the frequent term on 1,000,000 records with 800 text bytes the median of `write_bytes` per query fell from 889.4 MB to 29.1 MB. `read_bytes` was zero in every sample.
- **Follow-up.** One last series followed as the acceptance measurement of a library branch, with a control arm and a changed estimator; see the next section.
- **Conditions.** The 1-minute load average was between 1.00 and 1.40.

## Disk index: acceptance series of the library branch (negative result; the item is closed)

Directory: [disk-index-late-body-acceptance](disk-index-late-body-acceptance/). Baseline `07ca66d`, candidate `d9ed83f`, one commit on it that changes `DiskIndex` search as in the second variant ([library.diff](disk-index-late-body-acceptance/library.diff)); the branch is not merged. Rule frozen at 2026-11-30T02:47:18Z; the first call started 52.7 s later.

The estimator was changed after two failed series, for the reason given above. Three things were added so that the change does not decide in the candidate's favour by itself:

- **A control arm.** A2 is a byte-identical copy of the baseline program. The series only counts if A2 stays within 1/1.10 and 1.10 of A for every deciding figure in every cell.
- **The least favourable path, derived from the code.** The candidate pays one lookup for every row it checks, while the baseline reads the text from the sorter. Two cases per database check and reject rows through a context that admits no entry: all 1,000 or 10,000 hits of a rare term, and 100,000 hits of a frequent term up to the default scan limit. The earlier series checked at most about 100 rows per query.
- **The first call** of each connection, which includes the one-time preparation of the lookup statement, as a cost of its own.

Design: 44 cells (four databases, eleven cases), three arms per round in rotating order, one process at a time. Cases with hits: 6 rounds, one untimed and five timed calls per process. Single hit and no hit: 45 rounds, per process the first call, 20 untimed calls and 1,000 timed calls. Deciding figures per cell and arm: M, the median over the processes of the process medians; T, the median over the processes of the process p95; F, the median of the first calls. Limits: B at most 1.10 times A for M, T and F in every cell. All 1,728 processes ran once; every result matched the reference computed from the baseline.

| Records / text bytes | Frequent term, M of A → B | Single hit, M / T / F ratio | Rare term, every hit rejected: M of A → B | Ratio M / T | Frequent term, 100,000 rows rejected: ratio M / T |
| --- | --- | --- | --- | --- | --- |
| 100,000 / 64 | 83.42 ms → 68.56 ms (−17.8 %) | 0.991 / 1.004 / 1.068 | 3.227 ms → 4.939 ms | **1.531 / 1.498** | **1.157 / 1.152** |
| 100,000 / 800 | 193.8 ms → 104.8 ms (−45.9 %) | 0.988 / 0.990 / 1.040 | 4.966 ms → 6.705 ms | **1.350 / 1.255** | 0.821 / 0.819 |
| 1,000,000 / 64 | 919.4 ms → 760.5 ms (−17.3 %) | 1.006 / 1.005 / 1.043 | 33.01 ms → 51.02 ms | **1.546 / 1.506** | 0.858 / 0.871 |
| 1,000,000 / 800 | 2,056 ms → 1,050 ms (−48.9 %) | 1.003 / 1.001 / 1.050 | 66.44 ms → 72.14 ms | 1.086 / 1.075 | 0.560 / 0.567 |

- **Control.** Valid in all 44 cells: A2 against A was between 0.959 and 1.036 for M, 0.960 and 1.024 for T, and 0.920 and 1.066 for F.
- **Rule: failed** in four cells, each for M and T: the rare term with every hit rejected on three of four databases, and the frequent term with 100,000 rejected rows on the smallest one. The candidate is not accepted, and the item is closed. No further series follows for it.
- **What the candidate gains.** The 24 cells with many hits and few checked rows were 15 % to 50 % faster for M, each in six of six rounds. The rare-term case with ten returned hits was 4 % to 30 % faster.
- **Short queries cost nothing.** For a single hit and for no hit, M was between 0.966 and 1.006 and T between 0.967 and 1.005. The first call was at most 1.068 times the baseline's, which is the size of the control's own differences.
- **Where it loses.** When every hit is checked and rejected, the lookups cost 1.7 µs to 1.8 µs per row net on the three smaller databases (1,000 rows: 3.23 ms to 4.94 ms; 10,000 rows: 33.0 ms to 51.0 ms). Only with very many hits and large texts do the savings in the sorter outweigh them again (ratio 0.56 for 100,000 rejected rows on the largest database). A search with a narrow context is a normal use of this index, so this is a real regression and not a corner case.
- **Cause, derived from the code and not measured:** the baseline reads the text while it joins the full-text hits to the records in `rowid` order; the candidate comes back to each checked row a second time in rank order, with a page cache of 2 MiB mostly through a page access of its own.
- **The estimators side by side.** With 20 untimed calls and 1,000 timed calls per process the pooled p95 of the earlier rule was stable as well: 0.973 to 1.012 for B against A and 0.989 to 1.014 for the control in the eight short cells. Of 360 processes per arm in these cells, one (A), two (A2) and two (B) had a p95 above 1.25 times M.
- **Not measured.** A query without a context whose limit equals the number of hits (every hit loaded and returned) pays the same lookup per row; no cell covers it.
- **I/O.** For the frequent term on 1,000,000 records with 800 text bytes the median of `write_bytes` per query was 889.4 MB for both baseline arms and 29.1 MB for the candidate.
- **Conditions.** The 1-minute load average was between 0.54 and 1.32. The series ran once.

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
- **Follow-up.** Two lookup micro-benchmarks looked for a flat lookup that keeps up with the tree and found none; see the next section. The candidate line is closed.
- **Platform note.** The frozen reference file of these 3,792 cases has the SHA-256 `bf280075…` on this Linux host for the historical source, the baseline and the candidate alike, while the hash published for macOS arm64 was `22e4991a…`. The cause was not investigated; a different rounding of `f64::ln` in the two system libraries is a guess.
- **Conditions.** The 1-minute load average was between 0.13 and 1.18.

## Lexical index: lookup micro-benchmarks (no go; the slice line is closed)

Directory: [term-lookup-microbenchmark](term-lookup-microbenchmark/). Two programs that use the standard library only and measure a single lookup of a term in a per-document table, in nanoseconds per lookup, against `BTreeMap::get`. They were written to explain the loss of the slice candidate and to decide whether a further candidate is worth building. A micro-benchmark does not decide an acceptance; that stays with a search measurement that bounds every query case.

Design of both runs: tables drawn from a shared vocabulary of 2,000 interned words; a warm configuration (256 tables per size) and a cold one whose tables together exceed the cache of a core (20,000 tables of 40 terms, 5,000 of 160, 80,000 of 10) visited in a fixed shuffled order; ten cases per size (first and last key, a random key in each third, missing below, inside and above, sorted sequences of 3 and 32 words); at least 16,000 lookups per sample, 30 samples per row, one process per run. The checksums of every case were identical across all methods.

- **Run 1** (rule `ae824743…`, frozen at 2026-11-30T01:25:07Z; 90 cells): the binary search of the candidate was above 1.15 times the tree in 62 cells and a galloping forward search in 47, with ratios from 0.34 to 7.45. Neither replaces the tree.
- **Run 2** (rule `98cb835b…`, frozen at 2026-11-30T01:49:19Z, with a go criterion fixed before the run): a candidate is one routine for all cases and passes only if its median is at most 1.15 times the tree's in every one of 70 deciding cells. Six candidates: block-wise forward search with blocks of 8 and 16 and a linear forward search, each on the 24-byte pairs and on separate key and count arrays.

| Candidate | Cells above 1.15 of 70 | Largest ratio |
| --- | --- | --- |
| Blocks of 8 | 15 | 3.74 |
| Blocks of 16 | 16 | 2.81 |
| Linear | 28 | 10.45 |
| Blocks of 8, separate keys | 12 | 3.63 |
| Blocks of 16, separate keys | 12 | 2.78 |
| Linear, separate keys | 28 | 9.56 |

- **Result: no go.** No candidate meets the criterion. The two best ones miss 12 cells each, and in 7 cells none of the six stays within the limit.
- **Where a flat table wins and where it loses.** On cold tables of 40 terms, the shape of the base corpus, the two block searches on separate keys were faster than the tree in all ten cases (ratio at most 0.93). They lose mostly for keys in the last third and at the end, on cold tables of 160 terms (up to 3.63) and on warm tables of 16 to 128 terms (up to 2.78), where the cost of a flat search grows with the position and the tree absorbs it with its levels.
- **Decision.** The per-document term table stays a `BTreeMap`. The slice candidate `009f051` remains a data set: 4 % to 12 % less live heap on seven corpus shapes and 38 % on single-word documents, paid for with slower lookups. Saving this memory would need a layout with document ordinals in the postings, which changes the core and is a decision for the project owner.
- **Conditions.** The 1-minute load average was 0.32 before the first run and 0.72 after it, 0.00 before the second and 0.96 after it.

## Parallel normalization while building the index (closed without a new measurement)

The analysis report proposed to prepare documents in parallel during an index build. Before building a phase measurement, the share of `text::normalize` in `Engine::from_entries` was computed from the published samples of the [0.6.8 validation record](../../validation-0.6.8/README.md) (candidate arm, 105 normalization and 49 build samples per corpus; the library source is unchanged since then). With share p, a build cannot gain more than 1/(1 − p + p/8) from eight threads that normalize in parallel.

| Corpus | Normalization median | Build median | Share | Upper bound with 8 threads |
| --- | --- | --- | --- | --- |
| German words with umlauts | 127.3 ms | 621.5 ms | 0.205 | 1.22 |
| Pure ASCII | 33.2 ms | 368.9 ms | 0.090 | 1.09 |
| Ligature word first | 470.8 ms | 977.7 ms | 0.482 | 1.73 |
| No ASCII space | 458.6 ms | 954.4 ms | 0.480 | 1.73 |

- **Decision.** Closed as not worthwhile: for clean German text the bound is 1.22, below the threshold of 1.5 that was to justify a proposal for a new public function with threads in the core. The threshold was set before these figures were looked at.
- **What the figures show besides.** Where a text falls back to the previous normalization path, normalization is about half of the build. The lever there is the normalization itself, not threads. How common such texts are can only be seen on a real corpus.
- **Limit.** The share is an estimate from two separately timed metrics of the same process, not a phase measurement inside the build. Over the seven processes it was between 0.197 and 0.215 for the German corpus.

## Web terminal: incremental training after one new example (negative result; the item is closed)

Directory: [web-incremental-training](web-incremental-training/). The candidate appends one new example to the four trained agents instead of training all of them again on the whole knowledge base, in the two routes that add exactly one example. Its first commit, a correction of the failure path of the route that adds approved bot data, does not depend on the measurement and is released in 0.6.9; this section is about the second commit. In the copied rule texts the path of the test-control lock is replaced by `<repository>`; the checksums in `rule-frozen.sha256` refer to the original files.

Design of both series: three arms (baseline, a byte-identical copy of it as control, candidate), 15 rounds per cell in rotating order, one insertion per process into a knowledge base of 1,000 or 100,000 examples, followed by the first chat request. Deciding figures per cell: M, the median over the processes of the process medians, and T, the median over the processes of the process p95, for the insertion and for the first chat request. Limits: the candidate at most 1.10 times the baseline for M and T of the first chat request in all four cells; a gain only with a lower M and at least 13 of 15 faster rounds. The control stayed within its band in both series.

**Series 1** (rule `4d32289d…`, baseline `eb4f610`, candidate `d97e599`; then `add_knowledge` did not write to disk). The insertion became 18 to 70,000 times faster, but the first chat request directly after `add_training_data` was 1.15 to 1.23 times slower (M and T, at 1,000 and 100,000 examples). Rule failed. Already in the baseline the chat request after the disk write of `add_training_data` was twice as slow as after `add_knowledge`; the lead developer read this as a machine-state effect after waiting for the disk and changed the bracket for one last series.

**Series 2** (rule `cdae50ff…`, frozen 2026-11-30T10:23:27Z, baseline `eba8ef7` whose web source is identical to the 0.6.9 release, candidate `bb79174`). A fixed pause of 200 ms outside the clock separated insertion and chat request in every arm; the chat request without the pause was only reported. 312 processes ran once between 10:29:46Z and 11:07:07Z; every result matched the reference.

| Route, examples | Insertion M, baseline → candidate | Insertion M / T ratio | First chat M, baseline → candidate | First chat M / T ratio |
| --- | --- | --- | --- | --- |
| `add_knowledge`, 1,000 | 130.7 ms → 108.6 ms | 0.831 / 0.857 | 1.36 ms → 1.41 ms | 1.042 / 1.019 |
| `add_knowledge`, 100,000 | 1,486 ms → 117.0 ms | 0.079 / 0.136 | 62.5 ms → 87.8 ms | **1.404 / 1.403** |
| `add_training_data`, 1,000 | 130.8 ms → 108.9 ms | 0.832 / 0.931 | 1.35 ms → 1.42 ms | 1.047 / 1.029 |
| `add_training_data`, 100,000 | 1,476 ms → 119.3 ms | 0.081 / 0.137 | 62.4 ms → 87.1 ms | **1.397 / 1.387** |

- **Control.** Valid: the control over the baseline was between 0.976 and 1.068 for all figures.
- **Rule failed** in the two cells with 100,000 examples, for M and T of the first chat request; the candidate was slower there in 15 of 15 rounds. The second commit is closed as a negative result, as the rule stated before the series. It was not repeated.
- **What the candidate would have given.** An insertion into 100,000 examples takes about 0.12 s instead of about 1.48 s, and a chat request that waits behind the insertion took 0.30 s instead of 1.61 s in the median. The cost is about 25 ms on the first chat request after the insertion, which is what the rule bounded.
- **The bracket change did not help.** With the pause the difference became larger, not smaller, so the reading behind it was wrong.
- **Cause not isolated.** Training an agent is clearing it and then the same appending path, so the extra cost does not come from appending as such. It lies in the state the index and the caches are in after a full rebuild compared with one insertion into a long-lived index; that is an assumption, not a measurement.
- **Conditions.** The 1-minute load average before the processes was between 0.08 and 1.48.
