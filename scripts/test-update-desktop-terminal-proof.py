"""Verify terminal publication facts without invoking Windows."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import unittest


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


p = load('terminal', 'update-desktop-terminal-proof.py')
fixtures = load('fixture', 'update-native-test-fixtures.py')


def status(case):
    final = case['activationFinalization']
    root = final['updaterAfter'][1]
    fact = final['record']
    return dict(schemaVersion=1, updateId=root['updateId'], rootRevision=root['revision'],
                finalizationRevision=fact['revision'], phase='committed', state='worker_confirmed',
                targetSourceCommit=root['request']['source']['sourceCommit'], updatedAtMs=fact['updatedAtMs'])


def files(value):
    raw = json.dumps(value).encode()
    plan = dict(entries=[dict(name='update-state', snapshot=[
        dict(path='desktop-status.json', directory=False, bytes=len(raw),
             sha256=hashlib.sha256(raw).hexdigest())])])
    return {'main33-desktop-status.json': raw,
            'main33-runtime-archive-plan.json': json.dumps(plan).encode()}


class Terminal(unittest.TestCase):
    def test_archive_publication_matches_final_generation_and_survives_semantic_audits(self):
        proof, *_ = fixtures.two_generations(updater_schema=26)
        view = status(proof['cases'][0]['secondWorkflow'])
        result = p.audit(proof, files(view))
        self.assertEqual(result['updateId'], view['updateId'])
        self.assertEqual(result['negativeAudits'], 7)

    def test_previous_generation_with_a_matching_archive_hash_is_rejected(self):
        proof, _, baseline, *_ = fixtures.two_generations(updater_schema=26)
        first = proof['cases'][0]['activationFinalization']
        root = first['updaterAfter'][1]
        fact = first['record']
        previous = dict(
            schemaVersion=1, updateId=root['updateId'], rootRevision=root['revision'],
            finalizationRevision=fact['revision'], phase='committed', state='worker_confirmed',
            targetSourceCommit=baseline['sourceCommit'], updatedAtMs=fact['updatedAtMs'])
        with self.assertRaises(ValueError):
            p.verify(proof, files(previous))

    def test_file_hash_size_duplicate_path_and_duplicate_fields_are_checked(self):
        proof, *_ = fixtures.two_generations(updater_schema=26)
        original = files(status(proof['cases'][0]['secondWorkflow']))
        for fault in ('hash', 'size', 'duplicate_path', 'duplicate_fields', 'oversize'):
            changed = copy.deepcopy(original)
            plan = json.loads(changed['main33-runtime-archive-plan.json'])
            row = plan['entries'][0]['snapshot'][0]
            if fault == 'hash':
                row['sha256'] = '0' * 64
            elif fault == 'size':
                row['bytes'] = True
            elif fault == 'duplicate_path':
                plan['entries'][0]['snapshot'].append(dict(row))
            elif fault == 'duplicate_fields':
                changed['main33-desktop-status.json'] = b'{"schemaVersion":1,' + changed['main33-desktop-status.json'][1:]
            else:
                changed['main33-desktop-status.json'] = b' ' * 4097
            changed['main33-runtime-archive-plan.json'] = json.dumps(plan).encode()
            with self.subTest(fault=fault), self.assertRaises(ValueError):
                p.verify(proof, changed)


if __name__ == '__main__':
    unittest.main()
