# AIRust 0.6.21 validation record (in preparation)

0.6.21 follows 0.6.20. So far it changes tests only; no public item is added, removed or changed and no product code differs from 0.6.20.

## Tests

- **Server stop test: both child processes share one guard (`STOPTEST1`, `778e001`, analysis agent).** In the test added with 0.6.20 the wait loop for the `stop` child left on an error of the status query and fell into an unbounded wait for its output, so such an error could pass unnoticed. The loop now distinguishes the three cases: on a timeout or a failed status query it attempts to kill and wait for the child (both results are discarded) and fails, with the query's error in the second case. The server and the `stop` child use the same guard type. Port selection and the five success criteria are unchanged. Evidence: with a status error injected after the observed exit 0, the old loop passes and the new one fails with `could not query stop process status`; after the injection is taken back the test passes ([hand-over](evidence-2026-12-11/stoptest1/handover.de.md), `rot-old.log`, `rot-new.log`, `rot-ruecknahme.diff`, `normal.log`). **Not checked separately:** ending a child that is still running on a status error, a timeout or a panic.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261211T220408Z-0ce41110` on `778e001`, run by the analysis agent in the worktree of its branch: format, Clippy, 279 default and 1,122 all-feature tests, contracts, test control and PDF backend, every area executed, none reused or skipped. The lead developer read the diff and ran nothing of his own; the same commit was adopted unchanged. No deep check has run for 0.6.21.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20).
- **Independent review** stands at 0 of 50.
