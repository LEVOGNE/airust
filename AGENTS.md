# AIRust engineering priorities

The user's standing priorities are memory safety and performance, together with stability, robustness and honesty. Treat these as release criteria throughout the project.

- Preserve `#![forbid(unsafe_code)]` in owned library code. Keep allocations, file/network input, output, concurrency and model work explicitly bounded; retain original data on validation/publication failure.
- Measure representative behavior before claiming an improvement. Compare compatible baseline/candidate builds, retain raw samples and every regression, and distinguish warm retrieval from complete request, startup and external-service costs.
- Prefer small coherent modules and existing validated APIs. Keep default features small and preserve documented ownership, scopes, revisions, error categories and compatibility boundaries.
- Run meaningful tests for changed behavior, feature/platform/compiler gates and scoped Miri controls where applicable. State interpreter/FFI exclusions and failures explicitly; a partial or unavailable run is not a pass.
- Preserve frozen datasets, source/model identities and historical evidence. Never present generated examples, replayed user questions or self-authored judgments as independent customer traffic or human review.
- Do not mark a quality or adoption gate complete without its actual inputs and observed result. No unmeasured speed, safety, accuracy, token-saving or production-capacity claims.

Select and record test runs with the resource-aware test control in [docs/TESTPLAN.md](docs/TESTPLAN.md) (`uv run --no-project scripts/testctl.py quick|nightly|full|status`); report reused, skipped and incomplete checks separately from executed ones.

Follow CONTRIBUTING.md for release, backend provenance and compatibility requirements. Original knowledge, user databases and retained evidence are not build artifacts.

## MCP Registry entry

AIRust is to be listed in the official MCP Registry as `io.github.LEVOGNE/airust`; `server.json` in the repository root describes the entry. On 2026-12-15 the registry had no such entry (direct lookup: not found); it is created by the first `mcp-publisher publish` after `cargo publish` of 0.6.12. Change this paragraph to the present tense only when a recorded lookup shows the entry.

- Every release raises the versions in `server.json` together with `Cargo.toml`. `scripts/check_support.py` fails when they differ.
- After `cargo publish`, always run `mcp-publisher publish` in the repository root so that the registry knows the new version, and check the entry at `https://registry.modelcontextprotocol.io/v0/servers?search=io.github.LEVOGNE/airust`. A registry version is immutable, like a crate version.
- The line `mcp-name: io.github.LEVOGNE/airust` in `README.md` stays visible and unchanged. The registry reads it from the README that crates.io renders for the published version, and crates.io removes HTML comments.

## Resume roadmap work

For roadmap/release continuation, read docs/SESSION-HANDOFF.md first, then ROADMAP.md and docs/WORK-PROGRAM-NEXT.json. Verify current Git/release receipts before repeating completed work. Keep the handoff and work-program statuses current after each coherent step; retain original test/measurement identities and external-input gates. The user's planning preference is approximately 70% quality/documentation/integration/real validation and 30% justified new capabilities. Do not blindly implement or publish every roadmap version, duplicate existing control mechanisms, or create nominal crates merely to match conceptual component names.
