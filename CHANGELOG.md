# Changelog

## 0.6.25 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.25/README.md).

- **Test control: deep budget with overhead, recorded evidence per area, a reasoned retry, measured estimates (scripts).** `nightly` now reserves an overhead allowance per started area in its budget: the largest overhead measured per area in the last completed `nightly` of the status folder, otherwise 30 s from the plan. Each executed area records the overhead before and after it, its build and test time and load, CPU and I/O pressure at start and end. A failed fuzz area names the kind of each artifact and, for a timeout, whether the topmost frame is a system call such as `fsync` or program code, with a replay command. `--retry-known-failure KEY --reason TEXT` runs one named known failure again for one run, keeps the red attempt and records the reason; it is not allowed for release receipts. The deep estimates follow the probe run with a fresh status folder (three full blocks of 85 minutes and a short one). The pilot Python workflow suites run in quick when the reference example or the suites change, after building the example in the same target, and `scripts/check_support.py` checks that every file and path they use is an input of their area; that check runs again whenever a Python file below `tests/` changes. In `full` and on the release commit the same commands run in `suite` (`test.sh`). Release gates: a deep block that fails with a timeout in a system call is repeated as a whole in a new status folder after three clean replays of its artifacts. No library code changes.
- **Test control: `nightly` fills its budget with the next kind (scripts).** `nightly` without `--focus` ran the due items of one kind only (Miri, fuzzing, concurrency or stress) and left the rest of its budget unused. It now continues with the kind of the next fitting item in the same ranking when nothing of the first kind fits, one area at a time, and the estimates of all started items stay within the budget. A deferred item now reads "did not fit the remaining budget" instead of "exceeds remaining budget", in `full` as well; search older run logs for the old text. `nightly --focus` and `full` keep their behaviour. No library code changes.
- **Memory: retention changes nothing when it fails (`memory`).** `MemoryStore::apply_retention` could return an error after it had already deleted some of the selected records; this needed a revision sequence close to its end and was never observed in use. It now checks the whole series before the first deletion, and a failed call leaves the store unchanged. Signatures, error categories and the snapshot format are unchanged.
- **Pilot dataset tool: plan schema 2 and a check of frozen datasets (scripts).** `scripts/pilot_dataset.py` freezes plans with schema 2 next to schema 1: quality, resource and measurement blocks with every field required and one `policy_sources` line per block. `--check-frozen` checks a frozen directory without changing it, optionally against a published manifest hash. Under schema 2 with `relevance_match: contained`, a reviewed range that crosses a passage is refused. A plan with `schema_version` 3 or higher is now refused with "unsupported plan schema version" instead of "new dataset version required".
- **Tests: stored formats from the published 0.6.11.** Files that `airust` 0.6.11 from crates.io wrote for ten stored formats (SQLite store, versioned index, memory snapshot, provenance store, evidence receipt, feedback ledger, training dataset and model registry, lexical cache, web database, MCP session) are kept in `tests/fixtures/compat-0.6.11/`. The tests read them; all but the SQLite store, the cache, the web database and the MCP session are written back byte for byte, the cache loads with the same search results as a freshly built index, the web database keeps its rows, and the recorded MCP requests get the same replies apart from the package version. No library code changes.
- **Pilot: a first reference-v2 evaluator (examples, scripts).** `reference_workspace pilot evaluate`, built with `--features pilot,quality`, scores one part of a frozen dataset that `--check-frozen` accepted against its published hash: nDCG@10 through `airust::quality::evaluate_ranking` and Hit@6 from the same lexical ranking, with judgments over every passage the reviewed ranges meet under the plan's `relevance_match`. It stops when the ranking at ten does not start with the real reply at six or when a supported range meets no passage. `scripts/pilot_dataset.py --evaluate` runs the check first and passes the report through unchanged. Timings and resources are not measured, and the report always keeps `quality_gate_passed: false`; G3 stays open. No library code changes.
- **Reference application: errors name the path and the cause (examples).** `reference_workspace` prints errors as `Error: <message>` instead of their debug form. Creating a workspace or pilot directory that exists reports `<path> already exists; choose a new path`, and loading a directory without `workspace.json` reports `<path> holds no workspace.json; it is not a complete workspace`. The exit code on an error stays 1. Only the example program changes; no library API changes.
- **Pilot: a missing folder is named (examples).** `pilot capture` and `pilot review` into a missing target folder and `pilot export` from a missing input folder report `<folder> does not exist; create it or choose another path` instead of `No such file or directory (os error 2)`. The same applies to a missing request, review or case file and a missing source folder of `pilot init` or `build`; an existing export destination reports `<path> already exists; choose a new path`, and other file errors read `cannot access <path>: <error>`. Nothing is written in these cases, and the exit code stays 1. Only the example program changes; no library API changes.
- **Web: the stored version badge follows an upgrade (`web`).** A dashboard database created by an earlier version kept that version in the translation `landing.badge.version`, so `GET /api/translations/en` reported the old version after an upgrade; the terminal itself always showed the running version. Opening the database now replaces that text with the running version when it reads exactly `v<digits>.<digits>.<digits>`; any other text stays, including a text set by hand. A text of the form `vX.Y.Z` written by hand is replaced as well, because it cannot be told from an earlier default. Schema and public API are unchanged.
- **Pilot dataset tool: passages are trimmed like in the reference workspace (scripts).** `paragraphs` in `scripts/reference_dataset.py` trimmed U+001C to U+001F as whitespace, the Rust reference workspace does not. A text with such a character at a paragraph edge got other passage bounds, a paragraph of only such characters was counted differently, and such an export failed validation. The script now trims exactly the Unicode `White_Space` set that Rust uses; the query and label checks of `scripts/pilot_dataset.py` use the same set.

## 0.6.24 — unreleased

Content frozen; details in the [validation record](docs/validation-0.6.24/README.md).

- **Web terminal bots: run errors are stored and served without raw details (`bots`).** The error text of a failed bot run in `bot_runs.error_msg` and in `GET /api/bots/:id/runs` could contain raw details such as a fetched URL with its query. Newly stored runs and the HTTP answer now carry a fixed text, a known context such as `Fetch error`, or `details omitted`; a failed HTTP status stays visible as its number. Rows stored by earlier versions are unchanged on disk and are served without their details. The raw text of new runs is no longer stored.
- **Web terminal bots: the crawler logs a failed page without its URL (`bots`).** In the links mode the line on standard error for a failed page held the page's URL and the raw error text. It now reads `Crawl error:` followed by a fixed context such as `Fetch error`; which page failed can no longer be read from it.

In the test control, tool versions and the fuzzing sysroot are probed in the workspace a check runs in, not in the directory of the controller.

## 0.6.23 — unreleased

Content frozen; details in the [validation record](docs/validation-0.6.23/README.md).

- **Web terminal bots: a failed end of a bot run is reported (`bots`).** When the write that ends a bot run failed, the run stayed `running` without any notice. One line now goes to standard error with the bot ID, the run ID, the intended status and the cause. `Database::finish_bot_run` returns an error when it affects no row, for example for an unknown run ID, where it returned `Ok` before; its signature is unchanged.
- **Web terminal bots: a source is processed by one processor run only (`bots`).** Two processor runs, also of two different bots, could process the same pending source and overwrite a mark set by hand in the meantime. The processor now claims a source before it processes it, and a run that does not get the claim skips it. Status values and stored formats are unchanged.
- **Web terminal bots: a stopped bot counts as running until its work has ended (`bots`).** A stopped processor went on writing while the API showed the bot as stopped and allowed a new start. After `POST /api/bots/:id/stop` the bot now stays `running` until the current source or fetch has ended, an immediate restart is refused for that time, and the run ends as `error` with the text `Stopped by request` instead of staying `running`. A panic in a bot's work ends its run with an error instead of blocking the bot. The processor finishes a source it has begun, so stopping can take as long as one source.

In the test control, run reports now say per fuzz area how many inputs ran after the corpus was loaded, and name a run that only replayed its corpus as such; the short PDF fuzz area runs for 180 s instead of 60 s, so that it searches after loading its corpus.

## 0.6.22 — unreleased

Content frozen; details in the [validation record](docs/validation-0.6.22/README.md).

- **Web terminal: `/settings` in the chat reports a failed write (`web`).** When the settings could not be stored, the chat still answered `Settings updated: …` and the page switched the theme, although the old setting held again after a reload. `POST /api/query` now answers HTTP 500 with the error text in that case, as `POST /api/settings` already does. A successful command is unchanged.
- **Web terminal: the page no longer sends an unused `X-CSRF-Token` header (`web`).** The server never set the cookie the header was read from and never checked the header. Protection against requests from foreign pages rests, as before, on the Host list, the Origin and `Sec-Fetch-Site` checks and the API token ([security](docs/SECURITY.md)).

In the test control a repeatedly unavailable check no longer keeps the nightly focus from over-age checks of another kind, and run reports name the controller, the plan and the target revision.

## 0.6.21 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.21/README.md). No product change: the server stop test handles a failed status query of its `stop` child, and the test control stores an interrupted run as failed instead of passed, no longer credits an earlier success from a damaged or contradictory status, and selects its short risk checks also when a quick run has no baseline.

## 0.6.20 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.20/README.md).

- **`airust` reads its server state file once (`cli`, `web`).** The 4 KiB limit of `server.json` was checked before a second, unbounded read; it now applies to the opened file. Messages and exit codes were byte-identical in 28 comparisons with instrumented programs; a successful server start, the cleanup after the server ends and real signals were not compared.
- **Web terminal: works again with a configured API token.** Since 0.6.5 the terminal page did not send `AIRUST_API_TOKEN`, so with a token, and therefore for every use beyond loopback, its own requests were refused with HTTP 401. It now asks for the token in a masked line, keeps it in page memory and sends it with its API requests. Without a token the only difference is one read-only status request at start, followed by the settings request of the next entry. An error text that repeats the token is shown with `[token]` in its place. Not yet checked in a real browser.
- **Web terminal: questions with emoji or many non-ASCII characters, error texts and the stored theme.** Since 0.6.5 a first question could fail because its chat title was cut inside an emoji; a question that fitted into the field but exceeded 4,096 bytes was refused and left an empty chat; plain-text errors of the server were replaced by a generic message; and `/settings light` reported success without changing the page. All four are corrected in the page; the server is unchanged. Not yet checked in a real browser.
- **Documentation corrected against the code.** `docs/MCP.md` no longer names `pdf2kb` output as input for `airust-mcp --knowledge`. Smaller statements in the README, quickstart and support page are made exact.

## 0.6.19 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.19/README.md).

- **`SourceFingerprint::from_reader` rejects a reader that reports more bytes than its buffer holds (`documents`).** Such a reader made the call panic; it now returns an I/O error. Readers that keep the `Read` contract, such as files, are unaffected.
- **The MCP server keeps at most one entry above the limit while reading a knowledge file (`mcp`).** A file with more entries than `max_entries` was kept in memory as a whole array before it was rejected; the further entries are still decoded and checked for their type, but dropped at once. For 100,000 entries and a limit of 10,000 the peak heap falls from 14.1 MB to 4.2 MB. Every error and its precedence are unchanged.
- **`SqliteStore::set_busy_timeout` rejects a timeout SQLite cannot represent (`sqlite-storage`).** A duration of more than `i32::MAX` whole milliseconds made the call panic inside the SQLite binding; it is now a configuration error.
- **`airust`, `airust-mcp` and `merge_kb` accept file names that are not valid UTF-8 (`cli`, `mcp`).** On Unix such an argument made the programs panic at start. Paths with these names now work, and other invalid arguments are reported as usage errors. Output for valid arguments is unchanged.
- **Evidence receipts and feedback ledgers keep at most one item above their limit while they are read (`evidence-freshness`, `feedback`).** An input with more items than the limit was kept in memory as a whole array before it was rejected; the further items are still decoded and checked for their type, but dropped at once. For 100,000 items the peak heap falls from 90.8 MB to 9.4 MB (evidence) and from 27.7 MB to 3.1 MB (feedback). Every error and its precedence are unchanged.

## 0.6.18 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.18/README.md).

- **Context assembly copies its filter once per query (`context-assembly`).** `ContextAssembler::query` cloned the search options of the chosen mode, including their own filter, and then replaced that filter with the effective scope. With 1,024 filter IDs the lexical and semantic modes peak at about 132,000 instead of 196,000 bytes. Bundles, errors, progress and cancellation are unchanged.
- **Context excerpts normalize each word once (`context-assembly`).** Choosing where a shortened item starts normalized every word of the text again for every query term. For 32 terms and a match at the end of 6,001 words: 6,001 instead of 192,001 normalization passes. The chosen excerpt is unchanged.
- **Fuzzy matching sizes its work rows by the shorter text.** `MatchAgent` with the fuzzy strategy allocated two rows of the candidate's length even when the query was shorter. Distances, limits and rankings are unchanged.
- **Web terminal: the Tatoeba import reads the upload in place.** It copied the whole upload for the UTF-8 check and collected every tab column of every row. For 200,000 skipped rows: no parser allocation instead of 200,001. Imported pairs, skipped counts, errors and the row limit are unchanged.
- **Web terminal: the console sends its history without an intermediate JSON value.** A new connection built a reference list and a complete JSON value before the text; for 500 entries the peak heap falls from 429,186 to 65,536 bytes. The frames are byte-identical.

## 0.6.17 — unreleased

In preparation; details in the [validation record](docs/validation-0.6.17/README.md).

