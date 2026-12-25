import argparse
import hashlib
import io
import json
import os
import platform
import random
import re
import shutil
import signal
import socket
import subprocess
import sys
import time
from datetime import datetime, timedelta, timezone
from functools import cached_property
from pathlib import Path

FORMAT_VERSION = 1
PASSED = "passed"
FAILED = "failed"
INCOMPLETE = "incomplete"
UNAVAILABLE = "unavailable"
DOC_START = "<!-- testctl:areas:start -->"
DOC_END = "<!-- testctl:areas:end -->"
FUZZ_RUSTFLAGS = (
    "--cfg fuzzing -Cdebug-assertions -Zsanitizer=address -Cpasses=sancov-module "
    "-Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters "
    "-Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares"
)
PASSTHROUGH_ENV = ("RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_BUILD_TARGET", "CARGO_ENCODED_RUSTFLAGS", "MIRIFLAGS")
FUZZ_ASAN_OPTIONS = "detect_leaks=0:abort_on_error=1:symbolize=1"
SYSTEM_CALLS = ("fsync", "fdatasync", "close", "write", "pwrite", "pwrite64", "read", "open", "openat", "rename", "renameat",
                "renameat2", "unlink", "unlinkat", "mkdir", "mkdirat", "rmdir", "ftruncate", "sync_file_range")
MAX_HISTORY = 20
MAX_RETRY_REASON_BYTES = 500
CARGO_ENV = {"CARGO_INCREMENTAL": "0", "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
             "CARGO_PROFILE_RELEASE_DEBUG": "0", "CARGO_TERM_COLOR": "never"}


class Pressure:
    root = Path("/proc")

    @classmethod
    def sample(cls):
        try:
            values = {"loadavg1": float((cls.root / "loadavg").read_text().split()[0])}
            for kind in ("cpu", "io"):
                for line in (cls.root / "pressure" / kind).read_text().splitlines():
                    scope, *fields = line.split()
                    pairs = dict(field.split("=", 1) for field in fields)
                    for window in ("avg10", "avg60"):
                        values[f"{kind}_{scope}_{window}"] = float(pairs[window])
            return values
        except (OSError, ValueError, KeyError, IndexError) as error:
            return {"unavailable": type(error).__name__}


class BuildTime:
    FINISHED = re.compile(r"^\s*Finished `[^`]+` profile \[[^\]]*\] target\(s\) in ((?:\d+h )?(?:\d+m )?[\d.]+s)", re.MULTILINE)

    @classmethod
    def seconds(cls, paths):
        values = []
        for path in paths:
            try:
                values.extend(cls.FINISHED.findall(path.read_text(errors="replace")))
            except OSError:
                continue
        return round(sum(cls.parse(value) for value in values), 1) if values else None

    @staticmethod
    def parse(value):
        return sum(float(amount) * {"h": 3600, "m": 60, "s": 1}[unit] for amount, unit in re.findall(r"([\d.]+)([hms])", value))


class FuzzArtifacts:
    KINDS = ("crash", "timeout", "oom", "leak", "slow-unit")
    FRAME = re.compile(r"^\s*#\d+ 0x[0-9a-fA-F]+ in (\S+)")
    HARNESS = ("__sanitizer", "fuzzer::", "__asan", "__interceptor", "__lsan")

    @classmethod
    def kind(cls, path):
        name = Path(path).name
        return next((kind for kind in cls.KINDS if name.startswith(kind + "-")), "unknown")

    @classmethod
    def timeout_location(cls, text):
        start = text.find("ERROR: libFuzzer: timeout after")
        if start < 0:
            return None
        for line in text[start:].splitlines()[1:]:
            stripped = line.strip()
            if not stripped:
                continue
            if not stripped.startswith("#"):
                return None
            match = cls.FRAME.match(line)
            if match is None or match.group(1).startswith(cls.HARNESS):
                continue
            name = match.group(1)
            return f"system call ({name})" if name in SYSTEM_CALLS else f"program code ({name})"
        return None

    @classmethod
    def verdict(cls, found, location):
        kinds = sorted({cls.kind(path) for path in found})
        text = f"{', '.join(kinds)} ({len(found)} artifact{'' if len(found) == 1 else 's'})"
        if location:
            text += f"; timeout in {location}" + ("; I/O stall suspected" if location.startswith("system call") else "")
        return text + "; artifacts retained"


class ControllerError(Exception):
    pass


class Clock:
    def now(self):
        return datetime.now(timezone.utc)

    def stamp(self, moment=None):
        return (moment or self.now()).isoformat(timespec="seconds")

    def parse(self, value):
        return datetime.fromisoformat(value) if value else None


class Digest:
    @staticmethod
    def text(value):
        return hashlib.sha256(value.encode()).hexdigest()

    @staticmethod
    def data(value):
        return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()

    @staticmethod
    def file(path):
        digest = hashlib.sha256()
        with open(path, "rb") as stream:
            for block in iter(lambda: stream.read(1 << 20), b""):
                digest.update(block)
        return digest.hexdigest()


