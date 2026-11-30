# AIRust 0.6.10 validation record

0.6.10 follows 0.6.9 (`9a2e2f9`). Its changes optimize and harden what exists, under the owner's decision authority of 2026-11-30: every change keeps the public API compatible, keeps the stored formats, and every claimed gain is measured against a control.

The changes are the project's own work: the lead developer and a second automated agent implemented them, and the lead developer read every change before it was taken over. This is not independent review.

Host: Linux x86_64 (Ubuntu 26.04, 32 logical CPUs), shared with other agents.

## Process pool: an idle worker that exited is replaced (corrected)

Commit `7b99683`.

### Problem

`ProcessPool` returned a healthy worker to an idle list after a lease and handed it out again without checking it. A worker process that ended while it waited in the pool, for example because it was killed or crashed, was handed to the next caller, whose first request then failed with a connection error. The pool only retired the worker after that failure, so one caller per dead worker paid for it.

### Change

- Before an idle worker is handed out, the pool asks the operating system whether its process has exited (`Child::try_wait`, which does not block).
- An exited worker is retired: its slot is freed, it is reaped and its private model snapshot removed outside the pool lock, and waiting callers are woken. The caller then gets the next healthy idle worker or a new one within `max_workers`.
- Healthy idle workers are handed out as before.
- No public item changed. A worker that hangs without exiting is still only detected by the request timeout.
- A worker that is still exiting counts as alive, because the operating system does not report it as exited yet. The lease taken in that window fails on its first request and retires the worker, as before.

### Tests

- `an_idle_worker_that_exited_is_replaced_before_it_is_handed_out`: one worker, killed while idle; the next lease gets a new process that scores, the old one is reaped, the slot count stays at one, the snapshot directory holds exactly one copy, and the limit still rejects a second lease.
- `a_healthy_idle_worker_is_preferred_and_exited_ones_free_their_slots`: three idle workers, two of them killed; the next lease gets the healthy one, both exited ones are reaped and their slots and snapshots freed, and two further leases start new processes up to the limit.
- Both tests fail on 0.6.9: the first lease after the kill receives the dead worker. Both pass on the change, together with the 16 earlier tests of the process worker.
- Four deliberately wrong variants are detected: no check, the slot of an exited worker kept, only the first exited worker retired, retired workers not reaped. A fifth candidate variant did not compile and is not counted.
- The tests start real processes, so they are outside the Miri scope, like the other process-worker tests.

### With the real model worker

A consumer built against the change with Rust 1.92.0 ran a pool of one real worker (pinned model and ONNX Runtime) through four cycles: score 80 results, return the worker, kill it with `SIGKILL`, wait until its process has fully ended, take a new lease. Each time the pool handed out a new process, the 80 scores were bit-identical to the first worker's, there was exactly one private snapshot, and the snapshot parent was empty after the pool was dropped.

A first run of that consumer asked for the next lease as soon as the killed worker showed as a zombie, and got the dying worker back: its main thread had ended, but other threads were still exiting (`ps` state `Zl`), so the operating system did not yet report the child as exited. Waiting until the process had fully ended took 119.6 ms to 124.1 ms in the four cycles. This is the window described above, not a failure of the check.

### Cost

Not timed. The added work is one non-blocking `waitpid` call for each idle worker handed out, under the pool lock, against a model request that takes milliseconds.

## Checks

The release runs its gates on the release commit; they are listed in [RELEASE.md](RELEASE.md).