- **Exact `MatchAgent` answers stop at the requested matches.** The exact matcher compared every training entry and sorted all matches although they already come in training order; it now stops after the requested number. For 1,024 entries with the match in the middle, 513 instead of 1,024 entries are compared. Answers, confidences, metadata and the fuzzy matcher are unchanged.
- **Lexical coverage copies its scope once (`retrieval`).** `LexicalCoverageSource` copied its base search options again after intersecting the filters. With a base filter of 1,024 IDs: 1,024 instead of 2,048 copied IDs. Hits, progress and errors are unchanged.
- **Training datasets hash and export without temporary JSON (`training-pipeline`).** The fingerprint is streamed into SHA-256, the export is bounded while it is written, and curation checks the 16 MiB limit without building the export. At the limit, the export peaks at 33.5 MB instead of 50.3 MB and the fingerprint at 64 bytes. Checksums, exported bytes, errors and the limit are unchanged.
- **Web terminal: settings are written together.** `PUT /api/settings` and the chat `/settings` command stored each key in its own commit, so a write error left an arbitrary part of the request saved. They now use one transaction: after an error no key has changed. The replies are unchanged.
- **Quality metrics compute the ideal ranking from grade counts (`quality`).** `evaluate_ranking` collected and sorted every positive judgment for the ideal DCG; grades are limited to 0–31, so 32 counters give the same sequence. With 1,024 judgments and cutoff 10: one allocation instead of nine. Every nDCG value is bit-identical.
- **MCP source binding looks up each snapshot once (`mcp`).** The source of a bound search or match hit looked up its document snapshot a second time with newly built keys; it now uses the snapshot the binding already validated. Two allocations fewer per bound source; responses and errors are unchanged.
- **Feedback curation borrows event IDs (`training-pipeline`).** Event IDs are copied only for accepted rows, once. With 1,024 votes on a rejected pair: 43 instead of 1,067 allocations. Datasets are byte-identical.
- **Hybrid search copies its filter once (`hybrid`).** With both arms active, `hybrid_search` copied the request context for each arm; the lexical arm now takes over the semantic arm's unchanged copy. With a filter of 1,024 IDs: 1,325 instead of 2,520 allocations. Results are byte-identical.
- **Web terminal: bot vectors are stored in a reproducible order.** Rebuilding the bot vectors inserted the terms of each document in a random order, so two rebuilds of the same data stored the rows under different IDs. They are now inserted in term order. Scores and searches are unchanged; a document with only one or two distinct terms needs 220 bytes more during the rebuild, one with many terms less.
- **The knowledge fuzz target also checks training-dataset imports (tests only).** A `dataset:` mode feeds `TrainingDataset::from_json` with arbitrary and mutated exports and checks that accepted imports round-trip exactly; a test pins the 16 MiB limit.
- **The test control no longer schedules Miri and fuzz runs for web-terminal changes (tests only).** No Miri group and no fuzz target enables the `web` feature, so `src/web/**` is no longer one of their inputs; a change limited to the web terminal leaves their earlier results valid. A controller test resolves the features these checks enable and fails if `web` becomes reachable. Every other check keeps the crate-level scope.

## 0.6.16 — unreleased

Less avoidable work in the web terminal, each change counted against the previous code with byte-identical results; no speed claims. Details in the [validation record](docs/validation-0.6.16/README.md).

- **Web terminal: PDF uploads move the converted examples instead of copying them.** The upload route copied every converted example three times (for the source-file field, for the database batch and when merging into the live knowledge); it now changes the field in place, stores the batch and moves the same examples into the knowledge base. For four examples: no deep copy instead of twelve, extra peak heap 2,912 instead of 32,972 bytes. Order, metadata, weights, training and the behaviour on a database error are unchanged.
- **Web terminal: chat context reaches only the context agents.** With `add_context`, every active agent received its own copy of question and answer, although only context agents keep them. With the four default agents: one question copy instead of five and no answer clone instead of five. Answers and every context history are unchanged.
- **Web terminal: approved bot data moves into the knowledge base without copies.** Adding approved rows copied each question and answer again; the rows are now consumed and their text moved into the training example, which is built only after the row has been claimed. An already claimed row needs no allocation; a long row peaks at 7,954 instead of 22,318 bytes. Stored examples, metadata and the result after a restart are unchanged.
- **Web terminal: processor-bot pair hashes are computed without a temporary string.** The stored hashes are byte-identical, also with colons in question or answer.
- **Web terminal: the bot vector rebuild computes inverse frequencies in place.** A second table with a copy of every term is gone; for 256 unique terms in 64 documents the peak heap falls from 77,644 to 57,660 bytes. Scores, ranking and the rollback on errors are unchanged.
- **Web terminal: deletes leave no partial records behind.** Deleting a chat, a category, a vector collection or a bot ran its steps in separate commits; an error in a later step could leave, for example, a chat without messages. Each delete is now one transaction, so an error keeps the previous state; error replies are unchanged.
- **Web terminal: a chat question and its answer are stored together.** They were two commits, so a failed write of the answer could leave a question without answer in the history while the reply still came back with HTTP 200. Both messages and the chat timestamp are now one transaction; the reply is unchanged.
- **Web terminal: the processor bot checks each input for binary content once.** Accepted text ran through the binary check twice. Pairs, row states and the threshold are unchanged.

## 0.6.15 — unreleased

Further removal of avoidable work, each change counted against the previous code with byte-identical results; no speed claims. Details in the [validation record](docs/validation-0.6.15/README.md).

- **Internal index updates no longer copy the entry they remove (`shared-index`).** Versioned deletes and restores, dataset snapshot preparation and batch inserts discarded the removed entry that `remove` copied for its return value while a clone of the index was alive. With `shared-index`, deleting a versioned entry while a clone is held needs 9 instead of 16 allocations (970 instead of 3,479 bytes), and a lexical snapshot batch with one replacement and one deletion 102 instead of 130 (19,380 instead of 36,536 bytes). Public `remove` and `upsert` still return the previous entry; revisions, journals, snapshot statistics and errors are unchanged.
- **Versioned writes with an unchanged text keep the existing analysis (`versioning`).** `VersionedIndex::upsert`, restores and `MemoryStore::remember` analysed the text again even when it equalled the current text. They now replace only the stored entry and keep terms, postings and cached norms; revisions and journals advance as before. With the same text, changed metadata and a held clone: 18 instead of 295 allocations, peak heap 3,398 instead of 28,454 bytes (DHAT).
- **Retrieval collects hits and excerpt details directly in the response (`retrieval`).** An intermediate vector of hit and detail pairs is gone. For ten prefix hits the peak heap falls from 9,784 to 8,328 bytes, and to 5,768 bytes when the output limit cuts the result. When the second hit fails its excerpt selection, the error path needs one allocation more, with the same requested bytes and peak. Responses, errors and progress are byte-identical.
- **Retrieval builds a hit only after its excerpt has passed the duplicate check (`retrieval`).** With distinct-evidence selection, a candidate whose excerpt repeats an accepted one no longer copies its ID, excerpt, ranking evidence and metadata first. For 16 identical excerpts: 122 instead of 287 allocations and 10,182 instead of 26,004 bytes requested; distinct excerpts cost the same as before. Responses, errors, selection counters, progress and the text budget are unchanged.
- **Lexical and text retrieval sources build their search options from the intersected scope (`retrieval`).** They copied the source's whole filter before replacing it with the intersection of source and request filters. With filters of 1,024 IDs the text source copies 1,024 instead of 3,072 IDs when only the source filter is set and none instead of 1,024 when the filters are disjoint; no case needs more allocations, bytes or peak heap. Responses, errors, progress and cancellation points are unchanged.
- **Metadata checks accept scalar values without a traversal stack (`retrieval`).** One allocation of 16 bytes fewer for every scalar metadata root; limits and MCP error categories are unchanged.
- **The lexical fuzzing campaign saves a cache durably only for a fixed share of inputs (tests only).** Before, 802 of 973 seeds saved a cache with `fsync`, partly because the end of the input selected the save; now 5 do. Every input in the regular corpus mode checks loading and one kind of damage chosen by a salt byte: the four save selectors use the generated index, all other inputs a reference cache written once per process.

## 0.6.14 — unreleased

Further removal of avoidable work found by a read-only scan of the modules no earlier scan had covered. Each change keeps results, errors and their order and is supported by a deterministic count; none claims a speed gain. Heap figures compare the base, a separately compiled copy of it and the change; `SQLITEPREP1` counts statement preparations on the base and the change with the same instrumented rusqlite. Details and limits are in the [validation record](docs/validation-0.6.14/README.md).

- **Storage, snapshot and disk-index validation count the bytes of entries they only check (`storage`, `snapshots`, `disk-index`).** These paths built and discarded the JSON text of every entry; they now count the encoded bytes with the same limit (256 entries, DHAT: memory snapshot 9,526 → 5,430 allocations, SQLite snapshot 10,047 → 5,951, disk-index export 7,179 → 5,131, integrity check 7,685 → 5,637; each peak 64 bytes lower). `read_snapshot` still counts every entry of a foreign backend itself. Errors, limits and data are unchanged.
- **`FeedbackLedger::evidence` stops scanning once all votes recorded for the key have been found (`feedback`).** An unknown key no longer scans the ledger. Results, order and `truncated` are unchanged.
- **`FeedbackLedger::to_json` serializes the events without copying them and enforces the JSON byte limit while writing (`feedback`).** For 1,000 events: 16 instead of 4,013 allocations, peak 262,144 instead of 512,144 bytes (DHAT). Output, order and errors are unchanged. For an empty ledger the export needs 4 instead of 1 allocation with a lower peak (128 → 64 bytes); an empty ledger whose limit is one byte too small fails with 8 instead of 1 allocation (peak 128 → 187 bytes).
- **`FeedbackReranker` normalizes and hashes the query once per batch instead of once per document (`feedback`).** For 128 documents: 1 instead of 128 normalizations and query hashes. Validation order, first error, cancellation before model evaluation and scores are unchanged.
- **Evidence receipts stream their fingerprint and borrow the envelope for export and capture (`evidence-freshness`).** They built and cloned full JSON buffers; for a receipt over 64 sourced facts the export now needs 13 instead of 661 allocations and peaks at 39,488 instead of 61,816 bytes (DHAT). An empty receipt's export needs one more allocation (+49 requested bytes, +50 bytes peak). Bytes, fingerprints, limits and errors are unchanged.
- **Removing or replacing an index entry borrows the removed document (`shared-index`).** With a live clone of the index the removal copied the whole indexed document, including its term table, only to return the entry; it now borrows it for the cleanup and copies only the returned entry. With a sister clone: 257 term keys fewer copied, peak heap 2,381 instead of 9,901 bytes when removing and 3,456 instead of 10,248 when replacing (DHAT). Postings, groups, scores and the returned entry are unchanged, in the original and in the clone.
- **`DiskIndex` stages a batch with borrowed IDs and texts (`disk-index`).** It copied the ID and text of every put and the ID of every delete before the transaction. For 256 long puts the peak heap falls from 12,633,795 to 8,428,115 bytes, three allocations fewer per put (DHAT, counted on the 0.6.14 stack). Exports, generation, limits and the order of all errors are unchanged.
- **The process reranker serializes worker requests from the borrowed query and documents (`reranking`).** It copied every text into the request before encoding it. For 128 short documents the sender needs 7 instead of 137 allocations; for 31 long documents 2,031,628 bytes of copies are saved. The frames are byte-identical, the worker still decodes owned strings, and the request ID advances only after all checks, as before.
- **`KnowledgeGraph::remove_node` removes the relation IDs of incident edges directly (`graph`).** It collected them in a temporary set first; self-loops are now skipped in the second pass. For 256 edges with 64 self-loops: no allocation instead of 33. Removed relations, neighbours and the remaining graph are unchanged.
- **`CodeSpan::validate_in` checks both ends in one forward scan over the lines (`provenance`).** It searched the text from the start once for each end. With both ends on line 512: 512 instead of 1,024 lines visited. Errors and their order (start before end) are unchanged.
- **Excerpt selection finds the bounds of the winning window without collecting its matches (`retrieval`).** For a full window: 717 instead of 725 allocations and 8,160 bytes less requested. Text, reason, span and highlights are unchanged.
- **Quality-gate evaluation runs summarize their cases through borrowed metrics (`quality-gates`).** For 1,000 cases: 352,522 instead of 448,522 bytes requested and one allocation fewer. Sums are added in the same order, so every summary value is bit-identical; errors and their priority are unchanged.
- **`SqliteStore::apply` prepares its insert and delete statements once per batch instead of once per change (`sqlite-storage`).** 256 puts: 5 statement preparations instead of 260; a mixed batch of 256: 6 instead of 260. Errors, rollback, revision and contents are unchanged; a single-change batch prepares as before.

## 0.6.13 — unreleased

Less avoidable work across the library, the web terminal and its bots, decided under the owner's decision authority of 2026-11-30. One public item is new (`PdfLoader::pdf_to_knowledge_base_with_preview`); no public item was removed or changed, no stored format changed, there is no new dependency, and default features are unchanged. None of these changes claims a speed gain: each is supported by deterministic counts against the previous code and a separately compiled copy of it, and by tests that compare the outputs with the previous code byte for byte. Details and limits are in the [validation record](docs/validation-0.6.13/README.md).

