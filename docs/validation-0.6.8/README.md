# AIRust 0.6.8 validation record

0.6.8 contains one measured change on top of 0.6.7 (`408cc21`): faster normalization of text with non-ASCII characters (`29d0490`). It changes no normalized text and no index signature. It is the third candidate for this item; the two earlier ones failed their cost rules and are recorded in the [0.6.7 validation record](../validation-0.6.7/README.md#chunked-unicode-normalization-rejected-negative-result).

This record also holds the repetition of the 0.6.6 memory cost comparison on a quiet host.

The candidate was implemented by a second automated agent on a separate branch. The lead developer read the change, the tests and the measuring rule before the measurement and decided on acceptance under that rule. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. During both measurements nothing else was started on the host; the load before each process is recorded with the samples.

## Normalization of non-ASCII text (accepted)

Rule, measuring program, all samples and the summary: [evidence-2026-11-29/unicode-normalization](evidence-2026-11-29/unicode-normalization/). The rule was frozen with a checksum at 2026-11-29T20:17:01Z, before the first sample. It is the rule of the rejected second candidate with a new baseline and candidate; the measuring program is byte-identical to the one used then.

### Change

`text::normalize` sends every text with one non-ASCII character through NFKC, per-character lowercase and NFKC again. The candidate keeps that path and adds a bounded prefix step before it:

- The text is split before ASCII spaces (U+0020, U+0009 to U+000D). Such a character has canonical combining class 0 and is unchanged by NFKC and by lowercase, so both NFKC passes treat the pieces independently.
- A separator is searched only within the first sixteenth of the text length after the start of a piece. A pure ASCII piece is lowercased bytewise. A non-ASCII piece is only lowercased when the UAX #15 quick check answers `Yes` for the piece and for its lowercase form.
- When a piece fails the check, or no separator lies within the bound, the previous loop takes over from the start of that piece, with the same output buffer and the same pending-space state.
- The branch for pure ASCII text is unchanged byte for byte. Texts shorter than 16 bytes and texts without ASCII spaces take the previous path completely.

### Measurement

Baseline `a54eaf7` (the source of 0.6.7 plus documentation), candidate `29d0490`, each exported with `git archive` and built separately: `rustc` 1.100.1, release profile, thin LTO, one codegen unit, `--locked`, the same harness source and lock file.

Twelve generated corpora of 20,000 records each. Two metrics: one `text::normalize` call per record (15 timed passes per process, 105 samples per version) and one `Engine::from_entries` build (7 timed builds per process, 49 samples per version). Seven process pairs in alternating order; samples pooled per version.

Estimator: pooled median and pooled p95 on ascending sorted samples with the 0-based rank `ceil((n-1)*f)`, not the nearest-rank estimator `ceil(n*f)` used in other records of this repository. With 49 samples the p95 of the build metric is the third-largest value.

| Corpus | `normalize` median, baseline to candidate | Change | p95 ratio | Index build median change | p95 ratio |
| --- | --- | --- | --- | --- | --- |
| German words with umlauts | 479.9 ms to 127.3 ms | −73.5 % | 0.271 | −35.2 % | 0.639 |
| German, ligature and fullwidth letters at the end | 486.7 ms to 143.2 ms | −70.6 % | 0.294 | −33.3 % | 0.649 |
| German, decomposed umlaut at the end | 463.3 ms to 141.9 ms | −69.4 % | 0.293 | −33.4 % | 0.646 |
| ASCII, last quarter one piece with a decomposed umlaut | 523.2 ms to 191.6 ms | −63.4 % | 0.366 | −37.1 % | 0.611 |
| Ligature word in every tenth slot | 461.7 ms to 426.2 ms | −7.7 % | 0.928 | −2.1 % | 0.971 |
| Ligature word first | 482.6 ms to 470.8 ms | −2.4 % | 0.975 | −0.6 % | 0.996 |
| No ASCII space | 466.9 ms to 458.6 ms | −1.8 % | 1.023 | +0.8 % | 1.001 |
| No ASCII space, decomposed umlaut at the end | 471.2 ms to 464.4 ms | −1.5 % | 1.031 | +0.8 % | 0.994 |
| First piece at the limit, decomposed umlaut | 426.0 ms to 440.3 ms | +3.3 % | 1.013 | +4.6 % | 1.015 |
| First piece at the limit, dotted capital I | 439.7 ms to 468.3 ms | +6.5 % | 1.027 | +6.9 % | 1.045 |
| Six-word records | 23.88 ms to 23.99 ms | +0.5 % | 0.992 | +5.3 % | 1.019 |
| Pure ASCII (control) | 35.43 ms to 33.17 ms | −6.4 % | 0.927 | −0.6 % | 0.996 |

Result against the frozen rule:

- **Correctness.** The signatures of the normalized text and of the index were identical between both versions for every corpus in every process.
- **Cost rule.** The candidate's pooled p95 is at most 1.10 times the baseline's in all 24 cases; the largest ratio is 1.045.
- **Gain rule.** A gain is stated where the pooled median is lower and the candidate was faster in at least six of seven pairs: both metrics for the first four corpora of the table (seven of seven pairs each), and the normalization metric for the two ligature corpora (seven and six of seven).
- **Slower cases.** Five corpora have a slower median or p95 in at least one metric; all are in the table. The largest loss is the corpus whose first piece is exactly a sixteenth of the text and fails the second check at its end: 6.5 % in the normalization median and 6.9 % in the index build median, in seven of seven pairs.
- **Control.** Pure ASCII text takes unchanged code in both versions and still differed by 6.4 % in the normalization median. Differences of that size can come from code layout alone, and every figure above should be read with that margin.

Conditions:

- The 1-minute load average before the 14 processes was between 0.08 and 1.21 (median 1.01). No test-control run was active.
- The series ran once. Nothing was repeated.
- The corpora are generated. Texts with long first words, texts in scripts that do not use ASCII spaces and real documents were not measured; by construction the last two take the previous path.

### Tests

- A reference test compares `normalize` with the full NFKC, lowercase, NFKC chain for every Unicode scalar value alone; for every value that the quick check does not accept, behind a prefix that takes the new path and next to each of the six ASCII spaces, so that the hand-over to the previous loop is exercised; for the other values bundled in texts long enough to take the new path; for a separator on the last allowed byte and one byte later; and for 20,000 seeded mixed strings. It passes on the unchanged 0.6.7 code and on the change.
- A module test checks the search bound for all six separators on the last allowed position and one position later.
- Before the hand-over the reference test detected three deliberately wrong variants (a lost separator, skipped checks, a discarded fallback piece), and the module test a search that was one byte too wide.
- Cost of the tests: the reference test takes about 21 s natively. In the Miri interpreter it uses a reduced sample of scalar values with seven targeted values and took 59.55 s on the candidate; the module test took 0.21 s.

## Memory cost comparison, repeated on a quiet host

Raw summaries: [evidence-2026-11-29/memory-cost-quiet-host](evidence-2026-11-29/memory-cost-quiet-host/). This repeats the frozen design of the [0.6.6 record](../validation-0.6.6/README.md#cost-of-the-memory-change) with the same two binaries (their checksums are unchanged) and the same harness: 0.6.5 (`06ce9bf`) against the 0.6.6 memory change (`0300c84`), five rounds, 100,000 records per process, pooled nearest-rank p95. The 1-minute load average rose from 0.40 to 0.76 during the run, which is the run's own load.

| | 0.6.5 | 0.6.6 change | Ratio |
| --- | --- | --- | --- |
| `upsert` p95, plain versioned index (control) | 7.64 µs | 7.53 µs | 0.986 |
| `remember` p95 without claims | 9.11 µs | 8.97 µs | 0.985 |
| `remember` p95 with four claims | 19.82 µs | 20.75 µs | 1.047 |
| Retention pass p95 | 21.58 ms | 21.67 ms | 1.004 |
| Freshness pass p95 | 42.87 ms | 41.86 ms | 0.976 |

- **Criterion M5.2** (`remember` with four claims at most 20 µs p95): met by 0.6.5 with 19.82 µs and **not met by the 0.6.6 change** with 20.75 µs. In four of five rounds the 0.6.6 change was above 20 µs; 0.6.5 was above it in one of five. The memory code is unchanged since 0.6.6, so this holds for 0.6.7 and 0.6.8 as well.
- **Criteria M5.1, M5.3, M5.4, M5.5:** met by both.
- **Regression rule of the 0.6.6 record** (ratio above 1.10): not triggered; the largest ratio is 1.047.
- **Both runs together.** Under foreign load in the morning the four-claim p95 was 20.85 µs for 0.6.5 and 20.57 µs for the 0.6.6 change (ratio 0.987); on the quiet host it was 19.82 µs and 20.75 µs (ratio 1.047). The difference between the versions changed sign between the runs, so these two runs do not show whether the 0.6.6 change costs anything. What both runs show is that the current memory code misses the limit on this host by 0.6 µs to 0.8 µs.
- **Open.** The limit was set on macOS arm64, where the same benchmark measured 7.67 µs. Whether to optimize the four-claim path or to state a budget per host is a decision for the project owner. The limit was not changed.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md). Run identities and counts are in the release manifest on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.8).
