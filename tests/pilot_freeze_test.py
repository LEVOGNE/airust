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

    def plan_v2(self):
        plan = self.plan()
        plan['schema_version'] = 2
        plan['policy'] = {
            'quality': {'ndcg_at_10_minimum': .75, 'hit_at_6_minimum': .80, 'optional_ndcg_gain_minimum': .03,
                        'optional_hit_loss_maximum': .02, 'cutoff': 10, 'delivered_hits': 6,
                        'unjudged_policy': 'non_relevant', 'relevance_match': 'contained'},
            'resources': {'lexical_warm_p95_ms': 25, 'hybrid_warm_p95_ms': 250, 'rerank_warm_p95_ms': 1000,
                          'query_embedding_p95_ms': 100, 'lexical_request_p95_ms': 50, 'hybrid_request_p95_ms': 400,
                          'rerank_request_p95_ms': 1500, 'build_ms_maximum': 5000, 'lexical_peak_rss_mib': 512,
                          'worker_peak_rss_mib': 4096, 'embedding_service_peak_rss_mib': 4096},
            'measurement': {'warmups': 1, 'repetitions': 7, 'query_order_seed': 522026, 'rerank_candidates': 20,
                            'rrf_k': 60, 'hybrid_weights': [.5, .5]}}
        plan['policy_sources'] = {'quality': 'Gate text ROADMAP.md G3 and reference-v1-policy.json (synthetic test).',
                                  'resources': 'reference-v1-policy.json (synthetic test).',
                                  'measurement': 'reference-v1-policy.json (synthetic test).'}
        return plan

    def plan(self):
        assignments = {f'declared-fixture-{n:03}': {'family': f'family-{n // 25}', 'split': 'development' if n < 25 else 'evaluation'}
                       for n in range(50)}
        policy = {'ndcg_at_10_minimum': .75, 'hit_at_6_minimum': .80, 'optional_ndcg_gain_minimum': .03,
                  'optional_hit_loss_maximum': .02, 'lexical_warm_p95_ms': 25, 'hybrid_warm_p95_ms': 250,
                  'rerank_warm_p95_ms': 1500, 'worker_peak_rss_mib': 4096, 'embedding_service_peak_rss_mib': 4096}
        return {'schema_version': 1, 'dataset': 'reference-v2', 'provenance_reviewed_by': 'synthetic-format-test',
                'assignments': assignments, 'policy': policy}

    def build(self, plan_value=None):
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
        plan.write_text(json.dumps(plan_value if plan_value is not None else self.plan()))
        return export, plan


