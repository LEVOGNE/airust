# Evidence for the MCP Registry branch (2026-12-15)

- `registry-2026-12-15T2000Z/`: the first lookup of the public registry API. The two stored answers and the calls; the HTTP status of the first lookup was printed only, the control search was not stored.
- `registry-recheck/`: the same three calls repeated at 22:52 UTC with each URL, status and stored answer in `calls.txt`: the search for `airust` returns no server, the direct lookup of `io.github.LEVOGNE/airust` answers 404 `Server not found`, the control search returns two servers.
- `quick-646f1e9.log`, `quick-646f1e9.json`: quick candidate run `20261215T200133Z-d1313f04` on `646f1e9` after the guard change. The log has the run output and the line `exit 0`, but no line with the invoking HEAD; the report names the candidate.
- `quick-eb9b53e.log`, `quick-eb9b53e.json`, `contracts-eb9b53e.log`: quick candidate run `20261215T225235Z-7c9c7a62` on `eb9b53e` with the new test module. The wrapper log starts with the invoking HEAD, a clean checkout and the SHA-256 of the controller and the plan, and ends with `exit 0`; `contracts` ran the eight tests of `tests/check_support_test.py`.

Both runs used the controller of 0.6.12, which has no `termination` field; their reports have no entry in `gaps`, and the exit code is 0. Host paths are replaced by placeholders.
