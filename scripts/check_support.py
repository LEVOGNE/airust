import json
from pathlib import Path
import re
import tomllib


root = Path(__file__).resolve().parents[1]


class RegistryEntry:
    NAME = re.compile(r'[a-zA-Z0-9.-]+/[a-zA-Z0-9._-]+')
    SERVER = 'io.github.LEVOGNE/airust'
    INSTALL = re.compile(r'cargo install [^"\\]*')
    REQUIRED = ('--features mcp', '--bin airust-mcp')
    CONTINUES = re.compile(r'[A-Za-z0-9._/-]')

    def __init__(self, root, package):
        self.text = (root / 'server.json').read_text()
        self.entry = json.loads(self.text)
        self.readme = re.sub(r'<!--.*?-->', '', (root / package['readme']).read_text(), flags=re.S)
        self.package = package

    def versions(self):
        version = self.package['version']
        found = {'server.json version': self.entry.get('version')}
        for number, item in enumerate(self.entry.get('packages', [])):
            if item.get('registryType') == 'mcpb':
                tag = f'/releases/download/v{version}/'
                found[f'package {number} release tag'] = version if tag in item.get('identifier', '') else item.get('identifier')
            else:
                found[f'package {number} version'] = item.get('version')
        for number, pinned in enumerate(re.findall(r'--version (\S+)', self.text)):
            found[f'install command {number}'] = pinned
        for where, value in found.items():
            if value != version:
                raise SystemExit(f'{where} is {value!r}, not the crate version {version}; the MCP Registry entry would describe another release.')
        self.installs()

    def installs(self):
        commands = self.INSTALL.findall(self.text)
        if not commands:
            raise SystemExit('server.json names no cargo install command for the server binary.')
        pin = f'--version {self.package["version"]} '
        for command in commands:
            missing = [part for part in (pin.strip(),) + self.REQUIRED if part + ' ' not in command + ' ']
            if not command.startswith(f'cargo install {self.package["name"]} ') or missing:
                raise SystemExit(f'install command {command!r} must install {self.package["name"]} with {pin.strip()}, {" and ".join(self.REQUIRED)}.')

    def packages(self):
        for number, item in enumerate(self.entry.get('packages', [])):
            if item.get('registryType') == 'cargo' and item.get('identifier') != self.package['name']:
                raise SystemExit(f'package {number} identifier is {item.get("identifier")!r}, not the crate name {self.package["name"]}.')

    def name(self):
        name = self.entry.get('name', '')
        if not self.NAME.fullmatch(name):
            raise SystemExit(f'server.json name {name!r} is not a registry server name.')
        if name != self.SERVER:
            raise SystemExit(f'server.json name is {name!r}, not {self.SERVER}.')
        token = 'mcp-name: ' + name
        start = self.readme.find(token)
        while start >= 0:
            rest = self.readme[start + len(token):start + len(token) + 1]
            if not self.CONTINUES.match(rest):
                return name
            start = self.readme.find(token, start + 1)
        raise SystemExit(f'{self.package["readme"]} has no visible line "{token}"; the MCP Registry reads it from the README that crates.io renders, which drops HTML comments.')

    def check(self):
        if not 1 <= len(self.entry.get('description', '')) <= 100:
            raise SystemExit('server.json description must have 1 to 100 characters.')
        if not self.entry.get('packages'):
            raise SystemExit('server.json lists no package.')
        self.packages()
        self.versions()
        return self.name()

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
registry_name = RegistryEntry(root, package).check()
print(f'Support matrix verified: {len(support["features"])} declared entries; entry-point links exist; MCP Registry entry {registry_name} matches {package["version"]}.')