class FrozenDataset:
    def __init__(self, directory):
        self.directory = directory

    def manifest(self):
        return json.loads((self.directory / 'manifest.json').read_text())

    def write_manifest(self, manifest):
        (self.directory / 'manifest.json').write_bytes(pilot_dataset.encoded(manifest) + b'\n')

    def replace(self, name, data):
        (self.directory / name).write_bytes(data)
        manifest = self.manifest()
        manifest['artifacts'][name] = {'sha256': hashlib.sha256(data).hexdigest(), 'bytes': len(data)}
        self.write_manifest(manifest)

    def anchor(self):
        return hashlib.sha256((self.directory / 'manifest.json').read_bytes()).hexdigest()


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
        self.dataset = FrozenDataset(self.frozen)

    def check(self, anchor=None):
        return pilot_dataset.FrozenCheck(self.frozen, anchor).run()

    def refused(self, message, anchor=None):
        with self.assertRaises(ValueError) as caught:
            self.check(anchor)
        self.assertEqual(str(caught.exception), message)

    def test_freeze_writes_the_bytes_pinned_before_the_rules_were_shared(self):
        actual = {name: hashlib.sha256((self.frozen / name).read_bytes()).hexdigest() for name in self.PINNED}
        self.assertEqual(actual, self.PINNED)

    def test_untouched_dataset_passes_with_and_without_anchor(self):
        unanchored = self.check()
        self.assertFalse(unanchored['anchor_checked'])
        self.assertEqual(unanchored['note'], pilot_dataset.FrozenCheck.UNANCHORED)
        self.assertFalse(unanchored['quality_gate_passed'])
        self.assertEqual((unanchored['cases'], unanchored['unsupported'], unanchored['splits']),
                         (50, 10, {'development': 25, 'evaluation': 25}))
        anchored = self.check(self.dataset.anchor())
        self.assertTrue(anchored['anchor_checked'])
        self.assertNotIn('note', anchored)
        self.assertEqual(anchored['manifest_sha256'], self.dataset.anchor())

    def test_1_unexpected_file_is_refused(self):
        (self.frozen / 'extra.txt').write_text('x')
        self.refused('frozen layout: unexpected or missing entry extra.txt')

    def test_2_manifest_claiming_a_quality_result_is_refused(self):
        manifest = self.dataset.manifest()
        manifest['quality_gate_passed'] = True
        self.dataset.write_manifest(manifest)
        self.refused('a frozen dataset cannot certify a quality result')

    def test_3_manifest_other_than_the_anchor_is_refused(self):
        anchor = self.dataset.anchor()
        manifest = self.dataset.manifest()
        manifest['status'] = manifest['status'] + ' '
        self.dataset.write_manifest(manifest)
        self.refused('manifest differs from the published anchor', anchor)

    def test_4_artifact_changed_without_its_manifest_entry_is_refused(self):
        (self.frozen / 'plan.json').write_bytes((self.frozen / 'plan.json').read_bytes() + b' ')
        self.refused('frozen artifact changed: plan.json')

    def test_5_manifest_naming_another_workspace_is_refused(self):
        manifest = self.dataset.manifest()
        manifest['workspace']['passages'] += 1
        self.dataset.write_manifest(manifest)
        self.refused('frozen workspace identity')

    def test_6_plan_below_the_quality_floor_is_refused(self):
        plan = json.loads((self.frozen / 'plan.json').read_text())
        plan['policy']['ndcg_at_10_minimum'] = .7
        self.dataset.replace('plan.json', pilot_dataset.encoded(plan) + b'\n')
        self.refused('quality floors')

    def test_7_case_assignment_other_than_the_plan_is_refused(self):
        rows = (self.frozen / 'cases.jsonl').read_bytes().splitlines()
        first = json.loads(rows[0])
        first['assignment']['family'] = 'family-1'
        rows[0] = pilot_dataset.encoded(first)
        self.dataset.replace('cases.jsonl', b''.join(row + b'\n' for row in rows))
        self.refused('case assignment differs from plan')

    def test_8_dataset_below_the_minimum_is_refused(self):
        rows = (self.frozen / 'cases.jsonl').read_bytes().splitlines()
        self.dataset.replace('cases.jsonl', b''.join(row + b'\n' for row in rows[1:]))
        self.refused(pilot_dataset.FreezeRules.MINIMUM)


class PlanSchemaTwoTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.synthetic = SyntheticExport(self.root)
        self.attempts = 0

    def freeze(self, plan):
        self.attempts += 1
        folder = self.root / f'attempt-{self.attempts}'
        folder.mkdir()
        export, plan_path = SyntheticExport(folder).build(plan)
        frozen = folder / 'frozen'
        try:
            return pilot_dataset.freeze(export, plan_path, frozen), frozen
        finally:
            self.last_frozen = frozen

    def refused(self, change, message):
        plan = self.synthetic.plan_v2()
        change(plan)
        with self.assertRaises(ValueError) as caught:
            self.freeze(plan)
        self.assertEqual(str(caught.exception), message)
        self.assertFalse(self.last_frozen.exists())

    def test_schema_two_freezes_and_passes_the_frozen_check(self):
        receipt, frozen = self.freeze(self.synthetic.plan_v2())
        self.assertFalse(receipt['quality_gate_passed'])
        report = pilot_dataset.FrozenCheck(frozen, hashlib.sha256((frozen / 'manifest.json').read_bytes()).hexdigest()).run()
        self.assertTrue(report['anchor_checked'])
        stored = json.loads((frozen / 'plan.json').read_text())
        self.assertEqual(stored['policy']['quality']['relevance_match'], 'contained')

    def test_overlap_is_accepted_only_when_written_in_the_plan(self):
        plan = self.synthetic.plan_v2()
        plan['policy']['quality']['relevance_match'] = 'overlap'
        self.freeze(plan)
        self.refused(lambda p: p['policy']['quality'].pop('relevance_match'), 'unexpected schema fields')

    def test_unjudged_policy_other_than_non_relevant_is_refused(self):
        self.refused(lambda p: p['policy']['quality'].update(unjudged_policy='require_judged'), 'unjudged passages must count as non_relevant')

    def test_gate_depths_are_fixed(self):
        self.refused(lambda p: p['policy']['quality'].update(cutoff=20), 'quality gate depths are fixed at nDCG@10 and Hit@6')
        self.refused(lambda p: p['policy']['quality'].update(delivered_hits=True), 'quality gate depths are fixed at nDCG@10 and Hit@6')

    def test_missing_policy_sources_are_refused(self):
        self.refused(lambda p: p.pop('policy_sources'), 'unexpected schema fields')
        self.refused(lambda p: p['policy_sources'].update(resources=''), 'invalid label')

    def test_measurement_and_resource_bounds(self):
        self.refused(lambda p: p['policy']['measurement'].update(repetitions=4), 'measurement settings')
        self.refused(lambda p: p['policy']['measurement'].update(hybrid_weights=[0, 0]), 'measurement settings')
        self.refused(lambda p: p['policy']['resources'].update(build_ms_maximum=0), 'finite positive resource budgets required')

    def test_quality_floors_apply_to_schema_two(self):
        self.refused(lambda p: p['policy']['quality'].update(hit_at_6_minimum=.7), 'quality floors')

    def test_unknown_schema_version_is_refused(self):
        self.refused(lambda p: p.update(schema_version=3), 'unsupported plan schema version')


