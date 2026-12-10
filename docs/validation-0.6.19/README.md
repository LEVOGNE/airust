# AIRust 0.6.19 validation record (in preparation)

0.6.19 follows 0.6.18. It starts from `RESTSCAN3`, a read-only pass of the analysis agent over input boundaries of the library (lengths, counts and indexes that come from callers or files), reported on 2026-12-11 for `d982b52`. No public item is added, removed or changed so far.

## Robustness

`SourceFingerprint::from_reader` no longer panics on a reader that breaks the `Read` contract (`READLEN1`, `a2e4961`). It sliced its 64 KiB buffer by the count the reader returned; a reader that reports more bytes than the buffer holds caused an out-of-range slice. Such a count is now an I/O error of kind `InvalidData`, also when it stays within the buffer but exceeds the part that was offered. A new test fails on the code before the fix with `range end index 65537 out of range for slice of length 65536` and passes after it; regular readers at the exact source limit and one byte above keep their results. Standard readers such as files keep the contract, so this was reachable only through a caller's own adapter.

## Reported by the scan and not changed

- **`McpServer::load_knowledge`** decodes the whole knowledge file before it checks `max_entries`. The file byte limit (256 MiB by default) bounds this; an earlier stop would change which error a file with too many entries and a later syntax error reports. Open, needs a design.
- **`agent::text_utils::create_ngrams`** materializes every window as its own string, so its output grows with the product of text length and `n`. The inputs are the caller's; it is documented behaviour to bound them. Not scheduled.
- **Collection limits checked after the iterator is consumed** (`Fact::with_sources`, `ReasoningOptions`, `CurationPolicy::new`, `MemoryStore::with_single_valued`): an endless iterator supplied by the caller does not return. A limit on delivered elements would change the contract for duplicates. Not scheduled.
- Paths the scan checked without a finding: the MCP transport budget reader, cache import lengths, disk-index page limits and excerpt spans.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261210T231423Z-77bdeb1c` on `9f65158` (with `READLEN1`): format, Clippy, 279 default and 1,102 all-feature tests, contracts, test control and PDF backend, every check executed in this fresh checkout.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **Independent review** stands at 0 of 50.
