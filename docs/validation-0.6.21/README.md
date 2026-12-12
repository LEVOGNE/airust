# AIRust 0.6.21 validation record (in preparation)

0.6.21 follows 0.6.20. So far it changes one test and the test control; no public item is added, removed or changed and no product code differs from 0.6.20.

## Tests

- **Server stop test: both child processes share one guard (`STOPTEST1`, `778e001`, analysis agent).** In the test added with 0.6.20 the wait loop for the `stop` child left on an error of the status query and fell into an unbounded wait for its output, so such an error could pass unnoticed. The loop now distinguishes the three cases: on a timeout or a failed status query it attempts to kill and wait for the child (both results are discarded) and fails, with the query's error in the second case. The server and the `stop` child use the same guard type. Port selection and the five success criteria are unchanged. Evidence: with a status error injected after the observed exit 0, the old loop passes and the new one fails with `could not query stop process status`; after the injection is taken back the test passes ([hand-over](evidence-2026-12-11/stoptest1/handover.de.md), `rot-old.log`, `rot-new.log`, `rot-ruecknahme.diff`, `normal.log`). **Not checked separately:** ending a child that is still running on a status error, a timeout or a panic.

## Test control

- **An interrupted run no longer stores a passing report (`CTLABORT1`, `7f8e45c`, from `297afe9` of the analysis agent).** A review session found, and the lead developer confirmed in `scripts/testctl.py`, that the report's `overall` looked only at executed results and known failures: an interruption between two areas was noted in `gaps`, the process exited 1, but the stored report said `passed`; another exception in the controller could also leave a passing report, and a failure while removing the worktree or writing the report left the lock behind. Now an interruption or a controller exception sets a `termination` entry and `overall: failed`; on SIGINT the running area is stored as incomplete and no further area starts; the lock is released when the clean-up or the report write fails, and a failed worktree removal fails the run. Six new controller tests fail on the previous script (confirmed by the lead developer: 33 tests, 6 failures) and all 33 pass on the change. The analysis agent also ran one probe with a real SIGINT (exit 1, incomplete area, no following area, lock released); file and worktree failures were simulated ([hand-over](evidence-2026-12-12/ctlabort1/handover.de.md)). **Not covered:** SIGTERM, SIGKILL and the host's two-hour limit still write no report and can leave the lock and child processes behind. Of all 225 earlier run reports one had `passed` with an interruption note (`20261204T070541Z-24da3dc6`); its hand-over already excluded it, so no validation record rests on such a run.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261211T220408Z-0ce41110` on `778e001`, run by the analysis agent in the worktree of its branch: format, Clippy, 279 default and 1,122 all-feature tests, contracts, test control and PDF backend, every area executed, none reused or skipped. The lead developer read the diff and ran nothing of his own; the same commit was adopted unchanged.

Quick candidate run `20261212T221152Z-3c815d21` on `7f8e45c` (with `CTLABORT1`), run by the lead developer with the changed control itself: format, Clippy, 279 default and 1,122 all-feature tests, contracts, test control (33 tests) and PDF backend, every area executed, exit code 0.

**Deep checks on the candidate: skipped, with reason.** Since the frozen 0.6.20 code `986b4d6` only `tests/cli.rs`, `scripts/testctl.py` and `tests/testctl_test.py` changed outside documentation. No Miri group, fuzz target, concurrency selection or stress example runs those files (the test control starts the deep checks but is not their subject), so a candidate run would repeat the deep check scopes on unchanged product code at a cost of about three host hours; a fuzz run would search the same targets with new seeds. The test control reports every deep check as due on this branch: the digest of `scripts/testctl.py` is part of every fingerprint, so `CTLABORT1` alone makes every earlier result invalid, and the branch has none of its own; no earlier result is credited, this is a stated omission. The candidate evidence is the quick run above, the native stop test, the fault-injection probe in both directions and the passing test after its removal. All due deep checks run on the release commit ([gate list](RELEASE.md)). This holds for the current scope without product changes and is reassessed if content is added.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20).
- **Independent review** stands at 0 of 50.
