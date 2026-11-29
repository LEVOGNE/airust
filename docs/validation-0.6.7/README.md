# AIRust 0.6.7 validation record

0.6.7 contains measured optimizations on top of 0.6.6 (`0d426c7`): relation ranking and fuzzy length filtering in the lexical index (`2e8c047`), the vector search of the web interface (`12be759`), and stored vector norms for exact semantic search (`8b75cf1`). None changes a result. Two candidates failed their cost criteria and are not part of this release: an earlier form of the vector norms (`23190f5`) and chunked Unicode normalization (`c8ebff4`). Their measurements are recorded below as negative results.

The candidates come from a source analysis of 2026-11-29 and were implemented by a second automated agent on separate branches. The lead developer read every change and decided on acceptance under rules that were frozen before each measurement. All of this is the project's own work; none of it is independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During the measurement series nothing else was started on the host; the 1-minute load average before each process is recorded with the samples and was between 0.5 and 1.6.

## Method common to all series

Policies, the measuring programs, all samples and the summaries are in [evidence-2026-11-29](evidence-2026-11-29/). Each policy was frozen with a checksum before its first measurement.

- **Pairs.** A baseline and one candidate commit, each exported with `git archive` and built separately. The baseline is 0.6.6 (`0d426c7`) for the first three series and the first 0.6.7 candidate (`2cddd32`) for the later ones; each section names it. Build: `rustc` 1.100.1, release profile, thin LTO, one codegen unit, `--locked`, the same harness source and lock file for both.
- **Design.** Seven process pairs in alternating order; an untimed pass first, then the timed passes. Samples are pooled per version over the seven processes.
- **Estimator.** Pooled median and pooled p95 on ascending sorted samples with the 0-based rank `ceil((n-1)*f)`. This is not the nearest-rank estimator `ceil(n*f)` used in other records of this repository.
- **Correctness inside the measurement.** Every process prints a signature of its results (IDs and score bits, and where applicable shared terms and similarity bits). The signatures were identical between both versions in every process and case of every series.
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

## Stored vector norms

Two candidates were measured. The first computed the norm on insertion and failed its cost rule; the second computes it on first use and is accepted.

Workload of both: generated vectors with uniform components, validated through `Embedding::new`; 40 queries with limit 10. The entries carry deliberately short texts so that the vector work has its largest share of an insertion.

### First candidate: norm on insertion (rejected, negative result)

Change `23190f5`, measured against 0.6.6 (`0d426c7`), not part of 0.6.7. `SemanticIndex` kept the norm of every stored vector, computed when the vector was inserted.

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

The cost rule fails for two of the three insertion cases, so this candidate was not accepted. Cause: the norm is computed once more for every inserted vector, one pass over its components.

### Second candidate: norm on first use (accepted)

Change `8b75cf1`, measured against the first 0.6.7 candidate `2cddd32`, whose `semantic` source is that of 0.6.6. Each stored vector keeps a write-once cell beside its buffer. The first search that scores a vector computes its norm with the unchanged `vector_norm` and stores it; a cache load stores the norm it already computed for validation; insertion computes nothing. The query norm is computed once per search. Dot product, division order and clamp are those of `cosine_similarity`, so every score keeps its bits.

The rule adds two metrics for the first use: one query on a newly built index, and four threads that each run one query on the same new index at once.

| Case | Baseline median | Candidate median | Change | p95 ratio | Faster pairs |
| --- | --- | --- | --- | --- | --- |
| Insert, 20,000 × 384 (49 samples per version) | 35.98 ms | 34.90 ms | −3.0 % | 1.001 | 5 of 7 |
| Insert, 20,000 × 768 | 36.19 ms | 36.06 ms | −0.4 % | 1.002 | 3 of 7 |
| Insert, 2,000 × 384 | 2.752 ms | 2.725 ms | −1.0 % | 0.982 | 5 of 7 |
| Cache load, 20,000 × 384 (49) | 104.4 ms | 104.6 ms | +0.2 % | 0.989 | 4 of 7 |
| Cache load, 20,000 × 768 | 159.4 ms | 162.0 ms | +1.6 % | 1.009 | 2 of 7 |
| Cache load, 2,000 × 384 | 8.521 ms | 8.486 ms | −0.4 % | 0.997 | 3 of 7 |
| First search, 20,000 × 384 (210) | 20.11 ms | 14.87 ms | −26.1 % | 0.771 | 7 of 7 |
| First search, 20,000 × 768 | 36.22 ms | 26.32 ms | −27.3 % | 0.728 | 7 of 7 |
| First search, 2,000 × 384 | 1.689 ms | 1.220 ms | −27.8 % | 0.727 | 7 of 7 |
| Four parallel first searches, 20,000 × 384 (210) | 21.73 ms | 18.91 ms | −13.0 % | 0.561 | 7 of 7 |
| Four parallel first searches, 20,000 × 768 | 38.01 ms | 29.77 ms | −21.7 % | 0.585 | 7 of 7 |
| Four parallel first searches, 2,000 × 384 | 2.123 ms | 1.827 ms | −14.0 % | 0.604 | 7 of 7 |
| Later searches, 20,000 × 384 (1,400) | 20.13 ms | 10.07 ms | −50.0 % | 0.499 | 7 of 7 |
| Later searches, 20,000 × 768 | 34.90 ms | 15.29 ms | −56.2 % | 0.438 | 7 of 7 |
| Later searches, 2,000 × 384 | 1.754 ms | 0.711 ms | −59.5 % | 0.411 | 7 of 7 |

