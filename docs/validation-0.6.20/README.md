# AIRust 0.6.20 validation record (in preparation)

0.6.20 follows 0.6.19. No public item is added, removed or changed so far.

## Robustness

`airust` reads its server state file through one opened handle (`STATEFILE1`, `eced826`). It checked the size of `server.json` by path and then read the file by path a second time without a limit, so a file that grew in between was read completely. The file is now opened once, and the existing 4 KiB limit is enforced on that handle and while reading. For 28 calls (missing, empty, valid and invalid file, exactly 4,096 and 4,097 bytes, a directory in its place, on the start, stop and readiness paths as far as they run without a server) standard output, standard error and exit code are byte-identical to the code before. A deterministic test lets the file grow after it was opened and fails without the length check while reading ([hand-over](evidence-2026-12-11/statefile1/handover.de.md)). No server was started and no process signalled for these checks.

## Waiting for the owner

Two reports of the analysis agent describe changes of visible behaviour and are not implemented: byte limits for knowledge files and input lines in `airust` and `merge_kb` (`CLIREAD1`), and an earlier record limit in the memory import that would replace some error messages (`MEMCOUNT1`, variant B). Both are recorded in the work program.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261211T013854Z-50432b0c` on `d4724ab` (with `STATEFILE1`): format, Clippy, 279 default and 1,120 all-feature tests, contracts, test control and PDF backend, every check executed in this fresh checkout.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **Independent review** stands at 0 of 50.
