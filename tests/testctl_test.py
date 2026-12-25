import contextlib
import hashlib
import importlib.util
import io
import itertools
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("testctl", ROOT / "scripts" / "testctl.py")
testctl = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(testctl)


class FixedClock(testctl.Clock):
    def __init__(self):
        self.moment = datetime(2026, 11, 26, 12, 0, tzinfo=timezone.utc)

    def now(self):
        return self.moment

    def advance(self, days):
        self.moment += timedelta(days=days)


class Sandbox:
    def __init__(self, directory):
        self.root = Path(directory) / "repo"
        self.counts = Path(directory) / "counts"
        self.state = Path(directory) / "state"
        self.root.mkdir()
        self.counts.mkdir()
        self.clock = FixedClock()
        self.git("init", "-q")
        (self.root / ".gitignore").write_text("ignored/\n")
        self.write("a/input.txt", "a1")
        self.write("b/input.txt", "b1")
        self.write("flag", "0")
        self.write("src/lib.rs", "fn main() {}\n")
        self.areas = []
        self.budgets = {}

    def git(self, *args):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", *args], cwd=self.root, check=True, capture_output=True)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "fixture")

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def counter(self, name, extra=""):
        target = self.counts / name
        code = f"import pathlib;p=pathlib.Path({str(target)!r});p.write_text(str(int(p.read_text()) + 1 if p.exists() else 1)){extra}"
        return ["{python}", "-c", code]

    def count(self, name):
        target = self.counts / name
        return int(target.read_text()) if target.exists() else 0

    def area(self, identifier, inputs, configs, kind="check", profiles=("quick", "full"), triggers=None):
        raw = {"id": identifier, "purpose": identifier, "kind": kind, "toolchain": None, "profiles": list(profiles),
               "inputs": inputs, "configs": configs}
        if triggers:
            raw["triggers"] = triggers
        self.areas.append(raw)

    @staticmethod
    def config(commands, **extra):
        return dict({"commands": commands, "timeout_seconds": 30, "estimate_seconds": 1}, **extra)

    def controller(self):
        plan = {"format_version": 1, "host_triple": "test-host",
                "budgets": dict({"quick_target_seconds": 300, "nightly_minutes": 90, "full_deep_minutes": 120, "starvation_factor": 2},
                                **self.budgets),
                "input_groups": {"all": ["**"]}, "areas": self.areas}
        plan_path = self.root.parent / "plan.json"
        plan_path.write_text(json.dumps(plan))
        doc = self.root.parent / "TESTPLAN.md"
        if not doc.exists():
            doc.write_text(f"intro\n{testctl.DOC_START}\n{testctl.DOC_END}\n")
        return testctl.Controller(self.root, self.state, plan_path, doc, self.clock)

    def run(self, profile, **options):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = self.controller().run_profile(profile, **options)
        reports = sorted((self.state / "runs").glob("*.json"), key=lambda p: p.stat().st_mtime_ns)
        return code, json.loads(reports[-1].read_text()), output.getvalue()

    def status(self):
        return json.loads((self.state / "status.json").read_text())


