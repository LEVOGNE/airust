# Local pilot and live search profiles

The reference example imports a chosen Markdown directory into an immutable local workspace. It returns ranked evidence with exact UTF-8 source coordinates through the CLI or five read-only MCP tools. It generates no answer. Case capture is explicit; normal query and serve commands do not log questions.

## Run the pilot

Run the pilot from a checkout of exactly the AIRust version you use, for example `git clone --branch v<version> https://github.com/LEVOGNE/airust` for a published `<version>`; `scripts/pilot_dataset.py` comes from the same checkout. Build with Rust 1.89 or newer. `mcp` is sufficient for lexical search and all capture commands. `pilot` additionally compiles the explicit HTTP embedding profiles; the default library still has no HTTP, database or model dependency.

```bash
export CARGO_TARGET_DIR=/tmp/airust-pilot-build
cargo build --release --locked --features pilot --example reference_workspace
export AIRUST_PILOT_BIN="$CARGO_TARGET_DIR/release/examples/reference_workspace"
"$AIRUST_PILOT_BIN" pilot init /absolute/path/to/markdown /tmp/airust-local-pilot manuals
"$AIRUST_PILOT_BIN" query /tmp/airust-local-pilot/workspace "Which rules protect memory?"
```

Use a **new** destination. Initialization creates `workspace/`, `cases/`, `reviewed/` and `mcp-client.json`. Add the generated MCP server entry to the calling client's configuration; it records the absolute executable and workspace paths. The equivalent direct command is:

```bash
"$AIRUST_PILOT_BIN" serve /tmp/airust-local-pilot/workspace
```

The server exposes its complete loaded workspace to its connected client. It provides no account isolation. Imported source files are not changed. Hidden files are skipped; source symlinks are rejected. The import accepts 1–256 UTF-8 Markdown files, at most 4 MiB per file and 32 MiB total, with depth bounded to 32. Paragraphs are split at original UTF-8 boundaries into at most 1800-byte passages. The workspace is capped at 100000 passages, including very short paragraphs. Workspace JSON is limited to 64 MiB and retains version-one document/revision framing.

## Capture one search case

Write a request JSON with these exact fields. This runnable example is deliberately labeled as a synthetic example:

```json
{
  "case_id": "example-001",
  "query": "Which rules protect memory?",
  "language": "en",
  "origin": "synthetic_test",
  "origin_evidence": "Copied documentation example; not genuine user traffic."
}
```

```bash
"$AIRUST_PILOT_BIN" pilot capture /tmp/airust-local-pilot /tmp/request.json /tmp/airust-local-pilot/cases/example-001.json
"$AIRUST_PILOT_BIN" pilot check /tmp/airust-local-pilot /tmp/airust-local-pilot/cases/example-001.json
```

`case_id` accepts 1–64 ASCII letters/digits, `_` and `-`; the query is nonblank and at most 4096 UTF-8 bytes. Language tags contain 2–32 ASCII letters/hyphens. `origin_evidence` is a nonblank label of at most 2048 bytes without controls. Unknown fields are rejected. The request file is limited to 16 KiB.

Use `user_supplied` for a question actually submitted in the pilot, retaining a local provenance reference. `user_question_replay` means an older real question rerun now; it is not deployed search traffic. `assistant_authored`, `synthetic_test` and `unknown` remain separate. A caller can make false declarations; the file format does not authenticate a person or traffic source. Avoid putting unnecessary identifying information into case files.

The checksummed envelope contains a schema-one payload with capture time, implementation version, immutable request, workspace identity, active retrieval recipe, visible fallback/reranking details, elapsed `query_ms`, truncation and exact document/revision/byte-range quotes. `query_ms` measures profile initialization plus the bounded query/wrapper after workspace loading; it excludes process startup and workspace loading and is **not** a warm-request benchmark. Each case begins with `review: null`.

