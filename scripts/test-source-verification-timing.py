#!/usr/bin/env python3
"""Negative audits for the source timing reader, never native execution proof."""
import copy
import importlib.util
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


if __name__ == '__main__':
    unittest.main()
