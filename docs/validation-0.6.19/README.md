# AIRust 0.6.19 validation record (in preparation)

0.6.19 follows 0.6.18. It starts from `RESTSCAN3` and `RESTSCAN4`, two read-only passes of the analysis agent over input boundaries of the library and its programs (lengths, counts and indexes that come from callers or files), reported on 2026-12-11. No public item is added, removed or changed so far.

## Robustness

`SourceFingerprint::from_reader` no longer panics on a reader that breaks the `Read` contract (`READLEN1`, `a2e4961`). It sliced its 64 KiB buffer by the count the reader returned; a reader that reports more bytes than the buffer holds caused an out-of-range slice. Such a count is now an I/O error of kind `InvalidData`, also when it stays within the buffer but exceeds the part that was offered. A new test fails on the code before the fix with `range end index 65537 out of range for slice of length 65536` and passes after it; regular readers at the exact source limit and one byte above keep their results. Standard readers such as files keep the contract, so this was reachable only through a caller's own adapter.

`SqliteStore::set_busy_timeout` rejects a timeout above `i32::MAX` milliseconds with a configuration error (`BUSYMAX1`, `a3c0299`). It passed every `Duration` on, and the SQLite binding (rusqlite 0.43) panics above that range. The new test accepts 0, 1 and the largest value and fails on the code before the fix with that panic.

The programs `airust`, `airust-mcp` and `merge_kb` read their arguments as native strings (`ARGSOS1`, `9a5b3bc`). They used `env::args()`, which panics on Unix when an argument is not valid UTF-8, before the program can report anything. File paths now work with such names; any other argument that is not UTF-8 takes the program's existing error path, and `airust-mcp` keeps its standard output empty. For 23 calls with valid UTF-8 (help, version, unknown option, missing value, minimal valid call) exit code, standard output and standard error are byte-identical to the code before; five Unix tests cover a non-UTF-8 path and a non-UTF-8 text argument, and going back to `env::args()` fails at least one of them per program ([hand-over](evidence-2026-12-11/argsos1/handover.de.md)). Not tested on Windows.

`McpServer::load_knowledge` bounds the entries it keeps while decoding (`MCPCOUNT1`, `4640bca`). It decoded the whole knowledge file into a vector before `max_entries` was checked. It now keeps at most one entry more than the limit and still decodes every further entry with its type, so the errors and their order stay: a file byte limit first, then any JSON or type error anywhere in the file including trailing characters, then the entry checks in file order. A test pins the error kind and message bytes of eight such files, and a deliberately wrong variant that stops at the limit fails it by hiding a late syntax error. Counted with a limit of 10,000 entries (A the base, A2 a separately compiled copy that counts the same, B the change): a file of 100,000 small entries peaks at 4,190,737 instead of 14,085,761 bytes and requests 8,842,241 instead of 27,192,321; files of 5,000, 10,000 and 10,001 entries count the same as before ([hand-over](evidence-2026-12-11/mcpcount1/handover.de.md)). The file itself is still read completely within its byte limit.

## Reported by the scan and not changed

- **`agent::text_utils::create_ngrams`** materializes every window as its own string, so its output grows with the product of text length and `n`. The inputs are the caller's; it is documented behaviour to bound them. Not scheduled.
- **Collection limits checked after the iterator is consumed** (`Fact::with_sources`, `ReasoningOptions`, `CurationPolicy::new`, `MemoryStore::with_single_valued`): an endless iterator supplied by the caller does not return. A limit on delivered elements would change the contract for duplicates. Not scheduled.
- **`RESTSCAN4`, limits that take effect after an allocation**, each bounded by an earlier byte limit and without a demonstrated failure: a storage batch serializes the next entry before the batch budget is checked; `SqliteStore::open` and the disk index copy stored identities and IDs before their length check (relevant for an inconsistent database file only); `MemoryStore::from_json_with_limits`, `FeedbackLedger::from_json` and evidence receipts check counts after decoding; `KnowledgeGraph::has_cycle` sizes its work arrays by the highest live node index; the PDF loader holds a page's text before its byte check; the model worker checks its document count after decoding a frame of at most 16 MiB. Recorded as candidates for the pattern of `MCPCOUNT1`; none is scheduled yet.
- **`airust` and `merge_kb`** read knowledge files through the explicitly unbounded `KnowledgeBase::load` and lines without a byte limit. Open.
- `RESTSCAN4` found nothing in snapshots, versioning, provenance, learned ranking, quality metrics and gates, and `pdf2kb`.
- Paths the scan checked without a finding: the MCP transport budget reader, cache import lengths, disk-index page limits and excerpt spans.

## Checks

The release gates run fresh on the release commit. On the branch so far: quick candidate run `20261210T231423Z-77bdeb1c` on `9f65158` (with `READLEN1`): format, Clippy, 279 default and 1,102 all-feature tests, contracts, test control and PDF backend, every check executed in this fresh checkout. Quick candidate run `20261210T233622Z-34d01bf4` on `2512a50` (with `MCPCOUNT1`): 279 default and 1,104 all-feature tests, format and Clippy, and the short concurrency suite and `fuzz-mcp/short` without a finding, selected by the change to `src/mcp.rs`; contracts, test control and PDF backend reused. Quick candidate run `20261210T235955Z-1b16595c` on `c594ae2` (with `BUSYMAX1` and `ARGSOS1`): 279 default and 1,110 all-feature tests, format and Clippy, and the short concurrency suite, selected by the change to `src/storage/sqlite.rs`; the rest reused.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **Independent review** stands at 0 of 50.
