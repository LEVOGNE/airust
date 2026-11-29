# AIRust 0.6.8 release verification

0.6.8 is released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Earlier releases and the PDF backend 0.3.5 are unchanged. The backend is not republished.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.8) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.8) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.8-2026-11-29/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: the Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection
  - a RustSec audit of all three lock files
  - extracted-package consumers with Rust 1.89 and 1.92: the README example, a normalization example with non-ASCII text, the relation and semantic examples, the memory guide example, the marker example and the three quickstart examples
  - the real native worker with Rust 1.92, the pinned model and the pinned ONNX Runtime
  - exact-source master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** The change was measured as the single commit `29d0490` against `a54eaf7` ([validation record](README.md)). The release commit adds the version number and documentation to that commit; the measurement is reused, not repeated.

## Limits

- **Synthetic corpora.** The stated gains were measured on generated text with the estimator named in the validation record. They are not application measurements.
- **Where there is no gain.** Pure ASCII text, texts shorter than 16 bytes, texts without ASCII spaces (for example text in scripts that do not separate words with spaces) and everything after the first piece that fails the check take the previous path.
- **Slower cases.** Text whose first piece is exactly a sixteenth of its length and fails the check at its end was up to 6.5 % slower in the normalization median and 6.9 % in the index build median, within the frozen limit.
- **Control difference.** The unchanged pure-ASCII path differed by 6.4 % in the median between the two builds.
- **Test cost.** The new reference test adds about 21 s to a native test run and about 60 s to the Miri group `core`, which then needs about 1,450 s of its job limit of 1,800 s.
- **Memory cost criterion M5.2.** Not met by the current memory code on the Linux host: 20.75 µs p95 on a quiet host against a limit of 20 µs ([validation record](README.md#memory-cost-comparison-repeated-on-a-quiet-host)). The limit was not changed.
- **Platforms.** Local checks ran on Linux x86_64 only. macOS arm64 is covered by hosted CI. Windows and Intel macOS are not covered.
- **Size figures.** The README figures were measured on macOS arm64 for the 0.6.5 web terminal source and were not measured again.
- **Linux prerequisite.** The `web`, `bots` and `pilot` features need the system OpenSSL development files on Linux ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- **Search budgets.** Bounded fuzzing and Miri are finite searches. They found nothing within their budgets; that is not a proof of correctness.
- **Unchanged limits.** Memory conflicts cover caller-declared claims only, freshness compares version labels, and retention runs only when called. Deleted IDs keep a revision head (`OPT01` in the work program). Process-worker latency depends on host load. Each native worker needs more than 1 GiB. The independent quality gate stands at 0 of 50, and no independent timed onboarding exists.