Source verification establishes exact provenance, not relevance or answerability. Nonempty candidates leave answerability unassessed; absence of hits means no evidence returned. Capture contains at most six excerpts, 2000 bytes each and 12000 bytes total. The encoded case limit is 128 KiB.

## Attach a review without replacing the capture

Reviews contain `reviewer`, `reviewer_kind` (`human`, `assistant`, `test`), `independence` (`independent`, `same_author`, `unknown`), `answerability` (`supported`, `unsupported`, `uncertain`), `relevant_sources` and `notes`. Only an actual independent human reviewer should declare `human` and `independent`; tooling cannot supply that review on their behalf.

A supported review must contain at least one relevant source. Copy the exact `document_id`, `revision`, `start_byte`, `end_byte` and `quote` from the captured evidence or a separately verified passage. Unsupported reviews contain no positive sources. Uncertain reviews stay ineligible for a frozen quality dataset. Maximums are 32 source ranges, 2000 bytes per quote and 4096 bytes of notes. Review JSON is limited to 128 KiB. For example, a synthetic negative check is:

```json
{
  "reviewer": "example-test",
  "reviewer_kind": "test",
  "independence": "same_author",
  "answerability": "unsupported",
  "relevant_sources": [],
  "notes": "Synthetic format example, not an independent human judgment."
}
```

```bash
"$AIRUST_PILOT_BIN" pilot review /tmp/airust-local-pilot /tmp/airust-local-pilot/cases/example-001.json /tmp/review.json /tmp/airust-local-pilot/reviewed/example-001.json
```

The new file preserves the request and source identity and includes the previous payload SHA-256. The original capture is retained. The hash establishes a payload link when both files are retained; it does not authenticate the reviewer or prevent someone constructing a different history. Re-review produces another new file. Select exactly one immutable revision per case for an export.

## Export and independently verify

```bash
"$AIRUST_PILOT_BIN" pilot export /tmp/airust-local-pilot /tmp/airust-local-pilot/reviewed /tmp/airust-pilot-export
python3 -B scripts/pilot_dataset.py /tmp/airust-pilot-export
```

An export contains the restorable workspace, sorted `cases.jsonl` and a manifest binding artifact hashes, byte sizes, workspace identity and declared origin/review counts. It accepts 1–256 regular non-symlink JSON case files, at most 32 MiB of JSONL. Duplicate IDs, modified text/revisions, split UTF-8, unknown schema fields or an incompatible workspace fail validation. The Python validator independently computes document framing, workspace identity, exact UTF-8 source projections and declared counts; it makes no model calls.

All semantic validation precedes output creation. Files use exclusive publication and existing destinations are never overwritten. An I/O failure can leave a partial **new** directory; `manifest.json`, written last, is the completion marker. Keep the original data and choose a fresh destination for recovery. These checks do not claim protection against concurrent hostile filesystem mutation or multi-file crash-atomic transactions.

An export always reports `evaluation_ready: false`. Counts are caller declarations. The validator reports the number of settled, declared user-supplied and independently human-reviewed cases, unique questions and unsupported cases. It does not certify that those declarations are true.

## Prepare a separately versioned evaluation

`scripts/pilot_dataset.py --freeze-plan PLAN --output NEW_DATASET EXPORT` validates the export before reserving a new output. It requires at least 50 unique eligible questions, unsupported cases and a complete plan assigning source families to development/evaluation. Each split needs at least ten questions and both supported/unsupported labels. A source document or family cannot appear across both splits.

