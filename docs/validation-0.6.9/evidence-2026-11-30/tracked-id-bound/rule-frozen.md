# OPT01: cost rule for the tracked-ID limit and the purge (frozen before the first sample)

Question: does the change `778bce2` (limit check in `VersionedIndex::upsert`, error mapping in `MemoryStore::remember`, two new methods) make the existing write paths slower?

- Arms: `baseline` is `9fede70` (library source identical to 0.6.8), `control` is a byte-identical copy of the baseline program, `candidate` is `778bce2`. Programs: `examples/memory_benchmark.rs` of each source, built from `git archive` exports with `cargo build --release --locked --offline --features memory`, rustc 1.100.1.
- Design: the 0.6.6 memory cost design (modes `versioned`, `memory0`, `memory4`; 100,000 records per process; one process at a time) with a control arm and nine rounds instead of five. The nine cells rotate their start position by one per round, so every cell runs once at every position.
- Quantities per arm: write latency of the three modes, the retention pass and the freshness pass. For each: the pooled nearest-rank p95 over all processes (the estimator of the earlier records) and the median over the processes of the process p95.
- Control: `control` over `baseline` must lie between 1/1.10 and 1.10 for both figures of all five quantities. Otherwise the outcome is "not decidable on this host", and no cost statement is made.
- Cost rule: `candidate` over `baseline` at most 1.10 for both figures of all five quantities. The mode `versioned` is a measured path here, not a control, because `upsert` changed.
- Reported, not deciding: the criteria M5.1 to M5.5 for all three arms. M5.2 (20 µs) is known to be missed on this host and is the subject of a separate item.
- One series, nothing repeated, load recorded before every process, abort when a test-control lock exists.

The scenario program (`scenario/src/main.rs`, 200 rounds of 1,000 new IDs with retention to 1,000 records, with and without purge) reports counts and bytes, which are deterministic, and durations of the purge calls, which are informative and not part of the rule.
