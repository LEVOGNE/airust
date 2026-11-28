# AIRust 0.6.4 memory lifecycle: results

Status on 2026-11-28. All criteria M1–M6 passed; M5 passed in run 4 under amendment 1 after runs 1–3 failed the original M5.2. **0.6.4 is not released.** Criteria: [SCOPE.md](SCOPE.md) section 6, frozen at 2026-11-28T11:01:52Z ([hash](evidence-2026-11-28/criteria-frozen.txt)).

## M1–M4: correctness and robustness

| Criterion | Test (`tests/memory.rs`) | Result |
| --- | --- | --- |
| M1: no silent loss | 10,000 records with 1,000 pinned; retention by age and by capacity | **Passed.** Every removal is reported and recorded as a versioned deletion with reason `retention`. Pinned records are kept, and a dry run leaves the JSON byte-identical. |
| M2: conflicts | 500 seeded conflicts (250 single-valued, 250 opposites) and 500 multi-valued pairs | **Passed.** 500 of 500 reported, 0 false conflicts. `Reject` stores nothing; `SupersedeOlder` keeps history. |
| M3: staleness | 10,000 records: 1,000 with a changed source, 100 with a removed source | **Passed.** 1,000 `Stale`, 100 `MissingSource`, 8,900 `Current` and 1 `Unverifiable`, with 0 false stale. |
| M4: robustness | 3,000 random operations with invariant checks; JSON round trip; corrupted, oversized and over-limit input; fuzz campaign inputs | **Passed.** Native tests pass. The libFuzzer target `memory` found nothing in a 60-second short run, which is not a correctness proof. The Miri group `memory` passed its 3 tests; all 13 Miri groups (131 tests) passed in the same run. |

The Miri group skips the four large 10,000-record fixtures. They run natively and are too slow under the interpreter. This exclusion is declared in `scripts/run_miri.py`.

## M5: cost against plain `VersionedIndex`

The measurement design and thresholds were frozen before run 1 ([policy](evidence-2026-11-28/m5-run1/policy.json)).

- **Design.** 100,000 records per process, 5 rounds of 3 modes in rotating order, pooled nearest-rank p95.
- **Host.** Each run started only after 3 quiet minutes.
- **Data.** Per-round percentile summaries are published with the SHA-256 of each raw file ([run 1](evidence-2026-11-28/m5-run1/), [run 2](evidence-2026-11-28/m5-run2/), [run 3](evidence-2026-11-28/m5-run3/)). The raw per-operation samples (1.5 million values per run) are kept locally.

| Criterion | Run 1 | Run 2 (claims moved, nested index) | Run 3 (hash lookup levels) | Limit |
| --- | --- | --- | --- | --- |
| M5.1 `remember` without claims / `upsert` p95 | 1.085 ✅ | 1.186 ✅ | 1.203 ✅ | ≤ 1.25 |
| **M5.2 `remember` with 4 claims / `upsert` p95** | **3.944 ❌** | **2.814 ❌** | **2.754 ❌** | ≤ 2.0 |
| M5.3 memory, `memory0` / `versioned` | 1.166 ✅ | 1.166 ✅ | 1.166 ✅ | ≤ 1.5 |
| M5.4 freshness pass, 100,000 records, p95 | 14.4 ms ✅ | 15.0 ms ✅ | 14.9 ms ✅ | ≤ 1,000 ms |
| M5.5 retention pass, 100,000 records, p95 | 5.2 ms ✅ | 5.8 ms ✅ | 5.9 ms ✅ | ≤ 1,000 ms |

**M5 failed in every run, on M5.2.**

- **Absolute cost.** `upsert` p95 is about 2.9 µs. `remember` with 4 claims was 11.7 µs in run 1 and 8.2 µs in run 2. That is roughly 120,000 records per second with claims.
- **Run 2 optimization.** Claims are moved instead of copied, and the conflict index is looked up per subject and predicate without allocating keys. This removed about 30 % of the cost with unchanged behavior, and it is kept.
- **Run 3.** Hash lookup levels brought no clear additional gain (2.81 → 2.75) and were reverted. The final code produces a release binary identical to run 2 (`ace68351…`).
- **No further runs.** Run 3 was declared beforehand as the last optimization attempt, and no more runs were made to reach a pass.

The remaining cost is the conflict check and the index entry per claim in ordered maps. Meeting 2.0× would need a different representation, such as interned identifiers, or a revised criterion. Either is a user decision.

### Run 4 under the amended M5.2 (2026-11-28 12:38 UTC)

[Amendment 1](SCOPE.md) replaced the M5.2 ratio with an absolute budget of at most 20 µs pooled p95 per record with 4 claims. The user approved it after runs 1 to 3 failed, and it applies only to later runs. Run 4 used the final code (release binary identical to run 2, `ace68351…`), the same design and the same host rule ([evidence](evidence-2026-11-28/m5-run4/)).

| Criterion | Run 4 | Limit |
| --- | --- | --- |
| M5.1 | 1.145 ✅ | ≤ 1.25 |
| **M5.2 (amended)** | **7.67 µs ✅** | ≤ 20 µs |
| M5.3 | 1.166 ✅ | ≤ 1.5 |
| M5.4 | 14.1 ms ✅ | ≤ 1,000 ms |
| M5.5 | 5.6 ms ✅ | ≤ 1,000 ms |

**M5 passed in run 4 under the amended criterion.** For transparency, the original ratio would still fail at 2.667. Runs 1 to 3 remain failed under the original wording.

## M6: compatibility

- The feature is optional and default features stay empty. The minimum Rust version is unchanged at 1.89.
- The support matrix lists 41 features, and the CI and testplan feature lists include `memory`.
- **M6 passed.** The full profile on the working tree (testctl run `20261128T123925Z-7a41fb6f`) passed:
  - `test.sh`: 1520 passed
  - all-feature tests: 958
  - Rust 1.89 and 1.92, and the backend
  - concurrency: 2375
  - stress
  - deep ASAN fuzzing of five targets including `memory` (1200 s each, no artifact; not a correctness proof)

  The 13 Miri groups (131 tests) were reused from run `20261128T120317Z-99ba7e3a`, because their inputs were identical.
