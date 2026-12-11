# AIRust 0.6.20 release verification (gate list, not yet released)

0.6.20 is to be released under the standing authorization of 2026-11-29: a version that has passed the complete release gates may be merged, pushed, tagged and published without a further request. A failed, incomplete or unavailable gate blocks publication. Its content follows the owner's decision authority of 2026-11-30: the terminal page of the web terminal sends the API token it asks for and four further defects of the page are corrected; `airust` applies the limit of its server state file to the opened file; no stored format changes and no change of the server routes. It is published only after 0.6.19 and depends on `airust-pdf-backend` 0.3.6 from the registry. Nothing below has run on a release commit yet; the candidate checks are in the [validation record](README.md).

## Receipts

- The [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.6.20) carries the exact crate, checksums and the release manifest with the run identities and counts of every gate.
- The [registry version](https://crates.io/crates/airust/0.6.20) must match the tag commit and the crate checksum.
- The local record is `local-lab/release-0.6.20-<date>/`. `final-closeout.json` exists only after all checks are complete.

## Release gates

- **Fresh checks on the release commit:**
  - `quick --candidate` and the `full` profile of the [test control](../TESTPLAN.md), run isolated
  - every deep check that the test control reports as due after the source and version change: all Miri groups, the repeated concurrency suite, the stress examples and the deep fuzz runs of all six targets, in several commands of less than two hours each
  - a clean `cargo package` and dry run, with a content inspection: no file below `docs/measurements/` or `docs/validation-<version>/` other than Markdown and the listed data file
  - a RustSec audit of all three lock files
  - a public-API comparison against 0.6.19 from crates.io; the expected result is no item added, removed or changed, and any difference blocks until it is explained in the changelog
  - extracted-package consumers with Rust 1.89 and 1.92, as for 0.6.19
  - the terminal page: the Node tests of `tests/web_token.test.cjs` and the router test on the release commit, and **one acceptance run in a real browser** (token prompt, masked input, a question with an emoji, a question above 4,096 bytes, a plain-text error, `/settings light`); **this gate blocks publication.** From 0.6.5 to 0.6.19 the page was unusable with a configured token and no test noticed, because none runs the page in a browser; the router and Node tests support the correction only indirectly. Minimum scope, on loopback with a headless browser: load the page with a token configured, enter the token, ask a question, perform one writing action, a wrong token gives the expected message, and without a token the page works as before; screenshots and the console log are kept as evidence. The run needs the owner's approval for the headless browser and has not happened
  - `airust` state file: messages and exit codes of the foreground start, the detached start including its readiness check, and `stop` against 0.6.19 from crates.io for a missing, valid, damaged and oversized `server.json`, and the server stop test
  - byte comparison of the HTTP API replies of the web terminal against 0.6.19 for the unchanged routes
  - snapshot and cache compatibility in both directions with 0.6.19
  - the start guides (README, STARTUP, quickstart) executed verbatim against the extracted package with Rust 1.89 and 1.92
  - exact-source branch, master and tag CI
  - an anonymous registry download, compared byte for byte
  - a registry consumer
  - the MCP Registry entry: `server.json` names this version, and `mcp-publisher publish` follows `cargo publish`
- **Measurements.** No change of this version claims a speed or memory gain. The release commit adds documentation and the version number.
