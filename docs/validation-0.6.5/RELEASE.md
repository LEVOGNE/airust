# AIRust 0.6.5 release verification

On 2026-11-29 the user authorized merging, pushing and publishing **0.6.5**: the master branch, an annotated tag, crates.io and a GitHub Release. The same instruction is a standing authorization for later versions that have passed the complete release gates. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.5) carries the exact crate, checksums and the release manifest.
- The [registry version](https://crates.io/crates/airust/0.6.5) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.5-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, the memory guide example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - registry consumers
- **Deep checks.** Miri, the repeated concurrency suite, the stress examples and deep fuzzing ran on the candidate `5a529f7` ([validation record](README.md)). The release commit differs from that candidate in documentation only. The test control decides from its input fingerprints which of these checks run again; the release manifest states which results were executed on the release commit and which were reused.
- **Native assets.** The model files and ONNX Runtime of the earlier host were not moved. They were downloaded again on 2026-11-29 from the pinned sources and verified against the recorded sizes and SHA-256 values: the model by `scripts/download_reranker.py` against `docs/models/mmarco-minilm-v2.json`, the runtime against the wheel pinned in the hosted native-worker job.

## Result (2026-11-29)

All gates passed, and 0.6.5 is published.

- **Source.** Release commit `06ce9bf`; annotated tag `v0.6.5` (tag object `7ce6fee`).
- **Package.** `airust-0.6.5.crate`, 7,694,034 bytes, 4,223 files, SHA-256 `eccc614d40c44ae126a7d88efa443e5726e6d2e1767292d4fa184aaa40e8d751`. The anonymous registry download and the GitHub release asset are byte-identical to the local package.
- **Test control.** `full` run `20261129T040219Z-dac7a45c` on `06ce9bf` executed every quick and full check fresh: 266 default tests, 969 all-feature tests (1 ignored), the complete `test.sh` with 1,532 test passes, Rust 1.89 and 1.92, the PDF backend. It reused the 13 Miri groups of run `20261128T205951Z-7c6a7fcc` because their inputs and configuration were identical. Before it, `quick --candidate` run `20261129T034730Z-e1079ea6` on `06ce9bf` executed the concurrency suite and five short ASAN fuzz runs without an artifact.
- **Not executed again on the release commit.** The repeated concurrency suite, the stress examples and the deep fuzz runs: they ran on `5a529f7`, whose source is identical.
- **Consumers.** Ten runs against the extracted package with Rust 1.89.0 and 1.92.0; the native worker with Rust 1.92.0 completed 8 load, score and drop cycles of 80 scored results each with bit-identical scores and an empty snapshot directory after every drop; a registry consumer with Rust 1.89.0 built the memory guide example from crates.io.
- **Audit.** `cargo-audit` 0.23.0, advisory database `3eebb90`: no vulnerability in the three lock files; maintenance notices for `chrono`, `paste`, `ttf-parser`, and `anymap2` in the backend lock.
- **Hosted CI.** Master run 46223006446 and tag run 46224537979: 6 of 6 jobs each, on Linux and macOS arm64.

## Limits

- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures (about 13 MB binary, about 12 MB idle memory) were measured on macOS arm64 on the 0.6.5 web terminal source before the review fixes. They were not measured again after those fixes. One Linux observation is in the [validation record](README.md) and is a separate configuration.
- **First start.** On a rotational disk the first start of the web server with a new database took 37 s in one observation; later starts took 0.24 s. The cause was not profiled.
- **Memory supersession markers.** A `superseded_by` marker stays when its superseding record is forgotten, removed by retention or rewritten ([guide](../MEMORY.md)). The behaviour is documented and pinned by a test, not changed.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness. The fuzz corpora on this host start from the versioned seeds.
- **Unchanged limits from 0.6.4.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
