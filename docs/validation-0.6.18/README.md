# AIRust 0.6.18 validation record (in preparation)

0.6.18 follows 0.6.17. It collects changes from the read-only scan `RESTSCAN2` by the analysis agent (on `865a8d8`, with the `HYBRIDCTX3` pass up to `a6af5c5` taken into account), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, and no stored format changes.

Each change needs a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), a test of its own contract that already passes on the base, and a deliberately wrong variant that the new test rejects. A candidate that makes any case worse in requested bytes or peak heap is closed without adoption.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Context assembly builds its ranker options with the effective scope (`CTXOPTS1`) | `8241726` | 1,024 filter IDs with large metadata: per mode 1,024 ID copies and 8,197 metadata bytes fewer; peak heap lexical 195,759 → 132,946 bytes, semantic 195,767 → 131,484, hybrid unchanged at 200,045; 42 cases byte-identical | [ctxopts1](evidence-2026-12-10/ctxopts1/handover.de.md) |
| Bounded fuzzy distance sizes its rows by the shorter string (`FUZZYROWS1`) | `56cae41` | 128 against 192 characters in `MatchAgent`: peak heap 5,216 → 4,192 bytes; `match_controlled` already did this and counts the same; 36 cases with equal hits and score bits | [fuzzyrows1](evidence-2026-12-10/fuzzyrows1/handover.de.md) |

Both option types are rebuilt from a complete struct literal, so a field added later cannot be forgotten without a compile error. The distance is symmetric; its new test compares both argument orders against the unbounded reference for multi-byte text at the limits 0, one below, exact and one above.

Excerpt trimming normalizes each word once for all query terms (`CTXEXCERPT1`, `ae6d95c`). The base count showed the cost: for a text of 6,001 words with the match at its end, the normalization iterator ran 6,001 times for one query term and 192,001 times for 32 terms ([base count](evidence-2026-12-10/ctxexcerpt1/handover.de.md)). The terms are now a sorted list that is narrowed byte by byte while a word is normalized once: 6,001 calls for 32 terms, 5,677 instead of 6,893 bytes requested, peak heap unchanged at 2,527 bytes; with the match at the start one call as before. All 20 outputs of A, A2 and B are byte-identical and no case is worse ([hand-over](evidence-2026-12-10/ctxexcerpt1/change/handover.de.md), [oracle](evidence-2026-12-10/ctxexcerpt1/change/oracle.de.md)). The analysis agent's test pins the first matching word in text order (a term that sorts later but occurs earlier) and exact UTF-8 bounds. The lead developer added a test for terms that are prefixes of each other (`4cb59f5`): it passes on the code before the change and fails for two deliberately wrong variants of the narrowing; its first draft did not reach the excerpt search for the negative cases and was corrected before it was counted.

Web terminal, the two candidates that `WEBSCAN2` had left open:

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| Tatoeba import parses the upload in place (`TATOEBA1`) | `cd65dae` | 200,000 skipped rows: 200,001 → 0 parser allocations; seven cases byte-identical, including the row limit and the order of the UTF-8 error | [tatoeba1](evidence-2026-12-10/tatoeba1/handover.de.md) |
| Console frames serialized from borrowed entries (`WSCONSOLE1`) | `1358163` | history of 500 entries on a new connection: peak heap 429,186 → 65,536 bytes; 16 cases with byte-identical frames | [wsconsole1](evidence-2026-12-10/wsconsole1/handover.de.md) |

The console frames keep the field order that `serde_json::json!` produced: sorted keys by default, insertion order when a dependent crate enables `serde_json/preserve_order`; both builds were compared. Lock release and subscription order are untouched.

Counted and set aside: `RERANKVEC1`. In a lab program one score vector instead of an `Option<f64>` per document halves 16,384 to 8,192 bytes for 1,024 scores, with one allocation either way ([count](evidence-2026-12-10/rerankvec1/handover.de.md)). The count starts after model inference, beside which 8 KiB do not matter, and the change would need an internal marker value among the scores; it is not scheduled.

## Checks

The release gates run fresh on the release commit. On the branch so far:

- Quick candidate run `20261210T221554Z-3b0ac87c` on `66b6c95` (with `CTXOPTS1` and `FUZZYROWS1`): format, Clippy, 279 default and 1,097 all-feature tests, contracts, test control and PDF backend, every check executed in this fresh checkout; without an earlier run record no risk-triggered short run was selected.
- Quick candidate run `20261210T222947Z-8547a60c` on `c94832c` (with `CTXEXCERPT1` and the prefix-term test; the later commit adds documentation only): format, Clippy, 279 default and 1,099 all-feature tests and contracts; test control and PDF backend reused.
- Quick candidate run `20261210T230427Z-dfbaab94` on `d982b52` (the complete content with `TATOEBA1` and `WSCONSOLE1`): format, Clippy, 279 default and 1,101 all-feature tests; contracts, test control and PDF backend reused. The content is frozen here.
- Deep checks on `d982b52`, each in an isolated worktree, all passed: all 14 Miri groups with 153 tests (`20261210T230837Z-a904f9af`); deep fuzzing of all six targets without a crash or artifact within the budgets, which is not a correctness proof (`20261211T001046Z-a2aeb33d`: knowledge 1,202 s with 97,655 executions, lexical 1,201 s with 43,998, MCP 601 s with 47,933, memory 1,201 s with 470,132, model worker 901 s with 23,036,441; `20261211T013731Z-72680175`: PDF 1,501 s with 32,908); the repeated concurrency suite (`20261211T020533Z-60f30932`) and the stress example (`20261211T021422Z-1790a31b`).
- Each adopted change passed its own quick run on its own commit (hand-overs).

## Known limits

- **One host.** All counts and tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
