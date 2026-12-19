import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import pilot_dataset


class SyntheticExport:
    COLLECTION = 'manuals'
    TEXTS = {'alpha.md': 'Alpha source about Rust memory.\n\nSecond alpha paragraph.\n',
             'beta.md': 'Beta source about ownership.\n\nSecond beta paragraph: 東京.\n'}

    def __init__(self, root):
        self.root = root

    @staticmethod
    def sha(data):
        return hashlib.sha256(data).hexdigest()

    def snapshot(self, name, text):
        raw = text.encode()
        document_id = self.COLLECTION + '/' + name
        recipe = pilot_dataset.RECIPE
        framing = [b'airust/document/v1', document_id.encode(), self.sha(raw).encode(), len(raw).to_bytes(8, 'little'),
                   recipe.encode(), b'supplied', self.sha(raw).encode(), (0).to_bytes(8, 'little')]
        revision = self.sha(b''.join(len(part).to_bytes(8, 'little') + part for part in framing))
        return {'format_version': 1, 'document_id': document_id, 'source': {'sha256': self.sha(raw), 'byte_len': len(raw)},
                'recipe': recipe, 'text_space': 'supplied', 'text_sha256': self.sha(raw), 'revision': revision,
                'text': text, 'pages': []}

    def workspace_bytes(self):
        documents = [{'name': name, 'snapshot': json.dumps(self.snapshot(name, text))} for name, text in sorted(self.TEXTS.items())]
        payload = json.dumps({'schema_version': 1, 'collection': self.COLLECTION, 'documents': documents})
        return json.dumps({'payload_sha256': self.sha(payload.encode()), 'payload': payload}).encode()

    def source(self, name, documents):
        snapshot = documents[self.COLLECTION + '/' + name]
        end = snapshot['raw'].index(b'.') + 1
        return {'document_id': snapshot['document_id'], 'revision': snapshot['revision'], 'start_byte': 0, 'end_byte': end,
                'quote': snapshot['raw'][:end].decode()}

    def case(self, n, identity, documents):
        negative = n % 5 == 0
        name = 'alpha.md' if n < 25 else 'beta.md'
        return {'schema_version': 1, 'captured_unix_ms': 1700000000000 + n, 'implementation_version': 'synthetic-format-test',
                'request': {'case_id': f'declared-fixture-{n:03}', 'query': f'Synthetic question {n}', 'language': 'en',
                            'origin': 'user_supplied', 'origin_evidence': 'Fabricated declaration solely for temporary format tests; not actual traffic.'},
                'workspace': identity,
                'observation': {'recipe': 'synthetic-recipe', 'fallback_reason': None, 'reranking': None, 'query_ms': 1.0,
                                'truncated': False, 'evidence': []},
                'review': {'reviewer': 'synthetic-human-role-fixture', 'reviewer_kind': 'human', 'independence': 'independent',
                           'answerability': 'unsupported' if negative else 'supported',
                           'relevant_sources': [] if negative else [self.source(name, documents)],
                           'notes': 'Fabricated role declaration used only to exercise validation.'},
                'previous_capture_sha256': self.sha(f'capture-{n}'.encode())}

    def plan(self):
        assignments = {f'declared-fixture-{n:03}': {'family': f'family-{n // 25}', 'split': 'development' if n < 25 else 'evaluation'}
                       for n in range(50)}
        policy = {'ndcg_at_10_minimum': .75, 'hit_at_6_minimum': .80, 'optional_ndcg_gain_minimum': .03,
                  'optional_hit_loss_maximum': .02, 'lexical_warm_p95_ms': 25, 'hybrid_warm_p95_ms': 250,
                  'rerank_warm_p95_ms': 1500, 'worker_peak_rss_mib': 4096, 'embedding_service_peak_rss_mib': 4096}
        return {'schema_version': 1, 'dataset': 'reference-v2', 'provenance_reviewed_by': 'synthetic-format-test',
                'assignments': assignments, 'policy': policy}

    def build(self):
        export = self.root / 'export'
        (export / 'workspace').mkdir(parents=True)
        workspace = self.workspace_bytes()
        (export / 'workspace/workspace.json').write_bytes(workspace)
        identity, documents = pilot_dataset.workspace(workspace)
        cases = b''.join(json.dumps(self.case(n, identity, documents)).encode() + b'\n' for n in range(50))
        (export / 'cases.jsonl').write_bytes(cases)
        manifest = {'format': 'airust-pilot-export-v1', 'schema_version': 1, 'workspace': identity, 'cases': 50,
                    'declared_user_supplied': 50, 'user_question_replays': 0, 'declared_independent_human_reviews': 50,
                    'declared_live_and_independently_reviewed': 50, 'evaluation_ready': False,
                    'artifacts': {'cases.jsonl': {'sha256': self.sha(cases), 'bytes': len(cases)},
                                  'workspace/workspace.json': {'sha256': self.sha(workspace), 'bytes': len(workspace)}}}
        (export / 'manifest.json').write_text(json.dumps(manifest))
        plan = self.root / 'plan.json'
        plan.write_text(json.dumps(self.plan()))
        return export, plan


class PilotFreezeTests(unittest.TestCase):
    PINNED = {
        'manifest.json': '9424c3cea0a3463c5f6fac20914e43bcf38632237e524438e94780891b71a48f',
        'plan.json': '794145ad7daa656ee37bdb2a24ceabd823cae8aaf2aef4c139bc4fc75feca316',
        'cases.jsonl': 'c9d0a53d4e60db2b0a075b22360990b27713a1400a4aacc9e5d69c2676fcb421',
        'workspace/workspace.json': '63b73c1fc226ca2465be96647fda660fff652c451610299044baf5a3a585f12c',
    }

    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.export, self.plan = SyntheticExport(self.root).build()
        self.frozen = self.root / 'frozen'
        pilot_dataset.freeze(self.export, self.plan, self.frozen)

    def test_freeze_writes_the_bytes_pinned_before_the_rules_were_shared(self):
        actual = {name: hashlib.sha256((self.frozen / name).read_bytes()).hexdigest() for name in self.PINNED}
        self.assertEqual(actual, self.PINNED)


if __name__ == '__main__':
    unittest.main()