- **Result.** The cost rule holds in all twelve cases it covers (insertion, cache load, first search, parallel first search), and the gain rule holds for later searches. The frozen rule states a gain only for later searches; the first-search figures are reported as measured.
- **Insertion and cache load** are within about 3 % of the baseline in both directions, which is the scatter of this measurement.
- **Memory.** On 64-bit targets a stored vector takes 24 bytes beside its buffer instead of 8.
- **Concurrency.** Threads that use a vector for the first time at once each compute the same norm and one of them stores it; none waits for another.
- **Rule versions.** Two earlier versions of this rule were frozen and replaced before any measurement: one for an earlier form of the code, one with fewer first-search samples. Nothing was measured under them.

Tests: a seeded test compares score bits, ties, thresholds, metadata scopes, replacements and removals with `cosine_similarity` for vectors scaled from 1e-30 to 1e30; two module tests check that norms are computed lazily, survive cloning, are reset by a replacement, agree under concurrent first use and are taken over from a cache load.

## Chunked Unicode normalization (rejected, negative result)

Change `c8ebff4`, measured against `2cddd32`, not part of 0.6.7. `normalize` sends every text with one non-ASCII character through NFKC, lowercase and NFKC again. The candidate split the text before each ASCII space, took pure ASCII chunks over the byte path and only lowercased a non-ASCII chunk of at most a sixteenth of the text when the UAX #15 quick check proved both NFKC passes to be identities; from the first other chunk the rest took the previous path. It is the second candidate for this item; the first (`378338e`, quick check over the whole text) had missed its own cost rule earlier on the same day.

Workload: twelve generated corpora of 20,000 records each; one `text::normalize` call per record (105 pooled passes per version) and one `Engine::from_entries` build (49 per version).

| Corpus | `normalize` median, baseline to candidate | Change | p95 ratio | Index build change | Cost rule |
| --- | --- | --- | --- | --- | --- |
| German words with umlauts | 478.8 ms to 163.8 ms | −65.8 % | 0.334 | −32.4 % | holds |
| German, decomposed umlaut at the end | 499.3 ms to 169.8 ms | −66.0 % | 0.351 | −32.8 % | holds |
| German, ligature and fullwidth letters at the end | 499.9 ms to 174.0 ms | −65.2 % | 0.352 | −32.4 % | holds |
| ASCII, last quarter one chunk with a decomposed umlaut | 547.4 ms to 222.6 ms | −59.3 % | 0.397 | −35.7 % | holds |
| Six-word records | 23.93 ms to 21.72 ms | −9.3 % | 0.909 | −3.3 % | holds |
| Ligature word in every tenth slot | 478.9 ms to 502.5 ms | +4.9 % | 1.038 | +2.5 % | holds |
| Ligature word first | 495.8 ms to 557.6 ms | +12.5 % | **1.113** | +5.7 % | **fails** |
| No ASCII space | 481.8 ms to 544.9 ms | +13.1 % | **1.123** | +10.4 % | **fails** |
| No ASCII space, decomposed umlaut at the end | 476.1 ms to 549.4 ms | +15.4 % | **1.125** | +10.1 % | **fails** |
| First chunk at the limit, decomposed umlaut | 442.3 ms to 515.9 ms | +16.6 % | **1.116** | +4.2 % | **fails** |
| First chunk at the limit, dotted capital I | 449.0 ms to 518.7 ms | +15.5 % | **1.169** | +6.0 % | **fails** |
| Pure ASCII (control) | 33.58 ms to 51.27 ms | +52.7 % | **1.574** | +7.7 % | **fails** |

- **Result.** The cost rule fails for `normalize` in six of twelve corpora, so the candidate is not accepted. The rule held for the index build in every corpus (p95 ratio at most 1.073). The signatures of the normalized text and of the index were identical in every process.
- **Finding.** Pure ASCII text is 53 % slower although it takes the byte path in both versions. The loss therefore comes from the rewritten byte loop, not from the chunking. The fallback cases cost 12 % to 17 %, more than a failed check over a sixteenth of the text explains. Neither was investigated.
- **Open.** The gain on ordinary German text is large. A third candidate would have to leave the existing ASCII path untouched and bound the fallback cost. It is not written.

## A failed check on the first candidate

The first candidate `2cddd32` failed one release gate. The Miri group `core` ran into its limit of 1,800 s after 15 of 27 tests. Cause: the new reference test for fuzzy matching compared 10 records with 6 queries, 2 strategies and 4 thresholds in the interpreter, about a thousand full comparisons with Unicode normalization. Its interpreter sizes had not been measured before the hand-over.

The fix changes test code only. Under `cfg(miri)` the fuzzy reference test now uses 3 records, 1 query and 2 thresholds, and the relation reference test 8 records instead of 12. The native sizes (120 and 150 records, all queries and thresholds) are unchanged, and no existing test was changed. Measured in the interpreter before the last reduction, the two tests took 62.5 s and 63.5 s. Every gate was run again on the corrected commit; the results of `2cddd32` are not used.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md). Run identities and counts are in the release manifest on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.7).
