# AIRust 0.6.7 validation record

0.6.7 contains two measured optimizations on top of 0.6.6 (`0d426c7`): relation ranking and fuzzy length filtering in the lexical index (`2e8c047`), and the vector search of the web interface (`12be759`). Neither changes a result. A third candidate, stored vector norms (`23190f5`), failed its cost criterion and is not part of this release; its measurement is recorded below as a negative result.

The candidates come from a source analysis of 2026-11-29 and were implemented by a second automated agent on separate branches. The lead developer read every change and decided on acceptance under rules that were frozen before each measurement. All of this is the project's own work; none of it is independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During the three measurement series nothing else was started on the host; the 1-minute load average before each process is recorded with the samples and was between 1.0 and 1.6.

## Method common to the three series

Policies, the measuring programs, all samples and the summaries are in [evidence-2026-11-29](evidence-2026-11-29/). Each policy was frozen with a checksum before its first measurement.

- **Pairs.** Baseline `0d426c7` and one candidate commit, each exported with `git archive` and built separately: `rustc` 1.100.1, release profile, thin LTO, one codegen unit, `--locked`, the same harness source and lock file for both.
- **Design.** Seven process pairs in alternating order; an untimed pass first, then the timed passes. Samples are pooled per version over the seven processes.
- **Estimator.** Pooled median and pooled p95 on ascending sorted samples with the 0-based rank `ceil((n-1)*f)`. This is not the nearest-rank estimator `ceil(n*f)` used in other records of this repository.
- **Correctness inside the measurement.** Every process prints a signature of its results (IDs and score bits, and where applicable shared terms and similarity bits). The signatures were identical between both versions in every process and case of all three series.
- **Rules.** A cost rule bounds every case: the candidate's pooled p95 is at most 1.10 times the baseline's. A gain is stated only where the candidate's pooled median is lower and its median is lower in at least six of seven pairs. Nothing is repeated to obtain a better result.
- **Workloads are synthetic.** They show the cost of these functions on generated data. They are not measurements of an application.

## Relation ranking and fuzzy matching (accepted)

Change `2e8c047`. `relate` built a term set, a list of owned shared terms and two owned IDs for every candidate before the bounded top-K discarded most of them; it now counts shared terms by merging the two sorted term tables and builds the explanation only for the returned targets. Fuzzy matching now applies its length filter before it computes the token score.

Workload: 20,000 generated records of 4 to 43 words from a 46-word vocabulary including stopwords; `relate` for 30 fixed sources with limit 10; `match_with_options` for 20 queries copied from records, fuzzy at 0.8 and token overlap at 0.5, limit 5. Index construction is outside the timer.

| Case | 0.6.6 median | Candidate median | Change | p95 ratio | Faster pairs |
| --- | --- | --- | --- | --- | --- |
| `relate` (630 samples per version) | 45.32 ms | 27.40 ms | −39.5 % | 0.595 | 7 of 7 |
| Fuzzy matching (420) | 34.99 ms | 23.68 ms | −32.3 % | 0.905 | 7 of 7 |
| Token overlap, control (420) | 27.09 ms | 24.39 ms | −9.9 % | 1.009 | 7 of 7 |

- **Result.** The cost rule holds in all three cases, and the gain rule holds for `relate` and fuzzy matching.
- **Control.** The token-overlap path is algorithmically unchanged and was frozen as a control that is never reported as a gain. Its median still differs by 9.9 %. An effect of that size can therefore come from code layout alone, and the two stated gains should be read with that margin.
- **Tail.** For fuzzy matching the p95 falls by less than the median (154.0 ms to 139.3 ms).

Tests: an independent set-based reference for relation targets, scores, shared terms, ties and limits, and a `compare`-based reference for fuzzy and token matches including the complete similarity evidence. Both pass on the 0.6.5 code and on the change.

## Web vector search (accepted)

Change `12be759`. `similarity_search` of the optional web interface built a dense TF-IDF vector over the whole collection vocabulary for the query and for every entry, sorted all entries and cloned every text before keeping `top_k`. It now computes the same weights only for the terms an entry or the query contains and takes the dot product over shared terms in vocabulary order. Zero terms only added exact zeros to the dense sums, so every positive score keeps its bits. The public functions, the stored `embedding_json` format and `compute_embedding_for_storage` are unchanged.

Workload: generated collections in memory, measured through `airust::web::vectordb::similarity_search` only; loading from SQLite, storing and HTTP are outside the timer. Fixed queries with a frequent, a rare and a missing term and one mixed query, `top_k` 5. "Fixed" vocabulary has 32 terms; "growing" adds one unique word per entry.