class TestControllerSelection(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.box = Sandbox(self.directory.name)

    def tearDown(self):
        self.directory.cleanup()

    def keys(self, items):
        return sorted(item["key"] for item in items)

    def test_identical_inputs_are_reused_and_reported_as_reused(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        code, first, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(first["executed"]), ["a/default"])
        code, second, text = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(second["executed"], [])
        self.assertEqual(self.keys(second["reused"]), ["a/default"])
        self.assertEqual(second["reused"][0]["from_run"], first["run_id"])
        self.assertIn("REUSED", text)
        self.assertEqual(self.box.count("a"), 1)

    def test_only_areas_with_changed_relevant_inputs_execute_again(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.area("b", ["b/**"], {"default": Sandbox.config([self.box.counter("b")])})
        self.box.run("quick")
        self.box.write("a/input.txt", "a2")
        _, report, _ = self.box.run("quick")
        self.assertEqual(self.keys(report["executed"]), ["a/default"])
        self.assertEqual(self.keys(report["reused"]), ["b/default"])
        self.box.write("unrelated.txt", "x")
        _, report, _ = self.box.run("quick")
        self.assertEqual(report["executed"], [])

    def test_same_content_with_new_timestamp_is_still_reused(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.run("quick")
        path = self.box.root / "a/input.txt"
        os.utime(path, (1, 1))
        _, report, _ = self.box.run("quick")
        self.assertEqual(self.keys(report["reused"]), ["a/default"])

    def test_failure_is_never_green_and_reruns_until_fixed(self):
        failing = ["{python}", "-c", "import sys;sys.exit(int(open('flag').read()))"]
        self.box.write("flag", "3")
        self.box.area("gate", ["flag"], {"default": Sandbox.config([failing])})
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"][0]["result"], "failed")
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 1)
        self.assertEqual(report["reused"], [])
        self.assertEqual(len(report["executed"]), 1)
        self.assertNotIn("last_success", self.box.status()["entries"]["gate/default"])
        self.box.write("flag", "0")
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(report["executed"][0]["result"], "passed")

    def test_corrupt_status_is_preserved_and_nothing_is_reused(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.run("quick")
        (self.box.state / "status.json").write_text("{broken")
        _, report, _ = self.box.run("quick")
        self.assertEqual(self.keys(report["executed"]), ["a/default"])
        self.assertTrue(any("unreadable" in note for note in report["notes"]))
        self.assertTrue(list(self.box.state.glob("status.corrupt-*.json")))
        self.assertEqual(self.box.count("a"), 2)

    def test_parallel_runs_are_refused_and_stale_locks_recovered(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        controller = self.box.controller()
        lock = testctl.Lock(self.box.state / "lock")
        lock.acquire()
        with self.assertRaises(testctl.ControllerError):
            controller.run_profile("quick")
        lock.release()
        dead = subprocess.Popen([sys.executable, "-c", "pass"])
        dead.wait()
        (self.box.state / "lock").write_text(json.dumps({"pid": dead.pid, "host": testctl.socket.gethostname()}))
        code, _, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertFalse((self.box.state / "lock").exists())

    def test_timeout_is_incomplete_and_not_success(self):
        sleeper = ["{python}", "-c", "import time;time.sleep(30)"]
        self.box.area("slow", ["a/**"], {"default": dict(Sandbox.config([sleeper]), timeout_seconds=1)})
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"][0]["result"], "incomplete")
        self.assertNotIn("last_success", self.box.status()["entries"]["slow/default"])

    def test_missing_executable_is_unavailable_not_passed(self):
        self.box.area("tool", ["a/**"], {"default": Sandbox.config([["airust-missing-tool-for-test"]])})
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"][0]["result"], "unavailable")

    def test_zero_executed_tests_fail_the_guard(self):
        empty = ["{python}", "-c", "print('test result: ok. 0 passed; 0 failed; 0 ignored')"]
        real = ["{python}", "-c", "print('test result: ok. 3 passed; 0 failed; 1 ignored')"]
        self.box.area("empty", ["a/**"], {"default": Sandbox.config([empty])}, kind="test")
        self.box.area("real", ["b/**"], {"default": Sandbox.config([real])}, kind="test")
        code, report, _ = self.box.run("quick")
        results = {item["key"]: item for item in report["executed"]}
        self.assertEqual(code, 1)
        self.assertEqual(results["empty/default"]["result"], "failed")
        self.assertIn("guard", results["empty/default"])
        self.assertEqual(results["real/default"]["result"], "passed")
        self.assertEqual(results["real/default"]["tests"], {"passed": 3, "failed": 0, "ignored": 1})

    def test_risk_triggers_run_short_checks_only_for_matching_changes(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.area("parser", ["**"], {"short": Sandbox.config([self.box.counter("short")], deterministic=False),
                                         "deep": Sandbox.config([self.box.counter("deep")], deterministic=False, max_age_days=7)},
                      kind="stress", profiles=("nightly",), triggers=["src/parser.rs"])
        self.box.commit()
        self.box.run("quick")
        self.assertEqual(self.box.count("short"), 0)
        self.box.write("a/input.txt", "a2")
        self.box.run("quick")
        self.assertEqual(self.box.count("short"), 0)
        self.box.write("src/parser.rs", "fn parse() {}\n")
        _, report, _ = self.box.run("quick")
        self.assertEqual(self.box.count("short"), 1)
        self.assertIn("parser/short", self.keys(report["executed"]))
        self.assertEqual(self.box.count("deep"), 0)

    def test_status_reports_never_run_trigger_checks_as_waiting_for_a_trigger(self):
        self.box.area("parser", ["**"], {"short": Sandbox.config([self.box.counter("short")], deterministic=False),
                                         "deep": Sandbox.config([self.box.counter("deep")], deterministic=False, max_age_days=7)},
                      kind="stress", profiles=("nightly",), triggers=["src/parser.rs"])
        self.box.commit()
        self.box.run("nightly")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.box.controller().status(True)
        rows = {row["key"]: row["next_due"] for row in json.loads(output.getvalue())["areas"]}
        self.assertEqual(rows["parser/short"], "on matching risk trigger in quick")
        self.assertNotEqual(rows["parser/deep"], "now")

    def test_without_baseline_checks_already_committed_risk(self):
        command = self.box.counter("short", ";print('test result: ok. 1 passed; 0 failed; 0 ignored')")
        self.box.area("concurrency", ["**"], {"short": Sandbox.config([command], deterministic=False)},
                      kind="concurrency", profiles=("nightly",), triggers=["src/parser.rs"])
        self.box.write("src/parser.rs", "fn parse() {}\n")
        self.box.commit()
        self.box.run("quick")
        self.assertEqual(self.box.count("short"), 1)
        (self.box.state / "status.json").unlink()
        self.box.write("src/parser.rs", "fn parse() { 1; }\n")
        _, report, _ = self.box.run("quick")
        self.assertEqual(self.box.count("short"), 2)
        self.assertTrue(any("concurrency/short: no usable quick baseline" in note for note in report["notes"]))

    def test_unsafe_outside_every_miri_group_is_reported_as_gap(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.commit()
        self.box.run("quick")
        self.box.write("src/lib.rs", "fn main() { unsafe { core::hint::unreachable_unchecked() } }\n")
        _, report, _ = self.box.run("quick")
        self.assertTrue(any("src/lib.rs" in gap and "Miri" in gap for gap in report["gaps"]))
        self.box.write("src/lib.rs", "#![forbid(unsafe_code)]\n// unsafe { } only in a comment\nfn main() {}\n")
        _, report, _ = self.box.run("quick")
        self.assertFalse(any("Miri" in gap for gap in report["gaps"]))

    def test_nightly_runs_due_work_then_exits_cleanly_when_nothing_is_due(self):
        self.box.area("deep", ["a/**"], {"deep": Sandbox.config([self.box.counter("deep")], max_age_days=7)}, kind="stress", profiles=("nightly",))
        self.box.commit()
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report["executed"]), ["deep/deep"])
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 0)
        self.assertEqual(report["executed"], [])
        self.assertTrue(any("nothing due" in note for note in report["notes"]))
        self.box.clock.advance(8)
        _, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(self.keys(report["executed"]), ["deep/deep"])
        self.assertIn("maximum 7 d", report["executed"][0]["reason"])

    def test_budget_and_focus_defer_work_visibly_and_starvation_raises_priority(self):
        self.box.area("fuzzish", ["a/**"], {"deep": Sandbox.config([self.box.counter("f")], deterministic=False, max_age_days=7, estimate_seconds=10)},
                      kind="fuzz-like", profiles=("nightly",))
        self.box.area("stressy", ["b/**"], {"deep": Sandbox.config([self.box.counter("s")], deterministic=False, max_age_days=7, estimate_seconds=10)},
                      kind="stress", profiles=("nightly",))
        self.box.commit()
        _, report, _ = self.box.run("nightly", in_place=True, focus="fuzz-like")
        self.assertEqual(len(report["executed"]), 1)
        self.assertEqual(len(report["deferred_due"]), 1)
        self.assertIn("focus", report["deferred_due"][0]["reason"])
        self.assertTrue(report["gaps"])
        _, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(len(report["executed"]), 1)
        self.assertEqual(self.box.count("f") + self.box.count("s"), 2)
        self.box.clock.advance(15)
        self.box.write("a/input.txt", "changed")
        _, report, _ = self.box.run("nightly", in_place=True, budget_minutes=0.1, focus="stress")
        self.assertIn("starvation", report["executed"][0]["reason"])
        _, report, _ = self.box.run("nightly", in_place=True, budget_minutes=0.0001)
        self.assertEqual(report["executed"], [])
        self.assertIn("did not fit the remaining budget", report["deferred_due"][0]["reason"])

    def test_requested_focus_selects_that_kind_and_defers_the_rest(self):
        self.box.area("alpha", ["a/**"], {"deep": Sandbox.config([self.box.counter("a")], deterministic=False, max_age_days=7)},
                      kind="alpha", profiles=("nightly",))
        self.box.area("omega", ["b/**"], {"deep": Sandbox.config([self.box.counter("o")], deterministic=False, max_age_days=7)},
                      kind="omega", profiles=("nightly",))
        _, report, _ = self.box.run("nightly", in_place=True, focus="omega")
        self.assertEqual(self.keys(report["executed"]), ["omega/deep"])
        self.assertEqual(self.keys(report["deferred_due"]), ["alpha/deep"])
        self.assertIn("waits for its own focus night", report["deferred_due"][0]["reason"])

    def test_known_deep_failure_is_reported_without_rerun_until_inputs_change(self):
        failing = ["{python}", "-c", "import sys;sys.exit(int(open('a/input.txt').read()))"]
        self.box.write("a/input.txt", "1")
        self.box.area("miriish", ["a/**"], {"deep": Sandbox.config([failing], max_age_days=7)}, kind="stress", profiles=("nightly",))
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 1)
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"], [])
        self.assertEqual(self.keys(report["known_failures"]), ["miriish/deep"])
        self.box.write("a/input.txt", "0")
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report["executed"]), ["miriish/deep"])

    def test_full_is_an_independent_control_without_reuse(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.commit()
        self.box.run("quick")
        _, report, _ = self.box.run("full", in_place=True)
        self.assertEqual(self.keys(report["executed"]), ["a/default"])
        self.assertEqual(report["reused"], [])
        self.assertEqual(self.box.count("a"), 2)

    def test_isolated_worktree_uses_the_commit_and_leaves_local_changes_untouched(self):
        reader = ["{python}", "-c", f"import pathlib;pathlib.Path({str(self.box.counts / 'seen')!r}).write_text(open('a/input.txt').read())"]
        self.box.area("deep", ["a/**"], {"deep": Sandbox.config([reader], max_age_days=7)}, kind="stress", profiles=("nightly",))
        self.box.commit()
        self.box.write("a/input.txt", "uncommitted")
        _, report, _ = self.box.run("nightly")
        self.assertEqual((self.box.counts / "seen").read_text(), "a1")
        self.assertEqual((self.box.root / "a/input.txt").read_text(), "uncommitted")
        self.assertTrue(any("uncommitted" in note for note in report["notes"]))
        record = self.box.status()["entries"]["deep/deep"]["last_success"]
        self.assertTrue(record["git"]["isolated_worktree"])
        self.assertFalse((self.box.state / "worktrees" / "isolated").exists())

    def test_in_place_records_uncommitted_inputs_for_every_area_of_one_run(self):
        for name in ("a", "b"):
            self.box.area(name, [f"{name}/**"], {"deep": Sandbox.config([self.box.counter(name)], max_age_days=7)},
                          kind="stress", profiles=("nightly",))
        self.box.commit()
        self.box.write("a/input.txt", "a2")
        self.box.write("b/input.txt", "b2")
        self.box.run("nightly", in_place=True, focus="stress")
        entries = self.box.status()["entries"]
        for name in ("a", "b"):
            record = entries[f"{name}/deep"]["last_success"]
            self.assertEqual(record["git"]["uncommitted_inputs"], [f"{name}/input.txt"])
            self.assertTrue((self.box.state / "manifests" / f"{record['manifest']}.json").is_file())

    def test_status_is_written_atomically_and_records_required_fields(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.run("quick")
        self.assertEqual(list(self.box.state.glob(".*.tmp")), [])
        record = self.box.status()["entries"]["a/default"]["last_success"]
        for field in ("run_id", "started_at", "finished_at", "duration_seconds", "result", "fingerprint", "manifest",
                      "commands", "tools", "configuration", "git", "log", "tests"):
            self.assertIn(field, record)
        self.assertTrue(Path(record["log"]).is_file())
        self.assertEqual(self.box.status()["entries"]["a/default"]["next_due"], "on relevant input, configuration or toolchain change")

    def test_documentation_drift_fails_the_plan_check(self):
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        controller = self.box.controller()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(controller.plan_command(True, False), 1)
            self.assertEqual(controller.plan_command(False, True), 0)
            self.assertEqual(controller.plan_command(True, False), 0)

    def test_invalid_plan_is_rejected(self):
        self.box.area("a", ["@missing"], {"default": Sandbox.config([["true"]])})
        with self.assertRaises(testctl.ControllerError):
            self.box.controller()


class TestRunIdentity(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.box = Sandbox(directory.name)
        self.controller = self.box.root / "scripts" / "testctl.py"
        self.box.write("scripts/testctl.py", Path(testctl.__file__).read_text())
        self.box.area("probe", ["a/**"], {
            "deep": Sandbox.config([self.box.counter("probe")], max_age_days=7),
            "default": Sandbox.config([self.box.counter("probe")]),
        }, kind="stress", profiles=("nightly", "quick"))
        self.box.controller()
        self.plan = self.box.root / "docs" / "testplan.json"
        self.box.write("docs/testplan.json", (self.box.root.parent / "plan.json").read_text())
        self.box.commit()

    @staticmethod
    def head(root):
        return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()

    def run_profile(self, *args, expected_key="probe/deep"):
        process = subprocess.run([sys.executable, "-B", str(self.controller), "--state", str(self.box.state), *args],
                                 cwd=self.box.root, capture_output=True, text=True)
        self.assertEqual(process.returncode, 0, process.stderr)
        (path,) = (self.box.state / "runs").glob("*.json")
        report = json.loads(path.read_text())
        self.assertEqual(report["overall"], "passed")
        self.assertEqual([item["key"] for item in report["executed"]], [expected_key])
        return report, process.stdout

    def assert_identity(self, report, output, invoking, target, plan, *, clean=True, controller_clean=True, plan_clean=True):
        controller_hash = hashlib.sha256(self.controller.read_bytes()).hexdigest()
        plan_hash = hashlib.sha256(plan.read_bytes()).hexdigest()
        self.assertIn("invoking_checkout", report)
        self.assertEqual(report["invoking_checkout"],
                         {"head": invoking, "clean": clean, "controller_clean": controller_clean})
        self.assertEqual(report["target_commit"], target)
        self.assertEqual(report["controller_sha256"], controller_hash)
        self.assertEqual(report["plan"], {"path": str(plan.resolve()), "sha256": plan_hash, "clean": plan_clean})
        (line,) = (line for line in output.splitlines() if line.startswith("  identity:"))
        labels = {True: "yes", False: "no", None: "unknown"}
        for value in (f"invoking HEAD {invoking or 'unknown'} (checkout clean: {labels[clean]})",
                      f"{controller_hash} (clean: {labels[controller_clean]})",
                      f"{plan_hash}, clean: {labels[plan_clean]}",
                      f"target {target}", str(plan.resolve())):
            self.assertIn(value, line)

    def test_isolated_older_revision_records_mixed_identity_without_failing(self):
        old = self.head(self.box.root)
        self.box.write("docs/testplan.json", self.plan.read_text() + "\n")
        self.box.commit()
        invoking = self.head(self.box.root)
        report, output = self.run_profile("nightly", "--rev", old[:12])
        self.assert_identity(report, output, invoking, old, self.plan)
        self.assertIn("invoking checkout HEAD differs from target commit", report["notes"])

    def test_same_revision_records_identity_without_mismatch(self):
        head = self.head(self.box.root)
        report, output = self.run_profile("nightly")
        self.assert_identity(report, output, head, head, self.plan)
        self.assertNotIn("invoking checkout HEAD differs from target commit", report["notes"])

    def test_external_plan_with_separate_root_records_loaded_bytes_and_both_commits(self):
        target_directory = self.box.root.parent / "target-checkout"
        target_directory.mkdir()
        target_box = Sandbox(target_directory)
        target_box.write("docs/testplan.json", "unused")
        target_box.commit()
        external = self.box.root.parent / "external plan.json"
        external.write_bytes(self.plan.read_bytes().replace(b"\n", b"\r\n") + b"\r\n")
        report, output = self.run_profile("--root", str(target_box.root), "--plan", "../external plan.json", "nightly")
        self.assert_identity(report, output, self.head(self.box.root), self.head(target_box.root), external, plan_clean=None)
        self.assertIn("invoking checkout HEAD differs from target commit", report["notes"])

    def test_dirty_invoking_checkout_records_executed_controller_bytes(self):
        head = self.head(self.box.root)
        self.controller.write_text(self.controller.read_text() + "\n")
        self.plan.write_text(self.plan.read_text() + "\n")
        report, output = self.run_profile("nightly")
        self.assert_identity(report, output, head, head, self.plan, clean=False, controller_clean=False, plan_clean=False)
        self.assertTrue(any("uncommitted local change" in note for note in report["notes"]))
        self.assertNotIn("invoking checkout HEAD differs from target commit", report["notes"])

    def test_quick_records_current_head_and_distinguishes_unrelated_dirty_file(self):
        head = self.head(self.box.root)
        self.box.write("flag", "1")
        report, output = self.run_profile("quick", expected_key="probe/default")
        self.assert_identity(report, output, head, head, self.plan, clean=False)
        self.assertNotIn("invoking checkout HEAD differs from target commit", report["notes"])

    def test_loose_controller_records_digest_without_invoking_head(self):
        loose = self.box.root.parent / "testctl.py"
        loose.write_bytes(self.controller.read_bytes())
        self.controller = loose
        report, output = self.run_profile("--root", str(self.box.root), "nightly")
        self.assert_identity(report, output, None, self.head(self.box.root), self.plan, clean=None, controller_clean=None)
        self.assertNotIn("invoking checkout HEAD differs from target commit", report["notes"])


class TestExecutionTools(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.box = Sandbox(directory.name)
        for name in ("probe-a", "probe-b"):
            self.box.area(name, ["a/**"], {"default": Sandbox.config([self.box.counter(name)])})
            self.box.areas[-1]["toolchain"] = "nightly"
        self.box.area("fuzz-probe", ["a/**"], {
            "deep": Sandbox.config([], deterministic=False, max_age_days=7, fuzz_seconds=1),
        }, kind="fuzz", profiles=("full",))
        self.box.areas[-1]["toolchain"] = "nightly"
        self.box.areas[-1]["fuzz"] = {"target": "probe", "features": [], "seeds": None, "max_len": 8192}
        self.box.commit()
        self.controller = self.box.controller()
        self.isolated = self.box.state / "worktrees" / "isolated"
        self.probes = []

    def run_with_tools(self, *, in_place=False, same_tools=False, profile="full"):
        real_run = subprocess.run

        def run(command, **kwargs):
            if command[0] not in ("cargo", "rustc"):
                return real_run(command, **kwargs)
            cwd = kwargs["cwd"]
            self.probes.append((cwd, tuple(command)))
            label = "root" if same_tools or cwd == self.box.root else "target"
            return subprocess.CompletedProcess(command, 0, stdout=self.tool_response(command, label))

        def spawn(command, cwd, env, log, deadline):
            if command[0] != "cargo":
                log.write(b"#1 INITED cov: 1\n#2 DONE cov: 1\nstat::number_of_executed_units: 2\n")
            return testctl.PASSED, 0

        with mock.patch.object(subprocess, "run", side_effect=run), \
             mock.patch.object(testctl.FuzzRunner, "spawn", side_effect=spawn), \
             contextlib.redirect_stdout(io.StringIO()):
            return self.controller.run_profile(profile, in_place=in_place)

    @staticmethod
    def tool_response(command, label):
        if command[-1] == "sysroot":
            return f"/{label}-sysroot"
        return f"{command[0]} {label}"

    def assert_tool_evidence(self, label):
        entries = self.box.status()["entries"]
        for area in self.controller.plan.areas:
            config, = area.configs.values()
            with self.subTest(key=config.key):
                attempt = entries[config.key]["last_attempt"]
                versions = {"nightly": {"rustc": f"rustc {label}", "cargo": f"cargo {label}"}}
                env = {"fuzz_rustflags": testctl.FUZZ_RUSTFLAGS}
                if area.kind != "fuzz":
                    versions["python"] = testctl.platform.python_version()
                    env = {name: os.environ.get(name) for name in testctl.PASSTHROUGH_ENV}
                self.assertEqual(attempt["tools"], versions)
                self.assertEqual(attempt["fingerprint"], testctl.Digest.data({
                    "definition": config.definition(), "controller": self.controller.controller_digest,
                    "inputs": {"a/input.txt": testctl.Digest.file(self.box.root / "a/input.txt")},
                    "tools": versions, "env": env, "cargo_env": testctl.CARGO_ENV, "host": self.controller.plan.host,
                }))

    def test_isolated_tools_drive_status_fingerprint_and_fuzz_sysroot(self):
        self.assertEqual(self.run_with_tools(in_place=False), 0)
        self.assert_tool_evidence("target")
        self.assertEqual(self.probes, [
            (self.isolated, ("rustc", "+nightly", "-vV")),
            (self.isolated, ("cargo", "+nightly", "-V")),
            (self.isolated, ("rustc", "+nightly", "--print", "sysroot")),
        ])

    def test_in_place_tools_do_not_reuse_the_isolated_probe_cache(self):
        self.assertEqual(self.run_with_tools(in_place=False), 0)
        self.probes.clear()
        self.assertEqual(self.run_with_tools(in_place=True), 0)
        self.assert_tool_evidence("root")
        self.assertEqual(self.probes, [
            (self.box.root, ("rustc", "+nightly", "-vV")),
            (self.box.root, ("cargo", "+nightly", "-V")),
            (self.box.root, ("rustc", "+nightly", "--print", "sysroot")),
        ])

    def test_quick_probes_the_in_place_workspace(self):
        self.assertEqual(self.run_with_tools(profile="quick"), 0)
        entries = self.box.status()["entries"]
        self.assertEqual(set(entries), {"probe-a/default", "probe-b/default"})
        for entry in entries.values():
            self.assertEqual(entry["last_attempt"]["tools"]["nightly"],
                             {"rustc": "rustc root", "cargo": "cargo root"})
        self.assertEqual(self.probes, [
            (self.box.root, ("rustc", "+nightly", "-vV")),
            (self.box.root, ("cargo", "+nightly", "-V")),
        ])

    def test_equal_tools_preserve_fingerprints_at_the_same_controller_digest(self):
        self.assertEqual(self.run_with_tools(in_place=False, same_tools=True), 0)
        self.assert_tool_evidence("root")
        isolated = self.box.status()["entries"]
        self.assertEqual(self.run_with_tools(in_place=True, same_tools=True), 0)
        in_place = self.box.status()["entries"]
        self.assertEqual(isolated.keys(), in_place.keys())
        for key in in_place:
            self.assertEqual(isolated[key]["last_attempt"]["fingerprint"],
                             in_place[key]["last_attempt"]["fingerprint"])

    def test_optional_identity_probes_report_unknown_on_oserror(self):
        plan_dir = self.box.root.parent / "external"
        plan_dir.mkdir()
        plan_path = plan_dir / "plan.json"
        plan_path.write_bytes(self.controller.plan.path.read_bytes())
        self.controller = testctl.Controller(self.box.root, self.box.state, plan_path, clock=self.box.clock)
        plan_path.unlink()
        plan_dir.rmdir()

        real_git = testctl.Workspace.git

        def git(workspace, *args):
            if workspace.root == self.controller.controller_path.parent:
                raise FileNotFoundError("invoking checkout disappeared")
            return real_git(workspace, *args)

        with mock.patch.object(testctl.Workspace, "git", new=git):
            self.assertEqual(self.run_with_tools(in_place=True), 0)
        path, = (self.box.state / "runs").glob("*.json")
        report = json.loads(path.read_text())
        self.assertEqual(report["overall"], "passed")
        self.assertEqual(report["invoking_checkout"], {"head": None, "clean": None, "controller_clean": None})
        self.assertEqual(report["plan"]["path"], str(plan_path))
        self.assertIsNone(report["plan"]["clean"])
        self.assertIsNotNone(report["target_commit"])


class TestNightlyFocus(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.box = Sandbox(self.directory.name)

    def area(self, name, kind, estimate=1, exit_code=0):
        self.box.area(name, [f"{name}/**"], {"deep": Sandbox.config(
            [self.box.counter(name, f";raise SystemExit({exit_code})")],
            estimate_seconds=estimate, max_age_days=7)}, kind=kind, profiles=("nightly",))

    def nightly(self, **options):
        return self.box.run("nightly", in_place=True, **options)

    def age_coverage(self):
        self.area("b", "stress")
        self.assertEqual(self.nightly()[0], 0)
        self.box.clock.advance(15)

    def unavailable(self):
        versions = testctl.Tools.versions

        def with_missing_tool(tools, area, config):
            if area.id == "a":
                return {}, ["fixture-tool"]
            return versions(tools, area, config)

        return mock.patch.object(testctl.Tools, "versions", with_missing_tool)

    def test_repeated_unavailable_yields_to_starved_other_kind_and_run_stays_red(self):
        self.age_coverage()
        self.area("a", "miri-like")
        with self.unavailable():
            initial = self.nightly(focus="miri-like")[1]
            self.box.clock.advance(1)
            retry = self.nightly(focus="miri-like")[1]
            self.box.clock.advance(1)
            code, report, rendered = self.nightly()
        self.assertEqual(initial["executed"][0]["result"], "unavailable")
        self.assertEqual([(item["key"], item["result"]) for item in retry["executed"]],
                         [("a/deep", "unavailable")])
        self.assertEqual([item["key"] for item in report["executed"]], ["b/deep"])
        self.assertEqual(code, 1)
        self.assertEqual(report["overall"], "failed")
        self.assertEqual(report["known_failures"], [{
            "key": "a/deep", "result": "unavailable", "from_run": retry["run_id"],
            "log": retry["executed"][0]["log"],
        }])
        self.assertIn("fixture-tool", Path(report["known_failures"][0]["log"]).read_text())
        self.assertIn("FAIL", rendered)
        self.assertEqual([item["key"] for item in report["deferred_due"]], ["a/deep"])
        self.assertEqual(self.box.status()["entries"]["a/deep"]["last_attempt"]["run_id"], retry["run_id"])

    def test_exact_budget_estimate_does_not_choose_the_focus(self):
        self.area("a", "miri-like", estimate=60)
        self.area("b", "stress", estimate=1)
        ticks = itertools.count()
        with mock.patch.object(testctl.time, "monotonic", side_effect=lambda: next(ticks) / 1000):
            code, report, _ = self.nightly(budget_minutes=1)
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["b/deep"])
        self.assertEqual([item["key"] for item in report["deferred_due"]], ["a/deep"])
        self.assertTrue(any("focus tonight: stress" in note for note in report["notes"]))

    def test_single_incomplete_is_retried_before_starved_other_kind(self):
        self.age_coverage()
        self.area("a", "miri-like")

        def timeout(runner, execution, log_path, area_dir):
            log_path.write_text("fixture timeout\n")
            return {"result": "incomplete", "exit_code": None}

        with mock.patch.object(testctl.CommandRunner, "run", timeout):
            code, first, _ = self.nightly(focus="miri-like")
        self.assertEqual(code, 1)
        self.assertEqual(first["executed"][0]["result"], "incomplete")
        self.box.clock.advance(1)
        code, report, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["a/deep", "b/deep"])
        self.assertEqual(report["known_failures"], [])

    def test_known_failed_attempt_does_not_choose_the_focus(self):
        self.age_coverage()
        self.area("a", "miri-like", exit_code=1)
        code, failed, _ = self.nightly(focus="miri-like")
        self.assertEqual(code, 1)
        self.assertEqual(failed["executed"][0]["result"], "failed")
        code, report, _ = self.nightly()
        self.assertEqual(code, 1)
        self.assertEqual([item["key"] for item in report["executed"]], ["b/deep"])
        self.assertEqual([item["key"] for item in report["known_failures"]], ["a/deep"])

    def keys(self, report, field="executed"):
        return [item["key"] for item in report[field]]

    def test_fill_runs_the_next_kind_when_the_first_is_done(self):
        self.area("a", "stress", estimate=10)
        self.area("b", "miri-like", estimate=10)
        code, report, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["a/deep", "b/deep"])
        self.assertEqual(report["deferred_due"], [])
        self.assertTrue(any("focus tonight: stress" in note for note in report["notes"]))
        self.assertTrue(any("then: miri-like" in note for note in report["notes"]))
        self.assertIn("kinds in order: stress, miri-like", report["notes"])

    def test_fill_continues_over_three_kinds(self):
        self.area("a", "stress", estimate=10)
        self.area("b", "miri-like", estimate=10)
        self.area("c", "fuzz-like", estimate=10)
        code, report, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["a/deep", "b/deep", "c/deep"])
        self.assertIn("kinds in order: stress, miri-like, fuzz-like", report["notes"])

    def test_requested_focus_does_not_fill_with_other_kinds(self):
        self.area("a", "stress", estimate=10)
        self.area("b", "miri-like", estimate=10)
        code, report, _ = self.nightly(focus="miri-like")
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["b/deep"])
        self.assertEqual(self.keys(report, "deferred_due"), ["a/deep"])
        self.assertIn("waits for its own focus night", report["deferred_due"][0]["reason"])
        self.assertFalse(any(note.startswith("then:") for note in report["notes"]))

    def test_an_area_that_does_not_fit_does_not_hold_up_smaller_ones(self):
        self.area("p", "stress", estimate=50)
        self.area("q", "stress", estimate=30)
        self.area("r", "stress", estimate=5)
        self.area("s", "miri-like", estimate=20)
        self.area("t", "fuzz-like", estimate=4)
        code, report, _ = self.nightly(budget_minutes=1)
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["p/deep", "r/deep", "t/deep"])
        self.assertEqual(self.keys(report, "deferred_due"), ["q/deep", "s/deep"])
        for item in report["deferred_due"]:
            self.assertIn("did not fit the remaining budget", item["reason"])
        self.assertTrue(report["gaps"])

    def test_started_estimates_stay_within_the_budget(self):
        for name in ("a", "b", "c"):
            self.area(name, "stress" if name != "b" else "miri-like", estimate=30)
        code, report, _ = self.nightly(budget_minutes=1)
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["a/deep", "c/deep"])
        self.assertEqual(self.keys(report, "deferred_due"), ["b/deep"])
        self.assertEqual(self.box.count("b"), 0)

    def test_a_yielding_area_runs_under_its_requested_focus_but_not_when_filling(self):
        self.age_coverage()
        self.area("a", "miri-like")
        with self.unavailable():
            self.nightly(focus="miri-like")
            self.box.clock.advance(1)
            self.nightly(focus="miri-like")
            self.box.clock.advance(1)
            _, focused, _ = self.nightly(focus="miri-like")
            self.box.clock.advance(1)
            _, filled, _ = self.nightly()
        self.assertEqual([(item["key"], item["result"]) for item in focused["executed"]], [("a/deep", "unavailable")])
        self.assertEqual(self.keys(focused, "deferred_due"), ["b/deep"])
        self.assertEqual(self.keys(filled), ["b/deep"])
        self.assertEqual(self.keys(filled, "deferred_due"), ["a/deep"])
        self.assertIn("repeated on unchanged inputs", filled["deferred_due"][0]["reason"])
        self.assertEqual(self.keys(filled, "known_failures"), ["a/deep"])

    def test_the_state_a_killed_run_leaves_keeps_its_area_due_and_its_logs_apart(self):
        self.area("k", "fuzz-like", estimate=10)
        code, first, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(first), ["k/deep"])
        self.area("l", "fuzz-like", estimate=10)
        dead = subprocess.Popen([sys.executable, "-c", "pass"])
        dead.wait()
        (self.box.state / "lock").write_text(json.dumps({"pid": dead.pid, "host": testctl.socket.gethostname()}))
        killed = self.box.state / "logs" / "killed-run" / "l-deep"
        killed.mkdir(parents=True)
        (killed / "partial.log").write_text("run interrupted\n")
        self.assertNotIn("l/deep", self.box.status()["entries"])
        self.box.clock.advance(1)
        code, report, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["l/deep"])
        self.assertIn("never run", report["executed"][0]["reason"])
        self.assertEqual(self.box.count("k"), 1)
        self.assertEqual(self.box.count("l"), 1)
        self.assertFalse((self.box.state / "lock").exists())
        log = Path(report["executed"][0]["log"])
        self.assertEqual(log.parent.name, report["run_id"])
        self.assertNotEqual(report["run_id"], "killed-run")
        self.assertNotIn("partial.log", [path.name for path in log.parent.rglob("*")])
        self.assertEqual(sorted(path.name for path in killed.iterdir()), ["partial.log"])
        self.assertEqual((killed / "partial.log").read_text(), "run interrupted\n")

    def test_equal_rank_takes_kinds_in_queue_order_and_groups_each_kind(self):
        self.area("k", "alpha", estimate=1)
        self.area("m", "omega", estimate=1)
        self.area("n", "alpha", estimate=1)
        code, report, _ = self.nightly()
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["k/deep", "n/deep", "m/deep"])
        self.assertIn("kinds in order: alpha, omega", report["notes"])


