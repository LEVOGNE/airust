import json
from pathlib import Path
import re
import tomllib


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
print(f'Support matrix verified: {len(support["features"])} declared entries, {len(covered)} CI jobs on their named platforms; entry-point links exist.')
