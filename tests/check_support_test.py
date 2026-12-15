import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SERVER = 'io.github.LEVOGNE/airust'
LINE = f'MCP Registry name: `mcp-name: {SERVER}`'
META = 'io.modelcontextprotocol.registry/publisher-provided'


class RegistryEntryTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.tree = Path(self.temporary.name)
        for source in ROOT.iterdir():
            target = self.tree / source.name
            if source.name in ('README.md', 'server.json'):
                shutil.copy2(source, target)
            elif source.name == 'scripts':
                shutil.copytree(source, target)
            elif source.name not in ('.git', '.testctl', 'target'):
                target.symlink_to(source)
        self.version = json.loads((ROOT / 'server.json').read_text())['version']

    def check(self):
        return subprocess.run([sys.executable, '-I', '-B', str(self.tree / 'scripts/check_support.py')], capture_output=True, text=True, timeout=60)

    def entry(self, change):
        path = self.tree / 'server.json'
        data = json.loads(path.read_text())
        change(data)
        path.write_text(json.dumps(data, indent=2) + '\n')

    def install(self, old, new):
        def change(data):
            hint = data['_meta'][META]
            hint['install'] = hint['install'].replace(old, new)
        self.entry(change)

    def rejected(self, expected):
        result = self.check()
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(expected, result.stdout + result.stderr)

    def test_current_entry_passes(self):
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(f'MCP Registry entry {SERVER} matches {self.version}', result.stdout)

    def test_other_server_name_is_rejected(self):
        other = 'io.github.LEVOGNE/other'
        self.entry(lambda data: data.update(name=other))
        readme = self.tree / 'README.md'
        readme.write_text(readme.read_text().replace(LINE, f'MCP Registry name: `mcp-name: {other}`'))
        self.rejected(f'not {SERVER}')

    def test_other_cargo_identifier_is_rejected(self):
        self.entry(lambda data: data['packages'][0].update(identifier='airust-mcp'))
        self.rejected('not the crate name airust')

    def test_install_without_version_pin_is_rejected(self):
        self.install(f'--version {self.version} ', '')
        self.rejected('must install airust with --version')

    def test_other_version_is_rejected(self):
        self.entry(lambda data: data['packages'][0].update(version='0.0.1'))
        self.rejected('not the crate version')

    def test_install_without_mcp_feature_is_rejected(self):
        self.install('--features mcp ', '')
        self.rejected('--features mcp')

    def test_install_without_binary_is_rejected(self):
        self.install(' --bin airust-mcp', '')
        self.rejected('--bin airust-mcp')

    def test_readme_without_visible_line_is_rejected(self):
        readme = self.tree / 'README.md'
        readme.write_text(readme.read_text().replace(LINE, f'<!-- mcp-name: {SERVER} -->'))
        self.rejected('has no visible line')


if __name__ == '__main__':
    unittest.main()
