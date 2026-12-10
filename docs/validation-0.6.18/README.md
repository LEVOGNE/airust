# AIRust 0.6.18 validation record (in preparation)

0.6.18 follows 0.6.17. It collects changes from the read-only scan `RESTSCAN2` by the analysis agent (on `865a8d8`, with the `HYBRIDCTX3` pass up to `a6af5c5` taken into account), under the owner's decision authority of 2026-11-30. No change has been adopted yet.

Each change needs a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), a test of its own contract that already passes on the base, and a deliberately wrong variant that the new test rejects. A candidate that makes any case worse in requested bytes or peak heap is closed without adoption.

Assigned in this order: `CTXOPTS1` (rank 1: `ContextAssembler::query` clones the search options of all three modes and then replaces their context with the computed scope), `FUZZYROWS1` (rank 2: `bounded_distance` sizes both rows by its second argument), `CTXEXCERPT1` (rank 3: excerpt trimming normalizes the same word once per query term; count first). The local-reranker result vector stays a note until a count shows a gain.

## Known limits

- **One host.** All counts and tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