class TestQuickFallback(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.box = Sandbox(directory.name)
        self.box.area("suite", ["a/**"], {"default": Sandbox.config([self.box.counter("suite")])})
        passed = ";print('test result: ok. 1 passed; 0 failed; 0 ignored')"
        concurrency = self.box.counter("concurrency", passed + ";raise SystemExit(int(pathlib.Path('flag').read_text()))")
        self.box.area("concurrency", ["flag"], {"short": Sandbox.config([concurrency], deterministic=False)},
                      kind="concurrency", profiles=("nightly",), triggers=["src/sync.rs"])
        for area, name in (("fuzz-parser", "parser"), ("fuzz-other", "other")):
            short = Sandbox.config([self.box.counter(name)], deterministic=False, fuzz_seconds=1)
            self.box.area(area, [f"src/{name}.rs"], {"short": short}, kind="fuzz", profiles=("nightly",),
                          triggers=[f"src/{name}.rs"])
        self.box.area("stress", ["src/legacy.rs"], {"short": Sandbox.config([self.box.counter("stress")])},
                      kind="stress", profiles=("nightly",), triggers=["src/legacy.rs"])
        for name, path in (("miri-risk", "src/risk.rs"), ("miri-safe", "src/lib.rs")):
            deep = Sandbox.config([self.box.counter(name)], deterministic=False, max_age_days=7)
            self.box.area(name, [path], {"deep": deep}, kind="miri", profiles=("nightly",), triggers=[path])
        self.box.write("src/risk.rs", "unsafe fn fixture() {}\n")
        self.box.write("src/parser.rs", "fn parser() {}\n")
        self.box.write("src/legacy.rs", "fn legacy() {}\n")
        self.box.commit()
        versions = mock.patch.object(testctl.Tools, "versions", return_value=({}, []))
        fuzz = mock.patch.object(testctl.FuzzRunner, "run", testctl.CommandRunner.run)
        for patch in (versions, fuzz):
            patch.start()
            self.addCleanup(patch.stop)

    def assert_fallback(self, report):
        selected = {"concurrency/short", "fuzz-parser/short", "fuzz-other/short", "miri-risk/deep"}
        self.assertEqual({item["key"] for item in report["executed"]} - {"suite/default"}, selected)
        self.assertEqual(report["deferred_due"], [])
        self.assertIn("no usable quick baseline; conservative risk checks on the current tree", report["notes"])
        for key in selected:
            self.assertTrue(any(note.startswith(f"{key}: no usable quick baseline; ") for note in report["notes"]), key)
        self.assertTrue(any("unsafe code in current tree: src/risk.rs" in note for note in report["notes"]))

    def test_clean_candidate_with_fresh_status_runs_all_fallback_checks(self):
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 0)
        self.assert_fallback(report)
        self.assertIn("quick", self.box.status()["baselines"])

    def test_clean_candidate_with_hash_invalid_baseline_runs_all_fallback_checks(self):
        self.assertEqual(self.box.run("quick", candidate=True)[0], 0)
        baseline = self.box.status()["baselines"]["quick"]["manifest"]
        (self.box.state / "manifests" / f"{baseline}.json").write_text("{}")
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 0)
        self.assertIn("quick baseline: manifest is missing or does not match its ID", report["notes"])
        self.assert_fallback(report)

    def test_clean_candidate_with_discarded_status_runs_all_fallback_checks(self):
        self.assertEqual(self.box.run("quick", candidate=True)[0], 0)
        (self.box.state / "status.json").write_text("[]")
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 0)
        self.assertTrue(any("status was unreadable" in note for note in report["notes"]))
        self.assert_fallback(report)

    def test_healthy_baseline_and_new_risk_commit_select_only_the_matching_check(self):
        self.assertEqual(self.box.run("quick", candidate=True)[0], 0)
        self.box.write("src/parser.rs", "fn parser() { let _changed = true; }\n")
        self.box.commit()
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["fuzz-parser/short"])
        self.assertEqual(report["executed"][0]["reason"], "risk trigger: src/parser.rs")
        self.assertEqual([item["key"] for item in report["reused"]], ["suite/default"])
        self.assertFalse(any("no usable quick baseline" in note for note in report["notes"]))

    def test_healthy_baseline_without_risk_change_runs_no_additional_checks(self):
        self.assertEqual(self.box.run("quick", candidate=True)[0], 0)
        self.box.write("a/input.txt", "a2")
        self.box.commit()
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["suite/default"])
        self.assertEqual(report["reused"], [])
        self.assertFalse(any("no usable quick baseline" in note for note in report["notes"]))

    def test_failed_fallback_check_prevents_a_new_baseline(self):
        self.box.write("flag", "1")
        self.box.commit()
        code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 1)
        self.assert_fallback(report)
        results = {item["key"]: item["result"] for item in report["executed"]}
        self.assertEqual(results["concurrency/short"], "failed")
        self.assertNotIn("quick", self.box.status()["baselines"])

    def test_interrupted_fallback_check_prevents_a_new_baseline(self):
        with mock.patch.object(testctl.FuzzRunner, "run", side_effect=KeyboardInterrupt):
            code, report, _ = self.box.run("quick", candidate=True)
        self.assertEqual(code, 1)
        self.assertEqual(report["termination"]["kind"], "interrupted")
        self.assertEqual([(item["key"], item["result"]) for item in report["executed"]],
                         [("suite/default", "passed"), ("concurrency/short", "passed"), ("fuzz-parser/short", "incomplete")])
        self.assertNotIn("quick", self.box.status()["baselines"])

    def test_no_head_and_no_baseline_still_report_a_gap(self):
        self.box.git("update-ref", "-d", "HEAD")
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["suite/default"])
        self.assertIn("no quick baseline and no git HEAD; risk triggers could not be evaluated", report["gaps"])


