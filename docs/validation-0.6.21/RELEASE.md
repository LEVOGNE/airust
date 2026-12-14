# AIRust 0.6.21 release verification (gate list, not yet released)

0.6.21 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its current scope is one test-only change, `STOPTEST1` (`778e001`), and three changes of the test control, `CTLABORT1` (`7f8e45c`), `CTLSTATUS1` (`a2d1832`) and `CTLBASE1` (`8505bf5`); this list applies to these work items regardless of their eventual release number. It is published only after 0.6.20 has been published and verified, so the [browser acceptance gate of 0.6.20](../validation-0.6.20/RELEASE.md) must have passed first; record the predecessor's acceptance and publication receipts. It depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

**Planning assumption (proposed to the owner, no decision recorded).** If the owner approves bundling several versions into one release, record the approved publication order, the actual published comparison baseline and the inherited gates before the release commit. Carry the blocking browser acceptance forward and run it on the combined release commit if the bundle includes the terminal changes of 0.6.20. Apply this list to `STOPTEST1` and add the gates of every other included change.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.21) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.21) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.21-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - the clean release commit identified after the published predecessor is merged in and the version step is made
  - every release run of the test control starts from a clean checkout of the exact release commit and uses that checkout's `scripts/testctl.py` and `docs/testplan.json`; the invoking HEAD, the SHA-256 of both files and the isolated revision are verified and recorded in the wrapper receipt, and isolated profiles run with `--rev <full release SHA>` from that checkout (the controller and the plan come from the invoking checkout, and the report names the target commit only)
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due on that source: the 14 Miri groups, the six bounded fuzz targets, the repeated concurrency suite and the stress examples, in several isolated commands where the budget requires it, each command under two hours; revision, run IDs and outcomes recorded, including exclusions, deferred work and the bounds of the fuzz search
  - **closing comparison of the deep gate:** Before the first deep block, record the expected deep configuration keys from the exact release commit's test plan (currently 22). Keep an index by configuration key and record the full release SHA, plan and controller SHA-256, profile/focus, wrapper exit code, run ID and area-log reference for each accepted passing execution. Use only completed, valid full/nightly receipts from that release commit, and take the union of keys with result passed in their executed lists. Reused, skipped and deferred entries, status alone, and runs on other revisions do not add coverage. Compare the union with the expected keys and run every missing key before declaring the deep gate complete. Record scope exclusions and fuzz bounds with the accepted logs. The expected set is every key `area.id/config.name` of the profiles `full` and `nightly` with `max_age_days` set in the release commit's `docs/testplan.json`: 14 `miri-*/deep`, six `fuzz-*/deep`, `concurrency/deep` and `stress/deep`; short configurations do not count. The receipt rule per block applies before it
  - **a status folder of its own for the deep runs:** `full` and the following deep blocks of one release SHA share one new status folder (`--state`), separate from the fresh status folder of the release quick, so that Miri groups selected by the quick fallback cannot mark deep blocks as covered. After an invalid block the missing keys are run in a further new status folder, and the valid reports of both folders are combined. The fuzz corpus may be copied into the new folder as a recorded copy, to keep the search history; status and manifest files are not copied, and copying the corpus credits no test, which the receipt states. The price is cold builds, because the target folder lies below `--state`
  - `STOPTEST1`: the native Unix all-feature integration test `server_stop::stop_signals_the_running_web_server_and_removes_its_record` passes in the all-feature log. It checks exit code 0 of `stop`, the exact line on standard output, empty standard error, the end of the server by SIGTERM and the removal of `server.json`. The [candidate evidence](evidence-2026-12-11/stoptest1/handover.de.md) shows that the test reports an injected status error after the child has exited; ending a child that is still running on a status error, a timeout or a panic was not tested separately, and the port reservation gap stays set aside as `STOPPORT1`
  - a clean `cargo package --locked` and `cargo publish --locked --dry-run`, with a content inspection: package boundary and size, no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file, no local artifacts or credentials
  - a RustSec audit of all three lock files
  - the extracted crate compared with the published 0.6.20 archive (or the approved published baseline of a bundle): for the current scope the file set and contents agree except for the recorded changes in `tests/cli.rs`, `scripts/testctl.py`, `tests/testctl_test.py` and `docs/TESTPLAN.md` (the package carries `scripts/**`, `tests/**` and `docs/**`), after accounting for the release documentation, the version step and Cargo-generated metadata, and **product sources and packaged runtime assets are byte-identical**; manifest and reviewed diff retained. This replaces a repetition of the terminal and state-file gates of 0.6.20
  - a public-API comparison against the published baseline under matching configurations; the expected result is no item added, removed or changed, and any difference blocks until it is reviewed and documented
  - extracted-package consumers with Rust 1.89 and 1.92 in their supported configurations
  - snapshot and cache compatibility in both directions with the baseline
  - the start guides (README, STARTUP, quickstart) executed against the extracted package with Rust 1.89 and 1.92; offline substitutions recorded for a verbatim replay against the registry
  - exact-source branch, master and tag CI
  - the MCP Registry entry: `server.json` and its version guard are in the release tree and name this version
- **After publication:**
  - `mcp-publisher publish` after `cargo publish`, and the resulting registry entry verified
  - an anonymous registry download, compared byte for byte with the exact release archive
  - a registry consumer, and a replay of every start-guide command that needed a local substitution
  - docs.rs and the GitHub release assets (archive, checksums, manifest); tag, packaged commit, registry checksum, release asset identity and receipts recorded together
- **Measurements.** No change of this version claims a speed or memory gain.

## Scope (frozen 2026-12-13 on `8505bf5`)

The content is frozen: `STOPTEST1`, `CTLABORT1`, `CTLSTATUS1` and `CTLBASE1`, no product code; commits after `8505bf5` change documentation only. `CTLFOCUS1` goes into the following version.

Added 2026-12-13: `CTLBASE1` (`scripts/testctl.py`, `tests/testctl_test.py`, `docs/TESTPLAN.md`). Its gate is the controller area on the release commit; the `quick --candidate` on the release commit runs with a fresh status folder (`--state`), so that it notes the missing baseline and lists the short concurrency suite and all six short fuzz runs in `executed`, none reused; when the fallback selects Miri groups, these are checked against the receipt in the same way.

Added 2026-12-13: `CTLSTATUS1` (`scripts/testctl.py`, `tests/testctl_test.py`). Its gate is the controller area on the release commit; in addition, a note `coverage not credited` in any release run report is read and explained before the run serves as a receipt.

Added 2026-12-12: `CTLABORT1` (`scripts/testctl.py`, `tests/testctl_test.py`). Its gates: the controller area passes on the release commit with all 55 tests, and every run that serves as a release receipt exited 0, says `overall: passed`, has no `termination` entry and no entry in `known_failures`, and covers the expected areas of its block in `executed` plus `deferred_due`; deferred configurations count for the block, not for the deep gate; a run with a known failure is not a valid receipt. The package comparison expects no difference in product sources; `scripts/` and `tests/` differ as recorded.

The expectations above of unchanged product, API and package describe the current scope: one test, the test control and its tests, no product code.
