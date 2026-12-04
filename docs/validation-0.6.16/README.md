# AIRust 0.6.16 validation record (in preparation)

0.6.16 follows 0.6.15. It removes avoidable work from the web terminal found by a second read-only scan (`WEBSCAN2`), under the owner's decision authority of 2026-11-30. No public item is added, removed or changed, and no stored format changes.

## How the changes are supported

None of these changes claims a speed gain. Each is supported by a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), by a test of its own contract and by a deliberately wrong variant that the new test rejects; where older tests were also run against the variant, the hand-over names them.

| Change | Commit | Count (A = A2 → B) | Evidence |
| --- | --- | --- | --- |
| PDF upload moves the converted examples into storage and live knowledge (`PDFUPLOAD1`) | `7553d16` | four examples: 12 deep copies → 0; extra peak heap between conversion and training 32,972 → 2,912 bytes | [pdfupload1](evidence-2026-12-04/pdfupload1/handover.de.md) |
| Chat context passed only to active context agents (`CHATCTX1`) | `d8a1100` | four default agents with context: question copies 5 → 1, answer clones 5 → 0 | [chatctx1](evidence-2026-12-04/chatctx1/handover.de.md) |
| Processor input classified once before cleaning (`PROCBIN1`) | `89c084a` | ten characters of accepted text: 60 → 30 character visits | [procbin1](evidence-2026-12-04/procbin1/handover.de.md) |

## Not part of this version

The scan also found single commits in chat, settings and multi-step deletes. Bundling them into transactions would change which partial states remain after an error; they wait for a decision on those failure contracts.

## Checks

To be completed on the release commit. On the branch so far:

- Quick candidate run `20261204T120529Z-d8cf3c34` on `1393da8` (`PDFUPLOAD1`, `CHATCTX1`, `PROCBIN1`, on the 0.6.15 head with `UTF8TRUNC1`): 277 default and 1,080 all-feature tests, Clippy, contracts, test control and PDF backend. The checkout had no earlier run record, so no risk-triggered short run was selected.
- Each change passed its own quick run on its own commit (hand-overs).

## Known limits

- **One host.** All counts and tests ran on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
