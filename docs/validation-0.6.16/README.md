# AIRust 0.6.16 validation record (in preparation)

0.6.16 follows 0.6.15. It removes avoidable work from the web terminal found by a second read-only scan (`WEBSCAN2`, [report](evidence-2026-12-04/webscan2/WEBSCAN2-8803fe3.md)), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, and no stored format changes.

## How the changes are supported

None of these changes claims a speed gain. Each is supported by a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), by a test of its own contract and by a deliberately wrong variant that the new test rejects; where older tests were also run against the variant, the hand-over names them.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| PDF upload moves the converted examples into storage and live knowledge (`PDFUPLOAD1`) | `7553d16` | four examples: 12 deep copies → 0; extra peak heap between conversion and training 32,972 → 2,912 bytes | [pdfupload1](evidence-2026-12-04/pdfupload1/handover.de.md) |
| Chat context passed only to active context agents (`CHATCTX1`) | `d8a1100` | four default agents with context: question copies 5 → 1, answer clones 5 → 0 | [chatctx1](evidence-2026-12-04/chatctx1/handover.de.md) |
| Processor input classified once before cleaning (`PROCBIN1`) | `89c084a` | ten characters of accepted text: 60 → 30 character visits | [procbin1](evidence-2026-12-04/procbin1/handover.de.md) |
| Approved bot data moved into the training example (`BOTKB1`) | `b0900b1` | already claimed entry: 6 → 0 allocations; long entry: peak heap 22,318 → 7,954 bytes | [botkb1](evidence-2026-12-04/botkb1/handover.de.md) |
| Bot pair hash computed without a joined string (`PAIRHASH1`) | `cccaf3c` | hash path 3 → 1 allocations; stored hash unchanged, pinned by a test with colons in both fields and non-ASCII text in the answer | [pairhash1](evidence-2026-12-04/pairhash1/handover.de.md) |
| Bot inverse frequencies computed in the frequency table (`BOTIDF1`) | `8468d46` | full rebuild of 64 documents: peak heap 28,967 → 28,802 bytes with repeated terms, 77,644 → 57,660 with 256 unique terms | [botidf1](evidence-2026-12-04/botidf1/handover.de.md) |

## Robustness: no partial states after write errors

Deleting a chat, a category, a vector collection or a bot ran two or three statements in separate commits, so an error in a later step could leave a chat without messages, a collection without entries, a category without assignments or a bot without its raw data. Each delete now runs in one transaction (`DELTX1`, `f749c8b`): chats, categories and collections need one commit instead of two, a bot one instead of three. With an error forced in the last step, every affected row is still there after reopening the database, where the previous code had already kept one or two steps ([deltx1](evidence-2026-12-04/deltx1/handover.de.md)).

A question with `chat_id` stored the question and the answer in two commits, so a write error on the answer left a question without answer behind an HTTP 200 reply. Both messages and the chat timestamp are now one transaction (`CHATTX1`, `b022164`): the reply is unchanged, and the history is either complete or unchanged ([chattx1](evidence-2026-12-04/chattx1/handover.de.md)).

## Not part of this version

Settings updates write each key in its own commit, and the chat settings command reports every requested change even if one write fails. One transaction would change that report; it waits for a decision.

Two further candidates of the scan stay open: the Tatoeba import (rank 6: one copy of the whole upload for the UTF-8 check and a vector of all tab columns per row) and the WebSocket console (rank 8: an intermediate JSON value per message). The scan's correctness finding, a truncation inside a UTF-8 character in the processor bot, is fixed in 0.6.13 (`UTF8TRUNC1`).

## Checks

The release gates run fresh on the release commit ([release verification](RELEASE.md)). On the branch so far:

- Quick candidate run `20261204T120529Z-d8cf3c34` on `1393da8` (`PDFUPLOAD1`, `CHATCTX1`, `PROCBIN1`, on the 0.6.15 head with `UTF8TRUNC1`): 277 default and 1,080 all-feature tests, Clippy, contracts, test control and PDF backend. The checkout had no earlier run record, so no risk-triggered short run was selected.
- Quick candidate run `20261204T123339Z-ce7920a5` on `c1fd6e3` (with `DELTX1` and `CHATTX1`): 277 default and 1,082 all-feature tests, Clippy; contracts, test control and PDF backend reused with identical inputs.
- Quick candidate run `20261204T131447Z-f7572fd2` on `50da046` (the complete 0.6.16 content with `BOTKB1`, `PAIRHASH1` and `BOTIDF1`): 277 default and 1,085 all-feature tests, format, Clippy and contracts; test control and PDF backend reused with identical inputs. No risk trigger matched the changed paths.
- Each change passed its own quick run on its own commit (hand-overs).
- **Deep checks on the candidate: skipped, with reason.** Since the 0.6.15 head `93dde4d` only files below `src/web/` changed. That code is compiled only with the `web` feature, which no Miri group (`scripts/run_miri.py`) and no fuzz target (`fuzz/Cargo.toml`) enables, so a candidate run would repeat the 0.6.15 results on unchanged code. The test control still reports every deep check as due, because its inputs are conservative at crate level; all of them run fresh on the release commit as gates.
- Public API of the candidate `9a2fd2a` against the 0.6.15 candidate `2ef4037` (rustdoc JSON with all features, nightly, from `git archive`; paths, fields, variants, trait implementations and method signatures): 3,876 items on both sides, none added, removed or changed. The release gate repeats this against 0.6.15 from crates.io.
- Example programs of the candidate `9a2fd2a` against the 0.6.15 candidate `2ef4037`, built from both sources: the 43 examples that need neither a local model nor a timing loop. 38 run without inputs; 34 of them print byte-identical output, and 4 differ only in fields that report elapsed time and are identical once those fields are masked (a second run of the 0.6.16 candidate varies in the same fields). The other 5 stop with their usage message because they need a dataset.
- Web terminal against the 0.6.15 candidate `2ef4037`, through its routes and database with a consumer built against both sources: 14 PDF uploads from the test fixtures (3 converted, 11 rejected with the same errors), the processor bot on 90 raw rows with the 160 resulting pairs added to the knowledge base twice, the bot vector rebuild, 18 searches and follow-up questions, and deletes of chats, categories, vector collections and bots, including unknown IDs. Replies, knowledge and every database table are byte-identical, except the bot vector rows, which are compared as a set of source, term and score bits: their insertion order follows a hash map with a random seed and already differs between two runs of the same build, while searches and scores do not.
- Hosted CI on the branch head `a747cfc` (GitHub Actions run `47352575148`): `./test.sh` passed on Linux and on macOS arm64, and the minimum-Rust, local-embedding, native-worker and PDF-backend jobs passed. Only `cargo package --locked` failed in both check jobs, because it resolves `airust-pdf-backend = "=0.3.6"` from crates.io, where that version is not yet published. The release gates require all jobs green on the release commit.

## Known limits

- **One host.** All counts and tests ran on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
