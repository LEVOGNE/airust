# AIRust 0.6.24 validation record (in preparation)

0.6.24 follows 0.6.23. So far it holds one correction of the bots in the web module of the library (feature `web`, alias `bots`) and one change of the test control with a corrected plan value. No public item is added, removed or changed so far, and no stored format changes; the value of one field of an HTTP answer and of newly stored rows changes, as described below.

## Web terminal bots

- **Run errors are stored and served without raw details (`BOTERRMSG1`, `5a849a6`, from `8511361` of the analysis agent).** When a bot run failed, the scheduler stored the raw error text in `bot_runs.error_msg`, and `GET /api/bots/:id/runs` served it; a send error of the HTTP client contains the fetched URL with its query. The scheduler now stores only what the classifier of `BOTFINISH1` lets through: a fixed text, a known context such as `Fetch error`, or `details omitted`. The route maps every existing `error_msg` through the same classifier, so rows stored by earlier versions are served without their details. The HTTP status stays visible: `Crawler requires a successful response; redirects are disabled (404 Not Found)` becomes `… (404)`, compared character by character with the canonical text of the status; any deviation gives `details omitted`. New in the classifier: `Hash check error` as a context and `Task error: bot work did not complete` as a fixed text.
  **Visible change:** the value of `error_msg` over HTTP and for newly stored runs. Unchanged: schema, status values, the shape of the answer, every public item, `Database::finish_bot_run`, `CrawlerBot::run` and `ProcessorBot::process`.
  Evidence: three new tests (`bot_error_diagnostic_accepts_only_exact_http_statuses`, `bot_scheduler_persists_only_safe_run_errors`, `bot_runs_project_legacy_errors_without_rewriting_rows`); three red probes, each failing in the intended test ([evidence](evidence-2026-12-18/boterrmsg1/README.md)).
  **Limits:** the raw text of new runs is stored nowhere any more; that is intended and makes the search for a cause harder. Rows of earlier versions keep their raw text on disk and stay readable raw through `Database::get_bot_runs`. Open as `BOTLOGURL1`: in the links mode the crawler writes an error per page with the raw URL to standard error.

## Test control

- **Tool versions are probed in the workspace a check runs in (`CTLTOOL1`, `b07dbc6`, from `1d3ec34` of the analysis agent).** The control determined the Rust versions, and with them the fingerprint, and the fuzzing sysroot in the directory of the controller, while the commands of `full` and `nightly` run in an isolated worktree. Each execution workspace now has its own probe cache, and versions, fingerprint and sysroot come from it. Purely observing Git probes (the head, the clean state of a file, the clean report of the invoking checkout) treat an `OSError` as unknown; resolving the target, creating the worktree and the clean requirement for candidates still block. Unchanged: the host triple (the plan value or detection at load, named as a limit in `docs/TESTPLAN.md`), the invalidation rule and the plan validation. With it `CTLEST1`: the documented estimate of `fuzz-pdf/short` is corrected from 300 to 450 s (observed 376.6 s and 387.7 s including the build); the control loads and validates the estimate of short configurations but does not use it for budget planning, so no budget decision changes.
  Evidence: two red probes, each failing in the intended test; 80 controller tests; quick `20261218T143655Z-387ec943` on `1d3ec34` ([evidence](evidence-2026-12-18/ctltool1/README.md)). **Deviation:** the analysis agent's session tool reported exit 1 after an ended wait call, cause not established; the wrapper log holds the controller's exit code 0 recorded directly after the call, and that value counts.
  **Consequence:** the digests of the controller and of the plan change, so every stored success lapses by the existing rule; after this version reaches `master`, the 22 deep keys of the nightly routine are due again and spread over several nights.

## Checks

The release gates run fresh on the release commit; the [gate list](RELEASE.md) names them for the scope so far. On the branch so far: quick `20261218T141228Z-8958db09` of the analysis agent on `8511361` with a fresh status folder, read by the lead developer: exit code 0, `overall: passed`, 15 areas executed, none reused, no known failure, only the three known notes on unsafe code of the PDF backend in `gaps`; all six short fuzz areas searched after initialization without a finding, which is not a correctness proof. The adopted commit `5a849a6` has the same tree as `8511361`, so this quick was not repeated. No deep check has run for 0.6.24.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20 and 0.6.22).
- **Independent review** stands at 0 of 50.
