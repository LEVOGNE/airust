# AIRust 0.6.22 release verification (gate list, not yet released)

0.6.22 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its current scope is two changes of the test control, `CTLFOCUS1` (`75319c9`) and `CTLREV1` (`31d2dba`); this list applies to these work items regardless of its eventual release number. It is published only after 0.6.21 has been published and verified; record the predecessor's publication receipts. It depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

**Planning assumption (proposed to the owner, no decision recorded).** If the owner approves bundling several versions into one release, record the approved publication order, the actual published comparison baseline and the inherited gates before the release commit, and add the gates of every other included change, including the blocking browser acceptance of 0.6.20 if its terminal changes are part of the bundle.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.22) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.22) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.22-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - the clean release commit identified after the published predecessor is merged in and the version step is made
  - every release run of the test control starts from a clean checkout of the exact release commit and uses that checkout's `scripts/testctl.py` and `docs/testplan.json`; the invoking HEAD, the SHA-256 of both files and the isolated revision are verified and recorded in the wrapper receipt and compared with the identity fields of each report (invoking HEAD equal to the target, checkout, controller and plan clean, no note of a differing HEAD), and isolated profiles run with `--rev <full release SHA>` from that checkout (the controller and the plan come from the invoking checkout; from 0.6.22 on the report names their identity itself and is compared with the wrapper receipt)
  - `quick --candidate` with a fresh status folder (`--state`) and the `full` profile of the [test control](../TESTPLAN.md), run isolated; the quick report notes the missing baseline and lists the short concurrency suite and all six short fuzz runs in `executed`, none reused, and any Miri group the fallback selects is checked against the receipt in the same way
  - the controller area passes with all 65 tests
  - every deep check that the test control reports as due on that source: the 14 Miri groups, the six bounded fuzz targets, the repeated concurrency suite and the stress examples, in several isolated commands where the budget requires it, each command under two hours; revision, run IDs and outcomes recorded, including exclusions, deferred work and the bounds of the fuzz search
  - **closing comparison of the deep gate:** Before the first deep block, record the expected deep configuration keys from the exact release commit's test plan (currently 22). Keep an index by configuration key and record the full release SHA, plan and controller SHA-256, profile/focus, wrapper exit code, run ID and area-log reference for each accepted passing execution. Use only completed, valid full/nightly receipts from that release commit, and take the union of keys with result passed in their executed lists. Reused, skipped and deferred entries, status alone, and runs on other revisions do not add coverage. Compare the union with the expected keys and run every missing key before declaring the deep gate complete. Record scope exclusions and fuzz bounds with the accepted logs. The expected set is every key `area.id/config.name` of the profiles `full` and `nightly` with `max_age_days` set in the release commit's `docs/testplan.json`: 14 `miri-*/deep`, six `fuzz-*/deep`, `concurrency/deep` and `stress/deep`; short configurations do not count. The receipt rule per block applies before it
  - **a status folder of its own for the deep runs:** `full` and the following deep blocks of one release SHA share one new status folder (`--state`), separate from the fresh status folder of the release quick, so that Miri groups selected by the quick fallback cannot mark deep blocks as covered. After an invalid block the missing keys are run in a further new status folder, and the valid reports of both folders are combined. The fuzz corpus may be copied into the new folder as a recorded copy, to keep the search history; status and manifest files are not copied, and copying the corpus credits no test, which the receipt states. The price is cold builds, because the target folder lies below `--state`
  - every run that serves as a release receipt exited 0, says `overall: passed`, has no `termination` entry and no entry in `known_failures`, and covers the expected areas of its block in `executed` plus `deferred_due`; deferred configurations count for the block, not for the deep gate; a run with a known failure is not a valid receipt, and explaining the entry serves the diagnosis without healing the run; a note `coverage not credited` is read and explained
  - a clean `cargo package --locked` and `cargo publish --locked --dry-run`, with a content inspection: package boundary and size, no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file, no local artifacts or credentials
  - a RustSec audit of all three lock files
  - the extracted crate compared with the published 0.6.21 archive (or the approved published baseline of a bundle): the file set and contents agree except for the recorded changes in `scripts/testctl.py` and `tests/testctl_test.py`, after accounting for the release documentation, the version step and Cargo-generated metadata, and **product sources and packaged runtime assets are byte-identical**; manifest and reviewed diff retained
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

## Scope before freezing

The version is still open to further changes. Before the candidate is frozen, record any added content here, the gates it needs and the baseline of each comparison. The expectations above of unchanged product, API and package describe the current scope: the test control and its tests, no product code.
