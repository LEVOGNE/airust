# AIRust 0.6.4 scope: memory lifecycle

Status: **approved by the user on 2026-11-28** ("alle so"): feature `memory`, default conflict policy `Report`, retention as versioned deletion, caller-supplied clock, 0.6.4 takes the record-level part of the 0.7.0 pipeline and observability moves to 0.6.5. The criteria in section 6 are frozen from this approval. They then follow the same rules as [0.6.3](../validation-0.6.3/CRITERIA.md): fixed before testing, failures recorded, no threshold changes after results.

## 1. Problem

AIRust can store, version and retrieve knowledge. It cannot yet answer three questions as one coherent, checkable process:

1. What does it keep, and when may something be removed?
2. Which retrieved knowledge is out of date because its source has changed?
3. Which stored statements contradict each other?

The goal of 0.6.4 is to connect existing building blocks into one optional memory lifecycle with explicit, testable rules. It is not a new engine, it does not judge truth, and it does not extract facts from text.

## 2. Inventory of existing building blocks

| Need | Existing API | What it already does | Gap |
| --- | --- | --- | --- |
| Durable records with history | `versioning::VersionedIndex` | Revisions, optimistic `ExpectedRevision`, tombstones, `restore`, bounded history journal, `ChangeMetadata` (actor, reason, JSON), versioned JSON format 1 | No provenance per record and no retention rule; history counts records, not bytes |
| Source identity | `documents::DocumentSnapshot` (`revision()`, `verify_source`) | Source revision hash and byte-exact passages | Records do not point to the source revision they were derived from |
| Detecting stale derivations | `evidence_freshness` (`SourceVersion`, `EvidenceView`, `capture_evidence`, `verify_evidence`) | Per proof: Current, Stale, Missing or NotAllowed when facts, rules or sources change | Works on reasoning proofs, not on ordinary stored records or search results |
| Contradictions | `reasoning` (`Statement`, `Fact`, `Conflict`) | Explicit positive/negative opposites appear as conflict pairs; both stay visible, no winner is chosen | No conflict for **single-valued** properties (same subject and predicate, different object); no check at write time |
| Bounded execution | `execution::WorkControl` | Deadlines and cancellation | — |

Everything above is optional and outside the default feature set. 0.6.4 must keep it that way.

## 3. Definitions

- **Memory record.** A `KnowledgeEntry` held in a `VersionedIndex` plus a **provenance** list.
  - Each provenance item is `(source_id, source_version)`, for example a document revision hash.
  - A record may carry **claims**: zero or more `reasoning::Statement` values (subject, predicate, object, negative) that the *caller* supplies.
  - AIRust never infers claims from text.
- **Retention.** A caller-declared policy decides which records are removed.
  - The policy uses a maximum record count and/or a maximum age against a caller-supplied clock, and exempts pinned records.
  - A removal is a `versioning` deletion with reason `retention`. It is reported by ID and never silent.
  - There is no automatic background deletion. Retention runs only when the caller calls it, and a dry run is available.
- **Stale.** A record is *stale* when any of its provenance sources has a different version in the caller-supplied current source catalog. It is *missing-source* when a source is absent.
  - A record without provenance is *unverifiable*, never *current*.
  - Staleness is reported, never repaired automatically.
- **Conflict.** Two claims conflict when either:
  - (a) they are explicit opposites (same statement, opposite `negative`, as in `reasoning`); or
  - (b) the predicate is declared **single-valued** by the caller, and the claims have the same subject and predicate but different objects.
  - Free-text contradictions without claims are out of scope.

## 4. Proposed design (subject to review)

The design is one new optional feature, `memory`. It depends on `versioning`, `reasoning` and `evidence-freshness`, and adds no new crate dependency.

- **`MemoryStore`** wraps `VersionedIndex`. `remember(entry, provenance, claims, expected, change)` returns `RememberOutcome { revision, conflicts }`.
- **`ConflictPolicy`** is chosen by the caller:
  - `Report`: store, and return the conflicts.
  - `Reject`: do not store when a conflict exists.
  - `SupersedeOlder`: store; the caller explicitly marks older conflicting claims as superseded. They are kept in history and stay visible as superseded.

  Single-valued predicates are declared in the policy. The policy decides; the library never picks a winner silently.
