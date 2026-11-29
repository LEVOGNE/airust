# AIRust 0.6.6 validation record

0.6.6 contains two fixes on top of 0.6.5 (`06ce9bf`): the lifetime of memory supersession markers (`b5f32c3`) and the initialization of the web database (`0300c84`). This record lists the evidence. The release gates and limits are in [RELEASE.md](RELEASE.md).

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents. Other workloads ran during both measurements; their load is recorded with every sample and was not excluded.

## Findings and fixes

Every fix has tests that failed on the unchanged code.

| Area | Finding | Evidence before the fix |
| --- | --- | --- |
| Memory | A `superseded_by` marker stayed when its superseding record was forgotten, removed by retention or stored again without the conflict. The marked record named a missing record and raised no conflicts. | With only an accessor added to the 0.6.5 source, the six new marker tests failed and the fuzz campaign found a marker that named a missing record: 7 of 14 tests failed. |
| Web database | Opening a new database committed 188 separate write transactions. | `a_new_database_is_initialized_in_one_write_transaction` read 188 from the database header instead of 1. The seven tests of `tests/web.rs` took 147 s. |
| Web database | A start that failed halfway left a partly initialized database. Later starts did not treat it as new, so it never received its lookup indexes. | `a_failed_initialization_leaves_the_database_unchanged` found the tables and indexes of the failed start beside the one table that existed before. |

After the fixes all 14 tests of `tests/memory.rs` and all 7 tests of `tests/web.rs` pass; the web tests take 14 s.

The marker semantics are described in the [memory guide](../MEMORY.md#lifetime-of-a-supersession-marker). The test that pinned the earlier behaviour (`a_supersession_marker_outlives_its_forgotten_superseding_record`) was replaced, because the behaviour was changed on purpose.

One additional run outside the test suite: 60,000 seeded random operation sequences of up to 200 operations passed the fuzz campaign with its marker model. The model is an independent re-statement of the conflict rule in the test code. It checks after every operation that a marker names a live record that was written later and conflicts, and that under `SupersedeOlder` an unmarked record has no later record that conflicts.

## First start of the web server

Policy, harness, raw samples and summary: [evidence-2026-11-29/first-start](evidence-2026-11-29/first-start/). The policy was frozen at 2026-11-29T04:31:55Z, before the first sample.

Five rounds, both binaries per round in rotating order, release builds of `06ce9bf` and `0300c84` with the `web` feature. One sample starts the server in an empty directory on the rotational data disk and measures from process start to the first complete HTTP response, then starts it again in the same directory.

| | 0.6.5 (`06ce9bf`) | Candidate (`0300c84`) |
| --- | --- | --- |
| First start, five samples | 34.814, 39.672, 41.501, 46.394, 51.060 s | 0.186, 0.277, 0.313, 0.323, 0.377 s |
| First start, median | 41.501 s | 0.313 s |
| Second start, median (minimum to maximum) | 0.104 s (0.088 to 0.125) | 0.099 s (0.083 to 0.186) |
| Write transactions of the first start | 188 | 1 |
| `fsync` calls of the first start (one untimed run under `strace`) | 753 | 5 |
| Flush requests of the block device during the first start | 1,573 to 2,390 | 8 to 19 |
| Created database | 118,784 bytes, 13 settings, 155 translations, 22 schema objects | the same |
| SHA-256 of the logical dump | `5efbd38f…` in all five samples | `5efbd38f…` in all five samples |

Result against the frozen claims:

- **First start.** Every candidate sample is below every sample of 0.6.5 (0.377 s against 34.814 s). The medians differ by a factor of 132.
- **Second start.** Not slower: the candidate median is 0.95 times the median of 0.6.5.
- **Content.** The logical dump is identical. The database files are not byte-identical, because the header counts the write transactions.

Conditions and failed attempts:

- The 1-minute load average before the samples was between 3.8 and 14.7. Another agent ran builds, tests and a fuzz run on the same disk during the measurement. The block-device counters include that foreign activity.
- One smoke sample with the candidate checked the harness before the measurement (first start 0.49 s). It is not among the samples.
- The first attempt ended before any sample: the harness rejected its own argument list. The second attempt produced all ten timed samples and then failed in its untimed `strace` step. That step was repeated separately; its two counts are from the repetition.
- The numbers hold for this disk. A solid-state disk makes each `fsync` cheaper, so the difference there is smaller; that was not measured.

## Cost of the memory change

Policy, harness, per-round summaries and summary: [evidence-2026-11-29/memory-cost](evidence-2026-11-29/memory-cost/). The policy was frozen at 2026-11-29T04:31:55Z. The raw files of about 0.9 MB each stay local; their SHA-256 values are in `rounds-summary.json`.

The design is that of the 0.6.4 criteria M5.1 to M5.5 ([scope](../validation-0.6.4/SCOPE.md)), run for both binaries: five rounds, three modes, 100,000 records per process, pooled nearest-rank p95. The benchmark source is identical in both sources.

| | 0.6.5 (`06ce9bf`) | Candidate (`0300c84`) | Candidate / 0.6.5 |
| --- | --- | --- | --- |
| `upsert` p95, plain versioned index (control) | 7.57 µs | 7.67 µs | 1.013 |
| `remember` p95 without claims | 9.04 µs | 9.24 µs | 1.022 |
| `remember` p95 with four claims | 20.85 µs | 20.57 µs | 0.987 |
| Retention pass p95, 100,000 records | 21.96 ms | 21.76 ms | 0.991 |
| Freshness pass p95, 100,000 records | 44.29 ms | 43.04 ms | 0.972 |
| Resident-memory growth without claims / plain index | 1.182 | 1.182 | |

Result against the frozen rules:

- **Regression rule.** No ratio is above 1.10. `remember` without claims is 2.2 % slower in the pooled p95, and the control without any memory code differs by 1.3 %.
- **Criteria M5.1, M5.3, M5.4, M5.5.** Passed for both binaries (M5.1: 1.19 and 1.20 against a limit of 1.25).
- **Criterion M5.2 (amended): failed for both binaries on this host.** The limit is 20 µs p95 per record with four claims; 0.6.5 measured 20.85 µs and the candidate 20.57 µs. Every single round of both binaries was above the limit (20.27 to 20.99 µs). The criterion was set and passed on macOS arm64 with 7.67 µs. Under the frozen rule this is a difference of the host and not a regression of this change, and it stays recorded as failed on this host.

Conditions and limits:

- The 1-minute load average rose from 2.7 to 5.3 during the run, caused by foreign builds and tests. A repetition on a quiet host is open; it may or may not bring M5.2 below its limit here.
- The benchmark stores no conflicting claims. The cost of evaluating a marker again is not part of these numbers. It grows with the number of records that share a subject and predicate with the evaluated record.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md). Run identities and counts are in the release manifest on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.6).