class SpanningExport(SyntheticExport):
    def source(self, name, documents):
        snapshot = documents[self.COLLECTION + '/' + name]
        end = snapshot['raw'].index(b'Second') + len(b'Second')
        return {'document_id': snapshot['document_id'], 'revision': snapshot['revision'], 'start_byte': 0, 'end_byte': end,
                'quote': snapshot['raw'][:end].decode()}


class PassageRuleTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.attempts = 0

    def freeze(self, plan):
        self.attempts += 1
        folder = self.root / f'attempt-{self.attempts}'
        folder.mkdir()
        export, plan_path = SpanningExport(folder).build(plan)
        return pilot_dataset.freeze(export, plan_path, folder / 'frozen'), folder / 'frozen'

    def plan(self, relevance_match):
        plan = SyntheticExport(self.root).plan_v2()
        plan['policy']['quality']['relevance_match'] = relevance_match
        return plan

    def test_contained_refuses_a_review_range_across_passages(self):
        with self.assertRaises(ValueError) as caught:
            self.freeze(self.plan('contained'))
        self.assertEqual(str(caught.exception), 'review range spans passages: declared-fixture-001')
        self.assertFalse((self.root / 'attempt-1' / 'frozen').exists())

    def test_overlap_and_schema_one_keep_the_range(self):
        self.freeze(self.plan('overlap'))
        self.freeze(SyntheticExport(self.root).plan())

    def test_frozen_check_applies_the_rule_to_a_changed_plan(self):
        _, frozen = self.freeze(self.plan('overlap'))
        dataset = FrozenDataset(frozen)
        plan = json.loads((frozen / 'plan.json').read_text())
        plan['policy']['quality']['relevance_match'] = 'contained'
        dataset.replace('plan.json', pilot_dataset.encoded(plan) + b'\n')
        with self.assertRaises(ValueError) as caught:
            pilot_dataset.FrozenCheck(frozen).run()
        self.assertEqual(str(caught.exception), 'review range spans passages: declared-fixture-001')


class ControlEdgeExport(SyntheticExport):
    TEXTS = {'alpha.md': '\u001cAlpha source about Rust memory.\u001c\n\nSecond alpha paragraph.\n',
             'beta.md': SyntheticExport.TEXTS['beta.md']}


