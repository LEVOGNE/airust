# Optimization measurements of 2026-12-01

Two phase measurements of items in the [work program](../../WORK-PROGRAM-NEXT.json), each on an instrumented lab copy with a control arm and a byte-identical second control: where the time of an MCP answer goes (`OPT12`), and where the time of an `upsert` goes (`UPSERT1`), followed by a lab study of the one candidate the second measurement suggested. None of them changes the product.

The measuring programs and rules were written by a second automated agent. The lead developer and a review thread read and confirmed each rule before its run, and the lead developer recomputed the deciding figures from the raw samples. This is the project's own work, not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. Every series ran once, one process at a time, in a window agreed with the other agents on the host: the two phase measurements between 17:10 and 17:14 Berlin time, the block study between 19:36 and 19:50. Nothing was repeated. All workloads are synthetic.

The frozen rule texts are in German and are kept as frozen (`rule-frozen.de.md`; the checksum lists name them by their original file names). The raw per-process files stay local; their checksums are in each directory. Scripts carry a `.txt` suffix.

## MCP answers: phase profile (closed, no candidate)

Directory: [mcp-phase-profile](mcp-phase-profile/). Rule `4ce8f28f…`, frozen at 2026-11-30T18:04:52Z, the second version after the review thread asked that only the six default cells decide and that the noise bands apply per cell. Source `4377b73`.

The analysis report of 2026-11-29 suspected that the MCP server spends time parsing its own retrieval response back into a value before the output budget is checked. The instrumented copy timed six server phases per request: retrieval, assembling the response, sources, reparsing, the budget check and the envelope check. The last three can change without changing the MCP contract.

- 42 processes: two corpora, seven rounds, three arms; per process twelve cases (1, 3 and 32 query words, limit 5 or 20, excerpts of 512 or 4,096 bytes), 30 requests each. Every answer matched the oracle.
- **Deciding:** in each of the six default cells (limit 5, excerpts of 512 bytes), the median of reparsing plus the two checks against the median end-to-end time of the instrumented arm, go at 15 % or more.

| Corpus | Words | End-to-end median (control) | Share of the three phases |
| --- | ---: | ---: | ---: |
| base | 1 | 742 µs | 7.84 % |
| base | 3 | 1,026 µs | 5.87 % |
| base | 32 | 22,045 µs | 0.41 % |
| long_documents | 1 | 833 µs | 7.12 % |
| long_documents | 3 | 1,020 µs | 6.46 % |
| long_documents | 32 | 16,295 µs | 0.59 % |

- Noise band (second control against control) 0.978 to 1.009, instrumentation overhead 0.990 to 1.012, both inside 1.10 in every default cell. With limit 20 the share reached 12.9 %, still below the threshold, and these cells do not decide.
- **Decision under the frozen rule: no go.** `OPT12` is closed without a change. The end-to-end time includes the wake-up between Tokio threads of the in-process client, which makes the share smaller than the share of server time; the report gives both ([result](mcp-phase-profile/result.de.md), [summary](mcp-phase-profile/summary.json)).
- **Deviation.** The frozen script ran the arms of a corpus as control, second control, instrumented copy; the rule text named control, instrumented copy, second control. The deciding share is taken from the instrumented processes alone, so the order does not change the decision. Recorded, not repeated.

## Upsert: phase measurement (go for the postings)

Directory: [upsert-phases](upsert-phases/). Rule `cd35edfa…`, frozen at 2026-12-01T13:42:39Z. Source `66b1dea`, which contains the conflict index change of 0.6.10.

After that change, the `upsert` inside `remember` was the largest remaining block of a slow memory write, and it grew with the store. The instrumented copy timed ten phases of `VersionedIndex::upsert` and `Engine::insert_validated`, with the timer cost measured per process and subtracted per interval.

