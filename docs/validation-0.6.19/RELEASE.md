# AIRust 0.6.19 release verification (gate list, not yet released)

0.6.19 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: four panics at input boundaries become errors and three imports keep at most one item above their limit while they are read; no stored format changes. It is published only after 0.6.18 and depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.19) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.19) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.19-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - **how the fresh runs become valid receipts (added 2026-12-15):** Run from a clean checkout of the exact release SHA with its controller and plan. Use a fresh quick state and run the short checks selected by the final diff explicitly if absent from executed. Use a separate new state folder for full and focused nightly blocks with `--rev <full SHA>`, each under two hours. Keep one recorded host environment and unchanged Rust/Cargo/Miri toolchains throughout. Record default and pinned versions before the first block and per wrapper, and verify no rustup directory override or toolchain file changes resolution.
  - **receipt per block:** Each block receipt records the invoking HEAD, controller and plan SHA-256, target SHA, profile/focus, wrapper exit, run ID and area logs. Require exit 0, `overall: passed`, no interruption in `gaps`, empty `known_failures` and the expected executed/deferred coverage. Exclude mismatched or uncertain blocks from the index. If the time of a toolchain change is unclear, discard the affected interval after the last unambiguous receipt.
  - **closing comparison of the deep gate:** Before full, list every full/nightly `area.id/config.name` with `max_age_days` from the release plan (22 now: 14 Miri, six fuzz including MCP, concurrency and stress). Close the deep gate only when valid passing executed entries for this SHA cover the list. Run missing keys after an invalid block in a new state folder. A recorded corpus copy is allowed. Do not copy status or manifests.
  - **what this version's controller requires by hand:** the test control of 0.6.12 to 0.6.20 has none of the later corrections `CTLABORT1`, `CTLSTATUS1`, `CTLBASE1`, `CTLFOCUS1` and `CTLREV1`. Interruption: there is no `termination` field and an interrupted run can write `overall: passed`; the wrapper's exit code and an interruption note in `gaps` decide, and the exit code beats the report. Identity: the report names neither controller nor plan; the wrapper receipt alone carries them. Focus: every deep block runs with an explicit `--focus miri|fuzz|concurrency|stress`; the automatic focus is not used. Risk checks: the fresh quick selects none on a clean HEAD. The short checks follow from the final difference to the predecessor and the triggers in the release commit's plan; they are run on the release SHA with the commands of the plan and recorded, because this controller has no switch for it. Miri in advance only if the final difference shows the unsafe pattern in a path it touches. The final difference, including the MCP Registry integration, is compared again before the runs.
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups (the two file-import tests of `mcp::response_tests` are compiled out under Miri and run natively only; their decoding is covered by `miri-input`, see the [validation record](README.md)), the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.18 from crates.io; the expected result is no item added, removed or changed, and any difference blocks until it is explained in the changelog
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.18
  - the changed behaviour checked by its tests: `SourceFingerprint::from_reader` with a reader that reports more bytes than its buffer holds, `SqliteStore::set_busy_timeout` above `i32::MAX` milliseconds, return errors where 0.6.18 panicked, and `airust`, `airust-mcp` and `merge_kb` accept file names that are not valid UTF-8 and report other invalid arguments as usage errors
  - byte comparisons against 0.6.18 from crates.io for inputs that both versions accept or reject without a panic: MCP knowledge files, evidence receipts and feedback ledgers below, at and above their limits, with every error and its precedence; the output of the three programs for valid arguments
  - snapshot and cache compatibility in both directions with 0.6.18
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
  - the MCP Registry entry: `server.json` names this version, and `mcp-publisher publish` follows `cargo publish`
- **Measurements.** No change of this version claims a speed gain. The peak-heap figures of the three imports are deterministic counts in separately built programs ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
