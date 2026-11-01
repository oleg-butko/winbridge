#!/usr/bin/env python3
"""Negative audits for historical profiling, not native execution evidence."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('profile', Path(__file__).with_name('verify-journal-startup-profile.py'))
p = importlib.util.module_from_spec(spec); spec.loader.exec_module(p)


class ReaderTests(unittest.TestCase):
    def fixture(self):
        update, previous, launch = ('1' * 8 + '-1111-4111-8111-' + '1' * 12,
                                    '2' * 8 + '-2222-4222-8222-' + '2' * 12,
                                    '3' * 8 + '-3333-4333-8333-' + '3' * 12)
        pin = dict(sourceCommit='a' * 40, sourceManifestSha256='b' * 64, sourceArchiveSha256='c' * 64)
        entry = dict(path='updates.sqlite', directory=False, bytes=4096, sha256='d' * 64, identity='fixture-id')
        plan = dict(kind='winbridge_test_runtime_archive', archiveDirectory='K:\\archive', entries=[
            dict(name='update', snapshot=[dict(path=root, directory=True) for root in (update, previous)]),
            dict(name='update-state', snapshot=[entry])])
        raw = json.dumps(plan).encode()
        meta = dict(archiveDirectory=plan['archiveDirectory'], archivePlanSha256=hashlib.sha256(raw).hexdigest(), updateId=update, launchId=launch)
        report = dict(schemaVersion=1, kind='journal_startup_profile', passed=True, error=None, **meta, **pin,
            previousUpdateId=previous, writerOpened=False, ownerCreated=False, runtimeApplied=False,
            installedRuntimeApplied=False, networkStarted=False, windowsOpened=False,
            copiedFiles=[dict(path=entry['path'], bytes=entry['bytes'], sha256=entry['sha256'], originalIdentity=entry['identity'])],
            commands=[dict(executable='cargo', exitCode=0, log='journal-startup.log', arguments=['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', '--locked', '--offline', '--', '--exact', p.TEST, '--ignored', '--test-threads=1', '--nocapture'])])
        proof = dict(schemaVersion=1, kind='historical_journal_read_profile', passed=True,
            writerOpened=False, ownerCreated=False, physicalGrantCreated=False, runtimeApplied=False, networkStarted=False,
            updateId=update, launchId=launch, previousUpdateId=previous, databaseSha256=entry['sha256'],
            build=dict(sourceCommit=pin['sourceCommit'], sourceDirty=False, sourceManifestSha256=pin['sourceManifestSha256']),
            samples=[dict(round=i, operation=op, elapsedNs=12345, resultSha256='e' * 64) for i in range(3) for op in p.OPERATIONS],
            snapshot=[dict(schemaVersion=25, activeUpdateId=update), dict(spec=dict(updateId=update, launchId=launch), phase='spawned'), dict(updateId=update, phase='requested')])
        log = ('running 1 test\ntest ' + p.TEST + ' ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n').encode()
        return report, proof, {'archive-plan.json': raw, 'journal-startup.log': log}, meta, pin

    def test_complete_readonly_fixture_never_claims_startup(self):
        result = p.validate(*self.fixture())
        self.assertFalse(result['startupProved'])
        self.assertTrue(result['historicalOnly'])

    def test_rejects_missing_repeated_changed_or_effectful_results(self):
        for change in (
            lambda a: a[1]['samples'].pop(),
            lambda a: a[1]['samples'].append(copy.deepcopy(a[1]['samples'][0])),
            lambda a: a[1]['samples'][8].update(resultSha256='f' * 64),
            lambda a: a[1]['samples'][7].update(round=True),
            lambda a: a[1]['snapshot'][1].update(phase='active'),
            lambda a: a[1].update(ownerCreated=True),
            lambda a: a[0]['copiedFiles'][0].update(originalIdentity='other'),
            lambda a: a[1]['build'].update(sourceDirty=True),
        ):
            args = self.fixture(); change(args)
            with self.assertRaises(ValueError):
                p.validate(*args)

    def test_rejects_repeated_skipped_and_wrong_native_selection(self):
        for change in (
            lambda a: a[2].update({'journal-startup.log': a[2]['journal-startup.log'] * 2}),
            lambda a: a[2].update({'journal-startup.log': b'running 0 tests\n'}),
            lambda a: a[0]['commands'][0]['arguments'].remove('--exact'),
        ):
            args = self.fixture(); change(args)
            with self.assertRaises(ValueError):
                p.validate(*args)

    def test_requires_exact_current_prefix_count_when_counter_is_advertised(self):
        args = self.fixture(); args[1]['graphPrefixCounters'] = True
        for s in args[1]['samples']:
            s['prefixLoads'] = 0 if s['operation'] in ('installation_info', 'supervisor_row') else 1
        p.validate(*args)
        for invalid in (0, 2, True):
            bad = copy.deepcopy(args); bad[1]['samples'][1]['prefixLoads'] = invalid
            with self.assertRaises(ValueError):
                p.validate(*bad)

    def test_comparison_rejects_changed_database_snapshot_and_result(self):
        _, proof, _, meta, _ = self.fixture()
        p.compare(meta, proof, meta, copy.deepcopy(proof))
        for field in ('databaseSha256', 'snapshot'):
            bad = copy.deepcopy(proof); bad[field] = None
            with self.assertRaises(ValueError):
                p.compare(meta, proof, meta, bad)
        bad = copy.deepcopy(proof); bad['samples'][1]['resultSha256'] = 'f' * 64
        with self.assertRaises(ValueError):
            p.compare(meta, proof, meta, bad)


if __name__ == '__main__':
    unittest.main()