The plan has `schema_version: 1`, `dataset: "reference-v2"` (or a later new version), `provenance_reviewed_by`, `assignments` keyed by eligible case ID with `family`/`split`, and `policy`. Policy fields are `ndcg_at_10_minimum` (at least 0.75), `hit_at_6_minimum` (at least 0.80), `optional_ndcg_gain_minimum`, `optional_hit_loss_maximum`, `lexical_warm_p95_ms`, `hybrid_warm_p95_ms`, `rerank_warm_p95_ms`, `worker_peak_rss_mib` and `embedding_service_peak_rss_mib`. Plan schema 2 (`schema_version: 2`) is accepted next to schema 1 and is the one a v2 evaluator needs. Every field is required: `policy` has three blocks, `quality` (`ndcg_at_10_minimum` at least 0.75, `hit_at_6_minimum` at least 0.80, `optional_ndcg_gain_minimum` and `optional_hit_loss_maximum` between 0 and 1, `cutoff` 10 and `delivered_hits` 6 fixed, `unjudged_policy` only `non_relevant`, and `relevance_match` `contained` or `overlap`), `resources` (eleven positive budgets: warm and complete-request p95 for lexical, hybrid and reranked search, query embedding p95, build time and three peak RSS values) and `measurement` (`warmups` at least 1, `repetitions` at least 5, `query_order_seed` below 2^32, `rerank_candidates` 1 to 100, `rrf_k` above 0, two nonnegative `hybrid_weights` with a positive sum); `policy_sources` names the source of each block in one line of at most 2,048 bytes. `contained` is the recommended `relevance_match`: a passage counts as relevant only if it contains the whole reviewed range, as in reference-v1. `overlap` counts any shared byte and must be written in the plan; its results are not comparable with v1. With `contained`, the freeze and `--check-frozen` refuse a supported case whose reviewed range does not lie completely inside one passage (`paragraphs(text, 1800)`, as in the validator) with `review range spans passages: <case_id>`; split such a range into two sources. Schema 1 and `overlap` keep such ranges. The freeze checks the form of these values, not their source. Freeze budgets and judgments before running candidates. Recommendations need actual first-stage rankings, independent known-reference measurements, acceptable costs on both splits and retained individual losses.

The completion manifest binds the plan/cases/workspace and explicitly leaves `quality_gate_passed: false`: freezing inputs is not executing an evaluation. Human provenance review remains a prerequisite outside the tool. The frozen assistant-authored reference-v1 corpus/results are unchanged. This version does not manufacture the missing genuine independently reviewed pilot dataset.

`scripts/pilot_dataset.py --check-frozen NEW_DATASET [--expect-manifest-sha256 HEX]` checks a frozen directory without changing it: its layout, the manifest format and `quality_gate_passed: false`, the manifest against a published hash when one is given, every artifact against the manifest, the workspace identity, the plan rules, every case against workspace and plan, and the minimums and split rules of the freeze. The first violation stops the check with its message. Without `--expect-manifest-sha256` the report says that only internal consistency was checked: whoever replaces the data and the manifest together produces a consistent directory, so publish the manifest hash before the first candidate run and check against it.

## Evaluate a checked frozen dataset (reference-v2, first step)

`reference_workspace pilot evaluate CHECKED_FROZEN_DIRECTORY development|evaluation --checked-manifest-sha256 HEX` needs a binary built with `--features pilot,quality`; without `quality` it stops with `compile with --features pilot,quality for the reference-v2 evaluator`. Run it only on a directory that `--check-frozen` accepted against the published hash, and pass that hash: the command refuses a manifest with another SHA-256, any artifact that differs from the manifest, a workspace with another identity and any plan other than schema 2.

For each case of the chosen part it asks the frozen workspace twice with the same retrieval options: the real reply (at most six passages) and an internal ranking of up to ten. The first six of the ranking must equal the reply; otherwise the run stops with `ranking differs between cutoff 6 and 10: <case_id> (6: …, 10: …)` and writes no report, because Hit@6 would then not be decidable. Judgments come from the reviewed ranges under the plan's `relevance_match`, over every passage of the workspace (the passage rule of the reference workspace, paragraphs up to 1,800 bytes), not only over returned ones. A supported case whose range meets no passage stops the run (`review range spans passages: <case_id>` under `contained`, `review range meets no passage: <case_id>` under `overlap`). nDCG@10 comes from `airust::quality::evaluate_ranking` with unjudged passages as non-relevant; Hit@6 is true when one of the first six ranked passages is relevant. Unsupported cases report only whether a candidate was returned.