- **Web terminal: the processor bot no longer aborts on long non-ASCII answers.** It shortened answers longer than 500 bytes by slicing at byte 500, which panicked when a multi-byte character (an umlaut, CJK or emoji) spanned that byte, after the source row had already been approved; the bot run then ended as failed. It now cuts at the preceding character boundary. ASCII text and cuts that already fall on a character boundary give the same answers as before. Found by the analysis agent's second web-terminal scan; versions up to 0.6.12 have the fault.
- **Web terminal: knowledge files are loaded with a byte limit.** `POST /api/knowledge/load` read the named workspace file completely, without the size limit that every other input path of the web terminal has. It now uses `KnowledgeBase::load_bounded` with 64 MiB, the default limit for memory snapshots, and also rejects anything that is not a regular file; larger files are refused with 400 instead of being read. The save route `POST /api/knowledge/save` applies the same 64 MiB bound while writing, so the web terminal cannot replace a file it can load with one it would refuse (pretty-printed JSON is larger than compact JSON); a knowledge base whose saved file would exceed the bound is refused with 400 before the file is replaced, and the existing file stays unchanged. `KnowledgeBase::save` itself is unbounded as before. Found by the analysis agent's review of fuzzing gaps; the missing save bound by the review thread.
- **New: `PdfLoader::pdf_to_knowledge_base_with_preview` (`pdf`).** It opens a PDF once, hands the first pages of raw text to a callback and converts the same opened document, so preview and result always come from the same version of the file. `pdf2kb --verbose` uses it: it opened and read the file twice (once for the raw preview, once for the conversion), and if the file was replaced in between, preview and knowledge base could come from different versions; it now opens it once (for `sentences.pdf`: 914 instead of 1,828 bytes read). Like `pdf_to_knowledge_base`, it reports `InvalidPath` for a missing or non-file input before opening it, and the callback does not run. Limits and page-tree checks apply before parsing as before; output, preview and exit codes are unchanged for stable files. The parser is released before the training pairs are built, as before: counted with DHAT, the peak heap of a conversion is unchanged (4,961,373 bytes for a 16-page PDF), and the combined preview and conversion of a 3-page PDF peaks 18,402 bytes above the earlier two-step run, because the preview's page caches stay with the one opened document.
- **Semantic cache writes its vectors without a lookup per entry (`cache`).** `IndexCache::save_semantic` looked up each vector by the ID of the lexical entry; it now walks the vector table, which has the same order. The cache file, fingerprint and checksum are byte-identical.
- **Semantic batch inserts check duplicates without copying IDs (`embeddings`).** The duplicate check copied every ID of a batch into a temporary set; it now borrows them. Errors and their order are unchanged; 128 IDs: 128 copies fewer.
- **Learned-ranking features borrow their tokens (`learned-ranking`).** The lexical feature extractor copied every token of query and document into its own string and built every document bigram also for one-word queries, whose bigram feature is 0. It now borrows the tokens and builds bigrams only for queries of two or more tokens. All six features are bit-identical, and a trained model and its ranking are unchanged; for one query token and 256 document tokens: 257 token copies and 255 bigram checks fewer.
- **Grouped splits read their bucket from the digest bytes (`learned-ranking`).** `split_grouped` formatted each SHA-256 digest as hex and parsed 16 characters back; it now reads the first eight bytes directly, which gives the same number. Train and holdout indices are identical for every seed.
- **TF-IDF agents no longer keep a copy of every input.** `TfidfAgent` stored each training example in full next to its index, although only the answer, weight and metadata are read back; the input lives in the index. The web terminal trains two such agents, so for 64 examples each full training copies 57,976 input bytes less. Answers, confidence bits, metadata and the IDs of empty inputs are unchanged.
- **Text search with `Any` and no phrase skips a redundant token scan (`advanced-search`).** Every candidate of such a search already comes from the postings of one of its terms, yet the filter looked up its token list and searched it for that term again. The filter now accepts these candidates directly; `All` and phrase queries are unchanged. For 100 candidates with the term at the end of 256 tokens: 0 instead of 25,600 token visits; IDs, order, score bits, matched terms, progress and cancellation are identical.
- **Versioned snapshots are written without temporary vectors (`versioning`).** `VersionedIndex::to_json` collected every entry and every version head into vectors before serializing; they are now written as sequences in the same order. The bytes are identical, also inside memory snapshots. For 192 entries and 256 heads the extra peak heap falls from 73,216 to 65,536 bytes.
- **Inference computes each rule fingerprint once (`reasoning`).** `infer` serialized and hashed a rule for every proposal it accepted; it now computes the fingerprint at the first accepted proposal of a rule and reuses it within the call. For 100 facts and two rules: 2 instead of 200 fingerprints; results, hashes, proofs and stop reasons are identical.
- **Page passages locate their page once (`documents`).** `DocumentSnapshot::page_passage` searched for the page and then searched again for the page of the same span; it now builds the passage from the page it found. 11 instead of 22 comparisons per call for 1,024 pages; an unknown page returns the same error.
- **Exact ANN fallback counts its candidates while scoring (`ann`).** When `HnswIndex` falls back to exact search, it walked every entry a second time only to report `candidates_scored`; the count now comes from the scoring pass. Mode, count, IDs, score bits, progress and cancellation are unchanged. With a context over 100 vectors: 100 instead of 200 filter checks.
- **Context assembly keeps only the state it uses (`context-assembly`).** Without deduplication the assembler no longer looks up normalized texts or keeps a table of them, without a graph it keeps no list of seed IDs, and provenance sources are resolved only for references that enter the bundle. Bundles are identical, including a content duplicate that still receives its reference when the text budget is spent. 256 entries with a text budget of 10 bytes, no graph and no deduplication: 4 instead of 261 allocations.
- **Empty context requests return before building a scope (`context-assembly`).** A request with an empty budget, or a query of only whitespace, returned an empty bundle only after intersecting the ID and metadata filters; it now returns first and touches neither the input iterator nor the embedding provider. For 128 shared IDs: 151 allocations and 18,864 bytes fewer on these paths.
- **Web terminal: the knowledge list pages without copying every match.** The list route collected an index and reference for every matching example before taking one page; it now counts the matches and keeps only the requested page. The JSON answer is byte-identical, also for an empty filter, Unicode, `limit = 0` and offsets past the end. For 4,096 examples and pages of 5: peak heap 65,981 to 445 bytes without a filter.
- **Web terminal: ordinary questions skip the theme lookup.** Every question read the theme setting before checking for the `/settings ` prefix; the setting is now read only for settings commands. 8 instead of 9 SQL statements per question with a chat; answers, chat rows and settings unchanged.
- **MCP server start counts metadata without encoding it (`mcp`).** Checking the metadata size of each knowledge entry serialized it into a buffer only to measure it; the same bounded serializer now counts into a sink. Errors and their order at both limits are unchanged. For 512 entries with nested metadata: 12,063 instead of 14,623 allocations and 1.81 MB instead of 3.44 MB requested; the peak heap is unchanged.
- **Bot search loads its hits in a few queries.** `VectorDB::search` read each ranked source with a query of its own; it now reads them in groups of up to 256 and keeps the ranking. Results are identical, including a source that no longer exists (skipped after the limit, as before) and the first read error. For 520 ranked hits: 4 statements instead of 521.
- **Processor bot: one transaction per pair and bounded memory.** The processor loaded every pending raw text at once and wrote each new question-answer pair as two separate commits. It now reads pending rows in pages of 256, newest first as before, and processes only rows that existed when it started; each new pair is written in one transaction. If a write fails, the earlier pairs stay and nothing of the failed pair remains, where a raw row without its approved row could remain before. As before, the source row is marked approved when its processing starts, so the next run does not retry the failed pair from that source. A row whose status someone changes during the run is no longer processed from a stale copy. The scheduler never runs the same bot twice, but two processor bots can run at the same time over the same pending rows: a row that the other run has already approved is now skipped instead of being processed a second time. The stored pairs are the same, because a pair whose content hash exists is not stored again; the counts each run reports can differ. Counted: for 2,048 pending rows of 2 KB the peak heap until the first status change falls from 4,582,390 to 575,006 bytes; 64 new pairs take 64 commits instead of 128.
- **Knowledge files are written without building the whole file in memory.** `KnowledgeBase::save` and `pdf2kb` serialized the complete pretty-printed JSON into a buffer before writing it. They now write through a buffered writer into the temporary file of the existing atomic write path. The bytes, file permissions, the behaviour for an existing target and the error kinds are unchanged; a failed write or flush removes the temporary file and leaves the previous file byte for byte. Counted with DHAT for 2,048 examples (1,103,702 bytes): the heap above the level before the call falls from 2,097,457 to 8,441 bytes when replacing and from 2,097,368 to 8,352 bytes when creating; the temporary file receives 137 writes of the 8 KB buffer instead of one.
- **Loading an index cache checks each document once (`cache`).** Source IDs, document count and character lengths were checked by the decoder and again while preparing the documents. The second check is removed; the decoder's checks run first and are unchanged, so every error and its order stay the same, and a failed load leaves the caller's records in place. For 2,048 documents a load skips 29,610 character checks and a temporary set of 2,048 IDs.
- **Fuzzing covers more of the inputs it receives.** The lexical campaign has a mode for free text queries that compares every phrase span with a brute-force search over three known documents, for `Any` and `All`; the knowledge campaign loads every raw payload at exactly its byte length, where it must give the same examples as parsing and validating it directly, and one byte below, where it must fail; and a change to the PDF backend's source now triggers the short PDF check, reported as corpus replay unless the log records executions after initialization. The knowledge campaign saves durably only for a fixed share of its valid inputs, chosen by a fixed selector, instead of for every one, reducing how often the campaign waits for a durable save on a busy disk; invalid inputs still exercise the rejection, and fixed cases cover both paths. A sixth fuzzing target drives MCP sessions through `McpServer::serve` over an in-memory transport: tool calls with valid, unknown, mistyped and oversized arguments, raw lines, split writes and lines cut off before their end, checking that every answerable request gets exactly one reply with its own ID, that discarded lines get none and that the served knowledge stays unchanged. Tests only; the library is unchanged, and the fuzzing crate's lock file takes the 30 crates it adds at the versions and checksums of the main lock file.

## 0.6.12 — 2026-12-03: less work in the web terminal, leaner memory snapshots and a bounded PDF parser

Optimizations of what exists and one robustness fix found by fuzzing, decided under the owner's decision authority of 2026-11-30. No public item and no stored format changed, there is no new dependency, and default features are unchanged; the optional PDF backend moves to 0.3.6. Checks and measurements are in the [validation record](docs/validation-0.6.12/README.md).

- **PDF import: damaged content streams no longer cost quadratic time (`pdf`, backend 0.3.6).** When a string, array, dictionary, inline image or operand run in a page's content stream had no closing delimiter, the parser skipped one byte and scanned to the end of the stream again, so the work grew with the square of the stream length. Fuzzing found an 11 KB file that took about 160 ms per page call in a release build, and constructed pages of 64 KB took 0.73 s; the web terminal accepts PDF uploads of up to 8 MB, and compressed streams may expand much further. Each traversal now has an allowance of 16 times the stream length plus 65,536 failed-scan steps. Below it nothing changes: all 17 pages of the 14 reference PDFs in the repository give byte-identical text and errors. Beyond it the stream ends regularly with the text already read, so a damaged page can lose text after its first unclosed delimiter; the fuzzing input gives 50 instead of 57 bytes. The constructed 64 KB page takes about 3 ms.
- **Memory snapshots are written without copying every record (`memory`).** `MemoryStore::to_json` and `to_json_with_limit` built a second metadata table with an owned copy of every provenance pair and claim before serializing it. They now serialize the store's own records; the written bytes are identical, including float metadata, provenance, supersession and the limit errors. Counted with DHAT for 2,048 records in separately built programs: allocations per write fall from 8,414 to 29 without claims and from 36,063 to 30 with four claims, and the heap above the level before the call from 1.96 MB to 1.57 MB and from 3.83 MB to 2.62 MB; the previous code and a separately compiled copy of it count the same.
- **Loading a memory snapshot builds no temporary ID set (`memory`).** The check that records and metadata name the same IDs now compares the two sorted ID sequences directly. Errors and their order are unchanged; for 2,048 records a load makes 191 fewer allocations (103,552 bytes).
- **PDF text cleaning keeps unchanged text (`pdf`).** Cleaning a page copied it twice even when the space and line-break rules changed nothing. The copies are now made only when a rule matches; the cleaned text and the training examples are byte-identical. Two allocations and about 8.7 KB less per counted page of 4.4 KB; where the line-break rule matches, the peak heap of the call is 256 bytes higher.
- **Dependencies.** `pin-project-lite` moves from 0.2.17 to 0.2.19 in all three lock files, because every earlier version was yanked from crates.io on 2026-12-02. RustSec reports no known vulnerability in the three lock files; the unmaintained `chrono`, `paste`, `ttf-parser` and, in the PDF backend, `anymap2` remain listed as warnings.

- **Web terminal: vector search and insertion skip the stored dense vectors.** For every search and every new entry, the routes loaded `embedding_json` of every entry in the collection, a dense TF-IDF vector over the vocabulary at the time of insertion, and never used it: scoring and the stored vector depend only on the text. With 2,000 entries of 40 words these vectors take about 100 MB of the database against 0.5 MB of text. Both routes now read only ID, collection, text and metadata. Results, stored bytes, public functions and the list route are unchanged. Measured in one process against the previous code and a separately compiled copy of it (control within 1 % in the median): a search takes 0.78 times as long with 100 entries, 0.46 with 500 and 0.34 with 2,000 (62.4 ms to 21.5 ms), and allocates 1.1 MB instead of 1.8 MB, 5.4 MB instead of 17.0 MB and 19.9 MB instead of 120.6 MB. An insertion is dominated by its commit; a gain is shown for 2,000 entries only (0.82), and smaller collections are within the noise of the disk. Details and limits are in the [validation record](docs/validation-0.6.12/README.md).
- **Web terminal: the bot vector table is rebuilt in one transaction.** The rebuild cleared the table in one commit and then wrote every row in a commit of its own, so a failure left a partial table and every row paid a write to disk. It now computes the rows first and replaces the table in one transaction; on failure the previous rows stay. The stored rows are the same as before. On the development host's rotating disk a rebuild of 125 term rows took 16.2 s before and 0.14 s after, and one of 251 rows 33.2 s and 0.14 s.
- **Web terminal: retraining no longer copies the knowledge base.** After every change of the knowledge (adding, importing, deleting, loading, a PDF upload, approving bot data) the server copied every training example before it retrained the agents, while holding the write lock. The agents now train from the knowledge base directly. Counted with DHAT for 512 examples and four agents (development profile): the extra live heap at the peak of the call falls from 1,329,152 to 664,576 bytes, and a separately compiled copy of the previous code counts the same bytes as the previous code. Answers, confidence bits and metadata are identical over a route sequence with duplicate questions, a partial failure and a restart.
- **Web terminal: a new vector entry tokenizes each stored text once.** Computing the stored vector of a new entry tokenized every existing text twice and the new text three times, 2N+3 tokenizer runs for N entries; it now needs N+1. The stored bytes are identical, checked against the previous functions for empty texts, punctuation, repeated words, Unicode and a growing vocabulary. No time was measured for this change.
- **Crawler bot: one request per page.** In `links_follow` mode the crawler requested every page below the depth limit twice, once for its text and once for its links. Links now come from the same response as the stored text, so the crawler no longer follows links of a second response whose text it never stored. As before it considers the first 100 links on the same host, visits pages in the same order, and checks every requested URL against the public-network rules.

## 0.6.11 — 2026-12-02: exact floats in snapshots and corrections of the pool, the web terminal and the start guides

Corrections of what exists, decided under the owner's decision authority of 2026-11-30; no public item and no stored format changed. Checks, measurements, the soak run of the memory store and the long-query candidates that were measured but not adopted are in the [validation record](docs/validation-0.6.11/README.md).

- **Snapshots keep float values exactly (`serde_json/float_roundtrip`).** Without this serde_json feature, floats are parsed with a fast approximation that can be one unit in the last place off. With 0.6.10 from crates.io, metadata values such as `1.0 / 11.0`, `14.0.sqrt()` or `0.009099999999999999` came back changed from `Engine`, `VersionedIndex` and `MemoryStore` snapshots, and the reloaded snapshot was no longer byte-identical; in a probe 10.6 % of uniform values in [0, 1) changed. The project's tests could not see it, because a test-only dependency enables the feature and Cargo unifies features. AIRust now always enables it, and the dependency check fails without it. Formats and stored bytes are unchanged; loading returns the values that were written. Because Cargo unifies features, an application that depends on AIRust also parses floats exactly in its own serde_json calls. Measured against the previous commit with a control arm, loading snapshots with no, two or 32 floats per record changed by factors between 0.991 and 1.037, within the spread of the control arm ([validation record](docs/validation-0.6.11/README.md)).
- **Process pool: a locally rejected request keeps its worker.** A lease decided whether to retire its worker by the kind of error, and a whitespace-only document passed directly to `score` returns an output error, so the pool retired a healthy worker for input it had never sent; the next caller then paid a new worker start (2.1 s in the median on the development host, measured for 0.6.10) and a new model snapshot. A lease now retires its worker only when the request reached the worker and failed, which stops the worker's transport. Error kinds and messages are unchanged. Not reachable through `rerank`, which rejects empty candidates before scoring.
- **Web terminal: the database browser lists every user table.** The table listing excluded names `LIKE 'sqlite_%'`, where `_` matches any character, so tables such as `sqlite1` or `sqlitex` were hidden. It now excludes only SQLite's internal tables, whose names start with `sqlite_`.
- **Web terminal: unknown paths answer only GET and HEAD with the interface.** A POST, PUT or DELETE to a path without a route received the interface page with status 200, which hid wrong API paths from clients. Such requests now receive 405. Known routes, static files and the 404 for unknown `/api/` paths are unchanged.
- **Linux figures in the README.** The stripped web binary is about 16 MB on Linux x86_64 and the server uses about 14 MB when idle, measured on this release's source under a rule frozen before the first value; the macOS arm64 figures stay.
- **Start guides.** README, STARTUP and the quickstart now say which commands run in a clone of the repository, where the dependency entry goes, that each program replaces `src/main.rs`, how a snapshot and a passage are saved and loaded, and that the MCP server needs a saved knowledge file. An executable check of every code block against the published 0.6.10 crate found these four gaps; the corrected guides passed it with Rust 1.89 and 1.100.

