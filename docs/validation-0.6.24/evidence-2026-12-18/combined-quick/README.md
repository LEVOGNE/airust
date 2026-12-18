# Note on the quick on the common head of 0.6.24

Quick `20261218T150344Z-ee7894bb` of the lead developer on `cb49da0` of `work-0.6.24`, the head after the adoption of `BOTERRMSG1` (`5a849a6`) and `CTLTOOL1` with `CTLEST1` (`b07dbc6`); neither candidate quick had tested the combination. It ran on 2026-12-18 from 16:03:44 to 16:24:22 with a fresh status folder, started at a host load of about 4.5 after the measuring driver of a neighbour project had not been visible for two minutes; the load stayed below 5. Host paths are replaced; otherwise the files are unchanged. `run.sh.txt` is the script that ran.

- `quick-wrapper.log`, `quick-ee7894bb.json`: exit code 0, `overall: passed`, 15 areas executed, none reused or skipped, no known failure, no termination entry. 279 default and 1,139 all-feature tests (4 ignored), 80 controller tests, 16 PDF backend tests, 106 tests of `concurrency/short`. The three new tests of `BOTERRMSG1` and the two standard-error tests of `BOTFINISH1` stand as passed in the all-feature log.
- `fuzz-<area>-short.log` with `fuzz-original-files.sha256` (checksums of the unchanged originals). Marker values `INITED` → `DONE`: lexical 974 → 3,178, knowledge 7 → 13,928, memory 2 → 72,999, MCP 5 → 4,542, model worker 2 → 2,025,320, PDF 1,519 → 3,780 in 181.7 s including corpus loading. All six searched; each log holds exactly one marker pair and no artifact line. This is no correctness proof.
- `gaps`: only the three known notes on unsafe code of the PDF backend without a Miri group.

**Limits.** This is no freeze quick: the scope of 0.6.24 is open (`BOTLOGURL1` is assigned). No deep check ran. The same lead developer adopted the changes and ran this quick: no independent review.
