"""Reject incomplete or inconsistent offline desktop evidence without Windows."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location(
    'proof', Path(__file__).with_name('desktop-update-presentation-proof.py'))
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)


def fixture():
    observations = dict(
        kind='desktop_update_presentation_fixture', syntheticFixture=True,
        runtimeApplied=False, updateId='00000000-0000-4000-8000-000000000001',
        workerOffline=True, trayReady=True, webviewResultVisible=True,
        invalidProjectionClearsOldResult=True, projectionRecoveryRendered=True)
    offline = dict(platform='windows', passed=True, error=None, observations=observations)
    capture = dict(
        name='companion-updater-offline', pid=17, exitCode=0, reportExists=True,
        executable=r'K:\test\winbridge-desktop.exe',
        arguments=['--validate-updater-offline', r'K:\test\offline.json'])
    companion = dict(
        passed=True, platform='windows', cleanupErrors=[], workerSurvivesQuit=True,
        updaterOffline=offline, executions=[capture])
    groups = ['companion-worker-build', 'companion-policy-and-persistence',
              'updater-publication-and-offline-read', 'worker-attention', 'companion-desktop-build']
    result = dict(
        sourceCommit='d' * 40, companion=companion,
        commands=[dict(name=name, exitCode=0) for name in groups])
    rows = [
        dict(pid=17, event='native.start',
             details=dict(build=dict(sourceCommit='d' * 40, sourceDirty=False))),
        *[dict(pid=17, event=event, details={}) for event in (
            'updater.status.unavailable', 'ui.close.request', 'native.exit.requested')]]
    return result, rows


def files(result, rows):
    companion = result['companion']
    return {
        'companion-report.json': json.dumps(companion).encode(),
        'companion-updater-offline.json': json.dumps(companion['updaterOffline']).encode(),
        'desktop-desktop.jsonl': b'\n'.join(json.dumps(row).encode() for row in rows)}


class ProofTests(unittest.TestCase):
    def test_complete_fixture_is_limited_to_presentation(self):
        result, rows = fixture()
        answer = proof.verify(result, files(result, rows))
        self.assertEqual(answer['processId'], 17)
        self.assertIs(answer['runtimeApplied'], False)

    def test_matching_reports_still_require_all_observations(self):
        original, rows = fixture()
        for key, value in [
            ('syntheticFixture', False), ('runtimeApplied', True),
            ('workerOffline', False), ('trayReady', False),
            ('webviewResultVisible', False), ('invalidProjectionClearsOldResult', False),
            ('projectionRecoveryRendered', False), ('updateId', 'wrong')]:
            with self.subTest(key=key):
                result = copy.deepcopy(original)
                result['companion']['updaterOffline']['observations'][key] = value
                with self.assertRaises(ValueError):
                    proof.verify(result, files(result, rows))

    def test_reports_cannot_borrow_another_process_or_skip_publication(self):
        original, original_rows = fixture()
        for fault in ('pid', 'build', 'dirty', 'events', 'cleanup', 'commands', 'file'):
            with self.subTest(fault=fault):
                result, rows = copy.deepcopy(original), copy.deepcopy(original_rows)
                if fault == 'pid':
                    result['companion']['executions'][0]['pid'] = 18
                elif fault == 'build':
                    rows[0]['details']['build']['sourceCommit'] = 'e' * 40
                elif fault == 'dirty':
                    rows[0]['details']['build']['sourceDirty'] = True
                elif fault == 'events':
                    rows.pop()
                elif fault == 'cleanup':
                    result['companion']['cleanupErrors'] = ['still running']
                elif fault == 'commands':
                    result['commands'].pop(2)
                data = files(result, rows)
                if fault == 'file':
                    data['companion-updater-offline.json'] = b'{}'
                with self.assertRaises(ValueError):
                    proof.verify(result, data)


if __name__ == '__main__':
    unittest.main()
