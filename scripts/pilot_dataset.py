"""Independent, bounded verification of local pilot exports; no model calls."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import stat
import subprocess

from reference_dataset import RustText, paragraphs

RECIPE = 'utf8-markdown-blank-paragraph-v1'
ASSURANCE = 'Caller declarations; neither traffic origin nor reviewer identity is authenticated.'


def encoded(value):
    return json.dumps(value, ensure_ascii=False, separators=(',', ':'), allow_nan=False).encode()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path, maximum):
    require(stat.S_ISREG(path.lstat().st_mode), 'expected non-symlink regular file: ' + str(path))
    with path.open('rb') as stream:
        data = stream.read(maximum + 1)
    require(len(data) <= maximum, 'file byte budget: ' + str(path))
    return data


def parse(data):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, 'duplicate JSON key: ' + key)
            result[key] = value
        return result

    def invalid(value):
        raise ValueError('nonfinite JSON number: ' + value)

    return json.loads(data, object_pairs_hook=pairs, parse_constant=invalid)


def fields(value, names):
    require(isinstance(value, dict) and set(value) == set(names.split()), 'unexpected schema fields')


def label(value, maximum):
    require(isinstance(value, str) and RustText.strip(value) and len(value.encode()) <= maximum
            and not any(ord(c) < 32 or 127 <= ord(c) < 160 for c in value), 'invalid label')


def source_range(source, documents):
    fields(source, 'document_id revision start_byte end_byte quote')
    snapshot = documents.get(source['document_id'])
    require(snapshot is not None and source['revision'] == snapshot['revision'], 'stale source revision')
    start, end, quote = source['start_byte'], source['end_byte'], source['quote']
    require(type(start) is int and type(end) is int and 0 <= start < end <= len(snapshot['raw']), 'source range bounds')
    require(isinstance(quote, str) and 0 < len(quote.encode()) <= 2000, 'source quote budget')
    require(snapshot['raw'][start:end].decode('utf-8') == quote, 'source quote mismatch')


def workspace(data):
    envelope = parse(data)
    fields(envelope, 'payload_sha256 payload')
    require(digest(envelope['payload'].encode()) == envelope['payload_sha256'], 'workspace envelope checksum')
    stored = parse(envelope['payload'])
    fields(stored, 'schema_version collection documents')
    require(stored['schema_version'] == 1 and 1 <= len(stored['documents']) <= 256, 'workspace version/count')
    label(stored['collection'], 128)
    documents = {}
    passages = 0
    total = 0
    for item in stored['documents']:
        fields(item, 'name snapshot')
        name = item['name']
        label(name, 768)
        require('\\' not in name and all(p not in {'', '.', '..'} for p in name.split('/')), 'source name')
        snapshot = parse(item['snapshot'])
        fields(snapshot, 'format_version document_id source recipe text_space text_sha256 revision text pages')
        raw = snapshot['text'].encode()
        total += len(raw)
        require(len(raw) <= 4 * 1024 * 1024 and total <= 32 * 1024 * 1024, 'source byte budget')
        require(snapshot['document_id'] == stored['collection'] + '/' + name, 'document binding')
        require(snapshot['format_version'] == 1 and snapshot['recipe'] == RECIPE
                and snapshot['text_space'] == 'supplied' and snapshot['pages'] == [], 'snapshot recipe/space')
        fields(snapshot['source'], 'sha256 byte_len')
        require(snapshot['source'] == {'sha256': digest(raw), 'byte_len': len(raw)}
                and snapshot['text_sha256'] == digest(raw), 'source/text fingerprint')
        framing = [b'airust/document/v1', snapshot['document_id'].encode(), digest(raw).encode(),
                   len(raw).to_bytes(8, 'little'), RECIPE.encode(), b'supplied', digest(raw).encode(), (0).to_bytes(8, 'little')]
        revision = digest(b''.join(len(part).to_bytes(8, 'little') + part for part in framing))
        require(revision == snapshot['revision'], 'snapshot revision framing')
        require(snapshot['document_id'] not in documents, 'duplicate document')
        documents[snapshot['document_id']] = {**snapshot, 'raw': raw}
        for _ in paragraphs(snapshot['text'], 1800):
            passages += 1
            require(passages <= 100000, 'workspace passage count')
    revisions = [[key, documents[key]['revision']] for key in sorted(documents)]
    identity = {'collection': stored['collection'], 'revision_sha256': digest(encoded([1, stored['collection'], RECIPE, revisions])),
                'documents': len(documents), 'passages': passages}
    return identity, documents


def validate_case(case, identity, documents):
    fields(case, 'schema_version captured_unix_ms implementation_version request workspace observation review previous_capture_sha256')
    require(case['schema_version'] == 1 and case['workspace'] == identity, 'case workspace/version')
    require(type(case['captured_unix_ms']) is int and 0 <= case['captured_unix_ms'] < 2**64, 'capture timestamp')
    label(case['implementation_version'], 128)
    parent = case['previous_capture_sha256']
    require(parent is None or isinstance(parent, str) and re.fullmatch('[0-9a-f]{64}', parent), 'parent hash')
    request = case['request']
    fields(request, 'case_id query language origin origin_evidence')
    require(re.fullmatch('[a-zA-Z0-9_-]{1,64}', request['case_id']), 'case ID')
    require(isinstance(request['query'], str) and RustText.strip(request['query']) and len(request['query'].encode()) <= 4096, 'query budget')
    require(re.fullmatch('[a-zA-Z-]{2,32}', request['language']), 'language tag')
    require(request['origin'] in {'user_supplied', 'user_question_replay', 'assistant_authored', 'synthetic_test', 'unknown'}, 'origin')
    label(request['origin_evidence'], 2048)
    observation = case['observation']
    fields(observation, 'recipe fallback_reason reranking query_ms truncated evidence')
    label(observation['recipe'], 4096)
    require(type(observation['query_ms']) in {int, float} and math.isfinite(observation['query_ms']) and observation['query_ms'] >= 0, 'query timing')
    require(type(observation['truncated']) is bool and len(observation['evidence']) <= 6, 'observation budget')
    require(sum(len(s['quote'].encode()) for s in observation['evidence']) <= 12000, 'total observed quote budget')
    require(observation['fallback_reason'] is None or len(observation['fallback_reason'].encode()) <= 4096, 'fallback budget')
    require(observation['reranking'] is None or len(encoded(observation['reranking'])) <= 8192, 'reranking budget')
    for source in observation['evidence']:
        source_range(source, documents)
    review = case['review']
    if review is not None:
        fields(review, 'reviewer reviewer_kind independence answerability relevant_sources notes')
        label(review['reviewer'], 128)
        require(review['reviewer_kind'] in {'human', 'assistant', 'test'} and review['independence'] in {'independent', 'same_author', 'unknown'}, 'review declaration')
        require(review['independence'] != 'independent' or review['reviewer_kind'] == 'human', 'independent review requires declared human role')
        require(review['answerability'] in {'supported', 'unsupported', 'uncertain'} and len(review['notes'].encode()) <= 4096, 'review label/notes')
        require(len(review['relevant_sources']) <= 32, 'review source budget')
        require(review['answerability'] != 'supported' or review['relevant_sources'], 'supported review needs sources')
        require(review['answerability'] != 'unsupported' or not review['relevant_sources'], 'unsupported review forbids positive sources')
        for source in review['relevant_sources']:
            source_range(source, documents)


class FreezeRules:
    MINIMUM = 'at least 50 unique declared genuine independently reviewed questions, including unsupported cases, are required'

    @staticmethod
    def counts(eligible):
        unique = len({c['request']['query'].casefold().strip() for c in eligible})
        negatives = sum(c['review']['answerability'] == 'unsupported' for c in eligible)
        return unique, negatives

    @staticmethod
    def minimum_met(unique, negatives):
        return unique >= 50 and negatives > 0

    QUALITY = 'ndcg_at_10_minimum hit_at_6_minimum optional_ndcg_gain_minimum optional_hit_loss_maximum cutoff delivered_hits unjudged_policy relevance_match'
    RESOURCES = 'lexical_warm_p95_ms hybrid_warm_p95_ms rerank_warm_p95_ms query_embedding_p95_ms lexical_request_p95_ms hybrid_request_p95_ms rerank_request_p95_ms build_ms_maximum lexical_peak_rss_mib worker_peak_rss_mib embedding_service_peak_rss_mib'
    MEASUREMENT = 'warmups repetitions query_order_seed rerank_candidates rrf_k hybrid_weights'

    @staticmethod
    def number(value):
        return type(value) in {int, float} and math.isfinite(value)

    @staticmethod
    def integer(value, low, high):
        return type(value) is int and low <= value <= high

    @staticmethod
    def plan(plan):
        require(isinstance(plan, dict) and plan.get('schema_version') in (1, 2), 'unsupported plan schema version')
        if plan['schema_version'] == 1:
            FreezeRules.plan_v1(plan)
        else:
            FreezeRules.plan_v2(plan)

    @staticmethod
    def plan_v1(plan):
        fields(plan, 'schema_version dataset provenance_reviewed_by assignments policy')
        require(re.fullmatch('reference-v[2-9][0-9]*', plan['dataset']), 'new dataset version required')
        label(plan['provenance_reviewed_by'], 128)
        fields(plan['policy'], 'ndcg_at_10_minimum hit_at_6_minimum optional_ndcg_gain_minimum optional_hit_loss_maximum lexical_warm_p95_ms hybrid_warm_p95_ms rerank_warm_p95_ms worker_peak_rss_mib embedding_service_peak_rss_mib')
        require(all(FreezeRules.number(v) and v >= 0 for v in plan['policy'].values()), 'finite predeclared budgets required')
        require(.75 <= plan['policy']['ndcg_at_10_minimum'] <= 1 and .80 <= plan['policy']['hit_at_6_minimum'] <= 1, 'quality floors')

    @staticmethod
    def plan_v2(plan):
        fields(plan, 'schema_version dataset provenance_reviewed_by assignments policy policy_sources')
        require(re.fullmatch('reference-v[2-9][0-9]*', plan['dataset']), 'new dataset version required')
        label(plan['provenance_reviewed_by'], 128)
        fields(plan['policy'], 'quality resources measurement')
        fields(plan['policy_sources'], 'quality resources measurement')
        for block in ('quality', 'resources', 'measurement'):
            label(plan['policy_sources'][block], 2048)
        quality = plan['policy']['quality']
        fields(quality, FreezeRules.QUALITY)
        require(all(FreezeRules.number(quality[name]) for name in FreezeRules.QUALITY.split()[:4]), 'finite predeclared budgets required')
        require(.75 <= quality['ndcg_at_10_minimum'] <= 1 and .80 <= quality['hit_at_6_minimum'] <= 1, 'quality floors')
        require(0 <= quality['optional_ndcg_gain_minimum'] <= 1 and 0 <= quality['optional_hit_loss_maximum'] <= 1, 'optional profile bounds')
        require(FreezeRules.integer(quality['cutoff'], 10, 10) and FreezeRules.integer(quality['delivered_hits'], 6, 6), 'quality gate depths are fixed at nDCG@10 and Hit@6')
        require(quality['unjudged_policy'] == 'non_relevant', 'unjudged passages must count as non_relevant')
        require(quality['relevance_match'] in ('contained', 'overlap'), 'relevance_match must be contained or overlap')
        resources = plan['policy']['resources']
        fields(resources, FreezeRules.RESOURCES)
        require(all(FreezeRules.number(v) and v > 0 for v in resources.values()), 'finite positive resource budgets required')
        measurement = plan['policy']['measurement']
        fields(measurement, FreezeRules.MEASUREMENT)
        weights = measurement['hybrid_weights']
        require(FreezeRules.integer(measurement['warmups'], 1, 1000) and FreezeRules.integer(measurement['repetitions'], 5, 1000)
                and FreezeRules.integer(measurement['query_order_seed'], 0, 2 ** 32 - 1)
                and FreezeRules.integer(measurement['rerank_candidates'], 1, 100)
                and FreezeRules.number(measurement['rrf_k']) and measurement['rrf_k'] > 0
                and isinstance(weights, list) and len(weights) == 2
                and all(FreezeRules.number(w) and w >= 0 for w in weights) and sum(weights) > 0, 'measurement settings')

    @staticmethod
    def ranges(plan, cases, documents):
        if plan['schema_version'] != 2 or plan['policy']['quality']['relevance_match'] != 'contained':
            return
        bounds = {}
        for case in cases:
            for source in case['review']['relevant_sources']:
                document = source['document_id']
                if document not in bounds:
                    bounds[document] = [(start, end) for start, end, _ in paragraphs(documents[document]['text'], 1800)]
                require(any(start <= source['start_byte'] and source['end_byte'] <= end for start, end in bounds[document]),
                        'review range spans passages: ' + case['request']['case_id'])

    @staticmethod
    def split(plan, cases):
        eligible = {c['request']['case_id']: c for c in cases if qualified(c)}
        require(FreezeRules.counts(eligible.values())[0] == len(eligible), 'duplicate eligible questions must be resolved before freezing')
        require(set(plan['assignments']) == set(eligible), 'assign every eligible case exactly once')
        families = {}
        documents = {}
        for identifier, assignment in plan['assignments'].items():
            fields(assignment, 'family split')
            label(assignment['family'], 128)
            split = assignment['split']
            require(split in {'development', 'evaluation'}, 'unknown split')
            for mapping, keys in [(families, [assignment['family']]), (documents, [s['document_id'] for s in eligible[identifier]['review']['relevant_sources']])]:
                for key in keys:
                    require(key not in mapping or mapping[key] == split, 'source/family leakage between splits')
                    mapping[key] = split
        for split in ['development', 'evaluation']:
            selected = [eligible[key] for key, a in plan['assignments'].items() if a['split'] == split]
            require(len(selected) >= 10 and any(c['review']['answerability'] == 'supported' for c in selected)
                    and any(c['review']['answerability'] == 'unsupported' for c in selected), 'each split needs at least ten cases and both answerability labels')
        return eligible


def qualified(case):
    review = case['review']
    return (case['request']['origin'] == 'user_supplied' and review is not None
            and review['reviewer_kind'] == 'human' and review['independence'] == 'independent'
            and review['answerability'] in {'supported', 'unsupported'})


def validate(directory):
    require(stat.S_ISDIR(directory.lstat().st_mode) and stat.S_ISDIR((directory / 'workspace').lstat().st_mode), 'non-symlink export directories required')
    manifest = parse(read(directory / 'manifest.json', 16 * 1024))
    require(manifest['format'] == 'airust-pilot-export-v1' and manifest['schema_version'] == 1, 'export format')
    require(manifest['evaluation_ready'] is False, 'an export cannot certify evaluation readiness')
    expected = {'cases.jsonl': 32 * 1024 * 1024, 'workspace/workspace.json': 64 * 1024 * 1024}
    require(set(manifest['artifacts']) == set(expected), 'unexpected export artifacts')
    artifacts = {name: read(directory / name, limit) for name, limit in expected.items()}
    for name, data in artifacts.items():
        require(manifest['artifacts'][name] == {'sha256': digest(data), 'bytes': len(data)}, 'artifact fingerprint: ' + name)
    identity, documents = workspace(artifacts['workspace/workspace.json'])
    require(identity == manifest['workspace'], 'manifest workspace')
    rows = artifacts['cases.jsonl'].splitlines()
    require(1 <= len(rows) <= 256 and all(0 < len(row) <= 128 * 1024 for row in rows), 'export count/row budget')
    cases = [parse(row) for row in rows]
    for case in cases:
        validate_case(case, identity, documents)
    ids = [case['request']['case_id'] for case in cases]
    require(ids == sorted(set(ids)), 'duplicate/unsorted case IDs')
    human = lambda c: c['review'] is not None and c['review']['reviewer_kind'] == 'human' and c['review']['independence'] == 'independent'
    counts = {'cases': len(cases), 'declared_user_supplied': sum(c['request']['origin'] == 'user_supplied' for c in cases),
              'user_question_replays': sum(c['request']['origin'] == 'user_question_replay' for c in cases),
              'declared_independent_human_reviews': sum(human(c) for c in cases),
              'declared_live_and_independently_reviewed': sum(c['request']['origin'] == 'user_supplied' and human(c) for c in cases)}
    require(all(manifest[name] == count for name, count in counts.items()), 'declared counts differ')
    eligible = [c for c in cases if qualified(c)]
    unique, negatives = FreezeRules.counts(eligible)
    report = {**counts, 'eligible_settled_cases': len(eligible), 'unique_eligible_questions': unique,
              'eligible_unsupported': negatives, 'input_minimum_met': FreezeRules.minimum_met(unique, negatives),
              'evaluation_ready': False, 'origin_assurance': ASSURANCE,
              'remaining': 'Independent provenance review, frozen source-family split/policy and measured quality/resource gates are required.'}
    return report, cases, manifest


def freeze(directory, plan_path, output):
    report, cases, manifest = validate(directory)
    require(report['input_minimum_met'], FreezeRules.MINIMUM)
    plan = parse(read(plan_path, 64 * 1024))
    FreezeRules.plan(plan)
    eligible = FreezeRules.split(plan, cases)
    FreezeRules.ranges(plan, eligible.values(), workspace(read(directory / 'workspace/workspace.json', 64 * 1024 * 1024))[1])
    # Validate all inputs before reserving a new output. Publish completion last.
    output.mkdir(exist_ok=False)
    (output / 'workspace').mkdir()
    shutil.copyfile(directory / 'workspace/workspace.json', output / 'workspace/workspace.json')
    require(digest((output / 'workspace/workspace.json').read_bytes()) == manifest['artifacts']['workspace/workspace.json']['sha256'], 'workspace changed during freeze')
    (output / 'cases.jsonl').write_bytes(b''.join(encoded({**eligible[key], 'assignment': plan['assignments'][key]}) + b'\n' for key in sorted(eligible)))
    (output / 'plan.json').write_bytes(encoded(plan) + b'\n')
    receipt = {'format': 'airust-pilot-evaluation-freeze-v1', 'dataset': plan['dataset'], 'workspace': manifest['workspace'],
               'origin_assurance': ASSURANCE, 'source_export_sha256': digest(read(directory / 'manifest.json', 16 * 1024)),
               'quality_gate_passed': False, 'status': 'inputs frozen; no candidate execution or quality result asserted',
               'artifacts': {name: {'sha256': digest((output / name).read_bytes()), 'bytes': (output / name).stat().st_size}
                             for name in ['workspace/workspace.json', 'cases.jsonl', 'plan.json']}}
    (output / 'manifest.json').write_bytes(encoded(receipt) + b'\n')
    return receipt


class FrozenCheck:
    ARTIFACTS = {'workspace/workspace.json': 64 * 1024 * 1024, 'cases.jsonl': 32 * 1024 * 1024, 'plan.json': 64 * 1024}
    UNANCHORED = 'Only internal consistency was checked; without the published manifest hash a replaced dataset and manifest cannot be detected.'

    def __init__(self, directory, anchor=None):
        self.directory = directory
        self.anchor = anchor

    def layout(self):
        require(stat.S_ISDIR(self.directory.lstat().st_mode) and stat.S_ISDIR((self.directory / 'workspace').lstat().st_mode), 'frozen layout: non-symlink directories required')
        present = sorted(str(path.relative_to(self.directory)) for path in self.directory.rglob('*') if not path.is_dir() or path.is_symlink())
        expected = sorted(['manifest.json', *self.ARTIFACTS])
        unexpected = [name for name in present if name not in expected] + [name for name in expected if name not in present]
        require(not unexpected and sorted(p.name for p in self.directory.iterdir()) == ['cases.jsonl', 'manifest.json', 'plan.json', 'workspace'],
                'frozen layout: unexpected or missing entry ' + (unexpected[0] if unexpected else 'directory'))

    def manifest(self):
        data = read(self.directory / 'manifest.json', 16 * 1024)
        manifest = parse(data)
        require(isinstance(manifest, dict) and manifest.get('format') == 'airust-pilot-evaluation-freeze-v1', 'freeze format')
        require(manifest.get('quality_gate_passed') is False, 'a frozen dataset cannot certify a quality result')
        if self.anchor is not None:
            require(digest(data) == self.anchor, 'manifest differs from the published anchor')
        return manifest, digest(data)

    def artifacts(self, manifest):
        require(isinstance(manifest.get('artifacts'), dict) and set(manifest['artifacts']) == set(self.ARTIFACTS), 'frozen artifact changed: artifact list')
        contents = {}
        for name, limit in self.ARTIFACTS.items():
            data = read(self.directory / name, limit)
            require(manifest['artifacts'][name] == {'sha256': digest(data), 'bytes': len(data)}, 'frozen artifact changed: ' + name)
            contents[name] = data
        return contents

    def run(self):
        self.layout()
        manifest, manifest_sha256 = self.manifest()
        contents = self.artifacts(manifest)
        identity, documents = workspace(contents['workspace/workspace.json'])
        require(identity == manifest.get('workspace'), 'frozen workspace identity')
        plan = parse(contents['plan.json'])
        FreezeRules.plan(plan)
        rows = contents['cases.jsonl'].splitlines()
        require(1 <= len(rows) <= 256 and all(0 < len(row) <= 128 * 1024 for row in rows), 'export count/row budget')
        cases = []
        for row in rows:
            frozen = parse(row)
            require(isinstance(frozen, dict) and 'assignment' in frozen, 'case assignment differs from plan')
            assignment = frozen.pop('assignment')
            validate_case(frozen, identity, documents)
            require(qualified(frozen), 'frozen case is not eligible')
            require(plan['assignments'].get(frozen['request']['case_id']) == assignment, 'case assignment differs from plan')
            cases.append(frozen)
        ids = [case['request']['case_id'] for case in cases]
        require(ids == sorted(set(ids)), 'duplicate/unsorted case IDs')
        unique, negatives = FreezeRules.counts(cases)
        require(FreezeRules.minimum_met(unique, negatives), FreezeRules.MINIMUM)
        FreezeRules.split(plan, cases)
        FreezeRules.ranges(plan, cases, documents)
        splits = {name: sum(a['split'] == name for a in plan['assignments'].values()) for name in ['development', 'evaluation']}
        report = {'manifest_sha256': manifest_sha256, 'anchor_checked': self.anchor is not None, 'dataset': plan['dataset'],
                  'cases': len(cases), 'unsupported': negatives, 'splits': splits, 'quality_gate_passed': False,
                  'origin_assurance': ASSURANCE}
        if self.anchor is None:
            report['note'] = self.UNANCHORED
        return report


class FrozenEvaluationRun:
    NO_QUALITY = 'compile with --features pilot,quality for the reference-v2 evaluator'
    PARTS = ('development', 'evaluation')
    MAX_REPORT = 32 * 1024 * 1024

    def __init__(self, directory, part, anchor, binary):
        self.directory = directory
        self.part = part
        self.anchor = anchor
        self.binary = binary

    def run(self):
        require(self.anchor is not None, 'the evaluator needs --expect-manifest-sha256: check the frozen dataset against its published hash')
        require(self.part in self.PARTS, 'part must be development or evaluation')
        FrozenCheck(self.directory, self.anchor).run()
        plan = parse(read(self.directory / 'plan.json', FrozenCheck.ARTIFACTS['plan.json']))
        require(plan['schema_version'] == 2, 'the reference-v2 evaluator requires plan schema 2')
        result = subprocess.run([str(self.binary), 'pilot', 'evaluate', str(self.directory), self.part,
                                 '--checked-manifest-sha256', self.anchor], capture_output=True)
        stderr = result.stderr.decode(errors='replace')
        require(result.returncode != 0 or len(result.stdout) <= self.MAX_REPORT, 'evaluator report byte budget')
        require(result.returncode == 0 or self.NO_QUALITY not in stderr,
                'the evaluator binary was built without quality; build it with cargo build --locked --features pilot,quality --example reference_workspace')
        require(result.returncode == 0, 'evaluator failed: ' + stderr.strip()[:4096])
        report = parse(result.stdout)
        require(isinstance(report, dict) and report.get('quality_gate_passed') is False, 'an evaluator report cannot pass the quality gate')
        require(report.get('manifest_sha256') == self.anchor and report.get('part') == self.part, 'evaluator report differs from the checked dataset')
        return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('export', type=Path)
    parser.add_argument('--freeze-plan', type=Path)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--check-frozen', action='store_true')
    parser.add_argument('--expect-manifest-sha256')
    parser.add_argument('--evaluate', action='store_true')
    parser.add_argument('--part')
    parser.add_argument('--binary', type=Path)
    args = parser.parse_args()
    if args.evaluate:
        if args.check_frozen or args.freeze_plan or args.output or args.part is None or args.binary is None:
            parser.error('--evaluate takes the frozen directory, --part, --binary and --expect-manifest-sha256')
        if args.expect_manifest_sha256 is not None and not re.fullmatch('[0-9a-f]{64}', args.expect_manifest_sha256):
            parser.error('--expect-manifest-sha256 needs 64 lowercase hexadecimal digits')
        print(FrozenEvaluationRun(args.export, args.part, args.expect_manifest_sha256, args.binary).run().decode().rstrip('\n'))
        return
    if args.part is not None or args.binary is not None:
        parser.error('--part and --binary require --evaluate')
    if args.check_frozen:
        if args.freeze_plan or args.output:
            parser.error('--check-frozen takes only the frozen directory and an optional --expect-manifest-sha256')
        if args.expect_manifest_sha256 is not None and not re.fullmatch('[0-9a-f]{64}', args.expect_manifest_sha256):
            parser.error('--expect-manifest-sha256 needs 64 lowercase hexadecimal digits')
        print(json.dumps(FrozenCheck(args.export, args.expect_manifest_sha256).run(), indent=2, ensure_ascii=False, allow_nan=False))
        return
    if args.expect_manifest_sha256 is not None:
        parser.error('--expect-manifest-sha256 requires --check-frozen')
    if bool(args.freeze_plan) != bool(args.output):
        parser.error('--freeze-plan and --output must be supplied together')
    result = freeze(args.export, args.freeze_plan, args.output) if args.freeze_plan else validate(args.export)[0]
    print(json.dumps(result, indent=2, ensure_ascii=False, allow_nan=False))


if __name__ == '__main__':
    main()
