# FLOAT1: cost of exact float parsing when loading snapshots (rule, frozen before the first sample)

FLOAT1 enables serde_json's `float_roundtrip`, so that floats in snapshots load with the value that was written. It is a correctness fix and ships regardless of this measurement; the measurement states its cost and checks that loads without floats do not become slower.

- Arms: A = the commit before the change (`identity.txt`), A2 = a byte-identical copy of A's program, B = the change. Sources from `git archive`, built separately, release profile of the repository.
- Program `probe`: builds snapshots in memory with the same generator in every arm, then times `Engine::from_json` and `MemoryStore::from_json` on them. Cells: `engine-none` (100,000 entries, metadata `{"project": "p<i%97>"}`), `engine-two` (100,000 entries, metadata with two floats `score` in [0, 1) and `weight` in [0, 1000)), `engine-many` (20,000 entries, 32 floats each), `memory-two` (50,000 records with the `engine-two` metadata). Per process and cell: one untimed load, then seven timed loads; the process value is their median.
- Nine rounds; per round the cells in rotated order and per cell the three arms directly one after another, also rotated by round. 108 processes, one at a time. Before each process: no test-control lock in either repository, no measuring process of another agent, 1-minute load recorded.
- Estimator: median over the nine process values per arm and cell. Control: A2/A in [1/1.10, 1.10] for every cell, otherwise the cell is not decidable.
- Expectation checked: `engine-none` B/A at most 1.10. A larger value there is unexpected, because no float is parsed, and blocks the release until explained.
- Reported, not gating: B/A of `engine-two`, `engine-many` and `memory-two`, and the number of rounds in which B was slower.
- Equality before timing: in every arm each loaded snapshot serializes back; in B byte-identical to the input in all cells; in A and A2 the number of changed floats is recorded.
- One series, nothing repeated. Only in a window without other agents' measurements.
