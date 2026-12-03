# AIRust session handoff

Read this first, then [WORK-PROGRAM-NEXT.json](WORK-PROGRAM-NEXT.json), [ROADMAP.md](../ROADMAP.md), [AGENTS.md](../AGENTS.md) and [CONTRIBUTING.md](../CONTRIBUTING.md). Communicate in German; keep repository code/docs in English.

## Current state: Linux host, 0.6.5 release authorized (2026-11-29, Claude Code)

**Read this section first. The sections below are history from the earlier macOS host.**

- **Standing release authorization (user, 2026-11-29).** A version that has passed the complete release gates may be merged, pushed, tagged and published (GitHub release and crates.io) without a further request. The patch number may be raised for such a version. A failed, incomplete or unavailable gate still blocks publication. Credentials come from the AZ5 vault only (`GITHUB_TOKEN`, `CARGO_REGISTRY_TOKEN`); never store or print them. Never republish or move a tag.
- **Release 0.6.5 (2026-11-29): released and closed.** Tag `v0.6.5` is on `06ce9bf`; the crates.io package is byte-identical to the local package, SHA-256 `eccc614d…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest. Results are in [validation-0.6.5/RELEASE.md](validation-0.6.5/RELEASE.md), local receipts in `local-lab/release-0.6.5-2026-11-29/`. Never republish or move the tag.
- **Git.** `master` and `origin/master` are at `693b6d1` (release 0.6.11) plus documentation commits after the release. Compare with `origin/master` before assuming anything was pushed.
- **Second working copy.** `/srv/az5-runner/projekte/airust-opt` is a git worktree of this repository, used by the analysis agent for branches named `opt/OPT-xx`. Its changes are reviewed by the lead developer before they enter a release; it does not push, tag or publish. Its report of 2026-11-29 is registered as `OPT01` to `OPT13` in the work program.
- **Host.** Linux x86_64 (Ubuntu 26.04, 32 CPUs), shared with other agents; check `uptime` before any timing measurement. No sudo, no system changes.
- **Host environment.** Run `. local-lab/host-tower/env.sh` before cargo or the test control. It sets a project-local `RUSTUP_HOME` (toolchains 1.89.0, 1.92.0, nightly with Miri, and a link to the machine's stable 1.100.1) and `OPENSSL_INCLUDE_DIR`/`OPENSSL_LIB_DIR` (headers extracted from the Ubuntu `libssl-dev` 3.5.5 package, libraries linked to the system ones). `local-lab/` is git-ignored; [TESTPLAN.md](TESTPLAN.md#host-prerequisites) says how to recreate it. Without it every all-feature build fails in `openssl-sys` and the pinned toolchains are missing.
- **Native assets on this host.** `local-lab/native-assets/` holds the pinned reranker model and ONNX Runtime 1.32.0, downloaded again on 2026-11-29 and verified against `docs/models/mmarco-minilm-v2.json` and the wheel checksum of the hosted native-worker job. Recreate them with `scripts/download_reranker.py` and the commands of that CI job.
- **Not on this host.** The earlier `local-lab/` (release receipts 0.6.0 to 0.6.4, consumers, private pilot data) and the earlier `.testctl/` (status, fuzz corpora). Fuzz corpora start again from the versioned seeds.
- **What the 2026-11-28 session did.** See the [0.6.5 validation record](validation-0.6.5/README.md) for evidence and [WORK-PROGRAM-NEXT.json](WORK-PROGRAM-NEXT.json) for every task with its category and status:
  - repaired the test control for the new host (`HOST1`);
  - fixed six review findings, each with a test that failed before (`REV1` to `REV4`, `MEM1`);
  - documented one memory limit without changing behaviour (`MEM2`);
  - unified the product description and added a tested quickstart (`DOC1`);
  - added an issue form for independent validation reports (`VAL1`).
- **Release 0.6.6 (2026-11-29): released and closed.** Tag `v0.6.6` is on `0d426c7`; the crates.io package is byte-identical to the local package, SHA-256 `1caa5f2a…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest. It contains the memory supersession-marker lifetime (`MEM2`) and the one-transaction initialization of the web database (`PERF1`). Results are in [validation-0.6.6/RELEASE.md](validation-0.6.6/RELEASE.md), local receipts in `local-lab/release-0.6.6-2026-11-29/`. Never republish or move the tag.
- **Lesson from this release.** A background command of the agent harness ends after two hours. `testctl full` with every deep check due needs about three hours. Give `full` a deep budget that fits into that limit, for example `--budget-minutes 80`, and run the rest with `nightly --focus <kind>`. An interrupted run keeps its per-check status entries but writes no run report.
- **Release 0.6.7 (2026-11-29): released and closed.** Tag `v0.6.7` is on `408cc21`; the crates.io package is byte-identical to the local package, SHA-256 `0c4bb03c…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest. It contains three measured changes: `OPT11`, `OPT06` step 1 and the second candidate of `OPT02`. Results are in [validation-0.6.7/RELEASE.md](validation-0.6.7/RELEASE.md), local receipts in `local-lab/release-0.6.7-2026-11-29/`. Never republish or move the tag.
- **Release 0.6.8 (2026-11-30): released and closed.** Tag `v0.6.8` is on `fbd9ff3`; the crates.io package is byte-identical to the local package, SHA-256 `b8e6966f…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest. It contains the third `OPT07` candidate. Results are in [validation-0.6.8/RELEASE.md](validation-0.6.8/RELEASE.md), local receipts in `local-lab/release-0.6.8-2026-11-29/`. Never republish or move the tag.
- **Release 0.6.9 (2026-11-30): released and closed.** Tag `v0.6.9` is on `9a2e2f9`; the crates.io package is byte-identical to the local package, SHA-256 `2ccc9400…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest; docs.rs built it. It contains the opt-in bound on tracked IDs (`OPT01`), the `add_to_kb` correction and persistent web knowledge (`WEBKB1`), the crate without measurement data (`PKG1`), the split Miri group (`MIRI1`) and the documented snapshot-size limits (`MEMLOAD1`). Results are in [validation-0.6.9/RELEASE.md](validation-0.6.9/RELEASE.md), local receipts in `local-lab/release-0.6.9-2026-11-30/`. Never republish or move the tag.
- **Next engineering work (user instruction 2026-11-29: carry the open work through, tests included).** Measured on 2026-11-30 and recorded in [measurements/optimization-2026-11-30](measurements/optimization-2026-11-30/README.md): `OPT10` is closed as a negative result: both lab variants failed their p95 rules (the second one only through single disturbed processes that the baseline shows just as often), and the acceptance series of the library branch `d9ed83f`, with a control arm and the least favourable path added, showed that searches whose context rejects every hit of a rare term become 1.35 to 1.55 times slower, while short queries cost nothing and queries with many hits gain 15 % to 50 %; the `OPT03` stage 2 candidate `009f051` passed its rule and was not accepted, because short queries became slower and the pooled limit did not see it; two lookup micro-benchmarks then found no flat lookup that keeps up with the tree, so stage 2 is closed and the term table stays a `BTreeMap`. `OPT08` (parallel normalization) is closed as not worthwhile: the published 0.6.8 samples bound the build gain at 1.22 for German text. Next for the analysis agent is `OPT13`, with a correction of the `add_to_kb` error path as its first commit. `WEBKB1` is new and needs a user decision: two web routes add knowledge in memory only. `MIRI1` is done: the Miri group `core` is split by test name into `core` (26 tests, 894 s) and `core-heavy` (the two longest tests, 584 s) of the limit of 1,800 s each; a new test in `tests/core.rs` lands in `core`, and there are 14 Miri groups now. `PKG1` is done: below `docs/measurements/` and `docs/validation-<version>/` the crate carries Markdown only (5.1 MB instead of 8.0 MB compressed, enforced by `scripts/check_package.py`). On 2026-11-30 the owner delegated the five open decisions to the lead developer: `WEBKB1` (persist, with the analysis agent), `OPT01` (bound on tracked IDs and explicit purge of deleted heads, lead developer), `MEMCOST1` (optimize the four-claim path, analysis agent, after `OPT01`), `PKG1` (done) and `SCHED1` (nightly AZ5 routine).
- **Release 0.6.10 (2026-12-01): released and closed.** Tag `v0.6.10` (tag object `a2c3d19`) is on `1cd5ac6`; the crates.io package is byte-identical to the local package, SHA-256 `1173d4ec…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest. It contains the snapshot output limits and `safe_purge_horizon` (`MEMLOAD1`), the conflict index change that meets M5.2 (`MEMCOST1`, 16.52 µs p95 against 20.86 µs, rule `bac2418d`), the pool replacement of exited idle workers (`OPT04` step a), the transport correction and the pilot correction (`OPT04B`). The worker start cost is measured (rule `d9437cf8`): no candidate. The first branch CI failed on macOS (an unused Linux-only test constant, corrected in `1cd5ac6`); the tag run's macOS job was not acquired by GitHub and the same commit ran again through a temporary branch, 6 of 6. Results are in [validation-0.6.10/RELEASE.md](validation-0.6.10/RELEASE.md), local receipts in `local-lab/release-0.6.10-2026-11-30/`. Never republish or move the tag.
- **After 0.6.10 (2026-12-01).** `OPT12` is closed without a change (MCP response checks 0.41 % to 7.84 % of an answer, threshold 15 %). `UPSERT1` step 1 found the postings loop as the one large phase of a slow `upsert`; the block form tested in step 2 is closed (faster appends, but 101 cost figures above 1.10 on reads, replacements and middle inserts). Records in [measurements/optimization-2026-12-01](measurements/optimization-2026-12-01/README.md). Next: `DOC1`, the quick-start guides executed verbatim against the published crate by the analysis agent. `DX1` needs an independent participant that only the owner can provide.
- **Release 0.6.11 (2026-12-02): released and closed.** Tag `v0.6.11` (tag object `9191806`) is on `693b6d1`; the crates.io package is byte-identical to the local package, SHA-256 `2025aea1…`; the GitHub release carries the crate, `SHA256SUMS` and the manifest; docs.rs built it. It contains exact float parsing for snapshots (`FLOAT1`: 0.6.10 changed metadata floats on load, hidden from the tests by the test-only dependency `jsonschema`; `scripts/check_mcp_dependencies.py` now requires `float_roundtrip`), the pool and web corrections from `OBS1`, the corrected start guides (`DOC1`) and Linux size figures (`SIZE1`). `SOAK1` found no divergence or leak. `OPT14` was measured twice and closed; `MEAS1` showed that separate program files of identical code differ by up to 8 % on this host. Results in [validation-0.6.11/RELEASE.md](validation-0.6.11/RELEASE.md), local receipts in `local-lab/release-0.6.11-2026-12-02/`. Never republish or move the tag. Next: `OPT03` stage 3, see the next item.
- **OPT03 stage 3 (2026-12-02, set aside).** The pre-study inside one process held all 39 cells (rule `fe3477e7`); the product branch `opt/OPT03-S3` (`6b590d5`, private `usize` ordinals, `u32` frequencies with an exact fallback) was accepted by the review. Its time cost could not be decided on this host: the control pilot R4 (index built once per process) failed in 192 of 328 cells, and R5 (rebuilt per round, many single values, frozen `139f56ed`) still in 74, mostly very short reads, mutations and first writes to clones, with directions that change across corpora and build orders. Under the rule fixed in advance it is set aside without a B timing value; details in `docs/WORK-PROGRAM-NEXT.json`, item `OPT03`. Everything stays in `airust-opt`; a DHAT count of B on the R4 heap programs is evidence only. Resume only with a method that holds the band for short operations or a purpose that the heap saving alone justifies.
- **0.6.12 release run (2026-12-03).** The first candidate `66f45d1` failed its quick run in `fuzz-pdf/short` (`PDFSLOW1`, an old quadratic rescan in the PDF backend). The fix is backend 0.3.6 (`fdea804`, version commit `6676b0d`), which is published first with tag `pdf-backend-v0.3.6`. Three counted core changes (`MEMSAVE1`, `MEMLOADSET1`, `PDFCLEAN1`) joined 0.6.12 instead of a later version, because the candidate needed all gates again. The release candidate is `f95a6c0` (adds `pin-project-lite` 0.2.19, because every earlier version was yanked); quick, full, all 14 Miri groups, deep fuzzing of all five targets and the concurrency suite passed on it. Publication waits for a crates.io token that may publish `airust-pdf-backend` (the vault token got 403 for it); then backend 0.3.6 first, tag `pdf-backend-v0.3.6`, then the remaining 0.6.12 gates in `local-lab/release-0.6.12-2026-12-03/` (`run_consumers.py` with web and PDF comparisons against 0.6.11, DOC1 by the analysis agent).
- **0.6.13 in preparation (2026-12-03).** `work-0.6.13` (pushed) starts at `f95a6c0` and carries 21 counted changes from the analysis agent's scans of the web terminal, the bots, MCP, documents, snapshots, retrieval, training, cache, embeddings and learned ranking, each with byte-identical outputs and a deterministic count instead of a timing series, plus fixed oracles for four self-comparing tests (`TESTPIN1`) and a parser-lifetime regression test (`PDFPEAK1`). One public item is new: `PdfLoader::pdf_to_knowledge_base_with_preview` (`pdf`). Two faults were caught on the branch and fixed: a test that saved under Miri (directory fsync, `c68a080`) and a conversion that kept the PDF parser alive while building training pairs (`25eebe5`). Checks: full `20261203T073148Z-48b387b9` on `de81d4e`, quick `20261203T091448Z-f1d9be29` on `fa35814`, nine Miri groups on `fa35814`; branch CI passes every test and stops at `cargo package` until backend 0.3.6 is published. `OPT06` step 3 (`opt/OPT06S3`, `4ae3dc2`: new web vector entries store `[]`) waits for the owner's decision, because stored bytes and one API output change. A restart of the AZ5 runner service ends every process of the agents, also detached ones; check `.testctl/lock` after any interruption.
- **0.6.12 in preparation (2026-12-03).** Five web-terminal changes are on `work-0.6.12`: vector search and insertion without the stored dense vectors (`OPT06` step 2, `eb37994`, measured under rule `06c641b5`: search 0.34 to 0.79 of the previous time, control within 1 %), the bot vector rebuild in one transaction (`BOTVEC1`, `458baf9`), and from the analysis agent's scan retraining without a copy (`WEBTRAIN1`), one tokenization per stored text (`VECTOK1`) and one crawler request per page (`CRAWL1`, a decided change of behaviour). Record: [validation-0.6.12/README.md](validation-0.6.12/README.md); lab files in `local-lab/opt06-step2/rule/`. Next for the analysis agent, toward the version after: `opt/MEMSAVE1` (memory snapshot written without a deep copy), `opt/PDFCLEAN1` and `opt/MEMLOADSET1`, each with deterministic counts instead of a timing series.
- **Decision authority and order (owner, 2026-11-30).** The owner left technical decisions to the lead developer, including additive public API, and set the priority: optimize what exists, every gain measured against a control. Breaking changes of public API, data formats or persistence guarantees still need his explicit approval. Order toward 0.6.10: `MEMLOAD1` (snapshot output limits and `safe_purge_horizon`, branch `opt/MEMLOAD1-B`), `MEMCOST1` (candidate `opt/MEMCOST1-H1b`, measured against the master that contains `MEMLOAD1`), then `OPT04` step a, `OPT12`, `OPT03` stage 3. `OPT06` storage format and `OPT05` rest.
- **OPT13 closed (2026-11-30).** The second commit (append instead of full training in the web terminal) failed its cost limit in two series; recorded in [measurements/optimization-2026-11-30](measurements/optimization-2026-11-30/README.md#web-terminal-incremental-training-after-one-new-example-negative-result-the-item-is-closed).
- **Rule for measuring rules.** Bound every query case separately on median and p95. A pooled p95 over cases of very different duration is decided by the slowest case alone. For cases below a millisecond, raise the number of processes and let each run long enough; a pooled p95 over few short processes is decided by one disturbed process. Add a control arm (baseline against a copy of itself) when a limit is close to the noise. Derive the candidate's least favourable path from the code and give it a cell of its own before the rule is frozen; for `OPT10` that cell decided. What this host can decide (OPT03, 2026-12-02): cells with fresh state per sample (build, M5), deterministic heap counts, and effects well above 5 %. Separately compiled copies of identical code and indexes built once per process differ by several percent in short operations, so a change whose benefit is memory alone and whose time cost must stay within 3 % needs a cost argument that does not rest on a ±3 % timing comparison, settled before any sample. Commit-dominated calls on this host's rotating data disk (0.6.12): their medians move in steps of one revolution (11.1 ms), and the offset depends on the database file and is constant within a process, so the effective sample count is the number of fresh files, not of samples; keep the commit out of the timed part, raise the number of files, or use a deterministic count. Run a control pilot with the frozen programs and read only the base and its copy before any candidate value, because an offset from code placement is the same in every process of one binary.
- **Rule for new tests in a Miri group.** Measure a new test in the interpreter before it is merged and keep it at about a minute or less. The job limit of the group `core` is 1,800 s (`scripts/run_miri.py`); the group needed 1,392 s for 0.6.7 and gains about 60 s with 0.6.8. Before adding another test to `tests/core.rs`, reduce an interpreter workload or split the group.
- **Two sessions of the lead developer.** A second thread of the lead developer reviews the analysis agent's branches while the release thread controls machine time. Read `local-lab/OPT-STATE.md` in `airust-opt` for the commit that is current before integrating a branch.
- **Shared host.** Two other agents use this machine. Agree on a window before any timing measurement, and record foreign load with every sample.
- **Checks.** On the candidate `5a529f7`: `full` passed (266 default and 969 all-feature tests, complete `test.sh`, Rust 1.89 and 1.92, backend), all 13 Miri groups (133 tests), 25 repetitions of the concurrency suite, stress, and deep ASAN fuzzing of all five targets without a crash. The checks on the release commit are recorded in the release manifest on the release page.

## Alternating agents (Claude Code and ChatGPT/Codex)

**Release 0.6.4 (2026-11-28): released and closed.**

- Tag `v0.6.4` is on `53bbc84`.
- The crates.io package is byte-identical to the local package, sha256 `7d047a31…`.
- The GitHub release carries the crate, `SHA256SUMS` and the manifest.
- docs.rs built successfully.
- Receipts are in `local-lab/release-0.6.4-2026-11-28/final-closeout.json`, and the gates and limits in [validation-0.6.4/RELEASE.md](validation-0.6.4/RELEASE.md).
- Never republish or move the tag.

**0.6.5 DOS-style web terminal: PAUSED by the user on 2026-11-28 (moving to another server).**

- **Done:**
  - Merged to `master` and pushed as `19a29ed`. The release commit is `84dc0dd`.
  - Version 0.6.5 is set everywhere.
  - CHANGELOG, SECURITY.md (CSP enforced) and the README are updated, including the screenshot and the measured size note.
  - The `quick` run passed: 960 tests.
  - The web worktree and branch were removed after the merge.
- **Not done:** no tag, no crates.io publish and no GitHub release.
  - `full` was started on `19a29ed` and aborted by the user before any result. It counts as not run.
  - The stale lock and the isolated worktree were removed.
- **Resume, only with the user's renewed go-ahead:**
  - Run `full` on the release commit.
  - Run the package and dry run, the audit, and the extracted consumers (core and memory on 1.89/1.92, native with the worker on 1.92).
  - Push the tag `v0.6.5` and run the tag CI.
  - Publish to crates.io.
  - Compare the published bytes and run a registry consumer.
  - Create the GitHub release with SHA256SUMS and the manifest.
  - Check docs.rs.
  - Write the closeout to `local-lab/release-0.6.5-2026-11-28/`.
- **Size claim:** the README states 13.1 MB stripped and about 12 MB idle RSS on macOS arm64. The receipt is in `local-lab/release-0.6.5-2026-11-28/size-measurement.json`. Re-measure if the code changes, and do not claim Linux numbers without measuring them.
- **Local only:** `local-lab/` (release receipts, models, ONNX Runtime, consumers, preview data), `.testctl/` state and the original `airust.db` are not in Git. Copy them manually when moving servers.

**0.6.4 memory lifecycle (2026-11-28, committed as `68d4037`):**

- The optional `memory` feature is implemented: `src/memory.rs`, `tests/memory.rs`, fuzz target `memory`, Miri group `memory`, `docs/MEMORY.md`, and the scope and results in `docs/validation-0.6.4/`.
- All criteria M1–M6 passed.
- M5.2 failed in runs 1 to 3 under the original ratio (3.94, 2.81, 2.75). It passed in run 4 under the user-approved absolute budget (7.67 µs ≤ 20 µs).

**Release 0.6.3 (2026-11-28):** conditional user authorization satisfied (R1 passed in the third run). Progress and receipts: `local-lab/release-0.6.3-2026-11-28/`; gates/limits: [validation-0.6.3/RELEASE.md](validation-0.6.3/RELEASE.md). If `final-closeout.json` is missing, resume only the recorded pending stage; never republish or move a tag. Next separate package (user request): local-LLM answer comparison via Ollama on the authored questions.

**Release 0.6.2 is published and verified (2026-11-27).**

- Tag `v0.6.2` points to `5b69258`.
- The crates.io checksum is `549117704f977a45b7b34ecda49f075295cfd414ecd6e67c26e52124aab8bf0c`, and the anonymous download is byte-identical.
- Branch, master and tag CI each passed 5 of 5 jobs.
- The GitHub Release assets and docs.rs were verified.
- The complete receipt is `local-lab/release-0.6.2-2026-11-27/final-closeout.json`, and the public manifest is on the [release page](https://github.com/LEVOGNE/airust/releases/tag/v0.6.2).
- Do not republish or move the tag.

**Next work, if the user asks for it:**

1. Investigate the process-mode warm-recovery latency failure, which failed 4 of 11 comparisons. Freeze a policy first and measure only on a host checked for foreign load.
2. Take the open review decisions listed below.

Miri, fuzz and concurrency become due again from 2026-12-04 (`testctl status`).

**0.6.3 operational robustness (2026-11-27 evening, uncommitted on top of local commit `0eceabc`, which is not pushed):**

- The criteria are frozen in `docs/validation-0.6.3/CRITERIA.md`, with amendment 1 recorded before any counted run. Results are in `docs/validation-0.6.3/RESULTS.md`.
- **R1, the 3-hour soak, failed on R1.6 only.** The p95 drift was 1.32, against a limit of 1.10, under heavy foreign load. R1.1 to R1.5 passed: 3897 cycles, 1169 injected faults, 0 leftovers, RSS range 0.81 MiB. Do not relabel it. A quiet-host repeat would be additional evidence only.
- **R1 repeat (2026-11-27 20:22 to 23:22 UTC, same binary): failed on R1.6 again**, at 1.50. The p95 was flat at 460 to 490 ms while the host was quiet, and jumped only when foreign compilers started in hour 3. 0.6.3 is **not released**. The user's conditional release approval required a full R1 pass and lapsed with this failure. Next step: a 3-hour run on a host without foreign load, or a user-revised, load-aware criterion applied only to future runs. The repeat documentation in `docs/validation-0.6.3/` is uncommitted.
- **R2.** `ProcessPool` with `RerankError::Busy` passes its mock test. Real-model throughput was 154 requests/min with 1 worker and 242 with 2.
- **R3.** The `native-worker-linux` CI job is prepared but has never run. It needs a push, which requires user approval.
- The user's next separate package is a local-LLM answer comparison via Ollama: Qwen3.8:27b on the 150 authored questions with deterministic checks, labelled as authored rather than independent.

**Session 2026-11-27 afternoon (committed locally as `0eceabc`, not pushed):**

- The user decided all six open review items, see CHANGELOG `Unreleased`. These are implemented with tests: admin mode requires a token, the worker environment is reduced, `ProcessOptions::with_runtime_identity` is added, web field limits with HTTP 413, indexes are created only for new databases, and the duplicated byte-label and SHA-256 checks are shared in `text::Identifier`.
- I recommended counting labels in characters, but implemented the byte count instead. Characters would loosen the memory bounds and break the compatibility of saved receipts. Tell the user if this needs revisiting.
- CSP is only partly done: a `Content-Security-Policy-Report-Only` header is sent. Enforcement needs a rewrite of `src/web/static/index.html`, which has an inline script with 110 free functions, alert/confirm/prompt and 79 inline handlers. The user's design guard rightly blocks moving that script unchanged. This is a separate user decision.
- Latency: an eight-pair monitored repeat on a user-freed host passed 1.10 in all 8 pairs (0.981 to 1.025). The frozen quiet-host claim is still not made, because the monitor saw brief foreign activity in every pair. The total is now 4 failures in 19 serial comparisons. See `docs/measurements/native-lifecycle-0.6.2/README.md`.

**Unattended block on 2026-11-27, 10:02 to 11:47 UTC (uncommitted, awaiting user review):**

- `testctl status` now reports never-run trigger-only `short` checks as "on matching risk trigger in quick" instead of "now". A regression test was added, 24/24 controller tests pass, and the CHANGELOG has an `Unreleased` entry.
- A fourth extended ASAN fuzz round ran outside testctl, 1200 s per target on the retained corpora: knowledge 151161 executions, lexical 117571, model_worker 117183122, pdf 29371. There was no artifact. Raw runs are in `local-lab/bin-weg-2026-11-27/fuzz-extended-4/`.
- Cumulative search since 2026-11-26 is about 140 to 186 minutes per target. Nothing was found within these budgets, which is not a correctness proof.
- No latency measurement was taken, because another project's compilation was running on the host. The latency item stays open.

The user alternates between Claude Code and ChatGPT/Codex on this repository. Whoever finishes a block updates this section. Last update: Claude Code, unattended maintenance 2026-11-26 20:13 to 2026-11-27 05:00 UTC.

- **Git state:**
  - `master` and `codex/stabilize-native-model-lifecycle` contain everything up to the release commit `5b69258` (tag `v0.6.2`). This handoff update follows on `master` only.
  - There are no uncommitted changes.
- **Test control:**
  - Use `uv run --no-project scripts/testctl.py status|quick|nightly|full` rather than ad hoc command lists.
  - Only one heavy run at a time; `.testctl/lock` enforces this.
  - The status in `.testctl/` is local and gitignored.
  - The exported receipt is in `docs/validation-0.6.2/maintenance-2026-11-26/testctl-receipt.json`.
- **Do not repeat:** the 2026-11-26/27 Miri (2 x 128 tests), fuzz, full, concurrency and stress runs, unless inputs change. Check `testctl status` first.
  - Fuzz: cumulative ASAN search of 105 to 140 min per target, 0.29 to 614 million executions, no artifact.
  - Concurrency: 25 + 100 + 500 release repetitions, 0 failures.
  - Further fuzzing should continue on the retained corpora in `.testctl/fuzz/corpus` rather than starting fresh.
- **Measurement caution:**
  - Another Claude Code session runs a long Miri job for an unrelated project. It has been at about 96 % of one core since 2026-11-26 00:17 UTC.
  - Check `ps` for foreign load before any timing measurement, and record it.
  - Do not stop other sessions' processes.
- **Honesty state:**
  - The warm-recovery 1.10 gate failed in 4 of 11 serial pair comparisons, including the original 1.213. It remains an open cost failure, not a pass.
  - IPC set 3 failed its p95 gate in all blocks under load.
  - Never re-run until a preferred result appears. Freeze a policy before any new measurement.
- **Open user decisions:** commit and push of the uncommitted work; CSP and inline handlers; admin mode without a token; web size limits; DB indexes (these change the `airust.db` checksum); duplicate hashes and labels; worker environment and runtime hash; a test scheduler (launchd or GitHub Action; none is installed).
- **Language:** talk to the user in German; repository text and code stay in English.

## Current engineering candidate: ML1, unreleased 0.6.2

**Update 2026-11-26 (supersedes the push status in the next paragraph):**

- The branch was pushed at `1cbd70e`, and hosted CI run `45669021076` passed.
- Local commit `9e792bc` holds the source review fixes and the resource-aware test control ([TESTPLAN.md](TESTPLAN.md)). It is **not pushed**.
- An unattended maintenance session then left uncommitted working-tree changes: the `ServerReset` consolidation in `src/web/mod.rs`, `testctl --focus`, the [IPC overhead record](measurements/ipc-overhead-0.6.2/README.md), a lifecycle repeat and the [maintenance validation section](validation-0.6.2/README.md#post-closeout-review-and-maintenance-2026-11-26) with its testctl receipt.
- Review and commit these first. Run `uv run --no-project scripts/testctl.py status` to see what is due.
- The 1.213 serial failure remains recorded.
- Open user decisions from the review: CSP and inline handlers, admin mode without a token, web size limits, database indexes, duplicate hashes and labels, worker environment and runtime hash, and a test scheduler (none is installed).

**Local implementation and clean-package/application closeout are complete at `a5725fcc0614982b016216679b7891546d0384c2`. The one remaining external step is blocked:** automatic approval review rejected the push of `codex/stabilize-native-model-lifecycle` to `https://github.com/LEVOGNE/airust.git` before execution. The candidate has not been uploaded or checked by hosted CI. Do not retry or use another transfer path without new explicit user approval for this concrete branch push. Read the final local receipt for the latest documentation-only commit/archive binding.

The user explicitly requested point 1 on 2026-11-25, then asked to finish everything without questions: reproduce/fix repeated local-model memory growth, measure before/after, test and document. Branch **codex/stabilize-native-model-lifecycle**. A new-version master merge/tag/GitHub Release/crates.io publication is not part of this instruction. The published release remains 0.6.1.

Start with **local-lab/native-lifecycle-2026-11-25/PROGRESS.json** and **final-closeout.json**, then [0.6.2 validation](validation-0.6.2/README.md), [API/ownership](LOCAL-MODEL-PROCESSES.md) and [all measurements](measurements/native-lifecycle-0.6.2/README.md). If the final receipt is complete, preserve the implementation/evidence and continue at actual external Q1/DX1 inputs or a separately scoped observed D1 problem. If incomplete, finish only the recorded clean-source package/CI/commit closing steps; do not restart unchanged campaigns or invent a release. Check current Git/remote receipts before repeating work.

The direct published loader/runtime remain byte-identical and still retain native allocator RSS. Three allocation ablations failed and are archived. The selected new `ProcessReranker` reuses the pinned scorer in one trusted process, requires verified private file snapshots, bounds transport/input/diagnostics and stops/reaps before releasing its parent-owned snapshot guard. `reranker.isolated` is opt-in and requires an explicit snapshot parent; native pilot builds use `pilot,local-reranking`. Model-free pilot/preflight builds stay independent of native inference.

There are 314 measured cycles across thirteen controls, including every failure. Three selected thirty-cycle post-warm parent-RSS ranges are **0.328 / 0.406 / 0.375 MiB**, with zero surviving model workers; the small unloaded test parent is about 4.2 MiB, not a full application footprint. Active model RSS exceeds 1 GiB. The serial warm-p95 confirmation **failed at 1.213**; the later alternating diagnostic 0.986 does not erase it. The memory-backed worker prototype also failed its cost gate and was removed. All raw samples, 309 slower comparison observations, score bits and reproducible negative patches remain public without private text.

Local checks passed: full test.sh (266 default / 940 all-feature) before the last crash test; final 941 all-feature including 40 doctests; latest 12 worker controls including 12 MiB escaped frames; 40 features; Rust 1.89 neutral and 1.92 all-target; backend 14 / C ABI/provenance/MSRV; five API views versus exact v0.6.1. Miri aggregate is 128 tests / 12 observed groups with the original worker-test compile failure retained and explicit successful replacement/final-example receipts. Fresh 600-second ASAN protocol fuzz executed 45952362 inputs with no artifact; FFInative/subprocess/leak-instrumentation exclusions remain explicit. Three RustSec locks have no listed vulnerability and 3 / 4 / 2 maintenance warnings; yanks are outside that check.

Separate extracted-package applications pass: model-free Rust 1.89 core, and Rust 1.92 standalone native helper with eight actual cycles / 160 baseline-exact results, all workers reaped/private copies removed. These are functional automated consumers, not timed benchmarks or independent human onboarding. Eleven retained model files / 19387512128 bytes, runtime, original database, backend, knowledge and frozen datasets matched identities. No model/runtime download or model-service startup occurred; user processes were not signalled. Preserve every model/database/evidence file and only remove marked task-owned regenerable targets after preserving artifacts.

Zero of fifty genuine independently source-reviewed cases is established. The four synthetic resource cases, four private exposed replay inputs and 150 authored reference cases never count as independent traffic/review. Actual E5 inference, Windows/Intel native runs, actual 1-GiB devices, hard OS quotas and unique system/GPU accounting remain unestablished. Private replay text stays outside Git. The original 0.6.1 macOS queue/capacity observations are separate history.

## Current release: 0.6.1, receipt-driven continuation

On **2026-11-25**, the user explicitly authorized merging the validated candidate into master and publishing **AIRust 0.6.1** with an annotated tag, GitHub Release and crates.io package, including all closing checks without further questions. This supersedes the earlier candidate-only authorization. Later versions still need their own release instruction.

First inspect **local-lab/release-0.6.1-2026-11-25/final-closeout.json**, **PROGRESS.json** and the [public release manifest](https://github.com/LEVOGNE/airust/releases/download/v0.6.1/release-manifest.json). The release source, annotated tag target, packaged Git commit, registry checksum and GitHub crate must agree. A completed receipt means preserve the release and proceed to D1; do not republish or move a tag. An absent/incomplete receipt means resume only its actual pending stage. [RELEASE.md](validation-0.6.1/RELEASE.md) defines the checks and limits. The manifest and separate anonymous public-verification receipt are authoritative publication evidence; a prepared version header is not itself a publication receipt.

The validated candidate is **2ef04aa7c005b5a6f315d5ebe649358a96fcd199**, with engineering implementation **b875707dea03fa16a24eb7e0a489de9741d32f1b** and earlier checkpoint 4cfbe9. Its complete receipt remains at local-lab/overnight-0.6.1-2026-11-24/final-closeout.json. Both candidate commits passed all five hosted jobs; clean archives and external consumers passed. Do not overwrite that historical evidence.

Release preparation changes documentation/version examples and continuation metadata only. Verify all 228 Rust/manifest/data files and nine measured method inputs against source-freeze-public-padding-tests.json. Model manifest, MCP schema and embedded static HTML also remain unchanged. README Rustdoc and STARTUP web-help text deliberately change for release usage; these are separately recorded documentation differences. The release repeats complete native/feature/compiler/backend/package/consumer/current-advisory controls. Existing finite Miri/fuzz/quiet benchmark results are reused with exact executable-input proof and explicit exclusions, not described as new runs.

## Completed candidate engineering scope

- Native 266 default  / 928 all-feature including 39 doctests, 40 isolated features; strict Clippy/rustdoc/real CLI/Python boundaries. Counts overlap. Rust 1.89 neutral/all targets, Rust 1.92 all-feature/all targets, five static API views versus exact 0.6.0, unchanged backend 0.3.5 regressions/C ABI/provenance/MSRV passed.
- Finite Miri: 121 tests  / 11 observed groups on dated nightly 1.102.0-nightly5f4effd579, TreeBorrows. Initial unsupported macOS directory-sync attempts remain failed, successful durability checked natively. Native FFI/HTTP/Tokio/ONNX/Metal/PDF and declared large/async scopes are excluded.
- Full selected fuzz: lexical 90 min/509913 units ASAN, training 60 min/405218 units ASAN, separate PDF 90 min/224254 units coverage-only. The original PDF 62 min corpus opendir(EINTR) exit remains failed. Recovery keeps the same binary/guards, copies every original/generated seed, disables unnecessary single-worker reload, and never stitches partial durations. Leak detection is off; C/std/native instrumentation incomplete.
- Final-source request/resource confirmation: 16 COW workers; 8 model-free workers  / 8000 timed + 256 warmup requests including 393216 terms; 600 timed + 600 initial paired MCP requests. Source/rank/known-quote controls match. Same-binary optional allocator comparison passes its declared 10% p95 cost gate; all 159 slower query means retained. Source/model/lock/binary identities and all primary regressions are public CSV with checksums.
- Actual local LLM attempts include a generated quotation mismatch and a confident incomplete historical-roadmap answer. The four exposed conversation inputs and 150 authored regression cases do not establish independent customer quality. [Primary study](measurements/profile-practical-0.6.0/README.md), [final cohort](measurements/configuration-0.6.1-final/README.md), [historical candidate closeout](validation-0.6.1/closeout.json).
- Original database/runtime and eleven model files  / 19387512128 bytes matched after inference. The task-owned Ollama server/runner are stopped. No automatic service/model restart. Thirteen owned Cargo targets were removed after preserving artifacts; opaque API/Miri/rustdoc outputs and all raw evidence remain retained. Existing ASAN runtime bytes were copied and three one-input replay/link controls passed after cleanup; these are not new campaigns.

## Historical 0.6.1 publication procedure — completed

The 0.6.1 final publication receipt is complete; the following procedure is historical. Do not repeat it for ML1. Read release PROGRESS.json and exact receipts before running a step. Prepare/test a clean release commit, inspect/dry-run the exact crate and immutable extracted consumers, fast-forward master, verify actual master/tag CI, publish one exact crate, compare anonymous registry/archive bytes/VCS/checksum, run real registry consumers and scoped installed MCP CLI, publish the GitHub payload, anonymously download/verify every asset and observe versioned docs.rs. Retain failures/unavailable jobs. Never interpret a queued/partial run or draft as a pass. Do not modify backend 0.3.5 or old release tags.

Preserve methods/locks/binaries/packages/logs/corpora before removing only known owned regenerable targets. Original knowledge, user databases/workspaces, models and retained evidence are not build artifacts. No unsolicited reviewer messages are authorized. After the final publication receipt is complete, the next conditional engineering step is **D1**: inventory current typed diagnostics/stats/preflight and scope an observed failure/cost problem with bounded output and measured overhead. Independent onboarding, genuine source-reviewed cases and external reproduction still need actual inputs. Do not restart unchanged C1 campaigns or implement/publish all roadmap versions blindly.

## Known limits and external gates

Native models exceed 1 GiB here. The small model-free host is measured separately on an M5 Max / 64-GiB Mac; an actual 1-GiB laptop is untested. Worker RSS is not total-system/shared-GPU accounting. Training sharing shifts work to the first write; all writers still need copies. Byte/diagnostic limits do not eliminate all parsed-heap/transient/native allocations. Cooperative cancellation cannot interrupt an executing native call.

Historical 0.6.1 direct native loading failed the RSS-growth budget twice under the default macOS allocator. The new explicit process mode has its own separate 0.6.2 observations above. Diagnostics showed retained free regions/fragmentation and zero unreachable malloc allocations, which is not an absence-of-leaks proof. Optional unchanged-binary child launch MallocSpaceEfficient=1 passed lifecycle growth; a separate same-final-binary request experiment passed its 10% p95-overhead gate (ratios 0.983 / 0.997), with every slower query retained. No global allocator/environment mutation is adopted. E5 asset rejection is tested; unavailable E5 assets do not establish successful inference.

**Zero of the required fifty genuine independently reviewed pilot questions are established.** Frozen 150 reference-v1 questions are assistant-authored. Three historical conversation replays plus one current request are exposed local probes; sixteen local-LLM attempts include an invalid quotation and a confident incomplete historical-roadmap answer. Valid quotations do not establish semantic completeness. Keep these actual questions/answers private; they are not independent customer traffic or human review.

Independent timed onboarding, clean-machine/external-client usage and independent benchmark/alternatives reproduction remain open. Use [INDEPENDENT-VALIDATION.md](INDEPENDENT-VALIDATION.md) and [PILOT.md](PILOT.md). Do not contact reviewers without authorization or fabricate participants. After C1 closeout, conditional diagnostics/observability/resources/security work starts from observed failures and existing APIs; version numbers do not authorize blind implementation/publication.

## Previous immutable release: 0.6.0

**0.6.0 remains released and verified**: historical source **8c098f15a39f6085f748c56ac52e5737abdff423**, annotated tag object **b80140d414a030585809da3ac98a2483f547e47f**, crates.io SHA-256 **5de243422a16f5bb6e8ecc425c657fc5104156d1e6324a8e22593afc445b104b**.

Authoritative [release assets](https://github.com/LEVOGNE/airust/releases/tag/v0.6.0) and local-lab/release-0.6.0-2026-11-24/final-closeout.json bind package/tag/registry, all five exact-source CI jobs and public-asset verification. Do not repeat publication, move tags or reinterpret historical RESUME-0.6.0.md as a current pause. The 0.5.4 pilot was integrated into 0.6.0; patch counts are not test counts.

## Preservation and working rules

- Memory safety/performance, stability, robustness and honesty are release criteria. Preserve owned-library forbid(unsafe_code), empty default features, original data on failure, typed errors, scopes/revisions and retained readers. Plan about 70% quality/docs/integration/validation and 30% justified capabilities; do not claim measured time accounting.
- Preserve original knowledge/, airust.db, sources, workspaces, frozen tests/fixtures/reference-v1/, historical releases/corpora and raw evidence. Original database SHA-256: **8048756bb34ea465ed4bdbc90537102e83e9690d360bba6c9d951b3b285bfbe8**.
- Keep local-lab/pilot-0.6.0/, release-0.6.0-2026-11-24/, profile-practical-0.6.0-2026-11-24/ and overnight-0.6.1-2026-11-24/. Never publish private replayed questions, LLM answers, service logs/environment/inventory or engineering-evidence-private.tar.gz.
- Existing MiniLM assets and ONNX runtime remain under local-lab/reference-workflow/models/mmarco-minilm-v2/ and local-lab/pdf-stability/python-deps-0315/onnxruntime/capi/. Model/runtime preservation receipts are in the overnight lab; no model downloads occurred.
- Backend **0.3.5** and its separate source/lock stay untouched. Use cargo fmt --package airust, never --all; backend provenance/regressions/MSRV have separate gates. Audit both locks and retain maintenance notices.
- Use dedicated owned target directories with debug info/incremental builds disabled. Reuse unchanged measurements only after verifying source/inputs; state scopes/exclusions and unavailable observations. Preserve evidence before build cleanup.
- Detailed public measurement JSON stays in Git and is intentionally excluded from crates; packaged CSV/figures/SHA256SUMS remain usable.
- Hosted CI uses Ubuntu and explicit macos-15 ARM64 with two Cargo jobs / a 45-minute macOS bound. Earlier capacity cancellations/Intel-unavailable attempts remain unavailable evidence, not Windows/Intel validation.

Inspect git status --short --branch and git log -6 --oneline before edits. No force/reset or cleanup of unknown changes. Update this handoff/work program after observed closeout so the next session starts at the actual remaining task.
