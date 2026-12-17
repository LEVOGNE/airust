# Note on the lead developer's own checks

Run on 2026-12-17 from 09:43:43 to 10:18:57 on `47a541f` of `work-0.6.23`, which differs from the adopted commits of `PROCCLAIM1`, `BOTSTOP1` and `CTLFUZZ1` in documentation only. Host paths are replaced (`<repo>`, `<lab>`); otherwise the files are unchanged. `run.sh.txt` is the script that ran, `probe.py` holds the five mutations.

- `start.log`: commit, clean tree, toolchain and load at the start.
- `controller.log`: 75 controller tests, all passing.
- `green.log`, `green-after.log`: the bot tests (`cargo test --locked --features web --lib web::bots::`) before and after the red probes, 28 passed and one ignored each time; `restored.diff` is empty, so the bot folder of the copy equals the branch again.
- `red-<case>.diff` and `red-<case>.log`: one mutation each on a copy of the source, with the tests that have to fail. `claim` (2 failed), `procstop`, `lock`, `panic`, `crawlstop` (1 failed each). The line `error: test failed` is Cargo's summary; no probe failed to compile.
- `quick-wrapper.log`, `quick-3f9eb77f.json`: quick `20261217T084731Z-3f9eb77f` with a fresh status folder, exit code 0, 15 areas executed, none reused. The PDF area replayed its corpus only and stands in `gaps`.
- `fuzz-<area>-short.log`: the six fuzz area logs of that quick from its status folder, with host paths replaced; `fuzz-original-files.sha256` lists the checksums of the unchanged originals. The marker values `INITED` → `DONE` can be read from them: lexical 974 → 3,073, knowledge 7 → 7,578, memory 2 → 29,203, MCP 5 → 4,299, model worker 2 → 1,616,930, PDF 1,519 → 1,519 (corpus replay only, 97.6 s).
- `summary.log`: exit codes and result lines in order.

**Limits.** The probes are the lead developer's own choice and mutate one place each; they show that the named tests notice these mutations, not that the tests are complete. During the quick, tests of a neighbour project drove the minute load of the shared host above 100; run times in these logs say nothing about speed. The same agent adopted the changes and ran these checks: this is no independent review.
