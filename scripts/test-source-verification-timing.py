#!/usr/bin/env python3
"""Negative audits for the source timing reader, never native execution proof."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('proof', Path(__file__).with_name('verify-source-verification-timing.py'))
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)


class ReaderTests(unittest.TestCase):
    def fixture(self):
        pin = dict(sourceCommit='a' * 40, sourceManifestSha256='b' * 64, sourceArchiveSha256='c' * 64)
        info = dict(referenceUpdater='K:\\archive\\update.exe', referenceUpdaterSha256='d' * 64,
                    referenceSource='K:\\source', referenceManifestSha256='e' * 64,
                    expectedResult=dict(readOnly=True, manifestSha256='e' * 64, fileCount=1208, bytes=17089469))
        report = dict(schemaVersion=1, kind='source_verification_timing', passed=True, error=None,
                      runtimeApplied=False, installedRuntimeApplied=False, networkStarted=False,
                      windowsOpened=False, **pin, **{k: v for k, v in info.items() if k != 'expectedResult'},
                      candidateBuild=dict(sourceCommit=pin['sourceCommit'], sourceDirty=False, sourceManifestSha256=pin['sourceManifestSha256']),
                      candidateSha256='f' * 64, commands=[], samples=[])
        commands = [('source-guards', ['test', '-p', 'winbridge-workspace-sync', '--lib', 'source_tree::hashing::tests::', '--locked', '--offline', '--', '--test-threads=1', '--nocapture']),
                    ('updater-build', ['build', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--bin', 'winbridge-update', '--locked', '--offline'])]
        for name, args in commands:
            report['commands'].append(dict(name=name, executable='cargo', arguments=args, exitCode=0, elapsedMs=1, log=name + '.log'))
        for index, arm in enumerate('ABABBAAB'):
            report['samples'].append(dict(arm=arm, warmup=index < 2, elapsedMs=100 if arm == 'A' else 70,
                executable=info['referenceUpdater'] if arm == 'A' else 'K:\\cache\\test-build-cache\\debug\\winbridge-update.exe',
                arguments=['verify-source', info['referenceSource'], info['referenceManifestSha256']], result=copy.deepcopy(info['expectedResult'])))
        names = ['readers_are_bounded_joined_and_never_skip_errors_or_spawn_fallback',
                 'panic_fails_closed_after_other_chunks_finish_and_empty_input_spawns_nothing',
                 'complete_streamed_inventory_matches_reference_and_rejects_changed_missing_unknown_and_types']
        log = 'running 3 tests\n' + ''.join('test source_tree::hashing::tests::' + n + ' ... ok\n' for n in names) + 'test result: ok. 3 passed; 0 failed; 0 ignored;\n'
        return report, {'source-guards.log': log.encode(), 'updater-build.log': b'fixture'}, info, pin

    def test_accepts_complete_evidence_without_claiming_startup(self):
        result = proof.validate(*self.fixture())
        self.assertEqual(result['gainPercent'], 30)
        self.assertFalse(result['startupProved'])

    def test_rejects_wrong_contents_build_order_command_and_effects(self):
        for mutation in (
            lambda r: r['samples'][4]['result'].update(bytes=1),
            lambda r: r['candidateBuild'].update(sourceDirty=True),
            lambda r: r['samples'][2].update(arm='B'),
            lambda r: r['samples'][5]['arguments'].append('--cached'),
            lambda r: r['commands'][0].update(exitCode=1),
            lambda r: r.update(networkStarted=True),
        ):
            args = self.fixture(); mutation(args[0])
            with self.assertRaises(ValueError):
                proof.validate(*args)

    def test_rejects_missing_duplicated_or_failed_guard_execution(self):
        for log in (b'running 0 tests\n', self.fixture()[1]['source-guards.log'] * 2,
                    self.fixture()[1]['source-guards.log'].replace(b'0 failed', b'1 failed')):
            args = self.fixture(); args[1]['source-guards.log'] = log
            with self.assertRaises(ValueError):
                proof.validate(*args)

    def breakdown_fixture(self):
        report, files, info, pin = self.fixture()
        info['includeBreakdown'] = True
        report['includeBreakdown'] = True
        report['breakdownCommand'] = dict(executable=report['samples'][1]['executable'], exitCode=0,
            arguments=['verify-source-timing', info['referenceSource'], info['referenceManifestSha256']])
        diagnostic = dict(schemaVersion=1, kind='source_verification_breakdown', passed=True,
            readOnly=True, error=None, verified=copy.deepcopy(info['expectedResult']), totalElapsedNs=6000,
            checkpoints=[dict(checkpoint=stage, elapsedNs=1000 * (i + 1), sincePreviousNs=1000)
                         for i, stage in enumerate(proof.STAGES)])
        files['source-breakdown.json'] = json.dumps(diagnostic).encode()
        return report, files, info, pin

    def test_opt_in_breakdown_preserves_the_complete_verification_result(self):
        result = proof.validate(*self.breakdown_fixture())
        self.assertEqual(result['sourceBreakdownTotalMs'], 0.006)
        self.assertEqual(len(result['sourceBreakdownMs']), 5)
        self.assertFalse(result['authorityEvidence'])

    def test_breakdown_rejects_missing_checks_bad_clocks_failed_or_different_contents(self):
        for mutation in (
            lambda d: d['checkpoints'].pop(),
            lambda d: d['checkpoints'].reverse(),
            lambda d: d['checkpoints'][1].update(elapsedNs=True),
            lambda d: d['checkpoints'][1].update(sincePreviousNs=0),
            lambda d: d.update(totalElapsedNs=4000),
            lambda d: d.update(passed=False, error='failure'),
            lambda d: d['verified'].update(bytes=1),
        ):
            args = self.breakdown_fixture(); d = json.loads(args[1]['source-breakdown.json']); mutation(d)
            args[1]['source-breakdown.json'] = json.dumps(d).encode()
            with self.assertRaises(ValueError):
                proof.validate(*args)
        args = self.breakdown_fixture(); args[2].pop('includeBreakdown')
        with self.assertRaises(ValueError):
            proof.validate(*args)


if __name__ == '__main__':
    unittest.main()