class AtomicFile:
    @staticmethod
    def write_json(path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        temporary = path.with_name(f".{path.name}.{os.getpid()}.tmp")
        try:
            with open(temporary, "w") as stream:
                stream.write(json.dumps(value, indent=2, sort_keys=True) + "\n")
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(temporary, path)
        finally:
            if temporary.exists():
                temporary.unlink()
        directory = os.open(path.parent, os.O_RDONLY)
        try:
            os.fsync(directory)
        finally:
            os.close(directory)


class Pattern:
    def __init__(self, text):
        self.text = text
        parts = []
        index = 0
        while index < len(text):
            if text.startswith("**", index):
                parts.append(".*")
                index += 2
            elif text[index] == "*":
                parts.append("[^/]*")
                index += 1
            elif text[index] == "?":
                parts.append("[^/]")
                index += 1
            else:
                parts.append(re.escape(text[index]))
                index += 1
        self.regex = re.compile("".join(parts) + r"\Z")

    def matches(self, path):
        return self.regex.match(path) is not None


class PathSet:
    def __init__(self, patterns):
        self.include = [Pattern(p) for p in patterns if not p.startswith(("!", "+"))]
        self.exclude = [Pattern(p[1:]) for p in patterns if p.startswith("!")]
        self.reinclude = [Pattern(p[1:]) for p in patterns if p.startswith("+")]

    def matches(self, path):
        if any(p.matches(path) for p in self.reinclude):
            return True
        return any(p.matches(path) for p in self.include) and not any(p.matches(path) for p in self.exclude)

    def select(self, paths):
        return [path for path in paths if self.matches(path)]


class AreaConfig:
    def __init__(self, area, name, raw):
        self.area = area
        self.name = name
        self.raw = raw
        self.commands = raw.get("commands", [])
        self.deterministic = raw.get("deterministic", True)
        self.repeat = int(raw.get("repeat", 1))
        self.max_age_days = raw.get("max_age_days")
        self.timeout = float(raw["timeout_seconds"])
        self.estimate = float(raw["estimate_seconds"])
        self.fuzz_seconds = raw.get("fuzz_seconds")
        if self.repeat < 1 or self.timeout <= 0 or self.estimate <= 0:
            raise ControllerError(f"invalid budget in {self.key}")
        if area.kind == "fuzz" and not self.fuzz_seconds:
            raise ControllerError(f"fuzz config without fuzz_seconds: {self.key}")
        if area.kind != "fuzz" and not self.commands:
            raise ControllerError(f"config without commands: {self.key}")

    @property
    def key(self):
        return f"{self.area.id}/{self.name}"

    @property
    def deep(self):
        return self.max_age_days is not None

    @property
    def trigger_only(self):
        return self.name == "short" and not self.deep

    def max_age(self):
        return timedelta(days=self.max_age_days) if self.deep else None

    def definition(self):
        return {"area": self.area.raw, "config": self.name}


class Area:
    def __init__(self, raw, groups):
        self.raw = raw
        self.id = raw["id"]
        self.purpose = raw["purpose"]
        self.kind = raw["kind"]
        self.profiles = set(raw["profiles"])
        self.toolchain = raw.get("toolchain", "default")
        self.inputs = PathSet(self.expand(raw["inputs"], groups))
        self.triggers = PathSet(raw.get("triggers", []))
        self.has_triggers = bool(raw.get("triggers"))
        self.fuzz = raw.get("fuzz")
        self.configs = {name: AreaConfig(self, name, value) for name, value in raw["configs"].items()}

    @staticmethod
    def expand(patterns, groups):
        result = []
        for pattern in patterns:
            if pattern.startswith("@"):
                if pattern[1:] not in groups:
                    raise ControllerError(f"unknown input group {pattern}")
                result.extend(groups[pattern[1:]])
            else:
                result.append(pattern)
        return result

    def toolchains(self, config):
        names = set() if self.toolchain is None else {self.toolchain}
        for command in config.commands:
            if command and command[0] == "cargo" and len(command) > 1 and command[1].startswith("+"):
                names.add(command[1][1:])
        return sorted(names)

    def uses_python(self, config):
        return any("{python}" in command for command in config.commands)


class Plan:
    def __init__(self, path):
        try:
            self.path = path.resolve()
            content = self.path.read_bytes()
            with io.TextIOWrapper(io.BytesIO(content)) as stream:
                self.raw = json.load(stream)
        except (OSError, ValueError) as error:
            raise ControllerError(f"cannot read test plan {path}: {error}") from error
        self.sha256 = hashlib.sha256(content).hexdigest()
        if self.raw.get("format_version") != FORMAT_VERSION:
            raise ControllerError("unsupported test plan format")
        self.budgets = self.raw["budgets"]
        self.host = self.raw.get("host_triple") or Tools.host_triple()
        self.areas = [Area(raw, self.raw["input_groups"]) for raw in self.raw["areas"]]
        ids = [area.id for area in self.areas]
        if len(ids) != len(set(ids)):
            raise ControllerError("duplicate area identifiers")
        self.all_inputs = PathSet(["**.rs"] + [p for area in self.raw["areas"] for p in Area.expand(area["inputs"], self.raw["input_groups"]) + area.get("triggers", []) if not p.startswith("!")])

    def configs(self):
        return [config for area in self.areas for config in area.configs.values()]

    def render_table(self):
        rows = ["| Area | Config | Kind | Profiles | Max age | Trigger paths | Commands | Purpose |",
                "| --- | --- | --- | --- | --- | --- | --- | --- |"]
        for config in self.configs():
            area = config.area
            if area.kind == "fuzz":
                commands = f"libFuzzer `{area.fuzz['target']}` for {config.fuzz_seconds} s (ASAN, nightly)"
            else:
                rendered = ["`" + " ".join(command).replace("|", "\\|") + "`" for command in config.commands]
                commands = "<br>".join(rendered) + (f" (x{config.repeat})" if config.repeat > 1 else "")
            age = f"{config.max_age_days} d" if config.deep else "input change"
            triggers = ", ".join(f"`{t}`" for t in area.raw.get("triggers", [])) or "-"
            profiles = ", ".join(sorted(area.profiles | ({"quick (trigger)"} if config.trigger_only else set())))
            rows.append(f"| {area.id} | {config.name} | {area.kind} | {profiles} | {age} | {triggers} | {commands} | {area.purpose} |")
        return "\n".join(rows)

    def documentation(self, doc):
        text = doc.read_text()
        if DOC_START not in text or DOC_END not in text:
            raise ControllerError(f"{doc} lacks the generated area markers")
        head, rest = text.split(DOC_START, 1)
        _, tail = rest.split(DOC_END, 1)
        return text, head + DOC_START + "\n" + self.render_table() + "\n" + DOC_END + tail


class Tools:
    def __init__(self, cwd):
        self.cwd = cwd
        self.cache = {}

    @staticmethod
    def host_triple():
        try:
            output = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
        except (OSError, subprocess.CalledProcessError):
            return None
        match = re.search(r"^host: (\S+)$", output, re.MULTILINE)
        return match.group(1) if match else None

    def probe(self, command):
        key = tuple(command)
        if key not in self.cache:
            try:
                result = subprocess.run(command, cwd=self.cwd, capture_output=True, text=True, timeout=120)
                self.cache[key] = result.stdout.strip() if result.returncode == 0 else None
            except (OSError, subprocess.TimeoutExpired):
                self.cache[key] = None
        return self.cache[key]

    def toolchain(self, name):
        prefix = [] if name == "default" else ["+" + name]
        rustc = self.probe(["rustc", *prefix, "-vV"])
        cargo = self.probe(["cargo", *prefix, "-V"])
        if rustc is None or cargo is None:
            return None
        return {"rustc": rustc, "cargo": cargo}

    def versions(self, area, config):
        versions = {}
        missing = []
        for name in area.toolchains(config):
            found = self.toolchain(name)
            if found is None:
                missing.append(f"Rust toolchain {name}")
            versions[name] = found
        if area.kind == "miri":
            versions["miri"] = self.probe(["cargo", "+nightly", "miri", "--version"])
            if versions["miri"] is None:
                missing.append("cargo-miri (nightly)")
        if area.uses_python(config):
            versions["python"] = platform.python_version()
        return versions, missing

    def sysroot(self, name):
        prefix = [] if name == "default" else ["+" + name]
        return self.probe(["rustc", *prefix, "--print", "sysroot"])


class Workspace:
    def __init__(self, root, isolated):
        self.root = root
        self.isolated = isolated
        self.hashes = {}
        self.listing = None

    @cached_property
    def tools(self):
        return Tools(self.root)

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.root, capture_output=True, check=True).stdout

    def files(self):
        if self.listing is None:
            listed = self.git("ls-files", "-z", "--cached", "--others", "--exclude-standard").split(b"\0")
            names = sorted({name.decode() for name in listed if name})
            self.listing = [name for name in names if (self.root / name).is_file()]
        return self.listing

    def digest(self, name):
        if name not in self.hashes:
            self.hashes[name] = Digest.file(self.root / name)
        return self.hashes[name]

    def manifest(self, pathset):
        return {name: self.digest(name) for name in pathset.select(self.files())}

    def head(self):
        try:
            return self.git("rev-parse", "HEAD").decode().strip()
        except (OSError, subprocess.CalledProcessError):
            return None

    def porcelain_status(self, *paths):
        return self.git("--no-optional-locks", "--literal-pathspecs", "status", "--porcelain=v1", "-z", "--untracked-files=all", "--", *paths)

    def file_clean(self, name):
        try:
            tracked = self.git("--literal-pathspecs", "ls-files", "-z", "--", name)
            return bool(tracked) and not self.porcelain_status(name)
        except (OSError, subprocess.CalledProcessError):
            return None

    def dirty(self):
        status = self.porcelain_status().split(b"\0")
        return sorted({entry[3:].decode() for entry in status if len(entry) > 3})