- **`RetentionPolicy { max_records, max_age, pinned }`** is applied with `apply_retention(now, dry_run)`, which returns a `RetentionReport` of removed and kept IDs, with reasons.
- **Freshness.** `freshness(&SourceCatalog)` returns, per record, `Current`, `Stale { changed }`, `MissingSource` or `Unverifiable`. `search_with_status(query, limit, &SourceCatalog)` returns the existing search hits, each annotated with that status. Ranking is unchanged.
- **Persistence.** Bounded, versioned JSON (format 1) extends the versioned snapshot with provenance, claims and superseded markers. Import validates everything and rejects unknown fields and inconsistencies.
- **Bounds.** There are explicit limits on provenance items and claims per record, claim text bytes, single-valued predicates and total records. All operations are synchronous, and `WorkControl` is supported for long passes.

## 5. Non-goals for 0.6.4

The following are not part of 0.6.4:

- Extracting claims or facts from natural language, or detecting contradictions with a language model. That could be a later, optional and measured step.
- Deciding real-world truth, or choosing a winner without a caller policy.
- Background jobs, file watchers or automatic deletion.
- Integration with MCP or the pilot. A read-only status field in MCP results may follow in a later version.
- Embedding refresh, graph sidecars or database synchronization. These remain caller-owned, as in `versioning`.

## 6. Acceptance criteria (frozen on approval)

- **M1 — no silent loss.**
  - On a fixed fixture of 10,000 records with seeded pinned and unpinned records, every record removed by retention appears in the `RetentionReport` and in the version history with reason `retention`.
  - Pinned records are never removed.
  - A dry run changes nothing, byte for byte in JSON.
- **M2 — conflicts.**
  - On a fixed fixture with 500 seeded conflicts (explicit opposites and single-valued) and 500 non-conflicting multi-valued pairs: 100 % of the seeded conflicts are reported and 0 false conflicts occur.
  - `Reject` stores nothing on conflict.
  - `SupersedeOlder` keeps all superseded claims in history.
- **M3 — staleness.**
  - On a fixed fixture where 1,000 of 10,000 records have changed sources and 100 have removed sources: 100 % are reported as `Stale` or `MissingSource`, and 0 unchanged records are reported as stale.
  - Records without provenance are always `Unverifiable`.
- **M4 — robustness.**
  - Property tests over random operation sequences preserve the invariants (no lost records, history consistency and the conflict set).
  - A JSON round trip is identical, and corrupted or oversized input is rejected.
  - A new libFuzzer target for memory JSON and a Miri group pass within their budgets.
- **M5 — cost, measured against plain `VersionedIndex` on the same records and host, without foreign load (as in 0.6.3 R1):**
  - `remember` p95 is at most 1.25× `upsert` p95 for records without claims, and at most 2× with 4 claims each.
  - Memory for 100,000 records with 1 provenance item each is at most 1.5× that of the plain index.
  - `freshness` over 100,000 records takes at most 1 s p95, and `apply_retention` over 100,000 records at most 1 s p95.
- **M6 — compatibility.**
  - Default features stay empty, existing APIs are unchanged, and the minimum Rust versions stay the same.
  - The full test control passes.

**Not a gate, reported separately:** whether stale-aware memory improves the answers of a local LLM. That is measured in the planned Ollama comparison on authored questions, clearly labelled. It is not an independent quality result; that gate remains 0/50.

## 7. Decisions (approved 2026-11-28)

1. **Feature name.** `memory`, or another name?
2. **Default conflict policy.** `Report` is the proposal; `Reject` and `SupersedeOlder` are opt-in.
3. **Retention action.** A versioned deletion that keeps history is the proposal. The alternative is a separate archive.
4. **Clock.** Always caller-supplied (proposal), or an optional system clock?
5. **Roadmap.** Accept that 0.6.4 takes over the record-level part of the 0.7.0 "knowledge pipeline", and that observability moves to 0.6.5?

## Amendment 1 (2026-11-28, approved by the user, applies only to runs after this point)

M5.2 originally required `remember` with 4 claims to stay within 2× of the plain `upsert` p95. It failed in runs 1 to 3 (3.944, 2.814, 2.754). Those failures remain recorded under the original wording.

A ratio against an intentionally cheap baseline (about 2.9 µs) does not reflect the cost an application cares about: four conflict lookups and four index entries per record. From this amendment on, M5.2 reads:

- **M5.2 (amended):** `remember` with 4 claims per record has a pooled p95 of at most **20 µs per record**, using the same benchmark design, host rule and estimator as runs 1 to 3.

All other criteria are unchanged.