## 0.6.10 — 2026-12-01: faster conflict search, bounded snapshot writes and replacement of exited pool workers

Optimizations and hardening of what exists, decided under the owner's decision authority of 2026-11-30. Checks and measurements are in the [validation record](docs/validation-0.6.10/README.md).

- **Process pool: an idle worker that exited is replaced.** `ProcessPool` handed an idle worker to the next caller without checking it, so a worker killed or crashed while it waited failed that caller's first request. The pool now asks the operating system, without blocking, whether the worker's process has exited before it hands it out; an exited worker is reaped, its private snapshot removed and its slot freed, and the caller gets the next healthy worker or a new one within the limit. A worker that is still exiting counts as alive (about 120 ms after `SIGKILL` for the real model worker); a lease taken then fails once and retires it, as before.

- **Faster conflict search in `remember` (`memory`); the cost criterion M5.2 is now met on the Linux host.** The claim index keeps each record's claims next to its ID, so the conflict search no longer looks up the metadata of every earlier record on the same subject or predicate, and one ID allocation is shared across a record's index entries. Conflicts, their order and the snapshot bytes are unchanged, and no public item changed. Measured against the previous commit with a control arm under a rule frozen before the run, on the development host: `remember` with four claims p95 20.86 µs → 16.52 µs (×0.79, faster in each of five rounds), so M5.2 (at most 20 µs) is met; with `SupersedeOlder` ×0.88, the retention pass ×0.81. Costs: the freshness pass of that workload ×1.06 at p50 and ×1.05 at p95, and about 289 bytes more memory per record when no two records share a claimed subject or predicate (×1.04). Replacing records and loading snapshots were not timed.
- **Snapshot writes bounded by the load limit (`versioning`, `memory`).** `VersionedIndex::to_json_with_limit(max_bytes)` and `airust::memory::MemoryStore::to_json_with_limit(max_bytes)` write a snapshot of at most `max_bytes` bytes or fail without output: `VersionError::OutputLimit` for the versioned index, `MemoryError::Limit("snapshot bytes")` for the memory store, also when the embedded versioned snapshot is already too large. A store therefore fails when it saves instead of when it restarts. `VersionedIndex::DEFAULT_SNAPSHOT_BYTES` (16 MiB) and `MemoryStore::DEFAULT_SNAPSHOT_BYTES` (64 MiB) name the limits that `from_json` already applied; their values are unchanged. `to_json`, snapshot format 1, `MemoryLimits` and the `MemoryError` variants are unchanged; `VersionError` gains `OutputLimit` (the enum is non-exhaustive).
- **Safe purge horizon (`versioning`).** `VersionedIndex::safe_purge_horizon()` returns the highest revision through which `purge_deleted` removes no history that the journal still shows, or `None` when nothing lies before the journal. A memory store uses `versioned().safe_purge_horizon()` with `purge_forgotten`. `purge_deleted` and `purge_forgotten` are unchanged.

- **Process worker: no signal to a child the system cannot report.** When `try_wait` fails, typically because the host application collected the child (for example with `SIGCHLD` ignored), dropping or aborting a worker sent `SIGKILL` to its process ID, which may already belong to another process. Both paths now signal only a child reported as running. A short window between the check and the signal remains.
- **Reference pilot: an isolated reranker recovers from a dead worker.** With `"isolated": true` the pilot kept one worker for its lifetime, and after that worker died every query failed until restart. It now leases from a pool of one, so the next request starts a replacement (2.2 s on the development host in a release build) and later requests run normally.

## 0.6.9 — 2026-11-30: bounded tracked IDs, persistent web knowledge and a smaller crate

Decisions the project owner delegated to the lead developer on 2026-11-30. No stored format changed, the new controls are opt-in, and no existing call behaves differently unless it uses them. Checks and measurements are in the [validation record](docs/validation-0.6.9/README.md).