class TestDamagedCoverage(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.box = Sandbox(directory.name)
        self.box.area("a", ["a/**"], {"default": Sandbox.config([self.box.counter("a")])})
        self.box.commit()
        code, self.first, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.status = self.box.status()
        self.status_path = self.box.state / "status.json"
        self.entry = self.status["entries"]["a/default"]

    def write_status(self):
        self.status_path.write_text(json.dumps(self.status))

    def assert_rechecked(self, note):
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(report["reused"], [])
        self.assertEqual([item["key"] for item in report["executed"]], ["a/default"])
        self.assertEqual(self.box.count("a"), 2)
        self.assertTrue(any(note in item for item in report["notes"]), report["notes"])

    def test_healthy_generated_status_is_reused_without_log_or_run_report(self):
        Path(self.entry["last_success"]["log"]).unlink()
        (self.box.state / "runs" / f"{self.first['run_id']}.json").unlink()
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(report["executed"], [])
        self.assertEqual([item["from_run"] for item in report["reused"]], [self.first["run_id"]])
        self.assertEqual(self.box.count("a"), 1)

    def test_attempt_with_same_run_id_but_failed_result_is_not_reused(self):
        self.entry["last_attempt"]["result"] = "failed"
        self.write_status()
        self.assert_rechecked("last attempt and last success must both be passed")

    def test_missing_run_ids_do_not_match_as_success_evidence(self):
        for name in ("last_attempt", "last_success"):
            del self.entry[name]["run_id"]
        self.write_status()
        self.assert_rechecked("same nonempty run ID")

    def test_future_timestamp_does_not_count_as_fresh(self):
        self.entry["last_success"]["finished_at"] = "2026-11-27T12:00:00+00:00"
        self.write_status()
        self.assert_rechecked("finish timestamp is in the future")

    def test_timestamp_without_time_zone_is_not_credited(self):
        self.entry["last_success"]["finished_at"] = "2026-11-26T12:00:00"
        self.write_status()
        self.assert_rechecked("finish timestamp is missing or has no time zone")

    def test_unreadable_timestamp_is_not_credited(self):
        self.entry["last_success"]["finished_at"] = "not a timestamp"
        self.write_status()
        self.assert_rechecked("finish timestamp is unreadable")

    def test_array_status_is_preserved_and_loaded_as_empty(self):
        self.status_path.write_text("[]")
        self.assert_rechecked("status was unreadable")
        backups = list(self.box.state.glob("status.corrupt-*.json"))
        self.assertEqual(len(backups), 1)
        self.assertEqual(backups[0].read_text(), "[]")

    def test_non_object_baselines_are_preserved_and_loaded_as_empty(self):
        self.status["baselines"] = []
        self.write_status()
        original = self.status_path.read_text()
        self.assert_rechecked("baselines is not an object")
        backups = list(self.box.state.glob("status.corrupt-*.json"))
        self.assertEqual(len(backups), 1)
        self.assertEqual(backups[0].read_text(), original)

    def test_missing_coverage_manifest_forces_a_new_run(self):
        identifier = self.entry["last_success"]["manifest"]
        (self.box.state / "manifests" / f"{identifier}.json").unlink()
        self.assert_rechecked("a/default: coverage not credited: coverage manifest")

    def test_manifest_with_wrong_content_is_not_credited(self):
        identifier = self.entry["last_success"]["manifest"]
        path = self.box.state / "manifests" / f"{identifier}.json"
        path.write_text("{}")
        self.assert_rechecked("a/default: coverage not credited: coverage manifest")
        self.assertEqual(testctl.Digest.data(json.loads(path.read_text())), identifier)

    def test_recreating_a_shared_manifest_cannot_credit_another_area_in_the_same_run(self):
        self.box.area("b", ["a/**"], {"default": Sandbox.config([self.box.counter("b")])})
        self.assertEqual(self.box.run("quick")[0], 0)
        identifier = self.entry["last_success"]["manifest"]
        (self.box.state / "manifests" / f"{identifier}.json").unlink()
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual(report["reused"], [])
        self.assertEqual([item["key"] for item in report["executed"]], ["a/default", "b/default"])
        self.assertTrue(any("b/default: coverage not credited: coverage manifest" in note for note in report["notes"]))

    def test_quick_baseline_with_wrong_manifest_is_not_compared(self):
        identifier = self.status["baselines"]["quick"]["manifest"]
        path = self.box.state / "manifests" / f"{identifier}.json"
        path.write_text("{}")
        code, report, _ = self.box.run("quick")
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["reused"]], ["a/default"])
        self.assertTrue(any("quick baseline: manifest is missing or does not match its ID" in note for note in report["notes"]))
        self.assertEqual(testctl.Digest.data(json.loads(path.read_text())), identifier)

    def test_missing_manifest_makes_a_varying_deep_area_due(self):
        self.box.area("varying", ["b/**"], {"deep": Sandbox.config(
            [self.box.counter("varying")], deterministic=False, max_age_days=7)},
            kind="stress", profiles=("nightly",))
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 0)
        self.assertEqual([item["key"] for item in report["executed"]], ["varying/deep"])
        entry = self.box.status()["entries"]["varying/deep"]
        identifier = entry["last_success"]["manifest"]
        (self.box.state / "manifests" / f"{identifier}.json").unlink()
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 0)
        self.assertEqual(report["reused"], [])
        self.assertEqual([item["key"] for item in report["executed"]], ["varying/deep"])
        self.assertEqual(self.box.count("varying"), 2)
        self.assertTrue(any("varying/deep: coverage not credited: coverage manifest" in note for note in report["notes"]))

    def test_known_deep_failure_is_retained_despite_contradictory_success(self):
        self.box.area("failing", ["b/**"], {"deep": Sandbox.config(
            [self.box.counter("failing", ";raise SystemExit(1)")], deterministic=False, max_age_days=7)},
            kind="stress", profiles=("nightly",))
        self.assertEqual(self.box.run("nightly", in_place=True)[0], 1)
        self.status = self.box.status()
        entry = self.status["entries"]["failing/deep"]
        entry["last_success"] = dict(entry["last_attempt"], result="passed")
        self.write_status()
        code, report, _ = self.box.run("nightly", in_place=True)
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"], [])
        self.assertEqual(report["reused"], [])
        self.assertEqual([item["key"] for item in report["known_failures"]], ["failing/deep"])
        self.assertEqual(self.box.count("failing"), 1)
        self.assertTrue(any("last attempt and last success must both be passed" in note for note in report["notes"]))


