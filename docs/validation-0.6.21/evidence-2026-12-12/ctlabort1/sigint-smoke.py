import importlib.util
import json
from pathlib import Path
import shlex
import signal
import subprocess
import sys
import tempfile
import time

root = Path(sys.argv[1]).resolve()
proof = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("controller_tests", root / "tests" / "testctl_test.py")
tests = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tests)

with tempfile.TemporaryDirectory(dir=proof) as directory:
    box = tests.Sandbox(directory)
    box.area("a", ["a/**"], {"default": tests.Sandbox.config([box.counter("a", ";import time;time.sleep(30)")])})
    box.area("b", ["b/**"], {"default": tests.Sandbox.config([box.counter("b")])})
    box.commit()
    controller = box.controller()
    command = [sys.executable, "-B", str(root / "scripts" / "testctl.py"),
               "--root", str(box.root), "--state", str(box.state),
               "--plan", str(controller.plan_path), "quick"]
    print(shlex.join(command), flush=True)
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) as process:
        try:
            deadline = time.monotonic() + 10
            while not (box.counts / "a").exists():
                assert process.poll() is None, "controller exited before the first area started"
                assert time.monotonic() < deadline, "first area did not start"
                time.sleep(0.02)
            print(f"Sending SIGINT to the test's own controller PID {process.pid}", flush=True)
            process.send_signal(signal.SIGINT)
            output, _ = process.communicate(timeout=15)
            print(output, end="")
            assert process.returncode == 1, process.returncode
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
                process.communicate(timeout=40)

    paths = list((box.state / "runs").glob("*.json"))
    assert len(paths) == 1
    document = json.loads(paths[0].read_text())
    assert document["overall"] == "failed"
    assert document["termination"]["kind"] == "interrupted"
    assert [(item["key"], item["result"]) for item in document["executed"]] == [("a/default", "incomplete")]
    assert box.status()["entries"]["a/default"]["last_attempt"]["interrupted"]
    assert box.count("b") == 0
    assert not (box.state / "lock").exists()
    (proof / "sigint-smoke-report.json").write_text(json.dumps(document, indent=2, sort_keys=True) + "\n")
    print("SIGINT: exit 1, area a incomplete, area b not started, lock released")
