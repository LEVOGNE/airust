# Contribute to AIRust

Use Rust 1.89 or newer for the core and provider-neutral embeddings/reranking. The optional local ONNX adapters and the complete all-feature check script need Rust 1.92 or newer. Python 3.11 or newer is needed for the model-download helper tests and the manifest-driven feature and support matrices, not for the library. Run the repository checks before submitting a change:

```bash
./test.sh
```

`test.sh` runs `python3 -B scripts/check_features.py` before the final package-boundary check: every declared feature is checked separately with all targets. Use `--report /tmp/features.json` to retain machine-readable results. This supplements the all-feature tests and targeted interaction tests; it does not enumerate every possible feature subset.

Keep the default build independent of PDF, HTTP, databases, and language models. Lexical retrieval features should use the shared index and tokenizer. Embedding providers receive original text and explicitly define their model's preprocessing recipe.

A relevance score is not a probability. Shared words do not prove a logical relationship. Name results accurately and describe their limitations.

For index changes, verify insertion, replacement, and removal. For text processing, cover Unicode and word boundaries. Preserve supported training formats and metadata.

Keep source identifiers, errors, interface text, and project documentation in English. Language samples used to test Unicode behavior may remain in their original script. Use concise Rustdoc for public contracts and comments for invariants, lock lifetimes, algorithmic choices and surprising constraints. Avoid comments that repeat obvious code. Preserved third-party source keeps its original notices and comments, with modifications marked for license and provenance compliance. Keep detailed public API contracts and design explanations in `docs/`, and demonstrate behavior with executable examples and meaningful tests.

Update the README, startup guide, API guide, migration notes, and changelog when public behavior changes. DenkMaps storage and rendering belong in DenkMaps. MCP tools and transport belong in the calling agent.

A published crate version is immutable. Prepare subsequent changes under a new version. Before publication, run the checks, create a clean release commit, and verify packaging:

```bash
cargo package --locked
cargo publish --locked --dry-run
```

Inspect the package contents. Local databases, credentials, logs, and backups must stay out of the crate. Measurement and validation data stay in the repository: below `docs/measurements/` and `docs/validation-<version>/` the crate carries the Markdown records only, plus the one data file a packaged test reads; the files those records link to are in the repository at the release tag. `scripts/check_package.py` enforces this and a budget of 24 MiB before compression. Put new samples, programs and receipts into those two places, not into other packaged directories. Publishing with `cargo publish` requires explicit release authorization. Check that the repository tag, packaged commit, registry checksum, and release asset identify the same source.

The MCP Registry entry follows every release: the versions in `server.json` equal the crate version (`scripts/check_support.py` enforces this and the visible `mcp-name:` line in the README), and `mcp-publisher publish` runs after `cargo publish`. The registry verifies the README that crates.io renders for exactly that crate version, so the crate must be published first.

## Release size and validation

The third version component is a patch (`0.4.24` to `0.4.25`); the second is a minor release (`0.5` to `0.6`). Cargo treats pre-1.0 minor lines as separate compatibility ranges. Publish a patch for a coherent validated fix, and a minor release for a justified milestone or compatibility boundary. Do not manufacture intermediate versions to increase the release count. Planned patch work may be integrated into the next minor release, with its scope documented.

Both patch and minor releases require the complete applicable native, feature, minimum-compiler, backend, package and independent-consumer gates. Record counts per invocation; default and all-feature totals overlap and must not be added as unique tests. Miri is a separately documented finite interpreter scope with explicit exclusions. Benchmarks require compatible source/features/models and retained raw samples, failures and regressions. A documentation-only release adjustment can reuse earlier measurements after verifying unchanged measured implementation and inputs; report that reuse instead of claiming a fresh campaign. A cancelled or unavailable platform job remains unavailable even when local checks pass. Attach exact release-source checks and publication receipts to the release without rewriting historical evidence.

For reranking changes, retain frozen judgments, compare actual first-stage prefixes without injecting relevant documents, record individual regressions and added cost, and test malformed outputs/recipe changes/scopes/fallbacks. Native inference remains an explicit asset-backed check; normal builds/tests must not download models or runtimes.


## Maintained optional PDF backend

The separately published backend lives under crates/airust-pdf-backend and has its own workspace. Keep its source at the exact maintained patch; `cargo fmt --all` also traverses local path dependencies and would reformat unchanged third-party code. Use `cargo fmt --package airust` for owned code, and `python3 scripts/check_pdf_backend.py` for backend provenance, licenses and its helper/test formatting. Run its owned regression suite separately as shown in [the validation guide](docs/validation-0.3.4/README.md). Its C ABI is explicitly opt-in; default Rust code must coexist with the original parser without duplicate symbols.

Audit both Cargo.lock and crates/airust-pdf-backend/Cargo.lock so the recorded upstream comparison dependency remains visible to advisory checks. Publish a changed backend only after its own exact-commit backend CI job and extracted tests; verify the registry archive immediately after publication, before the AIRust gates. Repeat the main release gates against the exact published backend version before publishing AIRust. Source files, checksums, tags and package archives have separate recorded identities. See [the parser guide](docs/PDF-PARSER.md).

For the document feature, preserve version-one hash framing and the independent Python-calculated fixtures. Test stale source/text/recipe/page identities, UTF-8 boundaries, bounded restoration and retained knowledge before changing its contract. See [documents](docs/DOCUMENTS.md).

For index refactoring, retain exact published-baseline signatures for BM25 and TF-IDF, including score bits, scopes, Unicode, retained clones, replacement/removal and JSON restoration. Run the paired controls described in [the index maintenance guide](docs/INDEX-INTERNALS.md). Keep slower measurements visible.
