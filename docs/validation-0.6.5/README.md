# AIRust 0.6.5 validation record

**Publication state: not published.** There is no `v0.6.5` tag, registry version or GitHub release. The release was paused on 2026-11-28 and needs a new explicit authorization. This record is engineering evidence for that decision, not a release receipt.

This file is completed by the closing commit of the branch `review-0.6.5-linux-host`. Until then the sections below state only what had been observed when they were written.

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

Recorded by the closing commit.

## Release gates that remain open

Recorded by the closing commit.