- **Bound on tracked IDs (`versioning`, `memory`).** A versioned index keeps a head for every ID it has seen, deleted ones included, so a store that keeps receiving new IDs grew without bound in tracked IDs and snapshot size even when retention held the number of records constant.
  - `VersionedIndex::purge_deleted(through)` and `MemoryStore::purge_forgotten(through)` remove the heads and retained history of IDs deleted up to a revision. A purged ID can be created again with `ExpectedRevision::Absent`; a stale `Exact` revision still conflicts. The head of the latest change is always kept, so a snapshot stays readable by earlier releases.
  - `with_tracked_id_limit(n)` on both types rejects a new ID beyond `n` tracked IDs with `VersionError::TrackedIdLimit` (in the memory store `MemoryError::Limit("tracked IDs")`) and changes nothing. The limit is not stored in a snapshot.
  - Neither runs by itself; retention and `forget` keep their deletion heads as before ([versioning](docs/VERSIONING.md#bounding-tracked-ids), [memory](docs/MEMORY.md#retention)).
  - **Measured.** 200,000 IDs written in rounds of 1,000 and held at 1,000 records: without purge 200,000 tracked IDs and a snapshot of 33.2 MB, with a purge after each retention pass 1,001 tracked IDs and 0.33 MB. The existing write paths did not become slower: against the baseline all ten deciding figures were between 0.968 and 1.002, with a control arm between 0.973 and 1.013.
- **Web terminal: approved bot data after a failed mark.** The route that adds approved bot data to the knowledge base added an item before marking it. When the mark failed, the item stayed unmarked in the knowledge base, the agents were not retrained, and the next call added it again. Items are now marked first and the agents are retrained on what was accepted before the error is returned.
- **Web terminal: knowledge that survives a restart.** `POST /api/knowledge` and the route that adds approved bot data changed only the knowledge base in memory; a restart or the next deletion of training data rebuilt it from the database and dropped those entries, while the bot rows stayed marked as added.
  - Both routes now store the example in `training_data` first, like `POST /api/training/data`. Approved bot data is stored and marked in one transaction per row, with its origin (`approved_data_id`, `source_url`) as metadata. The entries appear in the training-data list and can be deleted there.
  - The rebuild reads training data in insertion order, so for a duplicate question the older entry answers before and after a restart. Deleting training data and reading the remaining rows is one transaction.
  - **Once, on the first start of this version,** approved bot rows that an earlier version marked as added are reset, so that the next call stores them. The setting `internal.bot_marks_repaired` records this and appears in `GET /api/settings`.
  - **Changed behaviour:** `POST /api/knowledge` now writes to disk and can fail with a database error, without changing anything; answers from bot data carry the origin metadata.
  - **Still session-only:** deleting a knowledge entry by index and loading a knowledge file change the knowledge base in memory only; a stored entry deleted that way returns with the next rebuild. Saving exports only.
- **Smaller crate.** Measurement and validation data are no longer packaged: below `docs/measurements/` and `docs/validation-<version>/` the crate carries the Markdown records only, plus one data file a packaged test reads. The repository keeps every file. The package check enforces this and a budget of 24 MiB before compression; the crate shrinks from about 8.0 MB to about 5.1 MB compressed.
- **Documented limit: snapshot size.** `to_json` checks no size, but `from_json` of a memory store accepts at most 64 MiB, which records of about 50 characters with four claims exceed at about 101,000 records, a tenth of the default record limit; the versioned snapshot alone exceeds its 16 MiB at about 81,000. Nothing is lost, and `from_json_with_limit` loads such snapshots. The [memory guide](docs/MEMORY.md#persistence-and-bounds) now gives these figures and recommends a sized limit and `purge_forgotten` after retention. Behaviour is unchanged.
- **Test control.** The Miri group `core` is split into `core` and `core-heavy` so that neither part nears its limit of 1,800 s; no test changed.

Measured on 2026-11-29 and 2026-11-30 and not included, recorded with their numbers in [measurements/optimization-2026-11-30](docs/measurements/optimization-2026-11-30/README.md): loading disk-index texts after ranking (faster for many hits, up to 1.55 times slower for searches whose context rejects every hit), the document term table as a sorted slice (less memory, slower short queries), and incremental training of the web agents (the cost limit for the first chat request was missed; it gets one last series on top of the persistent web knowledge).

## 0.6.8 — 2026-11-29: faster normalization of non-ASCII text

One change that keeps every normalized text and every index signature. It was measured as a single commit against 0.6.7 under a rule frozen before the measurement; rule, program, all samples and limits are in the [validation record](docs/validation-0.6.8/README.md). The corpora are synthetic.

- **`text::normalize` for text with non-ASCII characters.** Before, one non-ASCII character sent the whole text through NFKC, lowercase and NFKC again. Now the text is split before ASCII spaces; a piece of at most a sixteenth of the text is only lowercased when the UAX #15 quick check proves that both NFKC passes leave it unchanged, and pure ASCII pieces take the byte path. From the first piece that fails the check, or that has no ASCII space within a sixteenth of the text, the rest takes the previous path. Pure ASCII text, texts shorter than 16 bytes and texts without ASCII spaces keep the previous path. Tokenization, indexing and search use this function.
  - **Measured** on twelve generated corpora of 20,000 records, seven alternating process pairs: on German text with umlauts the median of a normalization pass fell from 479.9 ms to 127.3 ms (−73.5 %) and of an index build from 958.5 ms to 621.5 ms (−35.2 %); three further corpora gained 63 % to 71 % and 33 % to 37 %, each in seven of seven pairs.
  - **Slower cases, within the frozen limit** of 10 % on the p95: text whose first piece is exactly a sixteenth and fails the check at its end was up to 6.5 % slower in the median (normalization) and 6.9 % (index build); six-word records were 5.3 % slower in the index build.
  - **Control.** Pure ASCII text takes unchanged code and still differed by −6.4 % in the median; effects of that size can come from code layout alone.
  - Two earlier candidates for this change failed their cost rules and were not released (see 0.6.7).

Repeated on a quiet host, recorded with this release: the 0.6.4 cost criterion M5.2 (`remember` with four claims at most 20 µs p95) is met by 0.6.5 (19.82 µs) and not by 0.6.6 (20.75 µs). Under load on the same day both had missed it (20.85 µs and 20.57 µs). The memory code is unchanged since 0.6.6.

## 0.6.7 — 2026-11-29: measured optimizations of relation search, fuzzy matching, semantic search and web vector search

Changes that keep every result and score bit. Each was measured as a single commit against its predecessor under a rule frozen before the measurement; rules, programs, all samples and limits are in the [validation record](docs/validation-0.6.7/README.md). The workloads are synthetic.

- **`relate` and fuzzy matching.** `relate` builds explanations only for the returned targets: it counts shared terms by merging the two sorted term tables instead of building a term set, owned shared terms and owned IDs for every candidate. Fuzzy matching applies its length filter before it computes the token score. Scores keep their bits; checkpoints and progress notifications keep their number and order.
  - **Measured** on 20,000 generated records, seven alternating process pairs: the median of a `relate` call fell from 45.32 ms to 27.40 ms (−39.5 %), of a fuzzy match from 34.99 ms to 23.68 ms (−32.3 %); both were faster in seven of seven pairs.
  - **Control.** The algorithmically unchanged token-overlap path differed by −9.9 % in the median and +0.9 % in the p95. It is not reported as a gain; effects of that size can come from code layout alone.
- **Web vector search.** `similarity_search` of the optional web interface scores over sparse term weights instead of one dense vector of the whole vocabulary per entry, and copies text and metadata only for the returned hits. Public functions and the stored format are unchanged.
  - **Measured** on eight generated in-memory collections of 16 to 4,096 entries: the median search time fell by 66.7 % to 98.0 %, in every case in seven of seven pairs. The smallest gain was 16 short entries with a fixed vocabulary (0.216 ms to 0.072 ms); 256 entries of 400 terms fell from 104.1 ms to 32.33 ms; 4,096 entries with a growing vocabulary fell from 956.2 ms to 19.00 ms.
  - **Not changed:** the search still loads and tokenizes the whole collection on every query, and insertion still stores a dense vector.

- **Exact semantic search.** `SemanticIndex` computes the norm of a stored vector on its first use and keeps it, and computes the query norm once per search, instead of recomputing and re-validating both norms for every stored vector on every query. This applies to exact search, hybrid search through it and the HNSW exact re-scoring. A cache load takes over the norm it already computes for validation. `cosine_similarity`, `Embedding::cosine` and the cache format are unchanged.
  - **Measured** on generated vectors (20,000 × 384, 20,000 × 768, 2,000 × 384): the median of a search after the first use fell by 50.0 %, 56.2 % and 59.5 %, in seven of seven pairs. Insertion and cache load stayed within the frozen limit (p95 ratio 0.98 to 1.01); the first search on a new index was not slower (p95 ratio 0.73 to 0.77).
  - **Memory.** On 64-bit targets a stored vector takes 24 bytes beside its buffer instead of 8.
  - **Negative result, recorded.** A first candidate computed the norm on insertion. It gave the same search gain but raised the insertion p95 by up to a factor of 1.235 against the frozen limit of 1.10 and was rejected.

Not included, recorded as a negative result: normalizing clean chunks between ASCII spaces without the two NFKC passes made `normalize` 59 % to 66 % faster on German text, but 53 % slower on pure ASCII text and 12 % to 17 % slower where the check fails early, against a frozen limit of 10 % on the p95. The change was not accepted.

## 0.6.6 — 2026-11-29: supersession-marker lifetime and web database initialization

Two fixes, each with tests that failed before. Evidence and measurements are in the [validation record](docs/validation-0.6.6/README.md).

- **Memory supersession markers.** A `superseded_by` marker is evaluated again when its superseding record is forgotten, removed by retention or stored again. It stays while that record still conflicts. Otherwise it moves, under `SupersedeOlder`, to the most recently written record that was written later and conflicts, or it is cleared; under `Report` and `Reject` it is only cleared. Before, the marker stayed, named a missing record, and the marked record raised no new conflicts. The new `MemoryStore::superseded_records(id)` lists the records marked by an ID. Format 1 is unchanged, and import restores markers as written: a snapshot of 0.6.4 or 0.6.5 keeps a marker of a missing record until the marked record is stored again ([guide](docs/MEMORY.md#lifetime-of-a-supersession-marker)).
  - **Behaviour change.** An application that relied on a marker surviving the removal of its superseding record now sees it cleared or moved.
  - **Tests.** The test that pinned the earlier behaviour is replaced by six tests of the new one. The fuzz campaign checks every marker against an independent model after each operation.
  - **Cost.** Against 0.6.5 on the same host the pooled p95 of `remember` changed by a factor of 1.02 without claims and 0.99 with four claims; the control without memory code differs by 1.01.
- **Web database initialization.** `Database::open` creates tables and lookup indexes and stores the default settings and translations in one immediate transaction instead of 188 separate write transactions. A start that fails halfway leaves the database unchanged. Before, it left a partly initialized database, which later starts no longer treated as new and which therefore never received its lookup indexes. Opening an initialized database writes nothing, as before.
  - **Measured** on a rotational disk of a shared Linux host, five alternating samples per version: the first start with a new database answered after 34.8 to 51.1 s (median 41.5 s) with 0.6.5 and after 0.19 to 0.38 s (median 0.31 s) with this version. `fsync` calls of the first start fell from 753 to 5. The second start is unchanged (median 0.104 s and 0.099 s). The logical content of the created database is identical.
  - A faster disk makes the difference smaller; that was not measured.

Known limit, recorded with this release: on the Linux host the 0.6.4 cost criterion M5.2 (`remember` with four claims at most 20 µs p95) is not met by 0.6.5 or by this version (20.85 µs and 20.57 µs under foreign load). It was set and passed on macOS arm64 with 7.67 µs. A repetition on a quiet host is open.

## 0.6.5 — 2026-11-29: DOS-style web terminal and review fixes

Replace the web dashboard with a single-column, DOS-style terminal:
- the `AIRust>` prompt with the commands `HELP`/`?`, `CLS`/`CLEAR`, `VER`, `STATUS`, `KB [filter]`, `NEW` and `ASK <text>`
- DOS-style errors for unknown commands or unexpected parameters
- direct questions in plain text
- a CRT overlay and the bundled VT323 pixel font (SIL OFL 1.1, `src/web/static/VT323-OFL.txt`)
- the new logo as favicon, app icon and boot logo

The interface has no inline script, inline handlers or inline styles, so the web server now enforces its `Content-Security-Policy` instead of sending it as report-only. Interface files are served from a fixed embedded list, and every other dotted path returns 404. The JSON API is unchanged.

Robustness fixes from a source review on 2026-11-28. Each has a regression test that failed before the fix.

- **MCP pending limit.** A cancelled request whose reply is not yet written keeps counting against `max_pending_requests`. Before, a client that stopped reading could cancel every request and keep an unbounded number of unsent replies queued, up to the session request limit, without reaching the pending limit.
- **`ProcessPool` leases.** A lease stays failed after a transport failure. Before, a later locally rejected request (empty query or budget) cleared the failure and the stopped worker went back into the pool for the next caller.
- **Atomic file publication.** The destination directory is opened before the rename or link. A directory that cannot be opened for the durability sync now fails while the original file is intact; before, the error arrived after the file had been replaced. A sync error after the replacement is still reported: the new content is then visible and its durability is unknown.
- **Private worker directories.** The model snapshot directory and the supervised PDF worker directory are created with mode `0700` on Unix instead of `0777` minus the umask. The `tempfile` requirement is now 3.9; the lock file is unchanged.
- **SQLite schema guard.** `DiskIndex` and `SqliteStore` no longer skip schema objects whose names only start with `sqlite` (an unescaped `_` wildcard). Such foreign databases are rejected and left unchanged.
- **Memory snapshots under declared limits.** The new `MemoryStore::from_json_with_limits(input, max_bytes, limits)` validates a snapshot against caller-declared `MemoryLimits` and keeps them on the restored store. Before, a store configured with raised limits wrote snapshots that no function could restore. `from_json` and `from_json_with_limit` keep the default limits; format 1 is unchanged.

Documented limit, no behaviour change: a memory `superseded_by` marker stays when its superseding record is forgotten, removed by retention or rewritten, and the marked record then raises no new conflicts ([guide](docs/MEMORY.md)). A test pins the current behaviour until the semantics are decided.

Test control after the move from the macOS arm64 host to a Linux x86_64 host:

- `docs/testplan.json` no longer pins `aarch64-apple-darwin`; the controller detects the host and records it in every fingerprint. With the pin, every fuzz build on another host targeted the wrong platform.
- `fuzz/Cargo.lock` still recorded `airust 0.6.4`, so every `--locked` fuzz build of 0.6.5 failed. The lock is updated and `scripts/check_support.py` now rejects a fuzz lock that does not match the package version.
- The worker-process test fixture wrote its executable from the multi-threaded test process and ran it at once. On Linux this failed sporadically with `Text file busy` (5 of 30 and 6 of 100 repeated runs); a separate process now writes the file (0 of 200).
- [TESTPLAN.md](docs/TESTPLAN.md) lists the host prerequisites, including the OpenSSL development files that the `web`, `bots` and `pilot` features need on Linux.

Documentation and metadata. No API or behaviour changes apart from two description strings:

- AIRust is described as a Rust-native knowledge and memory engine in the README opening, the crate description and keywords, `library_description()` and the CLI banner. The README, the roadmap and the architecture guide state which knowledge and memory functions are implemented and that automatic "intelligent memory" functions are not.
- The new [quickstart](docs/QUICKSTART.md) covers install, record, search, source passage and an optional MCP connection. Its Rust examples run as doctests in the all-feature test run.
- The README and cookbook feature tables list `versioning` and `memory`; the startup guide has a memory section and the architecture guide describes the memory lifecycle.
- The roadmap records 0.6.5 as the web terminal and moves the conditional observability, resource and security targets by one patch number.
- Independent validation reports can be submitted through a new issue form, described in [INDEPENDENT-VALIDATION.md](docs/INDEPENDENT-VALIDATION.md).

## 0.6.4 — 2026-11-28: memory lifecycle

Add the optional `memory` feature ([guide](docs/MEMORY.md)): `MemoryStore` over `VersionedIndex` with per-record provenance, caller-declared claims, conflict policies `Report` (default), `Reject` and `SupersedeOlder` for explicit opposites and declared single-valued predicates, caller-invoked retention with report and dry run, source freshness per record and in search results, and bounded format-1 JSON. No new dependency; default features unchanged. Criteria were frozen before testing ([scope](docs/validation-0.6.4/SCOPE.md), [results](docs/validation-0.6.4/RESULTS.md)): M1–M4 and M6 passed; M5.2 failed in three runs under the original ratio (3.94, 2.81, 2.75) and passed in a fourth run under a user-approved absolute budget (7.67 µs ≤ 20 µs per record with four claims). A copy-reducing optimization cut that cost by about 30 %.

Add the AIRust logo to the README, crates.io page and docs.rs (logo and favicon); image files live in `assets/` outside the published package.

## 0.6.3 — 2026-11-28: operational robustness of the process worker

0.6.3 operational robustness (criteria in [docs/validation-0.6.3/CRITERIA.md](docs/validation-0.6.3/CRITERIA.md)): optional `ProcessPool` with an explicit worker limit, bounded wait queue and the new `RerankError::Busy`; `native_worker_soak` and `native_pool_throughput` examples with fault injection and `scripts/analyze_worker_soak.py`; a Linux CI job that verifies pinned model and runtime artifacts and runs a shortened soak. Results: the three-hour fault-injection soak passed every criterion in a third run on a host without foreign load (4529 cycles, 1359 faults, 0 leftovers, p95 drift 0.9995); two earlier runs under foreign load failed the drift criterion (1.32, 1.50) and remain recorded; the Linux job passed. See [results](docs/validation-0.6.3/RESULTS.md).

Security and robustness decisions from the 0.6.2 source review:

- `AIRUST_ENABLE_ADMIN=1` now requires `AIRUST_API_TOKEN`. Without a token the server refuses to start; previously any local process could use file administration and SQL.
- The model worker starts with a reduced environment: only `PATH`, temporary-directory, locale and Windows system variables are passed, so secrets such as `AIRUST_API_TOKEN` are not inherited.
- `ProcessOptions::with_runtime_identity(bytes, sha256)` optionally pins the ONNX Runtime library. The library is verified while it is copied into the private snapshot directory, and the worker loads that copy.
- The web API rejects oversized values with HTTP 413 before storage: settings, chat titles, category and collection names and descriptions, vector content and metadata, and Tatoeba rows.
- Newly created web databases get lookup indexes on `messages(chat_id)`, `training_data(category_id)` and `vector_entries(collection_id)`. Existing database files are not changed by this step.
- One shared byte-bounded label check and one SHA-256 hex check replace the duplicated copies in eight modules. Behavior is unchanged; `versioning` keeps its documented character count.
- The web server sends a `Content-Security-Policy-Report-Only` header with a same-origin policy as the first CSP step. Enforcement needs a frontend rewrite, because the existing interface uses an inline script and inline handlers.

Test control: `status` reports never-run trigger-only checks (risk-triggered `short` configurations) as waiting for a matching risk trigger in `quick` instead of `now`, which no profile would have run. A regression test covers it. No library or binary change.

## 0.6.2 — 2026-11-27: explicit native model process ownership

Add opt-in `ProcessReranker` using the existing local reranking feature, pinned scorer and verified file snapshots. Bound input/frames/diagnostics, keep one worker and one I/O thread, stop/reap crashed or timed-out workers, and retain the snapshot guard until the process exits. Preserve the direct in-process constructors, empty default features and original model/database files. The pilot accepts explicit `reranker.isolated` together with a snapshot directory. Native repeated-load measurements reproduce allocator retention; process teardown stabilizes the unloaded parent. Preserve rejected allocator changes, the slower memory-worker prototype and the failed serial latency confirmation. Active model RAM and startup/request costs remain material. See [scope](docs/CHANGES-0.6.2.md), [migration](docs/MIGRATION-0.6.2.md), [process contract](docs/LOCAL-MODEL-PROCESSES.md) and [measurements](docs/measurements/native-lifecycle-0.6.2/README.md). This is a development candidate, not a new publication.

Correctness and robustness fixes from a source review: a rejected worker request no longer consumes the worker sequence ID; a provider `NonFiniteScore` position is reported as the original input rank across batches; web file writes publish atomically and retain the original on failure; Tatoeba imports are one transaction with reported errors before the knowledge base changes; web PDF uploads apply the default `PdfImportLimits`; chat messages and their timestamp update commit together; web vector ranking uses a total order; cache reads check type and length on the opened handle; a poisoned local-runtime lock no longer blocks later loads; `airust stop` tolerates an already removed state file and `airust -d` stops its child on startup observation errors. These fixes make no performance claim; the measured 0.6.2 latency/memory records predate them.

Add resource-aware test control: [docs/TESTPLAN.md](docs/TESTPLAN.md) with the machine-readable `docs/testplan.json` and the stdlib-only `scripts/testctl.py` (`quick`, `nightly`, `full`, `status`, `plan`). Results are reused only for deterministic checks with identical input-content, configuration, toolchain and environment fingerprints; fuzz, stress and repeated concurrency runs are never reused. Nightly and full runs use an isolated detached worktree, one compute-intensive focus, a 90-minute nightly budget, visible deferral with starvation priority, and a git-ignored atomic run status under `.testctl/`. Failed, incomplete, unavailable and zero-test runs are never reported as passes. `tests/testctl_test.py` covers selection, reuse, invalidation, locking, corrupt status, timeouts, budgets, worktree isolation and documentation drift; `test.sh` runs it. No scheduler is installed.

Consolidate the web console reset into one `ServerReset` type; a database that cannot be reopened during reset is logged and leaves the server stopped instead of panicking. `testctl nightly --focus` selects one heavy area explicitly. Maintenance evidence: Miri 128 tests / 12 groups, four ASAN libFuzzer campaigns (900-1500 s each, no artifact within budget), 25 release repetitions of the concurrency tests, the steady-state [IPC overhead](docs/measurements/ipc-overhead-0.6.2/README.md) record with a rejected buffered-stdin candidate, and a lifecycle repeat; the original 1.213 warm-recovery failure remains recorded. An eight-pair unattended repeat reproduced the recovery-cost failure in 3 of 8 pairs; all 2026-11-26 measurements ran beside a documented foreign one-core load. Fix test control garbage-collecting the input manifests of planned deep areas, which left in-place fuzz records without their uncommitted inputs; a regression test covers it. See [post-closeout maintenance](docs/validation-0.6.2/README.md#post-closeout-review-and-maintenance-2026-11-26).

## 0.6.1 — 2026-11-25: bounded configuration and measured memory work

Expose existing validated batch/candidate controls in the reference profile, preserve legacy automatic defaults, and add offline bounded profile checks. Actual local answer attempts and compatible native measurements precede this configuration work; failed quotes, semantic failures and slower measurements remain explicit. See [scope](docs/CHANGES-0.6.1.md), [configuration](docs/CONFIGURATION.md), [migration](docs/MIGRATION-0.6.1.md) and [validation](docs/validation-0.6.1/README.md). Add shared copy-on-write training snapshots, explicit bounded training input/retained JSON diagnostics, regular-file/E5 asset caps, optional verified native model snapshots and a small model-free MCP host using existing limits. Pure file/checksum helpers are separated from FFI for interpreter checks. Retain the reproduced stdio starvation and candidate UTF-8 retention failures with their fixes, the default native allocator's failed growth budgets, raw first-write/startup/memory costs and public numeric samples. See [resource contracts](docs/RESOURCE-LIMITS.md). Publication/source/registry checks are recorded in the [release validation](docs/validation-0.6.1/RELEASE.md).

## 0.6.0 — Bounded local pilot and explicit live search profiles

Bounded local pilot initialization/capture/review/export, independently verified provenance, explicit live CLI/MCP search profiles and an application-owned MCP backend hook. Defaults and saved workspace schema remain compatible; import/serialization/vector-allocation limits are strengthened. Genuine independently reviewed pilot-data readiness remains a separate unmet gate. See [scope and evidence](docs/CHANGES-0.6.0.md) and [migration](docs/MIGRATION-0.6.0.md).


## 0.5.3 — Reference workflow and measured maintenance work

Complete the reference workflow and measured maintenance work after the verified 0.5.2 baseline. Add a frozen, explicitly authored 150-question reference dataset, predeclared acceptance policy and an executable Markdown-to-snapshot-to-retrieval-to-MCP workflow. Preserve the published 0.5.2 artifact and compatible public calls, ranking behavior and saved formats. MCP schema identifiers follow the new crate version. The example keeps its own bounded workspace format; it adds no default feature or public library API.

Evaluate all nine existing retrieval profiles with actual local BGE-M3 vectors and MiniLMv2 reranking, retaining every per-question loss and resource cost. The development-selected hybrid/reranking profile qualifies on the reserved split; literal BM25 remains the default and its failed reference quality target remains visible. These are explicitly authored reference judgments, not customer traffic or independent answer-accuracy evidence. See [the complete results](docs/measurements/reference-v1/README.md).

Reorganize onboarding by application task. Isolate private ordered cursors and query-weight memoization while retaining published-baseline score-bit controls. Permit useful source comments for invariants and lock lifetimes. Fix a private semantic-provider feature gate so execution/embeddings builds without snapshots remain warning-free.

Add an exhaustive 39-entry feature/support contract, a macOS CI job alongside Linux, an explicit MCP/hybrid Clippy check and PDF patch-retirement gates. The maintained backend remains unchanged at 0.3.5. Preserve all original knowledge, source fixtures and historical release receipts. The 0.5.3 release keeps the existing minimum Rust versions and empty default feature set. See [upgrade instructions](docs/MIGRATION-0.5.3.md) and [release verification](docs/validation-0.5.3/README.md). See [the reference application](docs/REFERENCE-APPLICATION.md), [support](docs/SUPPORT.md), [index maintenance](docs/INDEX-INTERNALS.md) and [work program](docs/WORK-PROGRAM.json).

## 0.5.2 — Coverage-guided fuzzing with versioned seeds

Keep runtime source unchanged from 0.5.1, and therefore from 0.5.0, apart from the version string. Run nightly libFuzzer for 420 seconds on lexical search, rebuilds, retrieval, text spans, document JSON and damaged caches, and for 420 seconds on bounded PDF import. Minimize the inputs and replay them from `tests/fixtures/fuzz-seeds/v0.5.2/` with stable `cargo test`. No panic, timeout or score mismatch was found. `sha2` 0.10 is a dev-dependency for the seed manifest, not a new runtime dependency. No new algorithm, default feature, public API, schema shape, saved format or DenkMaps integration. The 0.5.0 measurements were not repeated. Read [scope and limits](docs/CHANGES-0.5.2.md) and [migration](docs/MIGRATION-0.5.2.md).

## 0.5.1 — Fuzz-check the unchanged 0.5.0 runtime

Keep runtime source unchanged from 0.5.0. Run a 10,000-seed differential fuzzer for lexical search, rebuilds, equivalent queries, retrieval and text spans, document JSON and rehashed caches, plus 160 bounded PDF import cases. No panic or score/contract mismatch was found. No new algorithm, dependency, default feature, public API, schema shape, saved format or DenkMaps integration. The 0.5.0 measurements were not repeated. Read [scope and limits](docs/CHANGES-0.5.1.md) and [migration](docs/MIGRATION-0.5.1.md).

## 0.5.0 — Verify Core and optional MCP stability

Keep Core/MCP runtime source unchanged from 0.4.25, retaining earlier measured fixes. Add a fixed-seed 250-step state/cache/clone regression against independent records, with a separately reduced Miri form. Compare exact 0.4.21/0.4.25/0.5.0 through 30 finite million-entry/500,000-entry clone processes and all retained RPC/startup/heap/retrieval controls. Preserve slower outcomes. Document explicit Cargo 0.5 selection, unchanged calls/formats and version-qualified MCP schema refresh. No new algorithm, dependency, default feature or DenkMaps integration. Read [results and limits](docs/CHANGES-0.5.0.md) and [migration](docs/MIGRATION-0.5.0.md).

## 0.4.25 — Release temporary startup input before indexing

Drop the owned knowledge-file JSON string immediately after parsing owned KnowledgeEntry values, before constructing the MCP index and schemas. Preserve bounded file reading, UTF-8/JSON/entry errors, original records, source files, public APIs, schemas and saved formats. Core source is unchanged. Two startup-only campaigns retain 84 exact-child peak/live/time observations; six separate DHAT profiles distinguish heap memory from RSS. Existing correctness, feature, minimum-Rust, API, consumer and 37 finite Miri controls pass. All slower query/startup observations remain. No new dependency, default feature, streaming parser, hard OS quota or DenkMaps integration. Read [all evidence and limits](docs/CHANGES-0.4.25.md).

## 0.4.24 — Keep bounded final MCP reply work with its worker

Prepare both MCP tool-result representations and perform the complete encoded-size check inside the admitted blocking worker. Hold its permit and connection tracker through that work. Add before/after cooperative checks, preserve the original absolute deadline/cancellation priority, and turn final output-budget failures into worker errors before progress completion. Preserve the immutable data witness, same-budget reuse, owned envelope move, full escaped/duplicated output bound, legacy wire/error payloads and static tool names. The pre-fix RPC test reproduces premature work completed; corrected RPC, pure final-checkpoint/wire and deterministic lease/shutdown/cancel tests pass (37 finite Miri cases overall). Core source is unchanged from 0.4.23. No new dependency, public API, schema shape, saved format or DenkMaps integration. Startup, SDK framing and final writes stay separate; no forced interruption inside serialization or hard OS quota is added. Read [MCP/API](docs/MCP.md) and [measurements and limits](docs/CHANGES-0.4.24.md).

## 0.4.23 — Less temporary storage for repeated-word Core queries

Borrow one unchanged lowercase ASCII alphanumeric word and its exact repetition count for raw Core queries of at most 4,096 bytes. Check differing words before canonical validation to avoid unnecessary fallback work. Use constant auxiliary recognition memory; this guard is not a public rejection limit. Keep single-word preparation and original analysis for different/long/noncanonical/preanalyzed queries. Preserve scores/order, scopes, matched terms, original positions, checkpoints and partial-result rejection. Add independent count/guard, score/filter/boundary/controlled-dispatch and checkpoint/recovery tests; 36 finite Miri cases pass overall. Retain both development trials, corrected version-key display evidence, two final Core matrices and all slower MCP/large/broad/heap controls. No new dependency, public API, schema shape, saved format or DenkMaps integration. Read [performance/API](docs/CORE-PERFORMANCE.md) and [measurements and limits](docs/CHANGES-0.4.23.md).

## 0.4.22 — Less duplicate work for bounded MCP replies

Keep the checked worker data in a private immutable value/budget witness. Reuse the check only at the same budget; recheck changed budgets. Move owned JSON into its envelope instead of cloning it. Always retain the final encoded-reply bound, including escaped text and duplicated structured content. Preserve legacy wire bytes, errors, schema, Core ranking and public APIs. Add three pure response boundary/wire/budget tests, also checked under finite Miri (33 cases total). Compare two new small-MCP three-version campaigns and all retained Core/large/broad controls, keeping slower observations. Final response construction still follows worker search completion; this is not a new end-to-end deadline guarantee. No new dependency, schema, migration or DenkMaps integration. Read [MCP/API](docs/MCP.md) and [measurements and limits](docs/CHANGES-0.4.22.md).

## 0.4.21 — Less preparation for simple Core queries

Borrow a raw nonempty lowercase ASCII alphanumeric query word and yield exact frequency 1 to the shared checked search pipeline. Avoid a normalized String, owned frequency-map key and temporary map node. All other inputs and preanalyzed maps retain original normalization and sorted counts. Keep exact scores/order, scopes, source positions, matched terms, checkpoints, cancellation/deadlines and the 0.4.20 large-query cursor. Add three independent normalization/score/filter/boundary/checkpoint/recovery tests, also checked under finite scaled Miri. Preserve three rejected specialization trials and the selected borrowed-word pilot. Run two small Core three-version campaigns and all retained MCP/large/broad/heap controls, keeping slower cases. Keep raw measurement JSON on GitHub/local outside the registry archive; required source/docs/examples/fixtures remain packaged. No new dependency, API, schema, data migration or DenkMaps integration. Read [performance/API](docs/CORE-PERFORMANCE.md) and [all measurements and limits](docs/CHANGES-0.4.21.md).

## 0.4.20 — Ordered document lookup for large searches

Reuse sorted candidate order through a query-local document cursor after 128 candidates when there are at least 1,024 candidates. Compare exact IDs with a safe live-Arc identity shortcut, read nearby map entries and seek directly after eight lower keys, checking cancellation/deadlines before the seek. Keep every original candidate check, posting visit, scope/source filter, score contribution, norm hint, matched term, tie and source position. Small candidate sets keep direct lookup; no persistent cache, heap allocation for the cursor, dependency, API, schema or format migration is added. Add three independent native cursor/score/filter/interruption regressions and two finite Miri cases. Run two separate large-corpus three-version campaigns and all retained broad/Core/MCP/heap controls, retaining slower results. Preserve knowledge and remove temporary builds after verified publication. No DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [measurements and limits](docs/CHANGES-0.4.20.md).

## 0.4.19 — Less broad-query explanation work

Share the exact checked dictionary intersection between scoring fallback and winner explanations. Sparse broad queries inspect document words instead of repeatedly probing absent query words. Keep exact sorted matched terms, score arithmetic/order, scopes and original source positions. Check every 128 actually inspected explanation words plus each winner; discard partial explanations after failure. Retain single/two-term paths, frequency cursors and MCP controls. Add independent Unicode/intersection/boundary and interruption regressions. Run three separate broad MCP campaigns, existing bounds/recovery checks and all retained native/feature/Miri/Core/MCP/heap controls. Preserve every slower observation and knowledge. No new dependency, API, schema, saved-format migration or DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [measurements and limits](docs/CHANGES-0.4.19.md).

## 0.4.18 — Direct merging for two-term searches

Merge two known terms' existing sorted posting lists directly instead of maintaining a general heap. Keep original visitation/checkpoint counts including overlaps and both tails, exact ID comparison with an allocation-identity shortcut, candidate order, filters and scoring. Bound initial borrowed-ID reservation to min(32, the larger posting count); retain the single-term path, large-query frequency cursors and small MCP timer behavior. Add independent union, separately allocated equal-ID, Unicode/control-ID, every-visit interruption and partial-result rejection checks. Repeat full validation and fresh 0.4.16/0.4.17/0.4.18 comparisons, preserving all slower observations and prior knowledge. Keep the private helper outside the caller with an inline-never boundary, selected after a slower cold-start candidate was retained and examined. No new dependency, public API, schema, saved-format migration or DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [all measurements and limits](docs/CHANGES-0.4.18.md).

## 0.4.17 — Less small-query candidate overhead

Read one known term's sorted, unique candidate list directly instead of constructing a one-list merge heap. Bound the initial borrowed-ID reservation to 32 entries or the smaller posting count. Keep every posting checkpoint and progress count, original ranking/filter/score order, large-query frequency cursors, norm hints and the small MCP timer behavior. Add hand-calculated small-index score/tie/Unicode/scope/limit checks and candidate-collection interruption recovery. Compare fresh 0.4.15/0.4.16/0.4.17 in two small Core campaigns with 96 extended cases, alongside direct controls, full MCP comparisons and memory measurements. No new dependency, default feature, public API, schema, saved-format migration or DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [all measurements and limits](docs/CHANGES-0.4.17.md).

## 0.4.16 — Large queries through bounded posting-frequency cursors

Reuse exact term frequencies from existing sorted postings on large small-term queries after enough candidates pass their filters. Keep contributions in normalized query-term order, compare live ID identity with exact-value fallback and checkpoint before seeking across gaps. Add bounded query-local scratch, with no new persistent field, dependency, API, schema or knowledge migration. Retain the 0.4.15 small-call timer behavior. Expand score oracles to 1,025 native records and test limits, gaps, IDs and cancellation. Preserve the rejected document-sweep prototype and compare fresh 0.4.14/0.4.15/0.4.16 servers, ordinary small/large MCP campaigns and direct control modes under sampled host load. No DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [all measurements and limits](docs/CHANGES-0.4.16.md).

## 0.4.15 — Small MCP calls without the initial timer wait

Schedule the first periodic progress tick one interval later and enter the existing worker/cancellation/deadline selector immediately. Preserve start/completion notifications, missed-tick skipping, original absolute deadlines, cancellation precedence, worker admission and transport budgets. Keep Core ranking, sources, APIs, schemas, formats and dependencies. Add direct timer-poll and complete small-tool progress/payload regressions. Compare freshly built 0.4.14/0.4.15 in two nine-case MCP campaigns including 1/4/16 entries with/without progress; retain the unfavorable pilot and all Core/RAM controls. No DenkMaps integration. Read [API/MCP](docs/MCP.md) and [all measurements and limits](docs/CHANGES-0.4.15.md).

## 0.4.14 — Warm and small query work

Batch successful norm-hint reads with bounded guard lifetimes; release before misses, callbacks and winner explanations. Keep warm dispatch compact and cold computation separate. Use an eight-slot inline exact-IDF memo and promote to the existing 256-slot heap memo after completed cold work, avoiding immediate 4 KiB allocation for small requests. Preserve persistent storage, exact scores/order, source positions and Rust/MCP contracts. Add release/miss, deferred-scratch and overlapping reader/cold-query regressions; measure tiny inputs and concurrent mixed work alongside retained warm/cold controls. No dependencies or DenkMaps integration. Read [API/performance](docs/CORE-PERFORMANCE.md) and [all measured costs and limits](docs/CHANGES-0.4.14.md).

## 0.4.13 — Bounded cold-query TF-IDF reuse

Reuse exact IDF word weights in a lazy 256-slot request-local memo while computing missing document norms. Compare full live-term identities; collisions recompute and replace a slot. Drop the memo after the query, preserving persistent cache size, exact arithmetic, sorted contribution order, checkpoints and nonblocking hint fallback. Add collision/recomputation and warm/interrupted allocation regressions. Preserve public Rust/MCP signatures, schemas, source positions and knowledge formats, with no startup prewarming, dependencies or DenkMaps integration. Read [performance/API](docs/CORE-PERFORMANCE.md) and [honest cold/warm/RAM results](docs/CHANGES-0.4.13.md).

## 0.4.12 — Compact cold TF-IDF hints

Store norm hints by a compact identity of the ID allocation already owned by the central index. Keep standard randomized hashing, exact scores, invalidation, complete-value publication and nonblocking contention/poison fallback. Avoid extra ID reference retention and string hashing without adding per-document fields, dependencies or public options. Add identifier-ownership, concurrent cold-query and retained-clone/reused-ID regressions. Fix the snapshot stress example to retry conflicts from both preparation and publication, with a deterministic example regression and repeated concurrent checks. Measure cold latency and hint heap separately from warmed queries and process RSS. Preserve sources, knowledge and MCP schemas. No DenkMaps integration. See [API/performance](docs/CORE-PERFORMANCE.md) and [honest measurements](docs/CHANGES-0.4.12.md).

## 0.4.11 — TF-IDF hints and sparse broad scoring

Use a protected hash dictionary for private TF-IDF norm hints with unchanged invalidation and nonblocking lock/poison fallback. Borrow Arc keys in wide candidate sets and intersect sparse document vocabularies with broad prepared queries while retaining contribution order, arithmetic and checkpoints. Add exact full-scan score/cold-warm/scope oracles and a sparse-scoring interruption test. Preserve signatures, schemas, sources and knowledge. Benchmark initial and repeated MCP requests separately, report cold hint memory, and retain broader-query fixtures. No dependencies or DenkMaps integration. See [API/performance](docs/CORE-PERFORMANCE.md), [MCP](docs/MCP.md) and [honest report](docs/CHANGES-0.4.11.md).

## 0.4.10 — Index normalization and ordered candidate merge

Use direct ASCII normalization with the same case/Unicode-whitespace rules. Merge at most 32 already sorted known-term posting lists into unique sorted borrowed IDs using a bounded heap; retain the prior ordered-set route for wider queries. Keep checkpoints for every posting, score arithmetic/order, filtering, winner ties, persistent state and MCP contracts. Add independent normalization and candidate-set/filter/update oracles. Repeat full validation, construction process pairs, allocation profiles and two complete MCP campaigns. No new dependency or DenkMaps integration. See [API/performance](docs/CORE-PERFORMANCE.md), [MCP](docs/MCP.md) and [executed report](docs/CHANGES-0.4.10.md).

## 0.4.9 — Faster complete retrieval and bounded MCP serialization

Use bounded direct ASCII excerpt tokenization and avoid Unicode normalization for ASCII graphemes in mixed text. Share retained JSON serialization and size-only counting through one bounded writer; avoid discarded buffers in candidate, metadata and MCP guards. Preserve public signatures, ranking, source positions, byte limits, schemas and error codes. Add exact escaped-budget/session-recovery and ASCII/Unicode/CRLF/span regressions. Repeat full validation and exact-registry old/new benchmarks. No new dependencies or DenkMaps integration. See [API/performance](docs/CORE-PERFORMANCE.md), [MCP](docs/MCP.md) and [honest report](docs/CHANGES-0.4.9.md).

## 0.4.8 — Query working allocations and MCP progress deadlines

Reuse normalized term keys for repeated occurrences and existing lexical uniqueness guarantees for coverage counts. Keep scorer arithmetic and retrieval responses unchanged. Apply the original request deadline and connection cancellation to start/heartbeat/final MCP progress waits, retain typed deadline errors and avoid starting expired work. No new dependencies or DenkMaps integration. See [API/performance](docs/CORE-PERFORMANCE.md), [MCP](docs/MCP.md) and [executed report](docs/CHANGES-0.4.8.md).


## 0.4.7 — Inspectable lexical evidence coverage

Add optional `LexicalCoverageSource` and bounded preparation/scoring options. Retain prepared lexical scores/ranks and expose distinct-term coverage diagnostics. Require patched optional `url >=2.5.9` and exercise nested-origin regressions. Fresh comparison retains 180 local replies, 5,130 timed retrieval samples and exposed/fresh quality limits. Default lexical search, index formats, citation validation and MCP behavior remain. See [API](docs/LEXICAL-COVERAGE.md) and [executed report](docs/CHANGES-0.4.7.md).


## 0.4.6 — Inspectable lexical questions and preserved context

Add explicit bounded English/German function-word filtering with protected identifiers/quoted terms and ASCII CamelCase/acronym/digit expansion to LexicalSource. Keep literal Engine and ordinary retrieval defaults. Add optional leading-context preference that preserves all term coverage and explicit phrase positions of the relevant window. Retain the 0.4.5 citation checks. Compare against published 0.4.5 BM25 and SQLite hybrid using exposed development data and newly frozen questions; report actual quality/cost tradeoffs. No mandatory models, new dependencies or DenkMaps integration. See [query API](docs/LEXICAL-QUERY.md) and [release report](docs/CHANGES-0.4.6.md).


## 0.4.5 — Explicit evidence selection and citation checks

Keep Engine BM25 and default retrieval/MCP behavior. Add optional complete-paragraph selection and exact delivered-excerpt deduplication with bounded refill, original positions/ranks and selection diagnostics. Add provider-neutral strict bounded cited-answer parsing and reference/quote/range validation against immutable delivered context. Distinguish ID existence, exact quotations and semantic truth. Add independent overlapping-quote/paragraph oracles, scope/revision/budget regressions and a separate Rust consumer. Compare the unchanged published 0.4.4 baseline, the explicit new selection and SQLite hybrid on exposed and newly authored questions. No DenkMaps integration or mandatory model. See [API/limits](docs/CITATIONS.md) and [tests and honest measurements](docs/CHANGES-0.4.5.md).

## 0.4.4 — Less temporary allocation traffic

Added a private bounded token batch that aggregates repeated word counts in place before interning and ordered collection. Empty/single-token input avoids oversized reservations. The centralized KnowledgeIndex, streaming tail, stable ranking, retained memory sharing, norm invalidation and vocabulary compaction remain. Added prefix/Unicode/lifetime regressions, interpreter checks and a reproducible differential stress consumer. Fixed cross-connection MCP shutdown interference with per-connection worker tracking, skipped stale progress heartbeats and verified batch-array rejection. Reused immutable per-server tool definitions with caller-edit/configuration isolation and a reproducible connection-allocation probe. Public APIs, knowledge/cache formats, optional MCP schemas and PDF backend 0.3.5 remain. No DenkMaps integration. See [behavior and limits](docs/CORE-PERFORMANCE.md) and [executed validation](docs/CHANGES-0.4.4.md).

Eight authored allocation distributions also measure long-word over-reservation: fewer allocation calls can still mean more working bytes. Build, warm-query, clone and release phases retain equal live heap in those comparisons. The real-document improvements and these limits are reported separately. Current API, support and future application-adapter guides are updated in English.

## 0.4.3 — Faster construction and BM25

Count a bounded prefix of borrowed tokens through sorted grouping, stream long-entry tails and use the standard randomly seeded hash dictionary for shared vocabulary lookups. Prepare query IDF once, compute BM25 normalization once per candidate and retain borrowed scores until top-K winners are selected. Allocate matched-term explanations only for winners. Preserve exact arithmetic order, deterministic ties/scopes, shared index memory, TF-IDF hints, knowledge/cache formats and MCP response version one. Add independent extreme-parameter/full-scan, batch-boundary/Unicode and deferred-explanation regressions. Recheck retained knowledge, real MCP/schema replies, minimum Rust, compatibility and memory/build/query costs. Backend remains 0.3.5; no DenkMaps integration. See [API behavior](docs/CORE-PERFORMANCE.md) and [results/limits](docs/CHANGES-0.4.3.md).

## 0.4.2 — Leaner core and MCP response schemas

Share immutable vocabulary, identifiers and normalized duplicate text internally. Avoid temporary owned token maps during normal insertion. Lazily reuse complete TF-IDF document norms while corpus statistics remain unchanged; invalidate on lexical changes and fall back to exact computation on cache contention/poisoning. Add cancellation checks inside cold norm calculations. Every MCP tool advertises a self-contained JSON Schema 2020-12 response schema for success and structured errors. Add exact old/new ranking/cache tests, adversarial cache cases, real-document schema validation and measured memory/latency comparisons. Public signatures, knowledge formats, MCP payload version one and PDF backend 0.3.5 remain. No DenkMaps integration. See [API behavior](docs/CORE-PERFORMANCE.md) and [executed results/limits](docs/CHANGES-0.4.2.md).

## 0.4.1 — Optional bounded MCP in the same crate

Added `mcp`, the `airust-mcp` stdio executable and an immutable public `McpServer` API. Five read-only tools expose lexical search, exact revision-bound passage reads, matching, shared-term suggestions and status. Added client-requested progress, cancellation, absolute time budgets, bounded workers/frames/results and connection flood/ID guards. Controlled matching/relations check expensive edit-distance work. Added raw-protocol, attack-oriented and executable tests, retained-knowledge checks and detailed [MCP](docs/MCP.md) / [security](docs/MCP-SECURITY.md) guides. Existing APIs, knowledge and PDF backend 0.3.5 remain. No DenkMaps integration. See [results and limits](docs/CHANGES-0.4.1.md).

## 0.4.0 — Document revisions and reliable text positions

Added optional `documents`: source fingerprints, immutable text snapshots, explicit physical page maps and revision-bound UTF-8 passages. Added bounded checked JSON, deterministic version-one identities, exact entry/retrieval projection and existing-provenance composition. Source/text/recipe/page changes invalidate old positions; old knowledge remains untouched. Core signatures and PDF backend 0.3.5 remain. See [API and upgrade](docs/DOCUMENTS.md) and [validation with limits](docs/CHANGES-0.4.0.md). No DenkMaps/MCP integration.


## 0.3.15 — Compact PDF page-tree validation

Reduced temporary pending-work memory for wide PDF trees without changing structural checks or public APIs. Added a deterministic 128-tree nested-count property regression, three official large-manual checks (one retained control), independent extraction/search probes and reproducible isolated memory measurements. All previous knowledge is retained. This is the final planned 0.3.x stability release; further patches require concrete defects. See [executed tests, benchmarks and limits](docs/CHANGES-0.3.15.md) and [API/upgrade](docs/PDF-PAGE-TREE-MEMORY.md). No DenkMaps/MCP integration.


## 0.3.14

Independently validate the reachable PDF page tree before extraction. Compare every present root/subtree count with actual leaves, reject duplicate/cyclic or malformed structures, bound validation work and enforce configured page limits on actual leaves. Require the parser count to agree. Preserve old output on direct/supervised failure. Public APIs/formats and backend 0.3.5 remain unchanged. See [results](docs/CHANGES-0.3.14.md) and [API/upgrade/limits](docs/PDF-PAGE-COUNTS.md). No DenkMaps/MCP integration.

## 0.3.13

Reject covered native Form depth/processing exhaustion and incomplete fallback page counts. Restore local Form state before propagating errors and avoid caching failed span results as successful extraction. Preserve existing public APIs/formats and earlier knowledge. Pin optional backend 0.3.5, with maintained provenance and four new backend regressions; add public library/direct-worker output-preservation checks. See [results](docs/CHANGES-0.3.13.md) and [API/upgrade/limits](docs/PDF-STRUCTURE-LIMITS.md). No DenkMaps/MCP integration.

## 0.3.12

Reuse immutable entry IDs in word lists and normalized duplicate groups, including cache reconstruction. Reduce repeated ID allocations without changing public entry types, ordering, query/matching results, clone isolation or JSON/cache formats. Validate real-knowledge and synthetic resource costs separately. Source data and all earlier exports remain retained. See [results](docs/CHANGES-0.3.12.md) and [API/upgrade/limits](docs/SHARED-IDENTIFIERS.md). Backend stays 0.3.4; no DenkMaps/MCP integration.

## 0.3.11

Defer character-distance explanations until token-overlap winners are selected. Preserve complete result IDs, ordering, scores and explanations while avoiding expensive distances for discarded candidates. Add full-comparison regressions and real-knowledge stability/benchmark evidence. Existing PDF behavior, backend 0.3.4 and retained knowledge remain. See [results](docs/CHANGES-0.3.11.md), [API and limits](docs/TOKEN-MATCHING.md) and [0.3.x gates](docs/STABILITY-0.3.md). No DenkMaps/MCP integration.

## 0.3.10

Expand the two missing st presentation ligatures and combine the initial NFC/Latin-ligature/control-cleaning stage into one pass. Avoid repeated whole-text replacement copies while preserving later composition and existing controls. Public methods/JSON fields remain compatible; corrected text can change derived chunks and indexes. Further official large PDFs, an independent oracle, malformed inputs and separate helper/PDF measurements support the change. Knowledge and evidence remain retained. See [results](docs/CHANGES-0.3.10.md) and [API/upgrade/limits](docs/PDF-CLEANING-PASS.md). Optional backend stays 0.3.4. No DenkMaps/MCP integration.

## 0.3.9

Track trimmed boundaries as PDF chunk windows advance, skip empty windows without temporary strings and validate chunk/UTF-8 quotas before retaining text. Keep public APIs, successful knowledge formats, boundary choices and budget errors compatible. Further official large PDFs, generated Unicode windows, malformed inputs and explicit synthetic/real cost comparisons support the change. Knowledge and raw evidence remain retained. See [results](docs/CHANGES-0.3.9.md) and [API/controls/limits](docs/PDF-OVERLAP.md). The optional backend stays 0.3.4. No DenkMaps/MCP integration.

## 0.3.8

Preserve original separators and indentation during PDF sentence/paragraph segmentation instead of trimming and inserting whitespace. Long-page knowledge chunks become contiguous excerpts of the extracted/cleaned source; outer trimming and chunk budgets remain. Corrected imports can change chunk IDs and ranking, so older knowledge is retained separately. Further official large PDFs, authored format cases and damaged inputs extend validation. See [results](docs/CHANGES-0.3.8.md) and [API/upgrade/limits](docs/PDF-CHUNKS.md). Optional backend remains 0.3.4. No DenkMaps/MCP integration.

## 0.3.7

Limit PDF previews to the requested usable prefix and use that API for the verbose CLI. Avoid duplicate full extraction and preserve early chunk-budget failures. Whole-file/page budgets remain enforced; a preview is not validation of later pages. Successful corpus imports, rankings and JSON remain identical to 0.3.6. More official large PDFs, difficult formats and damaged inputs are checked; knowledge and raw evidence remain local. See [results](docs/CHANGES-0.3.7.md) and [API/commands/limits](docs/PDF-PREVIEW.md). The optional backend remains 0.3.4. No DenkMaps/MCP integration.

## 0.3.6

Correct PDF text cleaning: keep digit boundaries and blank paragraphs, join chained wraps without losing match boundaries, normalize Unicode after transformations and retain internal numeric lines. Existing API/JSON formats remain compatible; corrected text can change chunks, offsets and rankings. The expanded 21-document corpus, independent cleanup oracle, fixed literal probes, difficult formats and malformed inputs validate the changes. Old knowledge and raw evidence remain local. See [results](docs/CHANGES-0.3.6.md) and [API/controls/upgrade/limits](docs/PDF-TEXT-FIDELITY.md). The optional backend stays 0.3.4. No DenkMaps/MCP integration is added.

## 0.3.5

PDF conversion now checks chunk count and overlap-expanded text budgets while visiting each page, avoiding needless later-page extraction after a failure. Validated chunks are staged once and the parser is released before training text is duplicated. Public signatures, successful JSON and the optional backend version remain unchanged. Additional official large documents and authored format tests extend validation; original knowledge, fresh imports and raw evidence remain local. See [release results](docs/CHANGES-0.3.5.md) and [API/behavior/limits](docs/PDF-IMPORT-PIPELINE.md). No DenkMaps/MCP integration is added.

## 0.3.4

Optimize optional PDF object loading with a bounded complete-nonstream-object fast path on long physical lines. Preserve source bytes, complete structure traversal, decryption, caches and original fallback. Fix UTF-8 predecessor slicing and default C-symbol collisions in the independently named optional backend. Five matched CLI runs reduce the known 494-page case from 23.36 to 0.58 seconds in the median; fifteen-document raw text/knowledge/rankings remain unchanged. See [API, results and limits](docs/PDF-PARSER.md) and [validation](docs/CHANGES-0.3.4.md). No DenkMaps/MCP integration or default-core dependency change.

## 0.3.3

Add optional supervised PDF conversion with time budgets, bounded diagnostics, bounded accepted JSON and parent-controlled atomic publication. The real slow-case deadline preserves prior output; all fifteen successful corpus imports retain checked text and provenance. Stateful real-PDF index soak results, frozen release sources and reusable knowledge remain retained. See [commands and limits](docs/PDF-WORKERS.md) and [validation](docs/CHANGES-0.3.3.md). Library/ranking APIs remain unchanged; no DenkMaps or MCP integration.

## 0.3.2

Add opt-in PDF budgets for file bytes, pages, raw/cleaned/chunk text and total chunks. Reject chunk amplification before retaining an oversized collection, handle OS-string CLI paths without argument panics, and escape controls in the CLI's own terminal output. Exclude retained lab data from the Docker context. All fifteen corpus imports match 0.3.1; native-call latency and hard-memory isolation remain open. See [API and limits](docs/PDF-LIMITS.md) and [validation](docs/CHANGES-0.3.2.md).

## 0.3.1

Harden optional PDF imports: exclusive atomic output publication, refusal of empty conversions, parser-panic containment, linear parenthesis tracking and explicit package isolation for retained local lab data. Real-document comparisons, retained private knowledge and adversarial regression cases support the change. See [results and limits](docs/CHANGES-0.3.1.md).

## 0.3.0

Stability release: consistent validation for direct model deserialization, a single bounded disk-state read, compatibility fixtures from 0.2.30, and a manifest-driven isolated-feature matrix. Existing algorithms and data-format versions are retained. See [results and limits](docs/CHANGES-0.3.0.md) and [migration](docs/MIGRATION-0.3.0.md).

## 0.2.30

a dedicated disk-backed full-text index with atomic revisions, scoped retrieval, bounded original-record export and integrity checks. See [report](docs/CHANGES-0.2.30.md).

## 0.2.29

trusted feedback curation, versioned datasets, grouped training and explicit quality-gated model promotion with rollback. See [report](docs/CHANGES-0.2.29.md).

## 0.2.28

per-document score explanations using the actual learned features and feedback adjustments. See [report](docs/CHANGES-0.2.28.md).

## 0.2.27

verification of captured proof dependencies against current facts, rules, source versions and allowed scope. See [report](docs/CHANGES-0.2.27.md).

## 0.2.26

comparisons of identified retrieval runs, visible per-query regressions and explicit quality/resource criteria. See [report](docs/CHANGES-0.2.26.md).

## 0.2.25

Evidence-backed rule proposals. an optional bounded rule interpreter that proposes conclusions with explicit premises, sources, revision, conflicts and incomplete-result status. See [report](docs/CHANGES-0.2.25.md).

## 0.2.24

Inspectable trainable ranking. an optional small linear model with replaceable bounded features, explicit training, grouped holdout evaluation and versioned artifacts. See [report](docs/CHANGES-0.2.24.md).

## 0.2.23

Explicit feedback learning. a bounded local feedback ledger and inspectable smoothed ranking adjustments. See [report](docs/CHANGES-0.2.23.md).

## 0.2.22

Optional adaptive retrieval: bounded explicit backend registration, replaceable query-shape policy, frozen analyzer/route planning and bounded decision traces. Original recipes/scopes survive routing; failures do not cause hidden retries. No model auto-loading. See [report](docs/CHANGES-0.2.22.md).

## 0.2.21

Incremental lexical/positional updates: metadata-only term/token reuse, clonable text indices, source-only projection reuse and changed-record reanalysis with fresh original coordinates. Diagnostic work receipts explain rebuilt/reused data. Serialized metadata representation is preserved exactly. See [report](docs/CHANGES-0.2.21.md).

## 0.2.20

Optional shared-index storage: immutable analyzed records, posting maps and normalized duplicate bindings are shared across clones and detached on mutation. Default storage, APIs and wire formats remain unchanged. Fixed before/after workloads expose both copy savings and single-owner tradeoffs. See [report](docs/CHANGES-0.2.20.md).

## 0.2.19

Reproducible guarded stress workloads: two-million-record lexical scale, retained-copy memory baseline and concurrent snapshot/source consistency with four readers/two writers. Seeded update and concurrent-reader regressions preserve existing APIs/defaults. See [report](docs/CHANGES-0.2.19.md).

## 0.2.18

Optional transport-neutral progress observers: actual phase/count events, known/unknown totals, sequenced delivery and callback diagnostics. Panics are isolated, busy/reentrant notifications are counted and dropped, and publication callbacks run outside locks. See [report](docs/CHANGES-0.2.18.md).

## 0.2.17

Optional monotonic time budgets on the shared execution controls. Earlier parent deadlines survive composition; late results remain typed deadline failures and never become provider fallbacks or partial publication. See [report](docs/CHANGES-0.2.17.md).

## 0.2.16

Optional execution control: shared one-way cancellation, controlled lexical/phrase/semantic/hybrid search, reranking and compact retrieval, plus cancelled dataset staging/publication without partial commits. Provider interruption remains cooperative. See [report](docs/CHANGES-0.2.16.md).

## 0.2.15

Optional retrieval evidence policies: explicit sufficient-by-policy, insufficient and uncertain decisions; per-excerpt coverage; caller-calibrated recipe-bound score gates; JSON-budget-aware reports. Defaults remain unchanged. See [report](docs/CHANGES-0.2.15.md).

## 0.2.14

Optional coherent dataset snapshots: one revision for search, vectors and source references, off-lock preparation, conflict-checked publication, full reconciliation, exact-text vector reuse and explicit model rebuilding. Optional positional search joins the same boundary. See [report](docs/CHANGES-0.2.14.md).


## 0.2.13

Optional query-related excerpts over existing retrieval results: original UTF-8 byte spans, grapheme-safe bounded highlights, phrase/term selection, analyzer forwarding and explicit fallback reasons. Prefix defaults and old public struct literals remain compatible. See [report](docs/CHANGES-0.2.13.md).


## 0.2.12

Optional Knowledge Retrieval API: interchangeable lexical/text/semantic/hybrid sources, compact owned excerpts with original ranking evidence, explicit reranking/fallbacks and exact complete-JSON budgets. Existing specialized APIs/defaults remain unchanged. See [report](docs/CHANGES-0.2.12.md).


## 0.2.11

Optional Storage Backend API: memory and standalone SQLite implementations, atomic revision-checked batches, bounded pages, consistent snapshot loading and explicit identity renewal. No default-feature or application integration changes. See [report](docs/CHANGES-0.2.11.md).


## 0.2.10

- Add explicitly selected Unicode word analysis, optional German Snowball stemming and required quoted token phrases.
- Reuse shared Engine postings/BM25/TF-IDF/top-K without changing default analysis or duplicating source records.
- Preserve original UTF-8 evidence across normalization/compatibility expansions; bound input/query/occurrence work and stage updates before mutation.
- Test ordering, overlaps, malformed queries, scope-before-top-K, Unicode spans, stem limitations and incremental/rebuilt agreement.
- Add executable recipes, measured scale checks, compatibility validation and English API guidance. No DenkMaps/MCP integration.

## 0.2.9

- Add optional provider-neutral candidate reranking with bounded batches/bytes, pre-inference scope checks, stable ties and preserved retrieval evidence.
- Add an explicitly loaded, size/SHA-256-verified multilingual MiniLMv2 cross-encoder; no automatic model/runtime downloads or new default dependencies.
- Fix local E5/reranker coexistence by sharing one ONNX environment. Reject a different runtime path instead of silently mixing libraries.
- Reject malformed scores/recipes and partial-result mixtures; opt-in original-order fallback cannot bypass a configured score threshold.
- Compare actual native reranking against the unchanged 0.2.8 fixture, retaining per-query regressions, no-answer failures and added CPU/RAM/latency.
- Extend API guides, executable examples, compatibility checks and CI. No DenkMaps or MCP integration.

## 0.2.8

- Add independent retrieval-quality metrics with graded judgments, explicit unjudged policy and defined-denominator summaries.
- Preserve old fixtures and add public literal/paraphrase/distractor/no-answer reference cases plus context/source/access contracts.
- Add reproducible scale/resource harnesses and a compiled generic knowledge pipeline.
- Document all new APIs, ownership choices and a proposed shadow-tested DenkMaps upgrade without integrating it.
- Update CI checkout to verified v7.0.1, pinned by commit, with Node 24 and read-only credentials policy.


## 0.2.7

- Add independent revision heads and deletion tombstones with explicit expected-version writes.
- Keep historical snapshots opt-in, bounded globally, and separate from application durability.
- Compare available states and restore them into new revisions without rewinding the sequence.
- Validate versioned JSON and standalone records, including sequence exhaustion and malformed histories.


## 0.2.6

- Add optional HNSW over shared semantic-vector buffers with configurable construction/search widths.
- Preserve exact final cosine scores, access-filter fallback, small-index fallback and stable result ordering.
- Track changed/deleted IDs with an exact live overlay and explicit topology compaction.
- Compare recall, build/query time and memory against exact search; retain existing exact APIs.


## 0.2.5

- Add optional versioned derived-index caches with source, analysis and model validation.
- Stream private atomic snapshots; preserve source ownership on every returned load error.
- Reuse lexical analysis and optional vector bits without inference; retain portable source JSON.
- Add corruption, malformed-format, crash and repeated-restart regression checks plus measured startup costs.


## 0.2.4

- Add independent optional source provenance with validated document/page/text/file/code locations.
- Intern reference definitions, bind stable entry IDs, preserve merged sources and reject conflicts before mutation.
- Add checked versioned JSON, pruning, missing/omitted states and borrowed context-source references.
- Preserve existing entry schemas, algorithms and default features; document coordinate and freshness limits.


## 0.2.3

- Add optional borrowed context assembly over existing lexical, semantic, hybrid and graph APIs.
- Preserve ranked source IDs, metadata, graph evidence and UTF-8 excerpt offsets within explicit node/text budgets.
- Add fail-closed scope intersection and predicate-filtered BFS without hidden bridges.
- Retain distinct duplicate source references; cover streaming, multilingual budgets, fallback and validation regressions.
- Record 1k/10k/100k assembly measurements, API contracts and migration notes without adding an application integration.

## 0.2.2 — Optional generic graph — November 16, 2026

- Reuse petgraph's stable storage, union-find, and iterative topological sorting behind an independent `graph` feature.
- Add shared stable IDs, typed directed/undirected relations, metadata, neighbors, and coordinated node/edge removal.
- Add deterministic iterative BFS/DFS with depth/node budgets, relation filters, and explicit allowed-ID sets.
- Detect mixed cycles and support checking selected relation types.
- Fix a long-chain stack overflow found in the initial upstream recursive cycle-check path by selecting iterative topological sorting.
- Add exhaustive small-graph reference checks, mutation tests, long-chain/high-degree regressions, and measurements through 100,000 nodes.

See the [0.2.2 report](docs/CHANGES-0.2.2.md) and [graph API](docs/GRAPH.md).

## 0.2.1 — Optional hybrid retrieval — November 16, 2026

- Reuse BM25, TF-IDF, exact semantic ranking, metadata filters, source entries, and deterministic top-result selection.
- Add configurable weighted reciprocal rank fusion with per-component candidate budgets and score/rank evidence.
- Keep IDs unique across component results and preserve original entry references and metadata.
- Offer an explicit provider-error fallback with a visible reason; model and vector integrity failures remain errors.
- Add rank-reference, failure, scope, extreme-configuration, and large-candidate tests and a real-model comparison.
- Preserve 0.2.0 APIs, feature defaults, and minimum toolchain boundaries.

See the [0.2.1 report](docs/CHANGES-0.2.1.md) and [hybrid API](docs/HYBRID.md).

## 0.2.0 — Optional embeddings — November 16, 2026

- Add the optional `embeddings` feature with provider-neutral batch inference, model-space validation, normalized vectors, and robust cosine similarity.
- Reuse the existing lexical index, entry storage, metadata filters, and bounded deterministic ranking for exact semantic retrieval.
- Validate and stage provider-backed batches before applying any source or vector updates.
- Add an optional local FastEmbed/E5 adapter that reads explicit files and fingerprints the complete model recipe; disable upstream downloads.
- Preserve Rust 1.89 for the core and general provider feature. The optional current ONNX adapter needs Rust 1.92.
- Add public multilingual reference cases, deterministic failure tests, examples, measured evaluation, and migration documentation.

See the [0.2.0 change report](docs/CHANGES-0.2.0.md). Hybrid fusion and the remaining roadmap stages are not part of this release.

## Repository documentation update — November 16, 2026

- Add the [follow-up 0.1.9 validation report](docs/VALIDATION-0.1.9.md), aggregate measurements, a separate registry test consumer, and public fixtures.
- Summarize the 187 published-package tests, real-corpus index checks, SQLite replay checks, and common-query scale measurements in the README.
- State the limits of lexical matching, application synchronization, scope handling, relevance evaluation, and the read-only DenkMaps investigation.
- Keep AIRust at 0.1.9. This documentation update introduces no library changes, new crate release, or DenkMaps/MCP integration.

## 0.1.9 — English and hardening — November 16, 2026

- Move project documentation and user-facing project text to English.
- Give documentation files English names and keep API contracts outside source comments.
- Remove source comments as requested.
- Validate training weights and replace saved collections atomically through private temporary files.
- Bound retained top results and prune edit-distance work while preserving deterministic ordering.
- Use private CLI runtime state, verified process identity, strict parsing, and explicit PDF overwrite.
- Add API authentication, Host/Origin checks, administrative opt-in, path confinement, and crawler limits.
- Add a configurable index benchmark and a clearly separated future roadmap.

See the [0.1.9 change report](docs/CHANGES-0.1.9.md) for implementation details and validation results.

Version artifacts: [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.1.9), [crates.io](https://crates.io/crates/airust/0.1.9).

## 0.1.8 — Knowledge library core — November 16, 2026

- Add generic knowledge entries with IDs, text, and metadata.
- Share an incrementally maintained index between BM25 and TF-IDF retrieval.
- Add text comparison, duplicate groups, and explained lexical relation suggestions.
- Add explicit search scope by entry ID and metadata.
- Disable PDF, HTTP, SQLite, and bots in the default build.
- Preserve existing agents and training formats as adapters.
- Correct Unicode limits, confidence forwarding, metadata handling, and PDF chunk boundaries.
- Make training-file merging repeatable without reading its output back as an input.
- Update dependencies within their compatible version ranges.
- Revise documentation, startup commands, dashboard text, container configuration, and tests.

See the [0.1.8 change report](docs/CHANGES-0.1.8.md) and [migration guide](docs/MIGRATION-0.1.8.md).

Published artifacts: [GitHub release](https://github.com/LEVOGNE/airust/releases/tag/v0.1.8), [crates.io](https://crates.io/crates/airust/0.1.8).

## 0.1.7 — Preserved original baseline

The supplied source contained the previous agents, PDF import, CLI, dashboard, SQLite storage, and bots. Before the core extraction, 158 unit tests and ten integration tests passed. The [original analysis](docs/ANALYSIS-0.1.7.md) describes that baseline.