class PassageEdgeTests(unittest.TestCase):
    FIXTURE = ROOT / 'tests/fixtures/passage-edges'

    def test_python_passages_match_the_fixture_shared_with_rust(self):
        for case in json.loads((self.FIXTURE / 'cases.json').read_text()):
            raw = case['text'].encode()
            actual = [{'start': start, 'end': end, 'sha256': hashlib.sha256(raw[start:end]).hexdigest()}
                      for start, end, _ in pilot_dataset.paragraphs(case['text'], 1800)]
            self.assertEqual(actual, case['passages'], case['name'])

    def test_trimmed_characters_are_the_rust_white_space_set(self):
        expected = json.loads((self.FIXTURE / 'white_space.json').read_text())['white_space']
        self.assertEqual([ord(c) for c in pilot_dataset.RustText.WHITE_SPACE], expected)

    def test_contained_rule_uses_rust_passage_edges_around_a_control_separator(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        export, plan = ControlEdgeExport(root).build(ControlEdgeExport(root).plan_v2())
        receipt = pilot_dataset.freeze(export, plan, root / 'frozen')
        self.assertFalse(receipt['quality_gate_passed'])
        rows = (root / 'frozen' / 'cases.jsonl').read_bytes().splitlines()
        first = json.loads(rows[1])
        self.assertEqual(first['review']['relevant_sources'][0]['start_byte'], 0)



class StubEvaluator:
    def __init__(self, folder, stdout, stderr, code):
        self.path = folder / 'stub-evaluator'
        self.path.write_text(f'#!{sys.executable}\nimport sys\nsys.stdout.write({stdout!r})\nsys.stderr.write({stderr!r})\nsys.exit({code})\n')
        self.path.chmod(0o755)


class EvaluationRunTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        synthetic = SyntheticExport(self.root)
        export, plan = synthetic.build(synthetic.plan_v2())
        self.frozen = self.root / 'frozen'
        pilot_dataset.freeze(export, plan, self.frozen)
        self.dataset = FrozenDataset(self.frozen)
        self.missing = self.root / 'no-binary-here'

    def refused(self, message, part='evaluation', anchor='', binary=None):
        anchor = self.dataset.anchor() if anchor == '' else anchor
        with self.assertRaises(ValueError) as caught:
            pilot_dataset.FrozenEvaluationRun(self.frozen, part, anchor, binary or self.missing).run()
        self.assertIn(message, str(caught.exception))

    def report(self, **changes):
        value = {'format': 'airust-reference-v2-evaluation-v1', 'manifest_sha256': self.dataset.anchor(), 'part': 'evaluation',
                 'profile': 'lexical', 'quality_gate_passed': False}
        value.update(changes)
        return json.dumps(value) + '\n'

    def test_without_the_published_anchor_the_evaluator_does_not_start(self):
        self.refused('the evaluator needs --expect-manifest-sha256', anchor=None)

    def test_a_changed_frozen_directory_is_refused_before_the_binary_runs(self):
        cases = (self.frozen / 'cases.jsonl').read_bytes()
        anchor = self.dataset.anchor()
        stub = StubEvaluator(self.root, self.report(), '', 0)
        self.dataset.replace('cases.jsonl', cases + b'\n')
        self.refused('manifest differs from the published anchor', anchor=anchor, binary=stub.path)

    def test_plan_schema_one_is_refused(self):
        folder = self.root / 'schema-one'
        folder.mkdir()
        export, plan = SyntheticExport(folder).build()
        frozen = folder / 'frozen'
        pilot_dataset.freeze(export, plan, frozen)
        with self.assertRaises(ValueError) as caught:
            pilot_dataset.FrozenEvaluationRun(frozen, 'evaluation', FrozenDataset(frozen).anchor(), self.missing).run()
        self.assertIn('requires plan schema 2', str(caught.exception))

    def test_an_unknown_part_is_refused(self):
        self.refused('part must be development or evaluation', part='training')

    def test_a_binary_without_quality_is_named_without_a_report(self):
        stub = StubEvaluator(self.root, '', 'Error: compile with --features pilot,quality for the reference-v2 evaluator\n', 1)
        self.refused('built without quality; build it with cargo build --locked --features pilot,quality', binary=stub.path)

    def test_a_report_that_passes_the_gate_or_names_another_dataset_is_refused(self):
        stub = StubEvaluator(self.root, self.report(quality_gate_passed=True), '', 0)
        self.refused('an evaluator report cannot pass the quality gate', binary=stub.path)
        stub = StubEvaluator(self.root, self.report(manifest_sha256='0' * 64), '', 0)
        self.refused('evaluator report differs from the checked dataset', binary=stub.path)

    def test_a_checked_report_is_passed_through_unchanged(self):
        text = self.report()
        stub = StubEvaluator(self.root, text, '', 0)
        output = pilot_dataset.FrozenEvaluationRun(self.frozen, 'evaluation', self.dataset.anchor(), stub.path).run()
        self.assertEqual(output, text.encode())


if __name__ == '__main__':
    unittest.main()
