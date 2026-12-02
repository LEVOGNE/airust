# OPT06 step 2 and BOTVEC1: web vector search, insertion and bot vector rebuild

Frozen before the first timed sample. Lead developer, 2026-12-02.

## Change under test

`routes::vector_search` and `routes::add_vector_entry` read the collection through
`Database::vector_entries_for_scoring` (id, collection, content, metadata) instead of
`Database::list_vector_entries`, which also returns `embedding_json` (a dense TF-IDF vector over
the vocabulary at insertion time) and `created_at`. Scoring and the stored vector use only the
content. `created_at` is left out as well because it follows `embedding_json` in the record, and
reading it makes SQLite walk the overflow pages of the stored vector. Stored bytes, public items
and the list route are unchanged.

## Arms

- A: source `e4dd54f` (work-0.6.12 before the change), local git identity `git/a.git`.
- A2: the same commit from `git/a2.git`, compiled separately (control).
- B: candidate commit `458baf9` (OPT06 step 2 `eb37994` and BOTVEC1 on top) from `git/b.git`.

All three are linked into one release binary (rustc 1.100.1, opt-level 3, one codegen unit,
lto off, debug 1, system allocator) with features `web`. Each arm runs the public route
functions directly on its own `AppState` (empty agents, empty knowledge base, its own
`Database` connection), in a current-thread tokio runtime.

## Fixtures

Synthetic, seeded (xorshift, seed 0x9e3779b97f4a7c15), words `w<rank hex>q` with rank
`floor(20000 * u^3)`: `s100`, `s500`, `s2000` with 40 words per entry, `l500` with 300 words per
entry. Schema from `Database::open` of arm A; rows inserted in one transaction with the stored
vector computed by `compute_embedding_for_storage` over the preceding entries, which is what the
insertion route stores. Fixture files are built once and their SHA-256 recorded.

## Cells and samples

- Search (8 cells): each fixture with the query `w0q w1q w2aq` (frequent words) and the query
  `nowhere` (no known word), `top_k` 5. All arms open the same fixture file; `Database::open`
  opens it for writing and runs its start transaction, which changes nothing in a file that
  has the schema (rule 7 checks that).
- Insert (4 cells): each fixture, one new 40-word entry per round (300 words for `l500`), the
  same text for every arm in a round. Each arm writes to its own byte-identical copy of the
  fixture, made at the start of each insert cell. The route call is timed, including
  its commit; reading the stored vector for the identity check and deleting the entry happen
  outside the clock.
- State: every search sample is a complete route call that reads all rows of the collection
  from SQLite into new allocations, so no index or row set lives across samples; only the
  connection and SQLite's page cache do. Every insert sample writes one new row and its
  deletion restores the logical state outside the clock.
- Five processes. Per process one untimed warm-up per cell and arm, then 120 search rounds and
  36 insert rounds. Every round runs the arms in one of the six orders of A, A2, B; the orders
  cycle, so each order occurs equally often (20 and 6 times).
- Why these counts: an insert is dominated by its commit, which took 117 to 195 ms in ten calls
  of the size probe made before this rule. With 12 samples the median of an arm would be
  uncertain by about 5 % and the control band would fail by chance in about one run of five;
  with 36 samples and five processes the expected spread of a cell's ratio is about 2.5 %.
  Search calls are cheap (1.5 to 69 ms in the size probe), so 120 rounds cost about a minute
  per process and make p95 the seventh-largest of 120 values instead of the second-largest
  of 30.
- One additional process built with dhat 0.3.3 counts the bytes allocated by Rust code during
  one search call per cell and arm, twice per arm, after one uncounted call. Memory that SQLite
  allocates in C, where it assembles overflow pages, is not counted.

## Decision

Per process, cell and arm: the median (for an even count the mean of the two middle values)
and p95 (nearest rank, `ceil(0.95 n)`, the 114th of 120 and the 35th of 36) of the samples.
Per cell: the median over the five processes of the per-process ratios B/A and A2/A.

1. Identity: every search returns identical entry IDs, score bits, content and metadata in all
   three arms in every round, and every inserted entry stores identical `embedding_json` bytes
   in all three arms. Any difference rejects the change.