| Entries × terms, vocabulary | 0.6.6 median | Candidate median | Change | p95 ratio |
| --- | --- | --- | --- | --- |
| 16 × 12, fixed | 0.216 ms | 0.072 ms | −66.7 % | 0.655 |
| 16 × 12, growing | 0.229 ms | 0.074 ms | −67.9 % | 0.320 |
| 256 × 12, fixed | 3.311 ms | 1.071 ms | −67.7 % | 0.334 |
| 256 × 12, growing | 6.926 ms | 1.196 ms | −82.7 % | 0.177 |
| 256 × 400, fixed | 104.1 ms | 32.33 ms | −69.0 % | 0.317 |
| 256 × 400, growing | 106.4 ms | 32.52 ms | −69.4 % | 0.315 |
| 4,096 × 12, fixed | 52.63 ms | 16.80 ms | −68.1 % | 0.325 |
| 4,096 × 12, growing | 956.2 ms | 19.00 ms | −98.0 % | 0.020 |

- **Result.** All three rules of the policy hold: identical hits everywhere, the cost rule in all eight cases, and a lower median in seven of seven pairs in every case (140 samples per version and case).
- **Scope.** This is step 1 of the reported item. The search still loads the whole collection, tokenizes every entry on every query and runs under the read lock of the web state; insertion still stores a dense vector of the vocabulary size. None of that was changed or measured.
- **Policy versions.** The policy has two versions, both frozen before any measurement. Version 2 added the cases with 400 terms per entry at the lead developer's request, because 12 terms per entry is the most favourable case for a sparse computation. Nothing was measured under version 1. The policy text is in German and is kept as frozen.

Test: a unit test compares IDs, score bits, content, metadata and order with a dense reference built from the unchanged public functions, for collections of 0 to 160 entries, ties, empty and punctuation-only entries, unknown and repeated query words and several `top_k` values. Before the hand-over it also detected three deliberately wrong variants (reversed order among ties, a changed IDF and a missing query norm).

## Stored vector norms (rejected, negative result)

Change `23190f5`, not part of 0.6.7. `SemanticIndex` would keep the norm of every stored vector and compute the query norm once per search, instead of recomputing both norms for every stored vector on every query.

Workload: generated vectors with uniform components, validated through `Embedding::new`; 40 queries with limit 10. The entries carry deliberately short texts so that the vector work has its largest share of an insertion.

| Case | 0.6.6 median | Candidate median | Change | p95 ratio | Cost rule |
| --- | --- | --- | --- | --- | --- |
| Search, 20,000 × 384 | 19.46 ms | 9.87 ms | −49.3 % | 0.505 | holds |
| Search, 20,000 × 768 | 36.21 ms | 15.87 ms | −56.2 % | 0.437 | holds |
| Search, 2,000 × 384 | 1.747 ms | 0.716 ms | −59.0 % | 0.409 | holds |
| Cache load, 20,000 × 384 | 101.9 ms | 103.7 ms | +1.7 % | 1.020 | holds |
| Cache load, 20,000 × 768 | 163.6 ms | 165.1 ms | +0.9 % | 1.018 | holds |
| Cache load, 2,000 × 384 | 8.381 ms | 8.509 ms | +1.5 % | 1.023 | holds |
| Insert, 20,000 × 384 | 36.13 ms | 40.39 ms | +11.8 % | 1.072 | holds |
| Insert, 20,000 × 768 | 35.84 ms | 46.97 ms | +31.1 % | **1.235** | **fails** |
| Insert, 2,000 × 384 | 2.778 ms | 3.307 ms | +19.1 % | **1.192** | **fails** |

- **Result.** The cost rule fails for two of the three insertion cases, so the change is not accepted. The search gain is real under this measurement and is not used.
- **Cause.** The norm is computed once more for every inserted vector, one pass over its components.
- **Open.** A candidate that computes the norm on first use instead of on insertion would leave insertion unchanged. It is not written or measured. The insertion workload is the least favourable one by design; whether the criterion should be an absolute cost per vector instead is a decision for the project owner and was not taken here.

## A failed check on the first candidate

The first candidate `2cddd32` failed one release gate. The Miri group `core` ran into its limit of 1,800 s after 15 of 27 tests. Cause: the new reference test for fuzzy matching compared 10 records with 6 queries, 2 strategies and 4 thresholds in the interpreter, about a thousand full comparisons with Unicode normalization. Its interpreter sizes had not been measured before the hand-over.

The fix changes test code only. Under `cfg(miri)` the fuzzy reference test now uses 3 records, 1 query and 2 thresholds, and the relation reference test 8 records instead of 12. The native sizes (120 and 150 records, all queries and thresholds) are unchanged, and no existing test was changed. Measured in the interpreter before the last reduction, the two tests took 62.5 s and 63.5 s. Every gate was run again on the corrected commit; the results of `2cddd32` are not used.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md). Run identities and counts are in the release manifest on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.7).
