# AIRust 0.6.17 validation record (in preparation)

0.6.17 follows 0.6.16. It collects changes from the read-only scan `RESTSCAN1` of the library modules that the earlier scans had not covered ([report](evidence-2026-12-04/restscan1/RESTSCAN1-50da046.md)), under the owner's decision authority of 2026-11-30. No change has been adopted yet.

## How the changes will be supported

Each change needs a deterministic count in separately built programs (A the base, A2 a separately compiled copy that must count the same, B the change), a test of its own contract that already passes on the base, and a deliberately wrong variant that the new test rejects. A candidate that makes any case worse in requested bytes or peak heap is closed without adoption.

Assigned in this order: `MATCHFIRST1` (rank 1, exact matching stops at the first match only where the current sort cannot prefer a later entry), `COVERSCOPE1` (rank 3, coverage source without a second copy of its base context), then `CURATEJSON1` (rank 2, dataset curation without discarded JSON). Ranks 4, 5, 7 and 8 stay in the report; ranks 6 and 9 touch validation boundaries and need a design first.

From `WEBSCAN2`, the settings transaction is decided (2026-12-04) and assigned as `SETTX1`: `PUT /api/settings` writes all keys of a request in one transaction and changes no key when a write fails (HTTP 500 as before); the chat `/settings` command writes its changes in one transaction and keeps its reply. The request is a map, so the order of the former single commits, and with it the partial state after an error, was arbitrary.

## Known limits

- **One host.** All counts and tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **No timing claims.**
- **Independent review** stands at 0 of 50.