2. Control: in every search cell A2/A must lie in [0.92, 1.08] for the median and, separately,
   for p95; in every insert cell for the median (the spread MEAS1 found between separately
   compiled copies of identical code on this host). Insert p95 is the second-largest of 36
   values per process and is dominated by single slow commits, so it is reported only. A cell
   outside the band cannot be decided.
3. No regression: in every search cell B/A median at most 1.03 and p95 at most 1.08; in every
   insert cell B/A median at most 1.10, the limit this project uses for write paths, because
   the commit dominates the call.
4. Two decisions, one per route, because the two call sites are independent. The search route
   keeps the change only if all eight search cells are decided and none regresses, and rule 5
   holds. The insertion route keeps the change only if all four insert cells are decided and
   none regresses. A route that fails is put back to `list_vector_entries`; the other is not
   affected. A failed or incomplete process, an identity difference or a changed fixture fails
   both.
5. Allocation: B must not allocate more bytes per search than A in any cell. A and A2 must
   count the same bytes, and each arm the same bytes in both counts.
6. Gain claim: a speed gain is stated only for a decided search cell with B/A median at most
   0.80 and for a decided insert cell with B/A median at most 0.90, and only for the cells
   where it holds.
7. The fixture files must have the same SHA-256 after every process as before the first one.

No repetition, no removal of samples. Raw samples, fixture hashes, binary hash and the foreign
load before each process are kept.

What was known before freezing: a size probe on other fixture files (search with full rows
1.5, 11.2 and 68.8 ms for 100, 500 and 2,000 entries against 1.1, 5.8 and 23.8 ms without the
two columns; insertion phases of ten calls) shaped the cells and the gain thresholds. A
functional run of the preceding build (30 search and 12 insert rounds, rebuild cells of 5 and
15 items) passed every identity assertion; its samples were not read, only its exit codes and
the size of its files. The frozen programs differ from that build in these constants and run
for the first time in the control pilot below. An independent review of rule, program, driver
and evaluation by a second instance of the lead developer (read-only, 2026-12-02) found no
arm preference; its points on the manifest, this paragraph, the error output, the completeness
checks and the pilot are worked in.

## Control pilot before the main series

Separately compiled copies of identical code can differ through code placement, and such an
offset is the same in every process of one binary, so more rounds or processes do not average
it out. Before the main series, one process of the frozen timing program (`run`, process
number 100, its own work folder) and one run of the frozen counting program are evaluated by
`pilot.py`, which skips every line of arm B before parsing it.

- The pilot passes if in every search cell the median ratio A2/A lies in [0.92, 1.08], every
  arm line count is as in this rule, and for every counted cell A and A2 counted the same
  bytes in both counts.
- p95 ratios of the search cells and the median ratios of the insert cells are printed but not
  judged: one process holds too few samples for the seventh-largest value and for a call that
  a commit dominates.
- If the pilot fails, the main series does not start, and the method is decided anew before
  any sample of B is read. If it passes, the main series runs with the same files, unchanged.
  The pilot's samples are not part of the decision.

## BOTVEC1: bot vector rebuild in one transaction

Change: `VectorDB::rebuild_all` used to delete the `vectors` table in one commit and then insert
every row in a commit of its own; a failure left a partial table. B computes the rows as before
and writes the deletion and all insertions in one immediate transaction; on failure the previous
rows stay. Adoption rests on the module tests (same rows as the row-by-row rebuild, previous rows
kept on a forced failure). The timing below decides only whether a speed gain may be stated.

- Cells: approved data of 4 and 8 items (8-word input, 24-word output, seeded), each arm with
  its own database file in the work folder, the same items in every arm.
- One process after the five OPT06 processes: one untimed rebuild per arm, then 6 timed rebuilds
  per arm and cell, the arms in the six orders of A, A2, B. (Cut before freezing from 5 and 15
  items after the functional run took 24 minutes for this part; its timings were not read.)
- Identity: after every rebuild the sorted rows (source, term, score bits) and the returned counts
  are identical in all arms. Any difference rejects the change.
- Control: A2/A median in [0.85, 1.15] (each A rebuild consists of one commit per row on this
  host's disk). Outside, no speed statement is made.
- Gain claim: B/A median at most 0.50.
- Separation: a failure or timeout of the rebuild process decides nothing about OPT06 step 2; an
  identity difference in it rejects BOTVEC1, a timeout only withholds the speed statement.
