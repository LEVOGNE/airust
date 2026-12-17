# Note on the CTLFUZZ2 evidence

`handover.de.md` is the analysis agent's hand-over with host paths replaced, otherwise unchanged; `original-files.sha256` lists the checksums of its local evidence folder (the SHA-256 of that list is `d9fb7ca344d1c28411a65d5dc5d7fb040e0aa31eb7b521ff80ae74fa9fd1f7f2`; the lead developer checked 24 of 24 in the review thread). Versioned from that folder, with host paths replaced: `candidate.diff`, `quick.log` with `quick-14e1095c.json` (quick `20261217T113945Z-14e1095c` on `7aceb11`, fresh status, exit code 0, 15 areas executed), `host-load.log` and the six fuzz area logs `fuzz-<area>-short.log`.

Marker values of that quick, `INITED` → `DONE`: PDF 1,519 → 3,681 in 181.3 s including corpus loading, lexical 974 → 2,013, knowledge 7 → 3,509, MCP 5 → 2,829, memory 2 → 57,209, model worker 2 → 1,642,609. All six searched; no area log shows an artifact line.

Adoption: `7aceb11` applied unchanged as `2728dca` on `work-0.6.23`; `docs/testplan.json` and `docs/TESTPLAN.md` are the only changed files, `scripts/testctl.py` is untouched.

**Limits.** That run started at a host load of 4.44. Under high load, loading the corpus can use up the 180 s again; the control then reports "corpus replay only" and the area stands in `gaps`. The estimate of the area in the test plan (300 s) was not raised; the area took 376.6 s with its build in this quick (`CTLEST1`, open). Reading the evidence and adopting the change were done by the same lead developer: no independent review.
