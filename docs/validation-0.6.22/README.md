# AIRust 0.6.22 validation record (in preparation)

0.6.22 follows 0.6.21. So far it changes the test control only; no public item is added, removed or changed and no product code differs from 0.6.20.

## Test control

- **A repeatedly unavailable area no longer keeps the nightly focus (`CTLFOCUS1`, `75319c9`, from `4b2438f` of the analysis agent).** A read-only review of the focus selection found two ways in which due work could wait indefinitely: an area that ends incomplete or unavailable night after night kept the highest priority and with it the focus of its kind, so over-age areas of other kinds never ran; and an entry whose estimate equalled the budget could choose the focus and then drop out at the remaining budget. The automatic focus now follows the first area that fits the remaining budget, and an area whose last two attempts on unchanged inputs ended incomplete or unavailable yields while over-age work of another kind fits; its last failed attempt stays in the report as a known failure and keeps the run failed. The status records gain one additive field for the repeated attempt; the format version is unchanged. Two of four new controller tests fail on the previous script (confirmed by the lead developer) and all 59 pass on the change ([hand-over](evidence-2026-12-13/ctlfocus1/handover.de.md)). Both defects were visible in the reports and gave no wrong success; the nine nightly reports of the routine from 2026-12-06 to 2026-12-13 show no area that was incomplete or unavailable, so no actual occurrence is known. **Left out on purpose:** rotation between kinds, a repeated explicit `--focus`, and areas above the total budget. The nightly routine itself runs the script of `master` and is unaffected until this version is merged.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261213T202606Z-1408fd05` on `75319c9`, run by the lead developer in a fresh worktree without a status: exit code 0; format, Clippy, 279 default and 1,122 all-feature tests, contracts, test control (59 tests) and PDF backend, and through the fallback of `CTLBASE1` the short concurrency suite and all six short fuzz runs without a finding, which is not a correctness proof; 15 areas executed, none reused. The report lists the three known gaps of `PDFMIRI1` ([log](evidence-2026-12-13/ctlfocus1/README.md)).

One isolated nightly run with the automatic focus on `2d3550e` (`20261213T204549Z-c7f81069`, budget 20 minutes), to exercise the changed selection natively: it chose the focus fuzzing and ran `fuzz-mcp/deep` (657 s, no crash within the budget, which is not a correctness proof); exit code 0, `passed`, no `termination` entry, 21 other due deep checks deferred and therefore not checked; lock and isolated worktree gone afterwards. The run shows the ordinary path of the new selection; the yielding of a repeatedly unavailable area is covered by the controller tests only. No other deep check has run for 0.6.22.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20).
- **Independent review** stands at 0 of 50.
