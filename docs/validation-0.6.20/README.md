# AIRust 0.6.20 validation record (in preparation)

0.6.20 follows 0.6.19. No public item is added, removed or changed so far.

## Robustness

`airust` reads its server state file through one opened handle (`STATEFILE1`, `eced826`). It checked the size of `server.json` by path and then read the file by path a second time without a limit, so a file that grew in between was read completely. The file is now opened once, and the existing 4 KiB limit is enforced on that handle and while reading. For 28 calls (missing, empty, valid and invalid file, exactly 4,096 and 4,097 bytes, a directory in its place, on the start, stop and readiness paths as far as they run without a server) standard output, standard error and exit code are byte-identical to the code before. The cleanup after a server has ended and real process signals are not covered by these calls. A deterministic test lets the file grow after it was opened and fails without the length check while reading ([hand-over](evidence-2026-12-11/statefile1/handover.de.md)). No server was started and no process signalled for these checks.

## Documents corrected against the code

A read-only comparison of the entry documents with the code by the analysis agent (`DOCSCAN1`) found two instructions that the code refutes; the lead developer confirmed both in the source before changing a word.

- **The web terminal and the API token (defect, fixed in this version, `WEBTOKEN1`, `a8011a3`).** `STARTUP.md` said that the browser asks for the token. The terminal page introduced with 0.6.5 never sent it: its requests carried the CSRF header only, while the server requires a Bearer header for every `/api/` path once `AIRUST_API_TOKEN` is set, so the page's own requests were answered with HTTP 401, and operation beyond loopback requires a token. The dashboard before 0.6.5 had asked for the token. The page now requests `/api/status` once after rendering; on HTTP 401 it shows one masked input line, checks the token with the same request, keeps it in page memory only and sends it as a Bearer header on its `/api/` requests, next to the unchanged CSRF header. A later 401 drops the token and asks again; a rejected write is not repeated, and a request with a token does not follow redirects. Without a configured token the only difference is that one read-only status request. Checked without a browser: a router test (plain-text 401 without or with a wrong token, 200 with the valid one, no chat created by the status request) and five tests of the page logic under Node with a replaced `fetch` (masked input, cancel, wrong format, wrong token, later 401, 403, network failure, timeout, no write to storage, history or log); two wrong variants fail them ([hand-over](evidence-2026-12-11/webtoken1/handover.de.md)). **Not checked:** rendering, focus and password-manager behaviour in a real browser, and the page behind a proxy. `test.sh` runs the Node tests when `node` is installed and prints `skipped: node not found` otherwise. The console log channel is not part of the terminal and was not added. The wrong sentence remains in the documents of 0.6.5 to 0.6.19.
- **`pdf2kb` output and `airust-mcp --knowledge`.** `docs/MCP.md` named `pdf2kb` as a producer of knowledge files. `pdf2kb` writes training examples (`input`, `output`, `weight`), which the MCP import rejects; the sentence is corrected and points to document snapshots.
- Smaller corrections: the `core` example is described as a broader example with its own records, not as the program printed in the README; `docs/SUPPORT.md` no longer says that the Linux host has no size or latency measurement (a first correction placed the start of the Linux measurements at 0.6.10; a second reviewer pointed to the records of 0.6.6 to 0.6.8, which name that host, and the page now says 0.6.6); the MCP error cap, the Docker build-context exclusions and the placeholder file names of the merge example are stated exactly.

## Waiting for the owner

Two reports of the analysis agent describe changes of visible behaviour and are not implemented: byte limits for knowledge files and input lines in `airust` and `merge_kb` (`CLIREAD1`), and an earlier record limit in the memory import that would replace some error messages (`MEMCOUNT1`, variant B). Both are recorded in the work program.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261211T013854Z-50432b0c` on `d4724ab` (with `STATEFILE1`): format, Clippy, 279 default and 1,120 all-feature tests, contracts, test control and PDF backend, every check executed in this fresh checkout. Quick candidate run `20261211T021726Z-a98e631f` on `4a9d1d0` (with the document corrections and `WEBTOKEN1`): 279 default and 1,121 all-feature tests, format, Clippy and contracts; the rest reused. The five Node tests of the terminal page passed in a separate call with Node 24.20 (`node --test tests/web_token.test.cjs`); the quick profile does not run them, `test.sh` does.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **Independent review** stands at 0 of 50.
