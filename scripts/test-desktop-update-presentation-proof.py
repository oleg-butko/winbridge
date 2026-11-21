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
        arguments=['--validate-updater-offline', r'K:\test\offline.json'],
        startedAt='2026-11-11T05:56:00.1234500Z',finishedAt='2026-11-11T05:56:01.1000000Z')
    background = dict(name='companion-background', pid=18, exitCode=-1,
                      arguments=['--background'],
                      startedAt='2026-11-11T05:55:00.1234500Z',finishedAt='2026-11-11T05:55:01.1000000Z')
    windows = [dict(handle=100, windowClass='Tauri Window', visible=False, width=1000, height=800,clientWidth=980,clientHeight=780),
               dict(handle=101, windowClass='local.winbridge.desktop.0123456789abcdef-sic',
                    visible=True, width=14, height=14,clientWidth=0,clientHeight=0)]
    companion = dict(
        passed=True, platform='windows', cleanupErrors=[], workerSurvivesQuit=True,
        updaterOffline=offline, executions=[capture, background], background=dict(pid=18),
        backgroundWindows=[dict(pid=18, windows=copy.deepcopy(windows)) for _ in range(2)])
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
    rows += [dict(pid=18, event='native.start',
                  details=dict(background=True,build=dict(sourceCommit='d'*40,sourceDirty=False))),
             dict(pid=18,event='native.background.tray',details=dict(mainVisible=False))]
    return result, rows


def files(result, rows):
    companion = result['companion']
    return {
        'companion-report.json': json.dumps(companion).encode(),
        'companion-updater-offline.json': json.dumps(companion['updaterOffline']).encode(),
        'desktop-desktop.jsonl': b'\n'.join(json.dumps(row).encode() for row in rows)}


class ProofTests(unittest.TestCase):
    def test_cargo_success_rejects_boolean_and_floating_exit_codes(self):
        for value in (False, 0.0):
            result, rows = fixture()
            result['commands'][0]['exitCode'] = value
            with self.assertRaises(ValueError):
                proof.verify(result, files(result, rows))

    def test_complete_fixture_is_limited_to_presentation(self):
        result, rows = fixture()
        answer = proof.verify(result, files(result, rows))
        self.assertEqual(answer['processId'], 17)
        self.assertIs(answer['runtimeApplied'], False)

    def test_updated_fixture_requires_its_offline_command_observation(self):
        result, rows = fixture()
        with self.assertRaises(ValueError):
            proof.verify(result, files(result, rows), require_interrupted_notice=True)
        view = result['companion']['updaterOffline']['observations']
        for invalid in (False, 1):
            view['interruptedAttemptJournalCommandRendered'] = invalid
            with self.assertRaises(ValueError):
                proof.verify(result, files(result, rows), require_interrupted_notice=True)
        view['interruptedAttemptJournalCommandRendered'] = True
        proof.verify(result, files(result, rows), require_interrupted_notice=True)

    def test_powershell_fractional_zero_trimming_preserves_exact_process_instants(self):
        result, rows = fixture()
        data = files(result, rows)
        for capture in result['companion']['executions']:
            capture['startedAt'] = capture['startedAt'].replace('1234500Z', '12345Z')
            capture['finishedAt'] = capture['finishedAt'].replace('1000000Z', '1Z')
        proof.verify(result, data)
        result['companion']['executions'][0]['finishedAt'] = '2026-11-11T05:56:01.1000001Z'
        with self.assertRaises(ValueError):
            proof.verify(result, data)
        result['companion']['executions'][0]['finishedAt'] = 'arbitrary timestamp'
        with self.assertRaises(ValueError):
            proof.verify(result, data)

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

    def test_native_windows_cannot_hide_visible_ui_or_borrow_process(self):
        original, rows = fixture()
        for fault in ('missing', 'pid', 'main', 'unknown', 'helper_size', 'typed', 'source', 'tray', 'focus', 'negative', 'retirement'):
            with self.subTest(fault=fault):
                result, changed_rows = copy.deepcopy(original), copy.deepcopy(rows)
                samples = result['companion']['backgroundWindows']
                window = samples[0]['windows'][0]
                if fault == 'missing': samples.clear()
                elif fault == 'pid': samples[0]['pid'] = 19
                elif fault == 'main': window['visible'] = True
                elif fault == 'unknown':
                    window.update(windowClass='Unknown Visible Window', visible=True)
                    samples[0]['windows'].append(dict(handle=102,windowClass='Tauri Window',visible=False,width=1,height=1,clientWidth=1,clientHeight=1))
                elif fault == 'helper_size': samples[0]['windows'][1].update(clientWidth=50,clientHeight=50)
                elif fault == 'typed': window['visible'] = 0
                elif fault == 'source': changed_rows[-2]['details']['build']['sourceCommit'] = 'e'*40
                elif fault == 'tray': changed_rows[-1]['details']['mainVisible'] = True
                elif fault == 'focus': changed_rows.append(dict(pid=18,event='window.focused',details=dict(focused=True)))
                elif fault == 'negative': samples[0]['windows'][1]['clientWidth'] = -1
                elif fault == 'retirement': result['companion']['executions'][0]['exitCode'] = None
                with self.assertRaises(ValueError):
                    proof.verify(result, files(result, changed_rows))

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
