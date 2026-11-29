# AIRust 0.6.5 validation record

**Publication state:** the user authorized the release on 2026-11-29; [RELEASE.md](RELEASE.md) and the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.5) govern it. This record is the engineering evidence collected on 2026-11-28, while the release was paused and nothing was published. It is not a release receipt.

All checks below ran on 2026-11-28 on the candidate commit `5a529f7` of the local branch `review-0.6.5-linux-host`, in the isolated worktree of the test control unless stated otherwise. Later commits on that branch change only this record, the session handoff and the work program. A release repeats the release gates on its own commit.

## Source and host

- Baseline: `master` at `29687e4` (identical to `origin/master` on 2026-11-28), package version 0.6.5.
- Host since 2026-11-28: Linux x86_64 (`x86_64-unknown-linux-gnu`, Ubuntu 26.04, 32 logical CPUs, 60 GiB RAM), shared with other workloads. Earlier evidence was recorded on a macOS arm64 host and is not carried over.
- Toolchains: stable 1.100.1, 1.89.0, 1.92.0 and nightly 1.102.0 (2026-11-27) with Miri, in a project-local `RUSTUP_HOME`. OpenSSL 3.5.5 development files were supplied through `OPENSSL_INCLUDE_DIR` and `OPENSSL_LIB_DIR`, because the system package is not installed ([host prerequisites](../TESTPLAN.md#host-prerequisites)).
- Not moved from the earlier host: `local-lab/` (release receipts, model files, ONNX Runtime, consumers) and `.testctl/` (run status, fuzz corpora). Fuzz corpora on this host start from the versioned seeds.

## Baseline before any change

`testctl quick` on the unchanged `29687e4`:

| Check | Result |
| --- | --- |
| Format, Clippy (default) | passed |
| Default tests | 266 passed |
| All-feature tests | 960 passed, 1 ignored (the helper launched by its parent test) |
| Feature/support and MCP dependency contracts | passed |
| Test-control tests | 24 passed |
| PDF backend regressions | 14 passed |
| Clippy and tests with all features, first attempt | **failed**: `openssl-sys` found no OpenSSL development files; passed after they were supplied |
| Fuzz targets (`--locked`) | **could not be built**: `fuzz/Cargo.lock` recorded `airust 0.6.4`, and the plan pinned `aarch64-apple-darwin` |

## Findings and fixes

Every fix has a test that failed on the unchanged code. Details are in the [changelog](../../CHANGELOG.md).

| Area | Finding | Evidence before the fix |
| --- | --- | --- |
| MCP transport | Cancelling requests hid unsent replies from the pending limit | With a limit of 2 and a client that never reads, 12 request/cancel pairs were accepted; the session did not fail closed within 3 s |
| Process pool | A failed lease was cleared by a later locally rejected request | The killed worker's process ID was handed to the next caller |
| Persistence | A directory-sync failure was reported after the file had been replaced | With a directory of mode `0300`, `atomic_write` returned an error and the file held the new content |
| Worker directories | Private directories had mode `0755` under the usual umask | Observed mode `40755` |
| SQLite schema guard | Objects named like `sqlitex` were skipped | A foreign database with only that table was initialized as an AIRust index |
| Memory snapshots | Snapshots written under raised limits could not be restored | `from_json` returned "invalid memory snapshot: record metadata" |
| Test fixture (Linux) | Worker tests failed sporadically with `Text file busy` | 5 of 30 and 6 of 100 repeated runs failed; 0 of 200 after the fix |

Documented and unchanged: a memory supersession marker outlives its superseding record ([memory guide](../MEMORY.md)).

## Checks after the changes

Executed, never reused, on `5a529f7`:

| Check | Result |
| --- | --- |
| `testctl full` (run `20261128T202436Z-00c977fb`): format, both Clippy sets, default tests, all-feature tests | passed: 266 default tests; 969 all-feature tests, 1 ignored |
| Complete `test.sh` (examples, Python workflows, isolated features, rustdoc, package boundary) | passed in 659 s; 1532 test passes counted across its invocations (they overlap with the rows above) |
| Minimum Rust 1.89.0 with the CI feature list; Rust 1.92.0 with all features and targets | passed |
| PDF backend 0.3.5: 14 regressions, C ABI check, provenance, its own Rust 1.89 check | passed |
| Miri, all 13 groups (run `20261128T205951Z-7c6a7fcc`, nightly 2026-11-27, Tree Borrows) | passed: 133 tests (core 25, index 41, input 6, MCP backend 3, MCP response 4, memory 5, model assets 2, model worker 6, pilot 12, profile configuration 8, stability state 1, training knowledge 18, training properties 2) |
| Repeated concurrency suite, 25 release-mode repetitions (run `20261128T215332Z-eb52b40f`) | passed: 2450 test passes, 0 failures |
| Stress examples at 10,000 records (run `20261128T215940Z-904c238b`) | passed |
| Fuzzing, ASAN, worker protocol, 900 s | no crash; 25,314,544 executions |
| Fuzzing, ASAN, deep runs (run `20261128T220035Z-99607b6d`) | no crash in any run: knowledge 1,201 s with 19,614 executions; lexical 1,201 s with 16,175; memory 1,201 s with 468,080; PDF 1,502 s with 21,462 |

Earlier in the session, in place on the working tree that became `5a529f7` apart from documentation:

- Short fuzz runs of 60 s per target after the lock repair found no crash: knowledge 1,092 executions, lexical 974, memory 75,663, worker protocol 2,332,616, PDF 1,517. The lexical and PDF runs mostly replayed their seed inputs.
- The worker-process tests ran 200 times in a row without a failure after the fixture repair.

After these runs `testctl status` shows no check due before 2026-12-05 (Miri, fuzzing, repeated concurrency) and 2026-12-12 (stress), unless inputs change.

Failed runs of the session, all before the candidate commit and all in [testctl-receipt.json](testctl-receipt.json):

- `20261128T193222Z-9616c7a8` (unchanged baseline): Clippy and tests with all features failed for the missing OpenSSL development files.
- `20261128T194349Z-a9a80429`: the short memory fuzz run failed to build because of the stale fuzz lock.
- `20261128T200433Z-b19b2a57`: Clippy with all features rejected an unused assignment in the first version of the MCP fix; the fix was rewritten before it was committed. All tests and the five short fuzz runs of that run passed.

Bounded fuzzing and Miri are finite searches. They found nothing within these budgets; that is not a proof of correctness. Miri excludes native FFI, operating-system processes, HTTP and the large workloads listed in `scripts/run_miri.py`.

## Release rehearsal on `5a529f7`

These steps publish nothing. Their identities belong to `5a529f7`, not to a future release commit.

- `cargo package --locked` from a clean checkout built and verified `airust-0.6.5.crate`: 7,672,567 bytes, 4,221 files, SHA-256 `7cd8489dd0f33b42d7b588438320e4b81a59b5a96059fdea14ac1a43321484ee`. It contains no database, local evidence, test-control state or image assets.
- `cargo publish --locked --dry-run` completed and stopped before the upload.
- Consumers built against the extracted package with Rust 1.89.0 and 1.92.0, with freshly resolved dependencies: the README example (no features), the memory guide example and the three quickstart examples (`memory`, `documents`). All ten runs passed.
- RustSec audit with `cargo-audit` 0.23.0 against advisory database commit `3eebb903` (2026-11-28): no known vulnerability in `Cargo.lock` (475 packages), the backend lock (505) or the fuzz lock (202). Maintenance notices: `chrono`, `paste`, `ttf-parser`; in the backend lock also `anymap2`.

## Observations on the new host

Single observations on a shared host, taken while a fuzz run used several cores. They are not benchmarks and are not comparable with the macOS figures in the README.

- Stripped `airust` binary with the `web` feature: 16,215,528 bytes. Resident memory 30 s after the first page load: 14,168 kB.
- First start in an empty directory answered after 37 s; a second start with the existing database answered after 0.24 s. The data disk is rotational. The database seeding runs without one enclosing transaction; that this causes the delay is likely but was not profiled.

## Release gates that remained open on 2026-11-28

The authorization followed on 2026-11-29; [RELEASE.md](RELEASE.md) lists the gates of the release itself. On 2026-11-28 publishing 0.6.5 still needed an explicit authorization and then, on the release commit:

1. Merge or fast-forward `review-0.6.5-linux-host` into `master`, or decide to release without it.
2. The `full` profile, a clean `cargo package`, the dry run, the audit and the extracted-package consumers again, because the package contains this documentation.
3. The native worker consumer with the real model. The model files and ONNX Runtime are not on this host.
4. Push, the hosted CI on `master` and on the tag (Linux, macOS arm64, minimum Rust, native worker on Linux).
5. Publication, an anonymous registry download compared byte for byte, registry consumers, the GitHub release with checksums and manifest, and the docs.rs build.

## Not verified here

- macOS and every other platform: this host is Linux x86_64 only. Hosted CI has not run on these commits because nothing was pushed.
- Native model inference, the worker soak and all latency or memory measurements with real models.
- The README size figures (macOS arm64). The Linux observation above is a separate configuration.
- Independent validation: zero of fifty reviewed questions and no timed independent onboarding exist. The issue form only prepares the submission path.
- The earlier host's local receipts for releases 0.6.0 to 0.6.4; their public receipts are on the release pages.
