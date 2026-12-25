import ast
import json
import os
from pathlib import Path
import re
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from testctl import Area, PathSet


root = Path(__file__).resolve().parents[1]
manifest = tomllib.loads((root / 'Cargo.toml').read_text())
support = json.loads((root / 'docs/support-matrix.json').read_text())
if set(manifest['features']) != set(support['features']) or manifest['features']['default'] != support['default_features']:
    raise SystemExit('Declared features and support matrix differ.')
for name, entry in support['features'].items():
    if not (root / 'docs' / entry['guide']).is_file():
        raise SystemExit('Missing feature contract: ' + name)
    expected = '1.92' if name in {'local-embeddings', 'local-reranking'} else manifest['package']['rust-version']
    if entry['minimum_rust'] != expected:
        raise SystemExit('Minimum Rust declaration differs: ' + name)
workflow = (root / '.github/workflows/ci.yml').read_text()
runners = dict(re.findall(r'^  ([a-z0-9-]+):\n(?:    [^\n]*\n)*?    runs-on: ([^\s#]+)', workflow, re.M))
jobs = set(re.findall(r'^  ([a-z0-9-]+):$', workflow, re.M)) - {'push', 'pull_request'}
if jobs != set(runners):
    raise SystemExit('CI jobs without a readable runs-on label: ' + ', '.join(sorted(jobs - set(runners))))
support_doc = (root / 'docs/SUPPORT.md').read_text()
covered = set()
for entry in support['platforms']:
    if not entry.get('ci_job'):
        continue
    for job in [name.strip() for name in entry['ci_job'].split(',')]:
        if job not in runners:
            raise SystemExit(f"Support matrix names CI job {job}, which ci.yml does not define.")
        label = runners[job]
        if label not in entry['platform']:
            raise SystemExit(f"Support matrix platform {entry['platform']!r} does not name the runner {label} of CI job {job}.")
        if f'`{label}`' not in support_doc:
            raise SystemExit(f"docs/SUPPORT.md does not name the runner `{label}` of CI job {job}.")
        covered.add(job)
if covered != set(runners):
    raise SystemExit('CI jobs missing from the support matrix: ' + ', '.join(sorted(set(runners) - covered)))
package = manifest['package']
fuzz_lock = tomllib.loads((root / 'fuzz/Cargo.lock').read_text())
locked = [entry['version'] for entry in fuzz_lock['package'] if entry['name'] == package['name']]
if locked != [package['version']]:
    raise SystemExit(f"fuzz/Cargo.lock records {package['name']} {locked}, not {package['version']}; every --locked fuzz build would fail.")
entry_points = ['README.md', 'STARTUP.md', 'docs/QUICKSTART.md', 'docs/API-COOKBOOK.md', 'docs/REFERENCE-APPLICATION.md', 'docs/SUPPORT.md', 'docs/PDF-MAINTENANCE.md']
for name in entry_points:
    path = root / name
    for target in re.findall(r'\[[^\]]+\]\(([^)]+)\)', path.read_text()):
        if target.startswith(('https://', 'http://', 'mailto:', '#')):
            continue
        target = target.split('#', 1)[0]
        if target and not (path.parent / target).exists():
            raise SystemExit(f'Broken entry-point link in {name}: {target}')


class CompileInputs:
    INCLUDE = re.compile(r'include_(?:str|bytes)!\s*\(\s*"([^"]+)"')

    def __init__(self, root):
        self.root = root
        plan = json.loads((root / 'docs/testplan.json').read_text())
        self.crate = PathSet(plan['input_groups']['crate'])

    def targets(self):
        found = {}
        for path in sorted((self.root / 'src').rglob('*.rs')):
            folder = path.parent.relative_to(self.root).as_posix()
            for literal in self.INCLUDE.findall(path.read_text()):
                found.setdefault(os.path.normpath(os.path.join(folder, literal)), path.relative_to(self.root).as_posix())
        return found

    def check(self):
        found = self.targets()
        missing = sorted(target for target in found if not self.crate.matches(target))
        if missing:
            raise SystemExit(f'Files included at compile time are missing from the crate input group of docs/testplan.json: {", ".join(missing)} (included by {found[missing[0]]}).')
        return len(found)


class PythonInputs:
    AREAS = ('pilot-dataset', 'pilot-workflow')
    PREFIXES = ('tests/', 'docs/', 'scripts/', 'examples/')
    FOLDERS = ('scripts', 'tests')

    def __init__(self, root, plan=None):
        self.root = root
        self.plan = plan if plan is not None else json.loads((root / 'docs/testplan.json').read_text())

    def scripts(self, raw):
        return sorted({part for config in raw['configs'].values() for command in config.get('commands', [])
                       for part in command if part.endswith('.py') and part.startswith(self.PREFIXES)})

    def rooted(self, node):
        while isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            node = node.left
        return isinstance(node, ast.Name) and node.id == 'ROOT'

    def joined(self, node):
        parts = []
        while isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            if not (isinstance(node.right, ast.Constant) and isinstance(node.right.value, str)):
                return None
            parts.append(node.right.value)
            node = node.left
        return '/'.join(reversed(parts)) if parts else None

    def references(self, start):
        seen, paths, queue = set(), set(), [start]
        while queue:
            current = queue.pop()
            if current in seen:
                continue
            seen.add(current)
            paths.add(current)
            tree = ast.parse((self.root / current).read_text())
            inner = {id(node.left) for node in ast.walk(tree) if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div)}
            for node in ast.walk(tree):
                names = []
                if isinstance(node, ast.Import):
                    names = [alias.name for alias in node.names]
                elif isinstance(node, ast.ImportFrom) and node.module and not node.level:
                    names = [node.module]
                for name in names:
                    for folder in self.FOLDERS:
                        candidate = f'{folder}/{name.split(".")[0]}.py'
                        if (self.root / candidate).is_file():
                            queue.append(candidate)
                if isinstance(node, ast.Constant) and isinstance(node.value, str) and node.value.startswith(self.PREFIXES):
                    paths.add(node.value.rstrip('/'))
                if isinstance(node, ast.BinOp) and id(node) not in inner and self.rooted(node):
                    path = self.joined(node)
                    if path and '/' in path and path.startswith(self.PREFIXES):
                        paths.add(path.rstrip('/'))
        return paths

    def files(self, path):
        target = self.root / path
        if target.is_dir():
            return sorted(p.relative_to(self.root).as_posix() for p in target.rglob('*') if p.is_file())
        return [path]

    def check(self):
        areas = {raw['id']: raw for raw in self.plan['areas']}
        count = 0
        for identifier in self.AREAS:
            raw = areas[identifier]
            inputs = PathSet(Area.expand(raw['inputs'], self.plan['input_groups']))
            for script in self.scripts(raw):
                for path in sorted(self.references(script)):
                    missing = [name for name in self.files(path) if not inputs.matches(name)]
                    if missing:
                        raise SystemExit(f'{path}, used by {script}, is missing from the inputs of the test area {identifier} in docs/testplan.json ({missing[0]}).')
                    count += 1
        return count


included = CompileInputs(root).check()
python_inputs = PythonInputs(root).check()
print(f'Support matrix verified: {len(support["features"])} declared entries, {len(covered)} CI jobs on their named platforms; entry-point links exist; {included} files included at compile time are crate inputs; {python_inputs} files and folders used by the pilot Python suites are inputs of their test areas.')
