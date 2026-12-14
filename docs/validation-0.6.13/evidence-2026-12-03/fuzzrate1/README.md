# Note on the FUZZRATE1 evidence (added 2026-12-15)

This folder was added after a status comparison found that `FUZZRATE1` had no evidence folder, although the record says the hand-overs are kept one folder per change. The files are copies from the analysis agent's local evidence folder of 2026-12-03 with host paths replaced; `original-files.sha256` lists the checksums of the originals, and `rot-test.rs.txt` is the original `rot-test.rs` under another name, chosen so that no tool takes the fragment for a Rust source file of the repository; the package rule did not require it.

- `handover.de.md`, `commit.txt`: the hand-over and the commit (`687c2ee`, adopted unchanged as `99d6953`).
- Red probe: `rot.diff`, `rot-test.rs.txt`, `rot.log` (a variant in which the bounded save reports success without writing fails the new check), `ruecknahme.log` and `test-kandidat.log` (the check passes after the variant is taken back). The variant was not run against the old tests.
- Quick `20261203T221354Z-5dbb8b6f` on `687c2ee`: `quick-kandidat-run.json`, `quick-kandidat-summary.log`, `fuzz-knowledge-short.log`, and `quick-basis-run.json` for the three reused areas.
- Miri group `training-properties`: `miri-training-properties-report.json` and `miri-training-properties.log`.

Two limits of this evidence: the quick report says passed, but its summary log holds no exit line of a wrapper, because it predates the receipt rule of 2026-12-12; and no controlled comparison of throughput was run, as the hand-over says itself.