`scripts/pilot_dataset.py NEW_DATASET --evaluate --part development|evaluation --binary PATH --expect-manifest-sha256 HEX` is the usual way to run it: it refuses to start without the published hash, runs `--check-frozen` against it, requires plan schema 2, passes the checked hash to the binary built with `cargo build --locked --features pilot,quality --example reference_workspace`, and prints the report unchanged after checking that it names the same manifest and part and keeps `quality_gate_passed: false`. A binary built without `quality` is named as such, and no report is printed.

The report names the manifest hash, the part, the profile `lexical` and the plan floors, and always carries `quality_gate_passed: false` with its reason. Limits of this first step: only the lexical profile; timings and resources are reported as `not measured`; one part per call, without selection on development and without losses against a baseline. G3 cannot be completed with it: independent cases, the profile selection and measured budgets are still missing.

## Explicit live profiles

Lexical defaults require no service. To select a profile, append `--profile /absolute/path/config.json` to `query`, `serve` or `pilot capture`. Config paths for vectors/model/runtime are resolved relative to the config file. Loading/config validation never downloads assets or starts services. The config is schema one and rejects unknown fields. A lexical config is:

```json
{"schema_version":1,"profile":"bm25","failure_policy":"error","embedding":null,"vectors":null,"reranker":null}
```

MCP may explicitly request `algorithm: "tfidf"` with this lexical profile; its recipe then says `airust-pilot-tfidf-v1`. Hybrid profiles require BM25 fusion and reject TF-IDF rather than ignoring it.

A hybrid config uses a model digest obtained from the **explicitly selected existing local service**, for example:

```json
{
  "schema_version": 1,
  "profile": "hybrid",
  "failure_policy": "error",
  "embedding": {
    "url": "http://127.0.0.1:11434",
    "model": "bge-m3:latest",
    "digest": "7907646426070047a77226ac3e684fbbe8410524f7b4a74d02837e43f2146bab",
    "dimensions": 1024,
    "timeout_ms": 2000
  },
  "vectors": "vectors.json",
  "reranker": null
}
```

The digest above identifies the retained reference model, not a promise about the model currently installed on another machine. Match it explicitly. Only plain HTTP loopback roots are accepted, without credentials/query/fragment; redirects and environment proxies are disabled. Source/query text is sent to that configured service. Model names alone are mutable; `/api/tags` digest checks bracket each `/api/embed` request. Raw original text is sent with `truncate: false`, and the recipe records normalization/dimensions. Dimension, zero/nonfinite values, count and byte bounds are checked.

```bash
"$AIRUST_PILOT_BIN" profile-build /tmp/airust-local-pilot/workspace /tmp/hybrid.json /tmp/vectors.json
"$AIRUST_PILOT_BIN" query /tmp/airust-local-pilot/workspace "Which rules protect memory?" --profile /tmp/hybrid.json
"$AIRUST_PILOT_BIN" serve /tmp/airust-local-pilot/workspace --profile /tmp/hybrid.json
```

The cache is tied to actual workspace passage IDs, source revisions and the model recipe. It is rebuildable derived data, at most 64 MiB encoded. Preparation also rejects more than 64 MiB of raw f32 vector values before embedding. Workspace, case and vector-envelope serialization stops when its byte budget is reached, including JSON escaping. A stale/corrupt/missing cache is a setup error. Preparation batches at most 16 texts/64 KiB with responses limited to 2 MiB. Service timeouts are 1–30000 ms; the active request's remaining budget can shorten them. Digest bracketing detects normal model replacement, not a malicious inference server impersonating an identity.

`hybrid` uses exact cosine plus BM25 with fixed RRF k=60 and equal weights. `hybrid_rerank` defaults to reranking the actual first 20 candidates (or the requested limit if larger). Build with `--features pilot,local-reranking` on Rust 1.92 or newer and set `reranker` to an object with `directory`, `runtime` and `threads` (1–64). Use the explicit asset setup in [LOCAL-RERANKING.md](LOCAL-RERANKING.md); the constructor verifies its pinned model files before loading the supplied native runtime. Native code is outside owned Rust's `forbid(unsafe_code)` and Miri coverage.

