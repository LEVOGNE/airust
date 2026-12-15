# AIRust 0.6.17 release verification (gate list, not yet released)

0.6.17 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. The release is pending: nothing below has run on a release commit yet, and the candidate checks are in the [validation record](README.md). Its content follows the owner's decision authority of 2026-11-30: no public item is added, removed or changed, and no stored format changes. The web terminal writes a settings request and the chat settings command in one transaction each, a decided change of the behaviour after a write error. It is published only after 0.6.16 and depends on `airust-pdf-backend` 0.3.6 from the registry.

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.17) will carry the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.17) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.17-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - **how the fresh runs become valid receipts (added 2026-12-15):** Run from a clean checkout of the exact release SHA with its controller and plan. Use a fresh quick state and run the short checks selected by the final diff explicitly if absent from executed. Use a separate new state folder for full and focused nightly blocks with `--rev <full SHA>`, each under two hours. Keep one recorded host environment and unchanged Rust/Cargo/Miri toolchains throughout. Record default and pinned versions before the first block and per wrapper, and verify no rustup directory override or toolchain file changes resolution.
  - **receipt per block:** Each block receipt records the invoking HEAD, controller and plan SHA-256, target SHA, profile/focus, wrapper exit, run ID and area logs. Require exit 0, `overall: passed`, no interruption in `gaps`, empty `known_failures` and the expected executed/deferred coverage. Exclude mismatched or uncertain blocks from the index. If the time of a toolchain change is unclear, discard the affected interval after the last unambiguous receipt.
  - **closing comparison of the deep gate:** Before full, list every full/nightly `area.id/config.name` with `max_age_days` from the release plan (22 now: 14 Miri, six fuzz including MCP, concurrency and stress). Close the deep gate only when valid passing executed entries for this SHA cover the list. Run missing keys after an invalid block in a new state folder. A recorded corpus copy is allowed. Do not copy status or manifests.
  - **what this version's controller requires by hand:** the test control of 0.6.12 to 0.6.20 has none of the later corrections `CTLABORT1`, `CTLSTATUS1`, `CTLBASE1`, `CTLFOCUS1` and `CTLREV1`. Interruption: there is no `termination` field and an interrupted run can write `overall: passed`; the wrapper's exit code and an interruption note in `gaps` decide, and the exit code beats the report. Identity: the report names neither controller nor plan; the wrapper receipt alone carries them. Focus: every deep block runs with an explicit `--focus miri|fuzz|concurrency|stress`; the automatic focus is not used. Risk checks: the fresh quick selects none on a clean HEAD. The short checks follow from the final difference to the predecessor and the triggers in the release commit's plan; they are run on the release SHA with the commands of the plan and recorded, because this controller has no switch for it. Miri in advance only if the final difference shows the unsafe pattern in a path it touches. The final difference, including the MCP Registry integration, is compared again before the runs.
  - **MCP Registry:** After the approved MCP package type is recorded, merge `mcp-registry` before the release commit, verify `server.json` names this version and run `mcp-publisher publish` after `cargo publish`.
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.16 from crates.io: no item added, removed or changed
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.16
  - byte comparisons against 0.6.16 from crates.io for the changed paths: exact and fuzzy `MatchAgent` answers, confidences and top-N lists; lexical coverage hits, progress and errors with base and request filters; curated training datasets, their exports, fingerprints and import errors up to the 16 MiB limit; quality metrics including nDCG bits; MCP search and match sources (bound, unavailable and unattached); and the web terminal's settings replies and stored values
  - the changed failure behaviour checked by its tests: with an error forced on the last key, a settings request and the chat settings command keep every previous value
  - bot vector rows: two rebuilds of the same data store identical rows under identical IDs, and searches and scores equal those of 0.6.16
  - snapshot and cache compatibility in both directions with 0.6.16
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
- **Measurements.** No change of this version claims a speed gain. The changes are supported by deterministic counts in separately built programs ([validation record](README.md)). The release commit adds documentation and the version number; the counts are reused, not repeated.
