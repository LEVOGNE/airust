# Wrapper logs of the two candidate deep blocks (2026-12-13)

`candidate-stress.log` and `candidate-concurrency.log` are the complete output of the two commands run on `707ce88`, each followed by two lines that the wrapper appended: `exit <code>` of the command, and the output of `ls .testctl/lock .testctl/worktrees` directly after it (the lock file is reported as missing and the worktree folder is listed empty). Host paths are replaced by placeholders. The command was, per block:

`ionice -c2 -n7 nice -n 19 uv run --no-project timeout --signal=INT 112m python3 -B scripts/testctl.py nightly --rev 707ce88 --focus <stress|concurrency> --budget-minutes 60`, with `CARGO_BUILD_JOBS=4`.

`candidate2-stress.log` and `candidate2-concurrency.log` are the same two commands repeated on `aae5f02` after `CTLSTATUS1` changed the test control again.

`candidate3-stress.log` and `candidate3-concurrency.log` are the same two commands repeated on `2a6a1d4` after `CTLBASE1`.

The area logs and JSON reports of the test control stay in the local `.testctl` folder and are not versioned.
