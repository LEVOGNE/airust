# AIRust 0.6.7 release verification

0.6.7 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.7) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.7) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.7-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs. The agent harness ends a background command after two hours, so the deep checks are run in several commands; every run identity is in the release manifest
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example, the marker example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The three accepted changes were measured as single commits against their predecessors ([validation record](README.md)). The release commit contains exactly these three commits, the version number, documentation and a reduction of the interpreter workload of two new tests; the measurements are reused, not repeated on the combined source.

## Result (2026-11-29)

All gates passed on the release commit, and 0.6.7 is published.

- **Source.** Release commit `408cc21`; annotated tag `v0.6.7` (tag object `4095c38`). It contains the three accepted changes as `769172e`, `874cef3` and `eb48550`, and the test adjustment `bb2c298`.
- **Package.** `airust-0.6.7.crate`, 7,935,952 bytes, 4,305 files, SHA-256 `0c4bb03c16b9c2b8b93f9ae40cb108a58eff2fa921e9cf90336ee2bf490e0638`. The anonymous registry download and the GitHub release asset are byte-identical to the local package.
- **Quick candidate run** `20261129T160537Z-ded3246a`: format, both Clippy sets, 268 default tests, 982 all-feature tests (1 ignored), contracts, the concurrency suite and a short ASAN fuzz run of the lexical target.
- **Full profile**, run `20261129T161232Z-41b5332f`, isolated worktree, deep budget 80 minutes, completed with result passed. Fresh suite: the checks above, the controller tests, the PDF backend, the complete `test.sh` with 1,547 test passes, Rust 1.89 and 1.92, the backend ABI and provenance. Deep checks: all 13 Miri groups (140 tests; the group `core` passed 27 tests in 1,392 s), 25 repetitions of the concurrency suite (2,450 passes) and the stress examples.
- **Fuzz run** `20261129T173339Z-e733daef` (`nightly --focus fuzz`): knowledge 1,201 s with 17,929 executions, lexical 1,201 s with 15,968, memory 1,201 s with 200,121 and PDF 1,501 s with 16,095. No run produced an artifact. Other workloads ran on the host during these runs.
- **Not repeated on the release commit.** The deep fuzz run of the worker-protocol target (901 s, 28,306,800 executions, no artifact) ran on the first candidate `2cddd32`. Its inputs in the test plan, the protocol source, the fuzz crate with its lock and the toolchain, are identical on `408cc21`, so the test control did not report it as due.
- **Failed and stopped runs.** On `2cddd32` the Miri group `core` ran into its limit of 1,800 s ([validation record](README.md#a-failed-check-on-the-first-candidate)); that run was then stopped. A full run on the intermediate commit `bb2c298` was stopped by the operator during its fresh suite in order to include one more measured change. No result of either run is used, apart from the worker-protocol fuzz run named above.
- **Consumers.** Sixteen runs against the extracted package with Rust 1.89.0 and 1.92.0, including `relate`, fuzzy matching and exact semantic search with score bits compared against `cosine_similarity`; the native worker with Rust 1.92.0 completed 8 load, score and drop cycles of 80 scored results each with bit-identical scores and an empty snapshot directory after every drop; two registry consumers with Rust 1.89.0 built the semantic and the relation example from crates.io.
- **Audit.** `cargo-audit` 0.23.0, advisory database `ab9242e` of 2026-11-29: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser`, and `anymap2` in the backend lock.
- **Hosted CI.** Branch run 46282061054, master run 46282692806 and tag run 46298394718: 6 of 6 jobs each, on Linux and macOS arm64.

## Limits

- **Synthetic workloads.** The stated gains were measured on generated data with the estimator named in the validation record. They are not application measurements.
- **Control difference.** The unchanged token-overlap control of the first series differed by 9.9 % in the median. Effects of that size can come from code layout alone.
- **Web vector search.** Only the scoring changed. The search still loads and tokenizes the whole collection on every query and runs under the read lock of the web state; insertion still stores a dense vector of the vocabulary size.
- **Not included.** Two candidates failed their cost rules and are not part of this release: stored vector norms computed on insertion, and chunked Unicode normalization.
- **Semantic search.** The norm of a stored vector is computed on its first use, so the first search on a new index does that work; a stored vector takes 24 bytes beside its buffer instead of 8 on 64-bit targets.
- **Memory cost criterion M5.2.** Unchanged from 0.6.6: not met on the Linux host under foreign load; a repetition on a quiet host is open.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures were measured on macOS arm64 for the 0.6.5 web terminal source and were not measured again.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness. No Miri group covers the web or the semantic module.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Deleted IDs keep a revision head (`OPT01` in the work program). Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
