# Note on the BOTERRMSG1 evidence

`handover.de.md` is the analysis agent's hand-over with host paths replaced, otherwise unchanged; `original-files.sha256` lists the checksums of its local evidence folder (the SHA-256 of that list is `d2cd39d85343b5370745d6a580691bbe909a973fe67ba59b4a0ebb32db4ece05`; the lead developer checked 34 of 34 in the review thread). Versioned from that folder, with host paths replaced: `candidate.diff`; the three red probes `red-scheduler`, `red-route` and `red-status` as diff and log (the classifier switched off in the scheduler, switched off in the route, the status comparison widened to a prefix; each ends with exit code 101 and the intended test failing); `quick.log` with `quick-8958db09.json` (quick `20261218T141228Z-8958db09` on `8511361`, fresh status, exit code 0, 15 areas executed, started at a host load of 1.1); `host-load.log`; the six fuzz area logs.

Marker values of that quick, `INITED` → `DONE`: lexical 974 → 3,105, knowledge 7 → 16,952, memory 2 → 55,689, MCP 5 → 3,260, model worker 2 → 1,674,222, PDF 1,519 → 3,841. All six searched; this is no correctness proof.

Adoption: `8511361` applied as `5a849a6` on `work-0.6.24`, which starts at the same parent `ee6efe0`; the two commits have the same tree (`c5bd9c5a`), so the quick above ran on exactly the adopted content and was not repeated.

**Limits.** The diff was read, the red probes were run and the quick was read by the lead developer in the review thread, and the same lead developer adopted the change: no independent review.