class Lock:
    def __init__(self, path):
        self.path = path
        self.held = False

    @staticmethod
    def alive(pid):
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return False
        except PermissionError:
            return True
        return True

    def acquire(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        for _ in range(2):
            try:
                descriptor = os.open(self.path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
            except FileExistsError:
                try:
                    owner = json.loads(self.path.read_text())
                    pid = int(owner["pid"])
                    same_host = owner.get("host") == socket.gethostname()
                except (OSError, ValueError, KeyError, TypeError):
                    owner, pid, same_host = None, None, True
                if pid is not None and same_host and self.alive(pid):
                    raise ControllerError(f"another testctl run is active (pid {pid}); parallel duplicate runs are refused")
                if pid is not None and not same_host:
                    raise ControllerError(f"lock held by host {owner.get('host')}; remove {self.path} only if that run is gone")
                self.path.unlink(missing_ok=True)
                continue
            with os.fdopen(descriptor, "w") as stream:
                stream.write(json.dumps({"pid": os.getpid(), "host": socket.gethostname(), "started": Clock().stamp()}))
            self.held = True
            return
        raise ControllerError("could not acquire the testctl lock")

    def release(self):
        if self.held:
            self.path.unlink(missing_ok=True)
            self.held = False


class StatusStore:
    def __init__(self, directory):
        self.directory = directory
        self.path = directory / "status.json"
        self.manifests = directory / "manifests"
        self.notes = []
        self.planned = set()
        self.invalid_manifests = set()
        self.data = self.load()

    def empty(self):
        return {"format_version": FORMAT_VERSION, "entries": {}, "baselines": {}}

    def load(self):
        if not self.path.exists():
            self.notes.append("no previous run status; nothing can be reused")
            return self.empty()
        try:
            data = json.loads(self.path.read_text())
            if (not isinstance(data, dict) or data.get("format_version") != FORMAT_VERSION
                    or not isinstance(data.get("entries"), dict)):
                raise ValueError("unexpected status format")
            data.setdefault("baselines", {})
            if not isinstance(data["baselines"], dict):
                raise ValueError("baselines is not an object")
            for entry in data["entries"].values():
                if not isinstance(entry, dict):
                    raise ValueError("entry is not an object")
            return data
        except (OSError, ValueError) as error:
            backup = self.path.with_name(f"status.corrupt-{int(time.time())}.json")
            shutil.copy2(self.path, backup)
            self.notes.append(f"status was unreadable ({error}); preserved as {backup.name}; nothing reused")
            return self.empty()

    def entry(self, key):
        return self.data["entries"].setdefault(key, {})

    def peek(self, key):
        return self.data["entries"].get(key, {})

    def store_manifest(self, manifest):
        identifier = Digest.data(manifest)
        path = self.manifests / f"{identifier}.json"
        if self.read_manifest(identifier) is None:
            self.invalid_manifests.add(identifier)
            AtomicFile.write_json(path, manifest)
        self.planned.add(identifier)
        return identifier

    def read_manifest(self, identifier):
        if not isinstance(identifier, str) or not re.fullmatch(r"[a-f0-9]{64}", identifier):
            return None
        try:
            manifest = json.loads((self.manifests / f"{identifier}.json").read_text())
            return manifest if isinstance(manifest, dict) and Digest.data(manifest) == identifier else None
        except (OSError, ValueError, TypeError):
            return None

    def save(self):
        AtomicFile.write_json(self.path, self.data)
        referenced = set(self.planned)
        baseline = self.data["baselines"].get("quick")
        if isinstance(baseline, dict) and isinstance(baseline.get("manifest"), str):
            referenced.add(baseline["manifest"])
        for entry in self.data["entries"].values():
            for record in (entry.get("last_attempt"), entry.get("last_success")):
                if isinstance(record, dict) and isinstance(record.get("manifest"), str):
                    referenced.add(record["manifest"])
        if self.manifests.exists():
            for path in self.manifests.glob("*.json"):
                if path.stem not in referenced:
                    path.unlink(missing_ok=True)


class Execution:
    def __init__(self, config, fingerprint, manifest_id, versions, missing, workspace, tools, reason):
        self.config = config
        self.fingerprint = fingerprint
        self.manifest_id = manifest_id
        self.versions = versions
        self.missing = missing
        self.workspace = workspace
        self.tools = tools
        self.reason = reason


class CommandRunner:
    def __init__(self, controller):
        self.controller = controller

    def environment(self, workspace, toolchain):
        env = dict(os.environ)
        env.update(CARGO_ENV)
        lane = ("worktree-" if workspace.isolated else "") + (toolchain or "default")
        env["CARGO_TARGET_DIR"] = str(self.controller.state / "target" / lane)
        return env

    def substitute(self, command, log_dir):
        return [part.replace("{python}", sys.executable).replace("{log_dir}", str(log_dir)) for part in command]

    def spawn(self, command, cwd, env, log, deadline):
        log.write(f"\n$ {' '.join(command)}\n".encode())
        log.flush()
        try:
            process = subprocess.Popen(command, cwd=cwd, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        except FileNotFoundError as error:
            log.write(f"missing executable: {error}\n".encode())
            return UNAVAILABLE, None
        try:
            code = process.wait(timeout=max(1.0, deadline - time.monotonic()))
        except subprocess.TimeoutExpired:
            self.stop(process)
            log.write(b"\ntimeout: process group stopped\n")
            return INCOMPLETE, None
        except KeyboardInterrupt:
            self.stop(process)
            raise
        return (PASSED if code == 0 else FAILED), code

    @staticmethod
    def stop(process):
        for sent in (signal.SIGTERM, signal.SIGKILL):
            try:
                os.killpg(process.pid, sent)
            except ProcessLookupError:
                return
            try:
                process.wait(timeout=10)
                return
            except subprocess.TimeoutExpired:
                continue

    def run(self, execution, log_path, log_dir):
        config = execution.config
        env = self.environment(execution.workspace, config.area.toolchain)
        deadline = time.monotonic() + config.timeout
        commands = []
        result, code = PASSED, 0
        with open(log_path, "ab") as log:
            for iteration in range(config.repeat):
                for command in config.commands:
                    resolved = self.substitute(command, log_dir)
                    commands.append(resolved)
                    if config.repeat > 1:
                        log.write(f"\n== iteration {iteration + 1}/{config.repeat}\n".encode())
                    result, code = self.spawn(resolved, execution.workspace.root, env, log, deadline)
                    if result != PASSED:
                        return {"result": result, "exit_code": code, "commands": commands, "completed_iterations": iteration}
        return {"result": result, "exit_code": code, "commands": commands, "completed_iterations": config.repeat}


class FuzzRunner(CommandRunner):
    def run(self, execution, log_path, log_dir):
        config = execution.config
        spec = config.area.fuzz
        workspace = execution.workspace
        plan = self.controller.plan
        env = dict(os.environ)
        env.update(CARGO_ENV)
        env["RUSTFLAGS"] = FUZZ_RUSTFLAGS
        env["CARGO_TARGET_DIR"] = str(self.controller.state / "target" / ("worktree-fuzz" if workspace.isolated else "fuzz"))
        deadline = time.monotonic() + config.timeout
        build = ["cargo", "+nightly", "build", "--manifest-path", "fuzz/Cargo.toml", "--release", "--locked",
                 "--target", plan.host, "--no-default-features", "--features", ",".join(spec["features"]), "--bin", spec["target"]]
        corpus = self.controller.state / "fuzz" / "corpus" / spec["target"]
        artifacts = self.controller.state / "fuzz" / "artifacts" / spec["target"] / self.controller.run_id
        corpus.mkdir(parents=True, exist_ok=True)
        artifacts.mkdir(parents=True, exist_ok=True)
        seed = random.SystemRandom().randrange(1, 2**31 - 1)
        binary = Path(env["CARGO_TARGET_DIR"]) / plan.host / "release" / spec["target"]
        run = [str(binary), f"-max_total_time={int(config.fuzz_seconds)}", f"-seed={seed}", "-timeout=10",
               "-rss_limit_mb=2048", f"-max_len={spec['max_len']}", "-detect_leaks=0", "-print_final_stats=1",
               f"-artifact_prefix={artifacts}/", str(corpus)]
        if spec.get("seeds") and (workspace.root / spec["seeds"]).is_dir():
            run.append(str(workspace.root / spec["seeds"]))
        backend_fixtures = workspace.root / "crates/airust-pdf-backend/tests/fixtures"
        if spec["target"] == "pdf" and backend_fixtures.is_dir():
            run.append(str(backend_fixtures))
        before = len(list(corpus.iterdir()))
        with open(log_path, "ab") as log:
            result, code = self.spawn(build, workspace.root, env, log, deadline)
            if result != PASSED:
                return {"result": result, "exit_code": code, "commands": [build], "fuzz": {"stage": "build", "seed": seed}}
            runtime_env = dict(os.environ)
            runtime_env["ASAN_OPTIONS"] = FUZZ_ASAN_OPTIONS
            sysroot = execution.tools.sysroot("nightly")
            if sys.platform == "darwin" and sysroot:
                runtime_env["DYLD_LIBRARY_PATH"] = str(Path(sysroot) / "lib" / "rustlib" / plan.host / "lib")
            started = time.monotonic()
            result, code = self.spawn(run, workspace.root, runtime_env, log, deadline)
            elapsed = time.monotonic() - started
        text = log_path.read_text(errors="replace")
        stats = {key: int(value) for key, value in re.findall(r"stat::(\w+):\s+(\d+)", text)}
        markers = re.findall(r"^#(\d+)[ \t]+(INITED|DONE)\b", text, re.MULTILINE)
        labels = [label for _, label in markers]
        marker_issues = []
        for label in ("INITED", "DONE"):
            count = labels.count(label)
            if count == 0:
                marker_issues.append(f"missing {label} marker")
            elif count > 1:
                marker_issues.append(f"multiple {label} markers")
        init_units = done_units = search_units = None
        if not marker_issues:
            if labels != ["INITED", "DONE"]:
                marker_issues.append("DONE precedes INITED")
            else:
                init, done = (int(units) for units, _ in markers)
                if done < init:
                    marker_issues.append("DONE count below INITED")
                else:
                    init_units, done_units, search_units = init, done, done - init
        found = sorted(str(path) for path in artifacts.iterdir() if path.is_file())
        if not found:
            artifacts.rmdir()
        if result == PASSED and (found or stats.get("number_of_executed_units", 0) == 0):
            result = FAILED
        if result == PASSED:
            if search_units == 0:
                verdict = "corpus replay completed without a crash"
            elif search_units is None:
                verdict = "no crash found; search extent unknown"
            else:
                verdict = "no crash found within the search budget (not a correctness proof)"
        elif found:
            location = FuzzArtifacts.timeout_location(text) if any(FuzzArtifacts.kind(p) == "timeout" for p in found) else None
            verdict = FuzzArtifacts.verdict(found, location)
        else:
            verdict = "fuzz run did not complete"
        return {"result": result, "exit_code": code, "commands": [build, run],
                "fuzz_marker_issue": ", ".join(marker_issues),
                "fuzz": {"seed": seed, "seconds": round(elapsed, 1), "executed_units": stats.get("number_of_executed_units"),
                         "init_units": init_units, "done_units": done_units, "search_units": search_units,
                         "peak_rss_mb": stats.get("peak_rss_mb"), "corpus_files_before": before,
                         "corpus_files_after": len(list(corpus.iterdir())), "artifacts": found,
                         "artifact_kinds": sorted({FuzzArtifacts.kind(path) for path in found}),
                         "timeout_location": FuzzArtifacts.timeout_location(text) if found else None,
                         "replay": [f"ASAN_OPTIONS={FUZZ_ASAN_OPTIONS} {binary} -timeout=10 -rss_limit_mb=2048 {path}" for path in found],
                         "verdict": verdict}}


class DeepBudget:
    def __init__(self, seconds, by_estimate, overhead=0.0):
        self.seconds = seconds
        self.by_estimate = by_estimate
        self.overhead = overhead if by_estimate else 0.0
        self.started = time.monotonic()
        self.estimated = 0.0

    def remaining(self):
        elapsed = self.seconds - (time.monotonic() - self.started)
        return min(elapsed, self.seconds - self.estimated) if self.by_estimate else elapsed

    def fits(self, estimate):
        return estimate + self.overhead <= self.remaining()

    def start(self, estimate):
        self.estimated += estimate + self.overhead


class Report:
    def __init__(self, profile, run_id, clock, controller_digest, plan):
        self.profile = profile
        self.run_id = run_id
        self.clock = clock
        self.started = clock.stamp()
        self.invoking_checkout = {"head": None, "clean": None, "controller_clean": None}
        self.controller_sha256 = controller_digest
        self.plan = {"path": str(plan.path), "sha256": plan.sha256, "clean": None}
        self.target_commit = None
        self.executed = []
        self.reused = []
        self.skipped = []
        self.known_failures = []
        self.deferred = []
        self.retried = []
        self.gaps = []
        self.notes = []
        self.termination = None

    def record_termination(self, error):
        interrupt = isinstance(error, KeyboardInterrupt)
        if self.termination is None:
            self.termination = {"kind": "interrupted" if interrupt else "controller_error",
                                "type": type(error).__name__, "message": str(error)}

    def failed(self):
        return (self.termination is not None or any(item["result"] != PASSED for item in self.executed)
                or bool(self.known_failures))

    def retain_failure(self, key, attempt):
        self.known_failures.append({"key": key, "result": attempt["result"],
                                    "from_run": attempt["run_id"], "log": attempt.get("log")})

    def document(self):
        return {"run_id": self.run_id, "profile": self.profile, "started_at": self.started, "finished_at": self.clock.stamp(),
                "invoking_checkout": self.invoking_checkout, "controller_sha256": self.controller_sha256,
                "plan": self.plan, "target_commit": self.target_commit,
                "executed": self.executed, "reused": self.reused, "skipped": self.skipped,
                "known_failures": self.known_failures, "deferred_due": self.deferred,
                "retried_known_failures": self.retried, "gaps": self.gaps, "notes": self.notes,
                "overall": FAILED if self.failed() else PASSED,
                **({"termination": self.termination} if self.termination is not None else {})}

    def render(self):
        lines = [f"testctl {self.profile} run {self.run_id}"]
        clean = {True: "yes", False: "no", None: "unknown"}
        lines.append(f"  identity: invoking HEAD {self.invoking_checkout['head'] or 'unknown'} "
                     f"(checkout clean: {clean[self.invoking_checkout['clean']]}), "
                     f"controller SHA-256 {self.controller_sha256} (clean: {clean[self.invoking_checkout['controller_clean']]}), "
                     f"plan {json.dumps(self.plan['path'])} (SHA-256 {self.plan['sha256']}, "
                     f"clean: {clean[self.plan['clean']]}), target {self.target_commit or 'unknown'}")
        for note in self.notes:
            lines.append(f"  note: {note}")
        for item in self.executed:
            fuzz = item.get("fuzz") or {}
            extra = f" [{fuzz['verdict']}]" if "verdict" in fuzz else ""
            if "search_units" in fuzz:
                fields = (("INITED", "init_units"), ("DONE", "done_units"), ("search", "search_units"))
                units = " ".join(f"{label}={fuzz[key] if fuzz[key] is not None else 'unknown'}" for label, key in fields)
                extra += f" [{units} runtime={fuzz['seconds']:.1f}s including corpus loading]"
            counts = f" tests={item['tests']}" if item.get("tests") else ""
            if item.get("build_seconds") is not None:
                extra += f" [build {item['build_seconds']:.1f}s, test {item['test_seconds']:.1f}s]"
            overhead = item.get("overhead_seconds") or {}
            if overhead.get("before") is not None:
                extra += f" [overhead {overhead['before']:.1f}s before, {overhead['after']:.1f}s after]"
            pressure = item.get("pressure") or {}
            if "io_some_avg60" in pressure.get("start", {}):
                extra += (f" [load {pressure['start']['loadavg1']:.2f}, cpu {pressure['start']['cpu_some_avg60']:.2f}, "
                          f"io {pressure['start']['io_some_avg60']:.2f} at start]")
            lines.append(f"  EXECUTED  {item['key']:<32} {item['result']:<11} {item['duration_seconds']:>8.1f}s{counts}{extra} ({item['reason']})")
            for command in (item.get("fuzz") or {}).get("replay", []):
                lines.append(f"  REPLAY    {command}")
        for item in self.reused:
            lines.append(f"  REUSED    {item['key']:<32} passed in run {item['from_run']} at {item['at']} (identical inputs and configuration)")
        for item in self.retried:
            lines.append(f"  RETRIED   {item['key']:<32} known failure of run {item['from_run']} retried on request: {item['reason']}")
        for item in self.known_failures:
            lines.append(f"  FAILING   {item['key']:<32} {item['result']} in run {item['from_run']}; inputs unchanged, fix required ({item['log']})")
        for item in self.skipped:
            lines.append(f"  SKIPPED   {item['key']:<32} {item['reason']}")
        for item in self.deferred:
            lines.append(f"  DUE       {item['key']:<32} {item['reason']}")
        for gap in self.gaps:
            lines.append(f"  GAP       {gap}")
        if self.termination is not None:
            detail = self.termination["message"]
            lines.append(f"  ABORTED   {self.termination['type']}" + (f": {detail}" if detail else ""))
        lines.append("  RESULT    " + ("FAILED" if self.failed() else "passed"))
        return "\n".join(lines)


class Controller:
    def __init__(self, root, state, plan_path=None, doc_path=None, clock=None):
        self.root = root.resolve()
        self.state = state.resolve()
        self.plan_path = plan_path or self.root / "docs" / "testplan.json"
        self.doc_path = doc_path or self.root / "docs" / "TESTPLAN.md"
        self.plan = Plan(self.plan_path)
        self.clock = clock or Clock()
        self.run_id = self.clock.now().strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(4).hex()
        self.controller_path = Path(__file__).resolve()
        self.controller_digest = Digest.file(self.controller_path)
        self.area_mark = None
        self.overheads = []
        self.retry = {}

    def fingerprint(self, config, manifest, versions):
        env = {name: os.environ.get(name) for name in PASSTHROUGH_ENV}
        if config.area.kind == "fuzz":
            env = {"fuzz_rustflags": FUZZ_RUSTFLAGS}
        return Digest.data({"definition": config.definition(), "controller": self.controller_digest, "inputs": manifest,
                            "tools": versions, "env": env, "cargo_env": CARGO_ENV, "host": self.plan.host})

    def prepare(self, store, workspace, config, reason):
        manifest = workspace.manifest(config.area.inputs)
        tools = workspace.tools
        versions, missing = tools.versions(config.area, config)
        fingerprint = self.fingerprint(config, manifest, versions)
        return Execution(config, fingerprint, Digest.data(manifest), versions, missing, workspace, tools, reason)

    def success_time(self, store, report, execution, now):
        entry = store.peek(execution.config.key)
        attempt, success = entry.get("last_attempt"), entry.get("last_success")
        if success is None and (not isinstance(attempt, dict) or attempt.get("result") != PASSED):
            return None, "never run"
        reason = None
        if (not isinstance(attempt, dict) or not isinstance(success, dict)
                or attempt.get("result") != PASSED or success.get("result") != PASSED):
            reason = "last attempt and last success must both be passed"
        elif not isinstance(success.get("run_id"), str) or not success["run_id"].strip() or attempt.get("run_id") != success["run_id"]:
            reason = "last attempt and last success need the same nonempty run ID"
        elif attempt.get("fingerprint") != success.get("fingerprint"):
            reason = "last attempt and last success have different fingerprints"
        elif success.get("fingerprint") != execution.fingerprint:
            return None, "relevant inputs, configuration or toolchain changed since last success"
        else:
            for record in (attempt, success):
                try:
                    finished = self.clock.parse(record.get("finished_at"))
                    if finished is None or finished.utcoffset() is None:
                        reason = "finish timestamp is missing or has no time zone"
                    elif finished > now:
                        reason = "finish timestamp is in the future"
                except (TypeError, ValueError, OverflowError):
                    reason = "finish timestamp is unreadable"
                if reason:
                    break
            if reason is None:
                identifier = success.get("manifest")
                manifest = store.read_manifest(identifier)
                if (identifier != attempt.get("manifest") or manifest is None or identifier in store.invalid_manifests):
                    reason = "coverage manifest is missing or does not match its ID"
                elif identifier != execution.manifest_id:
                    reason = "coverage manifest does not describe the current inputs"
                else:
                    return finished, None
        report.notes.append(f"{execution.config.key}: coverage not credited: {reason}")
        return None, reason

    def reusable(self, store, report, execution):
        if not execution.config.deterministic:
            return None
        now = self.clock.now()
        finished, _ = self.success_time(store, report, execution, now)
        max_age = execution.config.max_age()
        if finished is None or (max_age and now - finished >= max_age):
            return None
        return store.peek(execution.config.key)["last_success"]

    def known_failure(self, store, execution):
        attempt = store.peek(execution.config.key).get("last_attempt")
        if not isinstance(attempt, dict) or attempt.get("result") != FAILED or attempt.get("fingerprint") != execution.fingerprint:
            return None
        run_id = attempt.get("run_id")
        return attempt if isinstance(run_id, str) and run_id.strip() else None

    def next_due(self, config, success):
        if not success:
            return "now"
        if config.deep:
            return self.clock.stamp(self.clock.parse(success["finished_at"]) + config.max_age())
        return "on relevant input, configuration or toolchain change"

    def execute(self, store, report, execution):
        config = execution.config
        manifest = execution.workspace.manifest(config.area.inputs)
        manifest_id = store.store_manifest(manifest)
        log_dir = self.state / "logs" / self.run_id
        log_dir.mkdir(parents=True, exist_ok=True)
        area_dir = log_dir / config.key.replace("/", "-")
        area_dir.mkdir(exist_ok=True)
        log_path = log_dir / (config.key.replace("/", "-") + ".log")
        started_wall = self.clock.stamp()
        started = time.monotonic()
        before = round(started - self.area_mark, 1) if self.area_mark is not None else None
        pressure = {"start": Pressure.sample()}
        print(f"-> {config.key} ({execution.reason})", flush=True)
        interruption = None
        if execution.missing:
            log_path.write_text("unavailable: " + ", ".join(execution.missing) + "\n")
            outcome = {"result": UNAVAILABLE, "exit_code": None, "commands": config.commands}
            report.gaps.append(f"{config.key}: missing tool(s) {', '.join(execution.missing)}; not executed, not passed")
        else:
            runner = FuzzRunner(self) if config.area.kind == "fuzz" else CommandRunner(self)
            try:
                outcome = runner.run(execution, log_path, area_dir)
            except KeyboardInterrupt as error:
                interruption = error
                outcome = {"result": INCOMPLETE, "exit_code": None, "commands": config.commands, "interrupted": True}
        finished = time.monotonic()
        pressure["end"] = Pressure.sample()
        build = BuildTime.seconds([log_path, *sorted(area_dir.rglob("*.log"))])
        tests = self.test_counts(log_path)
        if outcome["result"] == PASSED and config.area.kind in ("test", "concurrency") and tests["passed"] == 0:
            outcome["result"] = FAILED
            outcome["guard"] = "no tests were executed; a filter or target mismatch is a failure, not a pass"
        if not any(area_dir.iterdir()):
            area_dir.rmdir()
        record = {"run_id": self.run_id, "profile": report.profile, "started_at": started_wall, "finished_at": self.clock.stamp(),
                  "duration_seconds": round(time.monotonic() - started, 1), "result": outcome["result"],
                  "exit_code": outcome.get("exit_code"), "fingerprint": execution.fingerprint, "manifest": manifest_id,
                  "commands": outcome.get("commands"), "tools": execution.versions,
                  "configuration": {"kind": config.area.kind, "config": config.name, "repeat": config.repeat,
                                    "deterministic": config.deterministic, "env": CARGO_ENV,
                                    "passthrough_env": {n: os.environ.get(n) for n in PASSTHROUGH_ENV if os.environ.get(n)}},
                  "git": {"head": execution.workspace.head(), "isolated_worktree": execution.workspace.isolated,
                          "uncommitted_inputs": sorted(set(execution.workspace.dirty()) & set(manifest))},
                  "log": str(log_path), "tests": tests, "reason": execution.reason,
                  "build_seconds": build, "pressure": pressure}
        record["test_seconds"] = round(max(0.0, record["duration_seconds"] - build), 1) if build is not None else None
        for key in ("fuzz", "guard", "interrupted", "completed_iterations"):
            if key in outcome:
                record[key] = outcome[key]
        entry = store.entry(config.key)
        previous = entry.get("last_attempt")
        if (config.deep and outcome["result"] in (INCOMPLETE, UNAVAILABLE) and isinstance(previous, dict)
                and previous.get("result") in (INCOMPLETE, UNAVAILABLE)
                and previous.get("fingerprint") == execution.fingerprint
                and isinstance(previous.get("run_id"), str) and previous["run_id"].strip()):
            record["repeated_incomplete_or_unavailable"] = True
        if isinstance(previous, dict) and previous.get("result") not in (None, PASSED):
            history = entry.setdefault("failed_attempts", [])
            history.append(previous)
            del history[:-MAX_HISTORY]
        if config.key in self.retry:
            request = {"at": started_wall, "run_id": self.run_id, "reason": self.retry[config.key],
                       "from_run": previous.get("run_id") if isinstance(previous, dict) else None,
                       "fingerprint": execution.fingerprint}
            requests = entry.setdefault("retry_requests", [])
            requests.append(request)
            del requests[:-MAX_HISTORY]
            report.retried.append({"key": config.key, "reason": request["reason"], "from_run": request["from_run"]})
        record["overhead_seconds"] = {"before": before, "after": round(time.monotonic() - finished, 1)}
        entry["last_attempt"] = record
        entry["attempts"] = entry.get("attempts", 0) + 1
        if outcome["result"] == PASSED:
            entry["last_success"] = record
        if config.area.kind == "fuzz" and record.get("fuzz", {}).get("seconds"):
            totals = entry.setdefault("fuzz_seconds", {"all": 0.0, "by_fingerprint": {}})
            totals["all"] = round(totals["all"] + record["fuzz"]["seconds"], 1)
            by = totals["by_fingerprint"]
            by[execution.fingerprint] = round(by.get(execution.fingerprint, 0.0) + record["fuzz"]["seconds"], 1)
            for stale in list(by)[:-20]:
                del by[stale]
        entry["next_due"] = self.next_due(config, entry.get("last_success")) if outcome["result"] == PASSED else "now"
        store.save()
        self.area_mark = time.monotonic()
        if before is not None:
            self.overheads.append(before + record["overhead_seconds"]["after"])
        report.executed.append({"key": config.key, "result": outcome["result"], "duration_seconds": record["duration_seconds"],
                                "reason": execution.reason, "log": str(log_path), "tests": tests if tests["passed"] or tests["failed"] else None,
                                "build_seconds": build, "test_seconds": record["test_seconds"], "pressure": pressure,
                                "overhead_seconds": record["overhead_seconds"],
                                **({"fuzz": record["fuzz"]} if "fuzz" in record else {}), **({"guard": record["guard"]} if "guard" in record else {})})
        fuzz = outcome.get("fuzz", {})
        if "search_units" in fuzz:
            area = f"{config.key} ({config.area.fuzz['target']})"
            if fuzz["search_units"] == 0 and outcome["result"] == PASSED:
                report.gaps.append(f"{area}: corpus replay only, search budget not met")
            elif fuzz["search_units"] is None:
                report.gaps.append(f"{area}: search extent unknown ({outcome['fuzz_marker_issue']})")
        if interruption is not None:
            raise interruption
        return outcome["result"]

    @staticmethod
    def test_counts(log_path):
        try:
            text = log_path.read_text(errors="replace")
        except OSError:
            return {"passed": 0, "failed": 0, "ignored": 0}
        counts = {"passed": 0, "failed": 0, "ignored": 0}
        for passed, failed, ignored in re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", text, re.MULTILINE):
            counts["passed"] += int(passed)
            counts["failed"] += int(failed)
            counts["ignored"] += int(ignored)
        miri = re.findall(r'"passed_tests": (\d+)', text)
        if miri and not counts["passed"]:
            counts["passed"] = sum(map(int, miri))
        return counts

    def reuse(self, report, config, success):
        report.reused.append({"key": config.key, "from_run": success["run_id"], "at": success["finished_at"], "log": success.get("log")})

    def run_or_reuse(self, store, report, workspace, config, reason, allow_reuse=True, retry_known_failure=True):
        execution = self.prepare(store, workspace, config, reason)
        success = self.reusable(store, report, execution) if allow_reuse else None
        if success:
            self.reuse(report, config, success)
            return PASSED
        failure = None if retry_known_failure else self.known_failure(store, execution)
        if failure:
            report.known_failures.append({"key": config.key, "result": failure["result"], "from_run": failure["run_id"], "log": failure.get("log")})
            return FAILED
        return self.execute(store, report, execution)

    def changed_paths(self, store, workspace, report):
        baseline = store.data["baselines"].get("quick")
        identifier = baseline.get("manifest") if isinstance(baseline, dict) else None
        previous = store.read_manifest(identifier)
        if baseline is not None and (previous is None or identifier in store.invalid_manifests):
            report.notes.append("quick baseline: manifest is missing or does not match its ID")
            previous = None
        current = workspace.manifest(self.plan.all_inputs)
        if previous is None:
            if workspace.head() is None:
                report.gaps.append("no quick baseline and no git HEAD; risk triggers could not be evaluated")
                return None, current, False
            report.notes.append("no usable quick baseline; conservative risk checks on the current tree")
            return workspace.files(), current, True
        changed = sorted({p for p in set(previous) | set(current) if previous.get(p) != current.get(p)})
        return changed, current, False

    @staticmethod
    def unsafe_paths(workspace, paths):
        pattern = re.compile(r"\bunsafe\s*(\{|fn\b|impl\b|trait\b|extern\b)|#!?\[\s*(allow|warn)\s*\(\s*unsafe_code")
        found = []
        for path in paths:
            target = workspace.root / path
            if path.endswith(".rs") and target.is_file():
                code = re.sub(r"//[^\n]*", "", target.read_text(errors="replace"))
                if pattern.search(code):
                    found.append(path)
        return found

    def quick(self, store, report, workspace, candidate):
        if candidate:
            dirty = workspace.dirty()
            if dirty:
                raise ControllerError("--candidate requires a clean worktree; commit or stash first (uncommitted: " + ", ".join(dirty[:5]) + ")")
            report.notes.append(f"merge candidate {workspace.head()}")
        suite_ok = True
        for area in self.plan.areas:
            if "quick" in area.profiles and "default" in area.configs:
                result = self.run_or_reuse(store, report, workspace, area.configs["default"], "quick suite")
                suite_ok = suite_ok and result == PASSED
        paths, current, fallback = self.changed_paths(store, workspace, report)
        if paths is not None:
            unsafe = self.unsafe_paths(workspace, paths)
            covered = set()
            for area in self.plan.areas:
                hits = area.triggers.select(paths) if area.has_triggers else []
                fallback_short = fallback and "short" in area.configs and (area.kind == "fuzz" or area.id == "concurrency")
                if not hits and not fallback_short:
                    continue
                if area.kind == "miri":
                    risky = [p for p in unsafe if area.triggers.matches(p)]
                    if not risky:
                        if not fallback:
                            report.deferred.append({"key": area.configs["deep"].key, "reason": "relevant change (" + ", ".join(hits[:3]) + "); due in nightly with new-risk priority"})
                        continue
                    covered.update(risky)
                    reason = ("unsafe code in current tree: " if fallback else "unsafe change in ") + ", ".join(risky[:3])
                    config = area.configs["deep"]
                elif fallback_short:
                    reason = f"conservative short {area.kind} check"
                    config = area.configs["short"]
                elif not fallback and "short" in area.configs:
                    reason = "risk trigger: " + ", ".join(hits[:3])
                    config = area.configs["short"]
                else:
                    continue
                if fallback:
                    reason = "no usable quick baseline; " + reason
                    report.notes.append(f"{config.key}: {reason}")
                self.run_or_reuse(store, report, workspace, config, reason)
            for path in sorted(set(unsafe) - covered):
                report.gaps.append(f"unsafe code in {path} is not covered by any Miri group; add a group to scripts/run_miri.py and docs/testplan.json")
        if suite_ok and not report.failed():
            store.data["baselines"]["quick"] = {"manifest": store.store_manifest(current), "run_id": self.run_id, "at": self.clock.stamp()}
            store.save()

    def priority(self, store, report, execution, now):
        config = execution.config
        entry = store.peek(config.key)
        attempt = entry.get("last_attempt")
        factor = self.plan.budgets["starvation_factor"]
        finished, reason = self.success_time(store, report, execution, now)
        if isinstance(attempt, dict) and attempt and attempt.get("result") != PASSED:
            if self.known_failure(store, execution):
                if config.key in self.retry:
                    return 0.0, f"known failure retried on request: {self.retry[config.key]}"
                return None, "known failure"
            return 0.0, f"last attempt {attempt.get('result')}"
        if finished is None:
            return (1.0 if reason in ("never run", "relevant inputs, configuration or toolchain changed since last success") else 0.0), reason
        age = now - finished
        if age >= config.max_age() * factor:
            return 0.5, f"coverage {age.days} d old, more than {factor}x the {config.max_age_days} d maximum (starvation guard)"
        if age >= config.max_age():
            return 2.0, f"coverage {age.days} d old, maximum {config.max_age_days} d"
        return None, "covered"

    def deep_queue(self, store, report, workspace, profile):
        now = self.clock.now()
        queue = []
        for area in self.plan.areas:
            if profile not in area.profiles:
                continue
            for config in area.configs.values():
                if not config.deep:
                    continue
                execution = self.prepare(store, workspace, config, "")
                rank, reason = self.priority(store, report, execution, now)
                if reason == "known failure":
                    report.retain_failure(config.key, store.peek(config.key)["last_attempt"])
                    continue
                if rank is None:
                    success = store.peek(config.key).get("last_success")
                    if config.deterministic and success:
                        self.reuse(report, config, success)
                    continue
                last = store.peek(config.key).get("last_attempt") or {}
                if not isinstance(last, dict):
                    last = {}
                measured = last.get("duration_seconds") if last.get("result") == PASSED else None
                estimate = max(1.0, float(measured if measured is not None else config.estimate))
                execution.reason = reason
                finished_at = last.get("finished_at")
                queue.append((rank, finished_at if isinstance(finished_at, str) else "", config.key, execution, estimate))
        queue.sort(key=lambda item: (item[0], item[1], item[2]))
        return queue

    @staticmethod
    def auto_focus(store, queue, remaining):
        fitting = [item for item in queue if item[4] <= remaining]
        starved_kinds = {execution.config.area.kind for rank, _, _, execution, _ in fitting if rank == 0.5}
        yielding = {}
        for rank, _, key, execution, _ in fitting:
            kind = execution.config.area.kind
            attempt = store.peek(key).get("last_attempt")
            if (rank == 0.0 and starved_kinds - {kind} and isinstance(attempt, dict)
                    and attempt.get("repeated_incomplete_or_unavailable") is True
                    and attempt.get("result") in (INCOMPLETE, UNAVAILABLE)
                    and attempt.get("fingerprint") == execution.fingerprint
                    and isinstance(attempt.get("run_id"), str) and attempt["run_id"].strip()):
                yielding[key] = attempt
        focus = next((execution.config.area.kind for _, _, key, execution, _ in fitting if key not in yielding), None)
        return focus, yielding

    def deep(self, store, report, workspace, profile, budget_seconds, single_focus, requested_focus=None, fill=False):
        queue = self.deep_queue(store, report, workspace, profile)
        if not queue:
            if not report.known_failures:
                report.notes.append("nothing due; no expensive run started")
            return
        by_estimate = fill or single_focus or bool(requested_focus)
        budget = DeepBudget(budget_seconds, by_estimate, self.deep_overhead(store, report) if by_estimate else 0.0)
        self.area_mark = time.monotonic()
        self.overheads = []
        pending = list(queue)
        yielding = {}
        focus = requested_focus
        if requested_focus:
            report.notes.append(f"focus {focus} requested explicitly")
            self.run_kind(store, report, pending, focus, budget)
        elif single_focus or fill:
            focus, yielding = self.auto_focus(store, queue, budget.remaining() - budget.overhead)
            kinds = []
            while focus:
                kinds.append(focus)
                report.notes.append(f"focus tonight: {focus} (one compute-intensive focus at a time)" if len(kinds) == 1
                                    else f"then: {focus} (fills the remaining budget, one area at a time)")
                self.run_kind(store, report, pending, focus, budget, yielding)
                focus = next((execution.config.area.kind for _, _, key, execution, estimate in pending
                              if fill and budget.fits(estimate) and key not in yielding
                              and execution.config.area.kind not in kinds), None)
            if len(kinds) > 1:
                report.notes.append(f"kinds in order: {', '.join(kinds)}")
            focus = kinds[0] if kinds else None
        else:
            self.run_kind(store, report, pending, None, budget)
        left = budget.remaining()
        for rank, _, key, execution, estimate in pending:
            if key in yielding:
                report.retain_failure(key, yielding[key])
                report.deferred.append({"key": key, "reason": f"{execution.reason}; repeated on unchanged inputs, deferred while overdue work fits"})
            elif (requested_focus or (single_focus and not fill)) and focus and execution.config.area.kind != focus:
                report.deferred.append({"key": key, "reason": f"{execution.reason}; waits for its own focus night (priority {rank})"})
            else:
                report.deferred.append({"key": key, "reason": f"{execution.reason}; estimate {estimate:.0f}s did not fit the remaining budget {max(0, left):.0f}s"})
        if report.deferred:
            report.gaps.append(f"{len(report.deferred)} due deep check(s) did not fit this run; they stay due and gain priority with age")
        if profile == "nightly" and self.overheads:
            store.data["baselines"]["deep_overhead"] = {"seconds": round(max(self.overheads), 1), "run_id": self.run_id,
                                                        "at": self.clock.stamp()}
            store.save()

    def deep_overhead(self, store, report):
        measured = store.data["baselines"].get("deep_overhead")
        if isinstance(measured, dict) and isinstance(measured.get("seconds"), (int, float)):
            report.notes.append(f"overhead allowance {measured['seconds']:.1f}s per area, measured in run {measured.get('run_id')}")
            return float(measured["seconds"])
        default = float(self.plan.budgets.get("deep_overhead_seconds", 0))
        if default:
            report.notes.append(f"overhead allowance {default:.0f}s per area from the plan; no measurement in this status folder yet")
        return default

    def check_retries(self, store, workspace, profile, report, requested_focus):
        configs = {config.key: config for area in self.plan.areas if profile in area.profiles
                   for config in area.configs.values() if config.deep}
        for key in list(self.retry):
            config = configs.get(key)
            if config is None or not self.known_failure(store, self.prepare(store, workspace, config, "")):
                raise ControllerError(f"{key} is not a known deep failure with unchanged inputs in this status folder; nothing to retry")
            if requested_focus and config.area.kind != requested_focus:
                reason = self.retry.pop(key)
                report.gaps.append(f"{key}: retry on request not executed, --focus {requested_focus} excludes kind {config.area.kind} ({reason})")
            else:
                report.notes.append(f"retry on request: {key} ({self.retry[key]})")

    def run_kind(self, store, report, pending, kind, budget, yielding=()):
        for item in list(pending):
            _, _, key, execution, estimate = item
            if key in yielding or (kind is not None and execution.config.area.kind != kind):
                continue
            if budget.fits(estimate):
                pending.remove(item)
                budget.start(estimate)
                self.execute(store, report, execution)

    def full(self, store, report, workspace, budget_seconds):
        report.notes.append("independent control: every quick and full check executes fresh; nothing is reused")
        for area in self.plan.areas:
            if area.profiles & {"quick", "full"} and "default" in area.configs:
                self.run_or_reuse(store, report, workspace, area.configs["default"], "full independent control", allow_reuse=False)
        self.deep(store, report, workspace, "full", budget_seconds, single_focus=False)

    def worktree(self, revision):
        source = Workspace(self.root, False)
        path = self.state / "worktrees" / "isolated"
        if path.exists():
            subprocess.run(["git", "worktree", "remove", "--force", str(path)], cwd=self.root, capture_output=True)
            if path.exists():
                shutil.rmtree(path)
        subprocess.run(["git", "worktree", "prune"], cwd=self.root, capture_output=True)
        commit = source.git("rev-parse", "--verify", f"{revision}^{{commit}}").decode().strip()
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "worktree", "add", "--detach", str(path), commit], cwd=self.root, capture_output=True, check=True)
        return Workspace(path, True), commit

    def release_worktree(self, workspace):
        if workspace.isolated:
            subprocess.run(["git", "worktree", "remove", "--force", str(workspace.root)], cwd=self.root, capture_output=True, check=True)

    def finish_run(self, workspace, report):
        path = self.state / "runs" / f"{self.run_id}.json"
        try:
            self.release_worktree(workspace)
        except BaseException as error:
            report.record_termination(error)
            raise
        finally:
            try:
                AtomicFile.write_json(path, report.document())
            except BaseException:
                path.unlink(missing_ok=True)
                raise

    def run_profile(self, profile, candidate=False, revision="HEAD", in_place=False, budget_minutes=None, focus=None,
                    retry=(), reason=None):
        retry = list(dict.fromkeys(retry or ()))
        if retry and profile not in ("nightly", "full"):
            raise ControllerError("--retry-known-failure applies to nightly and full only")
        if retry and (reason is None or not reason.strip() or len(reason.encode()) > MAX_RETRY_REASON_BYTES):
            raise ControllerError(f"--retry-known-failure needs --reason with 1..{MAX_RETRY_REASON_BYTES} bytes")
        if reason is not None and not retry:
            raise ControllerError("--reason applies only together with --retry-known-failure")
        self.retry = {key: reason.strip() for key in retry}
        lock = Lock(self.state / "lock")
        lock.acquire()
        try:
            report = self.run_locked_profile(profile, candidate, revision, in_place, budget_minutes, focus)
        finally:
            lock.release()
        print(report.render(), flush=True)
        return 1 if report.failed() else 0

    def run_locked_profile(self, profile, candidate, revision, in_place, budget_minutes, focus):
        report = Report(profile, self.run_id, self.clock, self.controller_digest, self.plan)
        workspace = Workspace(self.root, False)
        try:
            invoking = Workspace(self.controller_path.parent, False)
            invoking_head = invoking.head()
            report.invoking_checkout["head"] = invoking_head
            try:
                report.invoking_checkout["clean"] = not invoking.porcelain_status()
            except (OSError, subprocess.CalledProcessError):
                pass
            report.invoking_checkout["controller_clean"] = invoking.file_clean(self.controller_path.name)
            report.plan["clean"] = Workspace(self.plan.path.parent, False).file_clean(self.plan.path.name)
            isolated = profile != "quick" and not in_place
            if not isolated:
                report.target_commit = workspace.head()
            store = StatusStore(self.state)
            report.notes.extend(store.notes)
            if isolated:
                local = workspace.dirty()
                workspace, commit = self.worktree(revision)
                report.target_commit = commit
                report.notes.append(f"isolated detached worktree at {commit}")
                if local:
                    report.notes.append(f"{len(local)} uncommitted local change(s) are not part of this run and remain untouched")
            if invoking_head and report.target_commit and invoking_head != report.target_commit:
                report.notes.append("invoking checkout HEAD differs from target commit")
            if self.retry:
                self.check_retries(store, workspace, profile, report, focus)
            if profile == "quick":
                self.quick(store, report, workspace, candidate)
            elif profile == "nightly":
                minutes = budget_minutes if budget_minutes is not None else self.plan.budgets["nightly_minutes"]
                report.notes.append(f"budget {minutes} min including compilation")
                self.deep(store, report, workspace, "nightly", minutes * 60, single_focus=False, requested_focus=focus, fill=True)
            else:
                minutes = budget_minutes if budget_minutes is not None else self.plan.budgets["full_deep_minutes"]
                report.notes.append(f"deep budget {minutes} min after the fresh suite")
                self.full(store, report, workspace, minutes * 60)
        except KeyboardInterrupt as error:
            report.record_termination(error)
            report.gaps.append("run interrupted; executed results up to this point are recorded, the rest did not run")
        except BaseException as error:
            report.record_termination(error)
            raise
        finally:
            self.finish_run(workspace, report)
        return report

    def status(self, as_json):
        store = StatusStore(self.state)
        rows = []
        for config in self.plan.configs():
            entry = store.peek(config.key)
            attempt, success = entry.get("last_attempt") or {}, entry.get("last_success") or {}
            rows.append({"key": config.key, "last_result": attempt.get("result", "never"), "last_attempt": attempt.get("finished_at"),
                         "last_success": success.get("finished_at"),
                         "next_due": entry.get("next_due", "on matching risk trigger in quick" if config.trigger_only else "now"),
                         "fuzz_seconds_total": entry.get("fuzz_seconds", {}).get("all")})
        if as_json:
            print(json.dumps({"notes": store.notes, "areas": rows}, indent=2))
            return 0
        for note in store.notes:
            print("note:", note)
        for row in rows:
            fuzz = f" fuzz={row['fuzz_seconds_total']}s total including corpus loading" if row["fuzz_seconds_total"] else ""
            print(f"{row['key']:<32} {row['last_result']:<11} success={row['last_success'] or '-':<26} due={row['next_due']}{fuzz}")
        return 0

    def plan_command(self, check, write):
        current, expected = self.plan.documentation(self.doc_path)
        if write:
            self.doc_path.write_text(expected)
            print(f"updated {self.doc_path}")
            return 0
        if check and current != expected:
            print(f"{self.doc_path} is out of date with {self.plan_path}; run: scripts/testctl.py plan --write-doc", file=sys.stderr)
            return 1
        if check:
            print(f"test plan valid: {len(self.plan.configs())} area configurations; documentation in sync")
            return 0
        print(self.plan.render_table())
        return 0


class Cli:
    def __init__(self):
        self.parser = argparse.ArgumentParser(prog="testctl", description="Resource-aware AIRust test control (see docs/TESTPLAN.md).")
        self.parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
        self.parser.add_argument("--state", type=Path)
        self.parser.add_argument("--plan", type=Path)
        self.parser.add_argument("--doc", type=Path)
        commands = self.parser.add_subparsers(dest="command", required=True)
        quick = commands.add_parser("quick")
        quick.add_argument("--candidate", action="store_true")
        for name in ("nightly", "full"):
            deep = commands.add_parser(name)
            deep.add_argument("--rev", default="HEAD")
            deep.add_argument("--in-place", action="store_true")
            deep.add_argument("--budget-minutes", type=float)
            deep.add_argument("--retry-known-failure", action="append", default=[], metavar="KEY")
            deep.add_argument("--reason")
            if name == "nightly":
                deep.add_argument("--focus", choices=["miri", "fuzz", "concurrency", "stress"])
        status = commands.add_parser("status")
        status.add_argument("--json", action="store_true")
        plan = commands.add_parser("plan")
        plan.add_argument("--check", action="store_true")
        plan.add_argument("--write-doc", action="store_true")

    def main(self, argv=None):
        args = self.parser.parse_args(argv)
        root = args.root.resolve()
        try:
            controller = Controller(root, args.state or root / ".testctl", args.plan, args.doc)
            if args.command == "quick":
                return controller.run_profile("quick", candidate=args.candidate)
            if args.command in ("nightly", "full"):
                return controller.run_profile(args.command, revision=args.rev, in_place=args.in_place,
                                              budget_minutes=args.budget_minutes, focus=getattr(args, "focus", None),
                                              retry=args.retry_known_failure, reason=args.reason)
            if args.command == "status":
                return controller.status(args.json)
            return controller.plan_command(args.check, args.write_doc)
        except ControllerError as error:
            print(f"testctl: {error}", file=sys.stderr)
            return 2


if __name__ == "__main__":
    sys.exit(Cli().main())
