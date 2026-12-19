# AIRust 0.6.25 validation record (in preparation)

0.6.25 follows 0.6.24. So far it holds one correction of the memory store. No public item is added, removed or changed so far, and no stored format changes; one public function, `MemoryStore::apply_retention`, changes its behaviour in one failure case, as described below.

## Memory

- **Retention checks the whole series before it deletes (`RETPRE1`, `5c01daf`, from `dbb0716` of the analysis agent).** `MemoryStore::apply_retention` deleted the selected records one after another; when a deletion failed, the earlier deletions of the same call stayed, and the caller got an error for a store that had changed in part. Reachable was this through an exhausted revision sequence: a valid snapshot whose sequence stands at `u64::MAX - 1` admits one more deletion, and the second fails with `VersionError::Exhausted`. The function now checks every precondition before the first deletion: every selected head exists and is not deleted, the revision sequence has room for all deletions, and the change reason is valid. If one fails, the store is unchanged. Selection, order and the result of every successful call are the same.
  **Visible change:** the behaviour of a public function in a failure case, judged a correction; no public item changes. Unchanged: signatures, error categories (still `MemoryError::Version(VersionError::Exhausted)`), the snapshot format.
  Evidence: three new tests in `tests/memory.rs`: `retention_exhaustion_leaves_the_store_unchanged` (the snapshot before and after the failed call is byte-identical), `retention_can_use_the_last_two_revisions` and `retention_mixed_snapshot_oracle`; the mixed run gives the same snapshot on base and candidate (SHA-256 `6abca426…`); without the pre-check the exhaustion test fails; that test also passes under Miri with the flags of the group `memory` ([evidence](evidence-2026-12-19/retpre1/README.md)).
  **Limits:** the partial state was theoretical: it needs a revision sequence close to `u64::MAX` and was never observed in use. The pre-check costs one more pass over the IDs to delete; no run time was compared and no speed is claimed. Under Miri one targeted test ran, not the whole group.

## Checks

The release gates run fresh on the release commit; the [gate list](RELEASE.md) names them for the scope so far. On the branch so far: quick `20261219T064714Z-75a79a06` of the analysis agent on `dbb0716` with a fresh status folder, read by the lead developer: exit code 0, `overall: passed`, 15 areas executed, none reused; all six short fuzz areas searched after initialization without a finding, which is not a correctness proof. The adopted commit `5c01daf` has the same tree as `dbb0716`, so this quick counts for it as reused, not as executed. For `b45311d` it counts in 14 of its 15 areas: the inputs of `contracts` include `docs/*.md`, and `docs/SESSION-HANDOFF.md` changed, so `contracts` runs again. The three retention tests stand as passed in its all-feature log ([excerpt with the checksum of the complete log](evidence-2026-12-19/retpre1/test-all-retention-excerpt.txt)). A separate run with the `memory` feature alone on `b45311d` passed 24 tests with 1 ignored, including the three ([log](evidence-2026-12-19/retpre1/memory-feature-tests.log)). No deep check has run for 0.6.25; because `src/memory.rs` changes, the candidate deep runs are assessed when the content is fixed.

## Known limits

- **One host.** All tests run on the shared Linux x86_64 host; macOS arm64 runs in hosted CI only.
- **The terminal page is not checked in a browser** (blocking gate of 0.6.20 and 0.6.22).
- **Independent review** stands at 0 of 50.
- **Miri does not cover the unsafe code of the PDF backend.** The quick report lists three gaps: `crates/airust-pdf-backend/src/document.rs`, `ffi.rs` and `rendering/text_rasterizer.rs` are not covered by any Miri group. This is the named boundary `PDFMIRI1`, not a new gap.
