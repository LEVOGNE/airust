# OPT04: start cost of a model worker (rule, frozen before the first sample)

Question: how much of a worker start is the second SHA-256 pass over the 470,883,696-byte model, and is it worth hashing both passes in parallel?

- Program `probe/src/main.rs`, built from `git archive 77b0746` (work-0.6.10) with Rust 1.92.0, release, thin LTO, one codegen unit. Modes, one per process: `copy` (std::fs::copy of the model into the snapshot parent), `hash1` and `hash2` (one or two SHA-256 states over the same 1 MiB reads, sha2 0.10.9), `memory` (FastEmbedReranker from memory), `snapshot` (FastEmbedReranker from a private snapshot), `worker` (ProcessReranker until Ready).
- One untimed worker start first. Then 15 rounds; each round runs the six modes once, the start position rotating by one per round. One process at a time, load recorded before each, abort when a test-control lock exists. Page cache warm. Every process must leave the snapshot parent empty.
- Reported: median and maximum per mode, load range.
- Decision: a candidate "both hash passes in parallel" is built only if (median hash2 - median hash1) / median worker >= 0.25. Otherwise the item is closed for hashing, and the start cost is recorded as measured.
- One series, nothing repeated. Only in a window agreed with Rusterpret and the AIRust Debugger.
- Seen before freezing: one smoke run per mode at a 1-minute load of about 11 (local-lab/opt04-start/smoke.jsonl), to check that the program works. Its values are not used. The threshold of 0.25 was written in PLAN.md at 16:45, before that smoke run.