- 45 processes: three modes (`versioned` with the public `upsert`, `memory0` and `memory4` with `remember`), five rounds, three arms; 100,000 new IDs per process, `history_limit` 0. Every snapshot matched the oracle, no record was replaced and no journal path ran.
- **Deciding:** among the operations of the instrumented arm at and above its pooled p95, the median of one single phase reaches at least 10 % of the median operation time of the same operations; no sums of phases.

| Mode | Slow operations | Their median | Postings loop | Share | Postings loop, median of all operations by quarter of the store |
| --- | ---: | ---: | ---: | ---: | --- |
| `versioned` | 25,205 | 9.24 µs | 3.70 µs | **40.0 %** | 1.52, 1.77, 1.82, 1.90 µs |
| `memory0` | 25,046 | 10.87 µs | 3.75 µs | **34.5 %** | 1.55, 1.82, 1.87, 1.94 µs |
| `memory4` | 25,067 | 17.87 µs | 2.44 µs | **13.7 %** | 1.65, 1.91, 1.97, 2.04 µs |

- Control bands: second control against control 0.981 to 1.005, instrumented against control at most 1.077, inside the frozen limits in every mode.
- No other phase reached the threshold; tokenization came next with 6.1 % to 6.8 %.
- **Decision under the frozen rule: go for the postings loop** in all three modes ([result](upsert-phases/result.de.md), [summary](upsert-phases/summary.json), [recomputation](upsert-phases/lead-recompute.json)). A go is a mandate to investigate, not a measured gain.
- **What it means.** In the slow operations the postings loop took about twice its typical time. A counting replay without timing (step 2, analysis agent) assigned 68 % of the slow `versioned` operations to the positions where the six words that every synthetic record contains need new B-tree nodes in all six lists at once. That synchrony is a property of the synthetic corpus; in 1,143 sections of the project's own documentation at most three such lists grew at the same insertion. The next step was therefore a lab study of a block form for long postings lists, decided on natural text and on build time and memory, not on the synthetic p95 alone.

## Postings as bounded sorted blocks (closed, not pursued)

Directory: [postings-block-study](postings-block-study/). Rule `60b3a5e1…`, frozen at 2026-12-01T16:57:30Z, before any timed sample. Source `66b1dea`.

The lab variant B keeps a postings list as a B-tree up to 64 IDs and as sorted blocks of at most 64 pairs above that; A is the present tree, A2 a byte-identical copy of each A program. Before the run, 3,792 search signatures with score bits and 18 state files with snapshots and cache bytes were byte-identical between A and B, with and without `shared-index`, and three deliberately wrong variants failed that check ([checks](postings-block-study/equality-checks.de.md)). 159 processes ran once between 19:36:01 and 19:49:22 Berlin time: seven rounds of two corpora in both index forms with all three arms, the read and write controls of an earlier pre-study, and twelve heap-counting processes.

| Corpus | Build B/A, direct | Build B/A, shared | Live heap B/A, direct | Live heap B/A, shared |
| --- | ---: | ---: | ---: | ---: |
| 100,000 synthetic records | 0.382 | 0.422 | 0.755 | 0.760 |
| 1,143 sections of the project documentation | 0.872 | 0.893 | 0.994 | 0.982 |

- **Formally not decidable.** The control arm missed its band in five cells, all below one microsecond (missing-term search, end of a list, first write to a clone; A2/A 0.833 to 1.125).
- **Costs.** 101 deciding cost figures exceeded B/A 1.10: replacing a frequency ×4.42, inserting into the middle of a full block ×3.20 at p95, reverse insertion ×3.00, combined insert and remove in the earlier pre-study ×1.25, positioning and walking short lists ×1.27 and ×1.37.
- **Decision: closed, no product branch, no repetition.** The build gain comes from appending in ascending ID order (12,368 new end blocks and no split in the synthetic build; 89 splits in the natural one). Inserting in the middle, replacing and positioning the cursor pay for it, and the read path serves every search. A later design would have to speed up appending only, without making reads or changes in the middle dearer; no such work is planned ([result](postings-block-study/result.de.md), [summary](postings-block-study/summary.json)).
