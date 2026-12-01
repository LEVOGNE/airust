# SIZE1: web binary size and idle memory on Linux (rule, frozen before the first sample)

Question: what are the stripped size and the idle resident memory of the `airust` web server on the Linux host, so that the README can state Linux figures next to the macOS arm64 ones?

- Source: the commit named in `identity.txt`, from `git archive`, built with the project toolchain: `cargo build --release --locked --features web --bin airust` in its own target directory. The binary is copied and stripped with `/usr/bin/strip`; its size in bytes is the reported binary size.
- Five processes, one at a time. Each starts the stripped binary in a new empty working directory with its own `AIRUST_RUNTIME_DIR`, as `airust --port 21600` (console 21601), bound to 127.0.0.1.
- Per process: wait until `GET /` answers 200 (at most 120 s), load `/` once, wait 30 s, read `VmRSS` and `VmHWM` from `/proc/<pid>/status`, then stop the server with SIGTERM and wait for it (at most 10 s, then SIGKILL, which marks the process invalid). The time until the first 200 is recorded, not judged.
- Reported: binary size, median, minimum and maximum of `VmRSS` over the five processes, `VmHWM`, the 1-minute load before each process. All five processes must be valid; otherwise the series is not used for a README figure.
- Use: if valid, the README states the Linux figures as measured for this commit next to the macOS figures, rounded to the nearest MB. RSS is not a time measurement; other processes may run, and their load is recorded.
- One series, nothing repeated.

## Version 2 (before any value was seen)

Version 1 (`fassung-1/`, frozen 2026-12-01T22:00:45Z) started all five processes, but the server refused to start: the measuring script created the runtime directory with default permissions, and the server requires 0700 (`Runtime directory must have private permissions (0700)`, seen in one manual start with no measurement). No process answered, no value was recorded, and the outer wrapper ended the series after 600 s. Version 2 changes only the script: the runtime directory is created with mode 0700, and each process keeps its standard error. Everything else stays as above. The aborted run is kept in `fassung-1/run-1-aborted`.