AIRust **0.6.1** additionally accepts `reranker.batch_size` (1–16, missing means 16) and `reranker.candidates` (1–100 when explicit). Missing/null candidates preserves the automatic max(20, requested result limit). An explicit candidate budget is not expanded by a larger result request: that request fails before model work and cannot become fallback. The first-stage window is at least 100 or the request's own bounded candidate count; a new explicit rerank window is capped at 100. The optional `model_snapshot_directory` selects a private verified native file copy, requiring explicit writable space; null/missing keeps memory-backed loading. It resolves relative to the config without creating anything during preflight. See [resource costs and cleanup](RESOURCE-LIMITS.md). An example tuning object is:

```json
{"directory":"/models/mmarco-minilm-v2","runtime":"/runtime/libonnxruntime.dylib","threads":2,"batch_size":1,"candidates":20}
```

Select a setting using compatible workload measurements, with the same first-stage candidates and token recipe. Smaller batches can avoid padding short documents to a longer peer on CPU; they do not shorten the 512-token maximum or recover missing candidates. More CPU threads have a resource cost. [The practical measurements](measurements/profile-practical-0.6.0/README.md) retain all tested options and regressions, including answer-quality failures.

For performance reproduction, retain the exact profile, resolved `profile-check` output, command, binary/lock and host/model identities alongside a captured case. Case model recipes and scored-candidate counts do not encode every CPU/batch/allocator setting. Capture/export does not automatically save the supplied host configuration or change its existing schema. Its `query_ms` remains a bounded complete query/setup observation, not the warm complete-MCP metric used in the paired measurement scripts.

Check the effective configuration before expensive loading:

```bash
"$AIRUST_PILOT_BIN" profile-check /tmp/hybrid.json
```

This requires the 0.6.1 source candidate built with `pilot`. It reads only the at-most-16-KiB config, validates settings and resolves paths relative to that config, and emits at most 32 KiB JSON. `assets_checked` and `service_contacted` are false: a missing cache/model/runtime may be structurally configured, but real execution still checks them. No workspace is needed and no HTTP/model/runtime loading occurs. Existing files remain unchanged and failed preflight emits no success JSON. See [configuration ownership](CONFIGURATION.md) and [migration](MIGRATION-0.6.1.md).

`failure_policy: "error"` returns provider/reranker failures. Opt-in `"lexical_fallback"` retries lexical retrieval only for inference-stage source/reranker errors and reports its distinct recipe and `fallback_reason`. Invalid setup and elapsed/cancelled requests never become successful fallbacks. Profile access is serialized per loaded model state; lock waiting observes cancellation/deadlines. HTTP/native work is cooperative and cannot be forcibly interrupted at an arbitrary instruction. CLI query work has a two-second budget after profile loading; MCP applies its request/server budgets and retains worker admission until the worker actually returns.

## Validate changes

`./test.sh` includes the Rust format/source-binding tests, real CLI/stdio pilot workflow, independent Python export checks and a synthetic loopback model protocol/failure suite. Ordinary tests download no model/runtime and claim no model quality. Miri and actual model-backed benchmarks have separate recorded scopes in the 0.6.0 validation evidence.

## Native process option (0.6.2)

A native reranking profile can opt into the pilot executable's trusted worker role with `"isolated": true` inside `reranker`. Also provide `"model_snapshot_directory": "/owned/existing/private-parent"`; missing snapshot configuration is rejected before asset or worker work. Relative paths resolve beside the profile as before. Build with `--features pilot,local-reranking` for native scoring; offline preflight alone requires only `pilot`. Existing profiles default to in-process loading, and offline `profile-check` never loads models. See [process ownership and measured costs](LOCAL-MODEL-PROCESSES.md). No independently reviewed questions are created by this option.