class TestControllerAborts(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.box = Sandbox(directory.name)
        for area in ("a", "b"):
            self.box.area(area, [f"{area}/**"], {"default": Sandbox.config([self.box.counter(area)])})
        self.box.commit()
        self.controller = self.box.controller()
        self.report_path = self.box.state / "runs" / f"{self.controller.run_id}.json"
        self.lock_path = self.box.state / "lock"

    def run_profile(self, profile="quick"):
        with contextlib.redirect_stdout(io.StringIO()):
            return self.controller.run_profile(profile)

    def assert_aborted_report(self, kind, exception_type, message):
        report = json.loads(self.report_path.read_text())
        self.assertEqual(report["overall"], "failed")
        self.assertEqual(report["termination"], {"kind": kind, "type": exception_type, "message": message})
        self.assertFalse(self.lock_path.exists())
        return report

    def test_interrupt_between_areas_fails_the_run(self):
        prepare = self.controller.prepare

        def interrupt_second(store, workspace, config, reason):
            if config.key == "b/default":
                raise KeyboardInterrupt
            return prepare(store, workspace, config, reason)

        with mock.patch.object(self.controller, "prepare", side_effect=interrupt_second):
            self.assertEqual(self.run_profile(), 1)
        report = self.assert_aborted_report("interrupted", "KeyboardInterrupt", "")
        self.assertEqual([(item["key"], item["result"]) for item in report["executed"]], [("a/default", "passed")])
        self.assertEqual(self.box.count("a"), 1)
        self.assertEqual(self.box.count("b"), 0)
        self.assertNotIn("quick", self.box.status()["baselines"])

    def test_controller_exception_before_first_area_is_reported_and_propagates(self):
        error = RuntimeError("controller failed before first area")
        with mock.patch.object(self.controller, "prepare", side_effect=error):
            with self.assertRaises(RuntimeError) as raised:
                self.run_profile()
        self.assertIs(raised.exception, error)
        report = self.assert_aborted_report("controller_error", "RuntimeError", str(error))
        self.assertEqual(report["executed"], [])

    def test_report_write_error_releases_own_lock(self):
        write_json = testctl.AtomicFile.write_json
        error = OSError("report could not be written")

        def fail_report(path, data):
            if path == self.report_path:
                raise error
            return write_json(path, data)

        with mock.patch.object(testctl.AtomicFile, "write_json", side_effect=fail_report):
            with self.assertRaises(OSError) as raised:
                self.run_profile()
        self.assertIs(raised.exception, error)
        self.assertFalse(self.lock_path.exists())
        self.assertFalse(self.report_path.exists())

    def test_report_sync_error_after_publication_leaves_no_green_report(self):
        write_json = testctl.AtomicFile.write_json
        error = OSError("report directory could not be synced")

        def fail_after_report_replace(path, data):
            write_json(path, data)
            if path == self.report_path:
                raise error

        with mock.patch.object(testctl.AtomicFile, "write_json", side_effect=fail_after_report_replace):
            with self.assertRaises(OSError) as raised:
                self.run_profile()
        self.assertIs(raised.exception, error)
        self.assertFalse(self.report_path.exists())
        self.assertFalse(self.lock_path.exists())

    def test_worktree_removal_error_is_reported_and_releases_own_lock(self):
        run = subprocess.run
        command = ["git", "worktree", "remove", "--force", str(self.box.state / "worktrees" / "isolated")]
        error = subprocess.CalledProcessError(1, command, stderr=b"worktree removal failed")

        def fail_removal(args, *positional, **options):
            if args == command:
                if options.get("check"):
                    raise error
                return subprocess.CompletedProcess(args, error.returncode, stderr=error.stderr)
            return run(args, *positional, **options)

        with mock.patch.object(testctl.subprocess, "run", side_effect=fail_removal):
            with self.assertRaises(subprocess.CalledProcessError) as raised:
                self.run_profile("nightly")
        self.assertIs(raised.exception, error)
        report = self.assert_aborted_report("controller_error", "CalledProcessError", str(error))
        self.assertTrue(any(note.startswith("isolated detached worktree at ") for note in report["notes"]))

    def test_interrupted_area_is_saved_incomplete_and_stops_the_profile(self):
        with mock.patch.object(testctl.CommandRunner, "run", side_effect=KeyboardInterrupt) as run:
            self.assertEqual(self.run_profile(), 1)
        self.assertEqual(run.call_count, 1)
        report = self.assert_aborted_report("interrupted", "KeyboardInterrupt", "")
        self.assertEqual([(item["key"], item["result"]) for item in report["executed"]], [("a/default", "incomplete")])
        status = self.box.status()
        entry = status["entries"]["a/default"]
        self.assertEqual(entry["last_attempt"]["result"], "incomplete")
        self.assertTrue(entry["last_attempt"]["interrupted"])
        self.assertNotIn("last_success", entry)
        self.assertNotIn("b/default", status["entries"])
        self.assertNotIn("quick", status["baselines"])


class TestFuzzReporting(unittest.TestCase):
    def run_fuzz(self, marker_lines, exit_code=0, artifact=False):
        with tempfile.TemporaryDirectory() as directory:
            box = Sandbox(directory)
            box.area("fuzz-pdf", ["a/**"], {"short": Sandbox.config([], deterministic=False, fuzz_seconds=60)},
                     kind="fuzz", profiles=("nightly", "full"))
            box.areas[-1]["fuzz"] = {"target": "pdf", "features": ["pdf"], "seeds": None, "max_len": 8192}
            box.commit()

            def spawn(command, cwd, env, log, deadline):
                if command[0] == "cargo":
                    return testctl.PASSED, 0
                log.write((marker_lines + "stat::number_of_executed_units: 1519\n"
                           "stat::new_units_added: 0\n").encode())
                if artifact:
                    prefix = next(arg.split("=", 1)[1] for arg in command if arg.startswith("-artifact_prefix="))
                    (Path(prefix) / "crash-fixture").write_bytes(b"fixture")
                return (testctl.PASSED if exit_code == 0 else testctl.FAILED), exit_code

            with mock.patch.object(testctl.Tools, "versions", return_value=({}, [])), \
                 mock.patch.object(testctl.Tools, "sysroot", return_value=None), \
                 mock.patch.object(testctl.FuzzRunner, "spawn", side_effect=spawn):
                return box.run("quick", candidate=True)

    def test_corpus_replay_sets_gap_without_failing_quick(self):
        code, report, text = self.run_fuzz("#1519\tINITED cov: 100\n#1519\tDONE cov: 100\n")
        self.assertEqual((code, report["overall"], report["executed"][0]["result"]), (0, "passed", "passed"))
        fuzz = report["executed"][0]["fuzz"]
        self.assertEqual((fuzz.get("init_units"), fuzz.get("done_units"), fuzz.get("search_units")), (1519, 1519, 0))
        self.assertIn("fuzz-pdf/short (pdf): corpus replay only, search budget not met", report["gaps"])
        self.assertIn("INITED=1519 DONE=1519 search=0 runtime=", text)
        self.assertIn("including corpus loading", text)

    def test_search_does_not_require_new_corpus_units(self):
        code, report, text = self.run_fuzz("#7\tINITED cov: 100\n#1519\tDONE cov: 100\n")
        self.assertEqual((code, report["overall"]), (0, "passed"))
        fuzz = report["executed"][0]["fuzz"]
        self.assertEqual((fuzz.get("init_units"), fuzz.get("done_units"), fuzz.get("search_units")), (7, 1519, 1512))
        self.assertEqual(report["gaps"], [])
        self.assertIn("INITED=7 DONE=1519 search=1512 runtime=", text)

    def assert_unknown_search(self, marker_lines, reason):
        code, report, text = self.run_fuzz(marker_lines)
        self.assertEqual((code, report["overall"]), (0, "passed"))
        fuzz = report["executed"][0]["fuzz"]
        self.assertIsNone(fuzz.get("init_units", "absent"))
        self.assertIsNone(fuzz.get("done_units", "absent"))
        self.assertIsNone(fuzz.get("search_units", "absent"))
        self.assertEqual(report["gaps"], [f"fuzz-pdf/short (pdf): search extent unknown ({reason})"])
        self.assertIn("INITED=unknown DONE=unknown search=unknown runtime=", text)

    def test_missing_marker_leaves_search_extent_unknown(self):
        self.assert_unknown_search("#7\tINITED cov: 100\n", "missing DONE marker")

    def test_missing_inited_leaves_search_extent_unknown(self):
        self.assert_unknown_search("#10 DONE cov: 100\n", "missing INITED marker")

    def test_decreasing_marker_counts_leave_search_extent_unknown(self):
        self.assert_unknown_search("#10 INITED\n#7 DONE\n", "DONE count below INITED")

    def test_duplicate_inited_leaves_search_extent_unknown(self):
        self.assert_unknown_search("#7 INITED\n#8 INITED\n#10 DONE\n", "multiple INITED markers")

    def test_inited_after_done_leaves_search_extent_unknown(self):
        self.assert_unknown_search("#10 DONE\n#7 INITED\n", "DONE precedes INITED")
        self.assert_unknown_search("#7 INITED\n#10 DONE\n#8 INITED\n", "multiple INITED markers")

    def test_duplicate_done_leaves_search_extent_unknown(self):
        self.assert_unknown_search("#7 INITED\n#10 DONE\n#10 DONE\n", "multiple DONE markers")

    def test_failed_area_with_equal_markers_has_no_replay_gap(self):
        code, report, _ = self.run_fuzz("#7 INITED\n#7 DONE\n", exit_code=77)
        self.assertEqual((code, report["overall"], report["executed"][0]["result"]), (1, "failed", "failed"))
        self.assertEqual(report["executed"][0]["fuzz"]["search_units"], 0)
        self.assertEqual(report["gaps"], [])

    def test_artifact_or_nonzero_exit_still_fails(self):
        for exit_code, artifact in [(0, True), (77, False)]:
            with self.subTest(exit_code=exit_code, artifact=artifact):
                code, report, _ = self.run_fuzz("#7\tINITED cov: 100\n#1519\tDONE cov: 100\n", exit_code, artifact)
                self.assertEqual((code, report["overall"], report["executed"][0]["result"]), (1, "failed", "failed"))
                self.assertEqual(bool(report["executed"][0]["fuzz"]["artifacts"]), artifact)


class TestRepositoryPlan(unittest.TestCase):
    def test_backend_source_triggers_pdf_short_and_invalidates_its_inputs(self):
        plan = testctl.Plan(ROOT / "docs" / "testplan.json")
        area = next(area for area in plan.areas if area.id == "fuzz-pdf")
        self.assertIn("short", area.configs)
        for path in ["crates/airust-pdf-backend/src/lib.rs", "crates/airust-pdf-backend/src/decoders/flate.rs"]:
            self.assertTrue(area.triggers.matches(path), path)
            self.assertTrue(area.inputs.matches(path), path)
        self.assertFalse(area.triggers.matches("crates/airust-pdf-backend/README.md"))

    def test_web_sources_are_inputs_only_of_areas_that_can_compile_them(self):
        plan = testctl.Plan(ROOT / "docs" / "testplan.json")
        features = tomllib.loads((ROOT / "Cargo.toml").read_text())["features"]
        miri = (ROOT / "scripts" / "run_miri.py").read_text()
        fuzz = tomllib.loads((ROOT / "fuzz" / "Cargo.toml").read_text())["features"]
        enabled = {name for group in re.findall(r"'--features', '([^']*)'", miri) for name in group.split(",")}
        enabled |= {value.split("/", 1)[1] for values in fuzz.values() for value in values if value.startswith("airust/")}
        pending = list(enabled)
        while pending:
            for value in features.get(pending.pop(), []):
                if value in features and value not in enabled:
                    enabled.add(value)
                    pending.append(value)
        self.assertNotIn("web", enabled)
        self.assertNotIn("--all-features", miri)
        for area in plan.areas:
            if area.id.startswith(("miri-", "fuzz-")):
                self.assertFalse(area.inputs.matches("src/web/routes.rs"), area.id)
            elif area.inputs.matches("src/lib.rs"):
                self.assertTrue(area.inputs.matches("src/web/routes.rs"), area.id)

    def test_repository_plan_pins_no_host_and_uses_the_detected_one(self):
        plan = testctl.Plan(ROOT / "docs" / "testplan.json")
        self.assertNotIn("host_triple", plan.raw)
        self.assertIsNotNone(plan.host)
        self.assertEqual(plan.host, testctl.Tools.host_triple())


class TestPatterns(unittest.TestCase):
    def test_single_star_stays_in_one_directory_and_double_star_recurses(self):
        paths = testctl.PathSet(["docs/*.md", "src/**", "!src/skip.rs"])
        self.assertTrue(paths.matches("docs/A.md"))
        self.assertFalse(paths.matches("docs/validation/A.md"))
        self.assertTrue(paths.matches("src/a/b.rs"))
        self.assertFalse(paths.matches("src/skip.rs"))


class TestDeepEvidenceAndRetry(unittest.TestCase):
    TRACE = ("==1== ERROR: libFuzzer: timeout after 11 seconds\n"
             "    #0 0x6252adc55ec1 in __sanitizer_print_stack_trace (/x/knowledge)\n"
             "    #1 0x6252add89ddb in fuzzer::PrintStackTrace() (/x/knowledge)\n"
             "    #2 0x6252add20f5d in fuzzer::Fuzzer::AlarmCallback() (/x/knowledge)\n"
             "    #3 0x76aa9b845caf  (/usr/lib/x86_64-linux-gnu/libc.so.6+0x45caf)\n"
             "    #4 0x76aa9b92c5a1 in fsync (/usr/lib/x86_64-linux-gnu/libc.so.6+0x12c5a1)\n"
             "    #5 0x6252adf96388 in <std::fs::File>::sync_all (/x/knowledge)\n"
             "\nSUMMARY: libFuzzer: timeout\n")

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.box = Sandbox(self.directory.name)

    def keys(self, report, field="executed"):
        return [item["key"] for item in report[field]]

    def area(self, name, kind="stress", estimate=1, fail_flag=False, command=None):
        flag = self.box.root / f"{name}.fail"
        code = f";raise SystemExit(1 if __import__('pathlib').Path({str(flag)!r}).exists() else 0)" if fail_flag else ""
        commands = [command] if command else [self.box.counter(name, code)]
        self.box.area(name, [f"{name}/**"], {"deep": Sandbox.config(commands, estimate_seconds=estimate, max_age_days=7)},
                      kind=kind, profiles=("nightly",))
        return flag

    def nightly(self, **options):
        return self.box.run("nightly", in_place=True, **options)

    def entry(self, key):
        return self.box.status()["entries"][key]

    def test_overhead_allowance_from_the_plan_defers_an_area_that_fits_only_without_it(self):
        self.box.budgets["deep_overhead_seconds"] = 30
        self.area("a", estimate=20)
        self.area("b", estimate=20)
        ticks = itertools.count()
        with mock.patch.object(testctl.time, "monotonic", side_effect=lambda: next(ticks) / 1000):
            code, report, _ = self.nightly(budget_minutes=1)
        self.assertEqual(code, 0)
        self.assertEqual(self.keys(report), ["a/deep"])
        self.assertEqual(self.keys(report, "deferred_due"), ["b/deep"])
        self.assertTrue(any("overhead allowance 30s per area from the plan" in note for note in report["notes"]))

    def test_measured_overhead_replaces_the_plan_value_and_records_each_area(self):
        self.box.budgets["deep_overhead_seconds"] = 30
        self.area("a")
        code, first, _ = self.nightly()
        self.assertEqual(code, 0)
        overhead = first["executed"][0]["overhead_seconds"]
        self.assertIsNotNone(overhead["before"])
        self.assertIsNotNone(overhead["after"])
        measured = self.box.status()["baselines"]["deep_overhead"]
        self.assertEqual(measured["run_id"], first["run_id"])
        self.assertAlmostEqual(measured["seconds"], round(overhead["before"] + overhead["after"], 1), delta=0.11)
        self.box.clock.advance(8)
        _, second, _ = self.nightly()
        self.assertTrue(any(f"measured in run {first['run_id']}" in note for note in second["notes"]))

    def test_build_and_test_seconds_come_from_the_cargo_finished_lines(self):
        log = self.box.root.parent / "build.log"
        log.write_text("   Compiling airust v0.6.12\n    Finished `release` profile [optimized] target(s) in 2m 43s\n"
                       "    Finished `test` profile [unoptimized] target(s) in 1.44s\n")
        self.assertEqual(testctl.BuildTime.seconds([log]), 164.4)
        empty = self.box.root.parent / "empty.log"
        empty.write_text("no build here\n")
        self.assertIsNone(testctl.BuildTime.seconds([empty, self.box.root.parent / "missing.log"]))
        line = "    Finished `test` profile [unoptimized] target(s) in 0.25s"
        self.area("a", command=["{python}", "-c", f"print({line!r})"])
        _, report, _ = self.nightly()
        item = report["executed"][0]
        self.assertEqual(item["build_seconds"], 0.2)
        self.assertEqual(self.entry("a/deep")["last_attempt"]["test_seconds"], item["test_seconds"])

    def test_pressure_is_recorded_at_start_and_end_or_marked_unavailable(self):
        proc = self.box.root.parent / "proc"
        (proc / "pressure").mkdir(parents=True)
        (proc / "loadavg").write_text("1.50 1.20 1.00 1/600 1234\n")
        (proc / "pressure" / "cpu").write_text("some avg10=0.10 avg60=0.20 avg300=0.30 total=1\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n")
        (proc / "pressure" / "io").write_text("some avg10=3.00 avg60=4.50 avg300=5.00 total=1\nfull avg10=1.00 avg60=2.00 avg300=3.00 total=1\n")
        self.area("a")
        with mock.patch.object(testctl.Pressure, "root", proc):
            _, report, text = self.nightly()
        pressure = report["executed"][0]["pressure"]
        for moment in ("start", "end"):
            self.assertEqual(pressure[moment]["loadavg1"], 1.5)
            self.assertEqual(pressure[moment]["io_some_avg60"], 4.5)
            self.assertEqual(pressure[moment]["io_full_avg60"], 2.0)
            self.assertEqual(pressure[moment]["cpu_some_avg10"], 0.1)
        self.assertIn("io 4.50 at start", text)
        with mock.patch.object(testctl.Pressure, "root", self.box.root.parent / "absent"):
            self.assertEqual(testctl.Pressure.sample(), {"unavailable": "FileNotFoundError"})

    def test_artifact_kind_comes_from_the_file_prefix(self):
        kinds = [testctl.FuzzArtifacts.kind(name) for name in
                 ("crash-1", "timeout-2", "oom-3", "leak-4", "slow-unit-5", "other-6", "/x/y/timeout-7")]
        self.assertEqual(kinds, ["crash", "timeout", "oom", "leak", "slow-unit", "unknown", "timeout"])
        self.assertEqual(testctl.FuzzArtifacts.verdict(["/a/crash-1", "/a/crash-2"], None), "crash (2 artifacts); artifacts retained")

    def test_timeout_location_names_a_system_call_or_program_code(self):
        self.assertEqual(testctl.FuzzArtifacts.timeout_location(self.TRACE), "system call (fsync)")
        program = self.TRACE.replace("in fsync (/usr/lib", "in <airust::Engine>::search (/usr/lib")
        self.assertEqual(testctl.FuzzArtifacts.timeout_location(program), "program code (<airust::Engine>::search)")
        self.assertIsNone(testctl.FuzzArtifacts.timeout_location("==1== ERROR: AddressSanitizer: heap-use-after-free\n"))
        self.assertEqual(testctl.FuzzArtifacts.verdict(["/a/timeout-1"], "system call (fsync)"),
                         "timeout (1 artifact); timeout in system call (fsync); I/O stall suspected; artifacts retained")

    def test_fuzz_report_names_kind_location_and_replay_command(self):
        self.box.area("fuzz-knowledge", ["a/**"], {"short": Sandbox.config([], deterministic=False, fuzz_seconds=60)},
                      kind="fuzz", profiles=("nightly", "full"))
        self.box.areas[-1]["fuzz"] = {"target": "knowledge", "features": [], "seeds": None, "max_len": 4096}
        self.box.commit()

        def spawn(command, cwd, env, log, deadline):
            if command[0] == "cargo":
                return testctl.PASSED, 0
            log.write(("#5\tINITED cov: 1\n" + self.TRACE + "#9\tDONE cov: 1\nstat::number_of_executed_units: 9\n").encode())
            prefix = next(arg.split("=", 1)[1] for arg in command if arg.startswith("-artifact_prefix="))
            (Path(prefix) / "timeout-fixture").write_bytes(b"x")
            return testctl.FAILED, 70

        with mock.patch.object(testctl.Tools, "versions", return_value=({}, [])), \
             mock.patch.object(testctl.Tools, "sysroot", return_value=None), \
             mock.patch.object(testctl.FuzzRunner, "spawn", side_effect=spawn):
            code, report, text = self.box.run("quick", candidate=True)
        fuzz = report["executed"][0]["fuzz"]
        self.assertEqual(code, 1)
        self.assertEqual(fuzz["artifact_kinds"], ["timeout"])
        self.assertEqual(fuzz["timeout_location"], "system call (fsync)")
        self.assertEqual(fuzz["verdict"], "timeout (1 artifact); timeout in system call (fsync); I/O stall suspected; artifacts retained")
        self.assertEqual(len(fuzz["replay"]), 1)
        self.assertIn("timeout-fixture", fuzz["replay"][0])
        self.assertIn("ASAN_OPTIONS=detect_leaks=0:abort_on_error=1:symbolize=1", fuzz["replay"][0])
        self.assertIn("REPLAY    ASAN_OPTIONS=", text)

    def known_failure(self, name, **options):
        flag = self.area(name, fail_flag=True, **options)
        flag.write_text("1")
        code, report, _ = self.nightly()
        self.assertEqual((code, report["executed"][-1]["result"]), (1, "failed"))
        return flag, report

    def test_retry_runs_a_named_known_failure_and_keeps_the_red_attempt(self):
        flag, first = self.known_failure("a")
        _, skipped, _ = self.nightly()
        self.assertEqual(skipped["executed"], [])
        flag.unlink()
        code, report, text = self.nightly(retry=["a/deep"], reason="artifact replayed three times without a failure")
        self.assertEqual((code, self.keys(report)), (0, ["a/deep"]))
        self.assertIn("known failure retried on request: artifact replayed three times without a failure", report["executed"][0]["reason"])
        self.assertEqual(report["retried_known_failures"], [{"key": "a/deep", "from_run": first["run_id"],
                                                             "reason": "artifact replayed three times without a failure"}])
        entry = self.entry("a/deep")
        self.assertEqual([item["run_id"] for item in entry["failed_attempts"]], [first["run_id"]])
        self.assertEqual(entry["retry_requests"][0]["from_run"], first["run_id"])
        self.assertEqual(entry["retry_requests"][0]["run_id"], report["run_id"])
        self.assertIn("RETRIED   a/deep", text)

    def test_retry_of_a_key_that_is_not_a_known_failure_exits_2_without_changing_the_status(self):
        self.area("a")
        self.assertEqual(self.nightly()[0], 0)
        before = (self.box.state / "status.json").read_bytes()
        plan = self.box.root.parent / "plan.json"
        doc = self.box.root.parent / "TESTPLAN.md"
        args = ["--root", str(self.box.root), "--state", str(self.box.state), "--plan", str(plan), "--doc", str(doc),
                "nightly", "--in-place", "--reason", "checked"]
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as error:
            self.assertEqual(testctl.Cli().main(args + ["--retry-known-failure", "a/deep"]), 2)
            self.assertEqual(testctl.Cli().main(args + ["--retry-known-failure", "unknown/deep"]), 2)
        self.assertIn("is not a known deep failure", error.getvalue())
        self.assertEqual((self.box.state / "status.json").read_bytes(), before)

    def test_retry_reason_is_required_nonblank_and_bounded(self):
        self.box.controller()
        for reason in (None, "   ", "x" * 501):
            with self.assertRaises(testctl.ControllerError):
                self.box.controller().run_profile("nightly", in_place=True, retry=["a/deep"], reason=reason)
        with self.assertRaises(testctl.ControllerError):
            self.box.controller().run_profile("nightly", in_place=True, reason="no key")
        with self.assertRaises(testctl.ControllerError):
            self.box.controller().run_profile("quick", retry=["a/deep"], reason="quick has no deep areas")
        self.assertFalse((self.box.state / "status.json").exists())

    def test_retry_runs_only_the_named_key(self):
        flag_a = self.area("a", fail_flag=True)
        flag_b = self.area("b", fail_flag=True)
        flag_a.write_text("1")
        flag_b.write_text("1")
        self.assertEqual(self.nightly()[0], 1)
        flag_a.unlink()
        flag_b.unlink()
        code, report, _ = self.nightly(retry=["a/deep"], reason="checked")
        self.assertEqual(code, 1)
        self.assertEqual(self.keys(report), ["a/deep"])
        self.assertEqual(self.keys(report, "known_failures"), ["b/deep"])

    def test_a_retried_area_that_fails_again_is_a_known_failure_again(self):
        _, first = self.known_failure("a")
        code, retried, _ = self.nightly(retry=["a/deep"], reason="checked")
        self.assertEqual((code, retried["executed"][0]["result"]), (1, "failed"))
        _, later, _ = self.nightly()
        self.assertEqual(later["executed"], [])
        self.assertEqual(self.keys(later, "known_failures"), ["a/deep"])
        entry = self.entry("a/deep")
        self.assertEqual([item["run_id"] for item in entry["failed_attempts"]], [first["run_id"]])
        self.assertEqual(entry["last_attempt"]["run_id"], retried["run_id"])

    def test_a_retry_request_holds_for_one_run_only(self):
        self.known_failure("a")
        self.nightly(retry=["a/deep"], reason="checked")
        _, later, _ = self.nightly()
        self.assertEqual(later["retried_known_failures"], [])
        self.assertEqual(len(self.entry("a/deep")["retry_requests"]), 1)

    def test_a_retried_area_ranks_first_but_keeps_to_the_budget(self):
        flag, _ = self.known_failure("a", estimate=10)
        flag.unlink()
        self.area("b", estimate=10)
        _, report, _ = self.nightly(retry=["a/deep"], reason="checked")
        self.assertEqual(self.keys(report), ["a/deep", "b/deep"])
        self.box.clock.advance(8)
        flag.write_text("1")
        self.assertEqual(self.nightly()[1]["executed"][0]["result"], "failed")
        flag.unlink()
        ticks = itertools.count()
        with mock.patch.object(testctl.time, "monotonic", side_effect=lambda: next(ticks) / 1000):
            _, small, _ = self.nightly(retry=["a/deep"], reason="checked", budget_minutes=0.1)
        self.assertEqual(small["executed"], [])
        self.assertIn("did not fit the remaining budget", small["deferred_due"][0]["reason"])

    def test_failed_attempts_and_retry_requests_are_bounded(self):
        self.known_failure("a")
        status = self.box.status()
        entry = status["entries"]["a/deep"]
        entry["failed_attempts"] = [{"run_id": f"old-{n}", "result": "failed"} for n in range(25)]
        entry["retry_requests"] = [{"run_id": f"old-{n}"} for n in range(25)]
        (self.box.state / "status.json").write_text(json.dumps(status))
        self.nightly(retry=["a/deep"], reason="checked")
        entry = self.entry("a/deep")
        self.assertEqual(len(entry["failed_attempts"]), 20)
        self.assertEqual(len(entry["retry_requests"]), 20)
        self.assertNotIn("old-0", [item["run_id"] for item in entry["failed_attempts"]])

    def test_a_retry_with_focus_on_another_kind_is_reported_and_not_executed(self):
        self.known_failure("a", kind="stress")
        code, report, _ = self.nightly(retry=["a/deep"], reason="checked", focus="miri-like")
        self.assertEqual(code, 1)
        self.assertEqual(report["executed"], [])
        self.assertEqual(self.keys(report, "known_failures"), ["a/deep"])
        self.assertTrue(any("retry on request not executed, --focus miri-like excludes kind stress" in gap for gap in report["gaps"]))
        self.assertNotIn("retry_requests", self.entry("a/deep"))

    def test_status_with_unknown_entry_fields_loads_and_keeps_them(self):
        self.area("a")
        self.nightly()
        status = self.box.status()
        status["entries"]["a/deep"]["future_field"] = {"kept": True}
        status["entries"]["unknown/deep"] = {"failed_attempts": [{"run_id": "x"}], "retry_requests": []}
        (self.box.state / "status.json").write_text(json.dumps(status))
        self.box.clock.advance(8)
        code, report, _ = self.nightly()
        self.assertEqual((code, self.keys(report)), (0, ["a/deep"]))
        saved = self.box.status()
        self.assertEqual(saved["entries"]["a/deep"]["future_field"], {"kept": True})
        self.assertEqual(saved["entries"]["unknown/deep"], {"failed_attempts": [{"run_id": "x"}], "retry_requests": []})
        self.assertEqual(list(self.box.state.glob("status.corrupt-*")), [])

    def test_reinclude_overrides_an_exclusion(self):
        paths = testctl.PathSet(["tests/**", "!tests/*.py", "+tests/pilot_workflow_test.py"])
        self.assertTrue(paths.matches("tests/pilot_workflow_test.py"))
        self.assertFalse(paths.matches("tests/other_test.py"))
        self.assertTrue(paths.matches("tests/core.rs"))


class TestPythonInputs(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("check_support", ROOT / "scripts" / "check_support.py")
        cls.module = importlib.util.module_from_spec(spec)
        with contextlib.redirect_stdout(io.StringIO()):
            spec.loader.exec_module(cls.module)

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / "scripts").mkdir()
        (self.root / "tests" / "fixtures" / "edges").mkdir(parents=True)
        (self.root / "tests" / "fixtures" / "edges" / "cases.json").write_text("[]")
        (self.root / "tests" / "suite_test.py").write_text("import helper\n")
        (self.root / "scripts" / "helper.py").write_text("import deep\n")
        (self.root / "scripts" / "deep.py").write_text("from pathlib import Path\nROOT = Path(__file__).resolve().parents[1]\n"
                                                         "FIXTURE = ROOT / 'tests' / 'fixtures' / 'edges'\n")

    def plan(self, inputs):
        return {"input_groups": {"crate": ["src/**", "tests/**", "!tests/*.py"]},
                "areas": [{"id": name, "inputs": inputs, "configs": {"default": {"commands": [["{python}", "-B", "tests/suite_test.py"]]}}}
                          for name in ("pilot-dataset", "pilot-workflow")]}

    def test_complete_inputs_pass_including_transitive_imports_and_rooted_paths(self):
        guard = self.module.PythonInputs(self.root, self.plan(["@crate", "+tests/suite_test.py", "scripts/helper.py", "scripts/deep.py"]))
        self.assertEqual(guard.check(), 8)

    def test_a_missing_transitive_input_is_named(self):
        guard = self.module.PythonInputs(self.root, self.plan(["tests/suite_test.py", "scripts/helper.py", "tests/fixtures/**"]))
        with self.assertRaises(SystemExit) as raised:
            guard.check()
        self.assertIn("scripts/deep.py, used by tests/suite_test.py, is missing from the inputs of the test area pilot-dataset",
                      str(raised.exception))

    def test_a_path_constant_without_a_plan_entry_is_named(self):
        (self.root / "scripts" / "deep.py").write_text("POLICY = 'docs/policy.json'\n")
        guard = self.module.PythonInputs(self.root, self.plan(["tests/suite_test.py", "scripts/helper.py", "scripts/deep.py"]))
        with self.assertRaises(SystemExit) as raised:
            guard.check()
        self.assertIn("docs/policy.json, used by tests/suite_test.py", str(raised.exception))


if __name__ == "__main__":
    unittest.main(verbosity=1)
