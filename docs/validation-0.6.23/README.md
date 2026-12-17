# AIRust 0.6.23 validation record (in preparation)

0.6.23 follows 0.6.22. It collects corrections of the bots of the web terminal; they concern only the web terminal with the `bots` feature, not the library. No public item is added, removed or changed so far, and no stored format changes.

## Web terminal bots

- **A failed end of a bot run is reported (`BOTFINISH1`, `2b42d00`, from `5f4bdff` of the analysis agent).** The scheduler discarded the result of the write that ends a bot run. When that write failed, the run stayed `running` for good, without an end time, error text or log line. The result is now evaluated: on a failure exactly one line goes to standard error with the bot ID, the run ID, the intended status and the cause as an SQLite code or a row count; of the run's own error only a fixed text or a known context such as `Fetch error` appears, otherwise `details omitted`, so that neither URLs nor trigger texts reach the log. The line is written with `writeln!` and its result discarded, so a closed standard error causes no panic and the bot's lock is still released. Database format, status values and API answers are unchanged.
  **One visible change of a public function:** `Database::finish_bot_run`, reachable as `airust::web::db::Database` with the `bots` feature, keeps its signature but now returns an error when its UPDATE affects no row, for example for an unknown run ID, where it returned `Ok` before. This is a correction: an end that ends nothing was never a success. The only caller in the repository outside tests is the scheduler. The comparison of the public API shows no difference, because no item changes; the new error type and `finish_bot_run_checked` are `pub(super)`.
  Red probes: on the unchanged product code two of the three new tests fail (missing row, message on standard error), and with `eprintln!` on a closed standard error one fails (analysis agent). The lead developer weakened the row check and saw two of the 21 bot tests fail ([hand-over](evidence-2026-12-17/botfinish1/handover.de.md)).
  **Limits:** the failures are produced by an SQLite trigger; a full disk and a foreign write lock were not tried. The message makes a hanging run visible and does not heal it; the row stays `running`. Unchanged behaviour: when the end of a failed run is stored successfully, the raw error text is in `bot_runs.error_msg` and readable through `GET /api/bots/:id/runs`; it can contain URLs (`BOTERRMSG1`, open).

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261217T025416Z-86de190b` on `2b42d00`, run by the lead developer in a fresh worktree without a status, exit code 0 ([wrapper log](evidence-2026-12-17/botfinish1/README.md)): 15 areas executed, none reused: format, Clippy, 279 default and 1,129 all-feature tests, contracts, test control, PDF backend and the short concurrency suite; of the six short fuzz areas five searched after initialization without a finding, which is not a correctness proof, and the PDF area replayed its corpus only (1,519 executions at `INITED` and at the end), so it shows no search. The analysis agent's quick on the original commit `5f4bdff` (`20261217T022426Z-453ddf82`) also ran with a fresh status and 15 areas. No deep check has run for 0.6.23; its candidate deep runs are assessed when the content is fixed.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20 and 0.6.22).
- **Bots:** `BOTSTOP1` (a stopped processor run goes on working, and the same bot may start again) and `PROCCLAIM1` (two processor runs can process the same source) are planned for this version and not yet adopted.
- **Independent review** stands at 0 of 50.
