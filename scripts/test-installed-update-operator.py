#!/usr/bin/env python3
"""Operator risks: durable Start, unknown ACK, and incomplete confirmation."""
import copy
import fcntl
import importlib.util
import json
from pathlib import Path
import tempfile
import time
import sqlite3
import subprocess
import sys
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import uuid
from contextlib import closing, redirect_stdout
from io import StringIO

spec = importlib.util.spec_from_file_location('operator_under_test', Path(__file__).with_name('update-installed.py'))
operator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(operator)


def confirmed():
    context = {'instanceId': 'test', 'journalIncarnation': 'original'}
    expected = {'workerConfigSha256': 'config', 'installationId': 'installation'}
    request = {'idempotencyKey': 'original-key', 'source': {'sourceCommit': 'target', 'manifestSha256': 'manifest'}, 'expected': expected}
    original = {'processId': 123, 'birth': '456'}
    prepared = {'request': {'request': request}, 'originalWorker': original,
                'before': {'fencedRequests': {'context': context}, 'generation': 'old', 'instanceId': 'test', 'nodeId': 'windows'}}
    probe = {
        'status': {'operation': {'key': 'original-key', 'phase': 'historical',
                                 'update': {'updateId': 'update', 'request': request, 'phase': 'committed'}},
                   'worker': {'generation': 'new', 'configSha256': 'config', 'build': {'sourceCommit': 'target', 'sourceManifestSha256': 'manifest'}}},
        'info': {'fencedRequests': {'context': context}, 'generation': 'new', 'instanceId': 'test', 'nodeId': 'windows',
                 'build': {'sourceCommit': 'target', 'sourceManifestSha256': 'manifest'}, 'controllerConnection': {'state': 'connected'}, 'maintenanceAvailable': True},
        'projection': {'updateId': 'update', 'state': 'worker_confirmed', 'targetSourceCommit': 'target'},
        'runtime': {'identity': {'descriptor': {'build': {'sourceCommit': 'target', 'sourceManifestSha256': 'manifest'}}}},
        'supervisor': {'record': {'phase': 'keeper', 'spec': {'updateId': 'update', 'worker': {'process': original}}},
                       'update': {'phase': 'committed', 'updateId': 'update'},
                       'journal': {'installationId': 'installation', 'activeUpdateId': None}},
    }
    return prepared, probe


class OperatorTests(unittest.TestCase):
    def test_build_failure_recovery_requires_test_and_separate_runner(self):
        prepared, _ = confirmed()
        prepared.update(history=dict(through=1, tasks=1, events=2, chunks=3, outputBytes=4, sha256='a'*64),
                        taskCheckpoint={'sha256': 'b'*64}, rollbackCheckpoint={'path': 'saved'})
        state = dict(parameters=dict(runtimeDirectory=r'K:\_proj-26\winbridge\runtime-test-205', verifyHistory=True),
                     runnerContext={'instanceId': 'runner'}, files={'recover-test-build.ps1': {}},
                     prepared=prepared, phase='prepared')
        operator.require_test_recovery(state, build=True)
        for change in (dict(parameters=dict(state['parameters'], runtimeDirectory=r'K:\_proj-26\winbridge\runtime')),
                       dict(phase='observing'), dict(updateId='existing'), dict(files={}),
                       dict(runnerContext=prepared['before']['fencedRequests']['context']),
                       dict(prepared=dict(prepared, rollbackCheckpoint=None))):
            with self.assertRaises(ValueError):
                operator.require_test_recovery(dict(state, **change), build=True)

    def test_recovery_receipt_binds_failure_history_and_original_worker(self):
        prepared, _ = confirmed()
        prepared['request']['request']['expected']['baselineManifestSha256'] = 'old-source'
        prepared['history'] = dict(through=1, tasks=1, events=2, chunks=3, outputBytes=4, sha256='a'*64)
        result = dict(kind='test_build_failure_recovered', updateId='update', generation='old',
                      rootPhase='failed_before_cutover', revision=9, job='empty', exitCode=1,
                      buildAttempt='compiler', sourceManifestSha256='old-source', history=prepared['history'])
        state = dict(phase='build-failed-recovered', updateId='update', prepared=prepared,
                     testBuildRecovery=result, tasks=[])
        report = operator.attempt_report(state)
        self.assertEqual(report['phase'], 'build-failed-recovered')
        self.assertEqual(report['rootPhase'], 'failed_before_cutover')
        self.assertEqual(report['revision'], 9)
        instance = operator.Operator.__new__(operator.Operator)
        task = dict(action='RecoverTestBuild', taskId='same-task')
        instance.state = dict(state, phase='needs-inspection', tasks=[task])
        instance.state.pop('testBuildRecovery')
        instance.checkpoint = lambda: None
        instance.submit = lambda action: self.fail('unexpected replay')
        seen = []
        instance.await_task = lambda entry, deadline: seen.append(entry['taskId']) or result
        with redirect_stdout(StringIO()):
            instance.observe_test_recovery(123)
        self.assertEqual(seen, ['same-task'])
        self.assertEqual(instance.state['phase'], 'build-failed-recovered')
        task['taskId'] = None
        with self.assertRaises(ValueError):
            instance.observe_test_recovery(123)
        self.assertEqual(seen, ['same-task'])
        for field, invalid in [('exitCode', 0), ('exitCode', True), ('job', 'unknown'),
                               ('rootPhase', 'committed'), ('generation', 'new'), ('updateId', 'other'),
                               ('revision', None), ('history', {}), ('sourceManifestSha256', 'target')]:
            altered = dict(state, testBuildRecovery=dict(result, **{field: invalid}))
            self.assertEqual(operator.attempt_report(altered)['phase'], 'needs-inspection', field)

    def test_build_recovery_never_replays_or_follows_a_later_phase(self):
        prepared, probe = confirmed()
        op = probe['status']['operation']
        op['phase'] = 'indeterminate'
        op['update']['phase'] = 'building'
        probe['status']['worker']['process'] = prepared['originalWorker']
        probe['info']['generation'] = 'old'
        state = dict(prepared=prepared, lastProbe=probe, phase='needs-inspection', updateId='update', tasks=[])
        instance = operator.Operator.__new__(operator.Operator)
        instance.state = state
        def unknown(action):
            state['tasks'].append(dict(action=action))
            raise RuntimeError('ACK lost')
        instance.submit = unknown
        for phase in ('candidate_verified', 'replacing', 'failed_before_cutover'):
            op['update']['phase'] = phase
            with self.assertRaises(ValueError):
                instance.recover_test_build(100)
        op['update']['phase'] = 'building'
        with self.assertRaisesRegex(RuntimeError, 'ACK lost'):
            instance.recover_test_build(100)
        with self.assertRaises(ValueError):
            instance.recover_test_build(100)
        self.assertEqual(state['tasks'], [dict(action='RecoverTestBuild')])

    def test_build_flag_preserves_original_activation_failure(self):
        reason = 'Activation process creation stopped: Execution Job Object already exists'
        probe = dict(status={'error': 'worker unavailable'},
                     journalObservation={'update': {'phase': 'verifying_local'}},
                     coordinatorObservation={'error': reason, 'stage': 'starting-worker'})
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'state.json'
            with (patch.object(operator, 'Operator') as ctor,
                  patch.object(operator, 'require_test_recovery'),
                  patch.object(sys, 'argv', ['update-installed.py', 'start', str(path),
                                             '--recover-test-build-failure'])):
                instance = ctor.return_value
                instance.state = dict(prepared={}, phase='needs-inspection', lastProbe=probe)
                instance.observe.side_effect = ValueError(operator.inspection_reason(probe))
                with self.assertRaisesRegex(ValueError, reason):
                    operator.main()
                instance.start.assert_called_once()
                instance.recover_test_build.assert_not_called()

    def test_report_distinguishes_measured_keeper_from_worker_and_rejects_mismatches(self):
        prepared, probe = confirmed()
        uid, launch = str(uuid.uuid4()), str(uuid.uuid4())
        old = dict(sourceCommit='a' * 40, sourceDirty=False, sourceManifestSha256='b' * 64, buildId='c' * 64)
        new = dict(sourceCommit='d' * 40, sourceDirty=False, sourceManifestSha256='e' * 64, buildId='f' * 64)
        prepared['before']['build'] = old
        prepared['request']['request']['source'].update(sourceCommit=new['sourceCommit'],
                                                       manifestSha256=new['sourceManifestSha256'])
        probe['info']['build'] = probe['status']['worker']['build'] = new
        probe['runtime']['identity']['descriptor']['build'] = new
        probe['projection'].update(updateId=uid, targetSourceCommit=new['sourceCommit'])
        probe['status']['operation']['update']['updateId'] = uid
        view = probe['supervisor']
        view['update']['updateId'] = uid
        view['physicalObservation'] = 'alive'
        record = view['record']
        record['process'] = dict(processId=42, birth='1234')
        spec = record['spec']
        spec['worker']['generation'] = 'old'
        spec.update(updateId=uid, launchId=launch, imageSha256='7' * 64,
                    imagePath=rf'\\?\{operator.TEST_BUILD_RUNTIME}\update\{uid}\supervisor\winbridge-update.exe')
        state = dict(phase='succeeded', updateId=uid, prepared=prepared, lastProbe=probe,
                     parameters=dict(runtimeDirectory=operator.TEST_BUILD_RUNTIME))

        def check(status, expected=None):
            report = operator.attempt_report(state)
            self.assertEqual(report['phase'], 'succeeded')
            self.assertEqual(report['observedCommit'], new['sourceCommit'])
            self.assertEqual(report['supervisorBuildStatus'], status)
            self.assertEqual(report['supervisorCommit'], expected)

        check('unknown')
        probe['supervisorImage'] = None
        check('unavailable')
        image = dict(updateId=uid, launchId=launch, process=record['process'], imageSha256=spec['imageSha256'])
        for build in (old, new):
            probe['supervisorImage'] = dict(image, build=build)
            check('verified', build['sourceCommit'])
        for change in (dict(updateId=launch), dict(launchId=uid), dict(imageSha256='0' * 64),
                       dict(process=dict(processId=42, birth='9999')), dict(build=None),
                       dict(build=dict(new, sourceDirty=True)), dict(build=dict(new, buildId='0' * 64))):
            with self.subTest(change=change):
                probe['supervisorImage'] = dict(dict(image, build=new), **change)
                check('inconsistent')
        probe['supervisorImage'] = dict(image, build=old)
        view['physicalObservation'] = 'gone'
        check('inconsistent')
        view['physicalObservation'] = 'alive'
        spec['imagePath'] = spec['imagePath'].replace(uid, launch)
        check('inconsistent')

    def test_report_is_local_and_rechecks_the_original_attempt(self):
        prepared, probe = confirmed()
        prepared['before']['build'] = {'sourceCommit': 'baseline'}
        prepared['history'] = probe['history'] = dict(through=1, tasks=1, events=2, chunks=3,
                                                       outputBytes=4, sha256='a' * 64)
        state = dict(phase='succeeded', updateId='update', prepared=prepared, lastProbe=probe,
                     tasks=[dict(action='Start', taskId='original', request='private-command')])
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'state.json'
            operator.save(path, state)
            before = path.read_bytes()
            output = subprocess.check_output([sys.executable, operator.__file__, 'report', path], text=True)
            self.assertEqual(path.read_bytes(), before)
            self.assertEqual(list(path.parent.iterdir()), [path])
            self.assertNotIn('private-command', output)
            report = json.loads(output)
            self.assertTrue(report['cached'])
            self.assertEqual(report['startTasks'], ['original'])
            self.assertEqual(report['originalCommit'], 'baseline')
            self.assertEqual(report['observedCommit'], report['targetCommit'])
            self.assertEqual(report['verifiedHistory']['events'], 2)
        for key in ('info', 'history', 'supervisor'):
            with self.subTest(key=key):
                incomplete = copy.deepcopy(state)
                del incomplete['lastProbe'][key]
                report = operator.attempt_report(incomplete)
                self.assertEqual(report['phase'], 'needs-inspection')
                self.assertIsNone(report['verifiedHistory'])
        state['updateId'] = 'another'
        self.assertEqual(operator.attempt_report(state)['phase'], 'needs-inspection')

    def test_report_retains_initial_timeout_when_journal_later_confirms_failure(self):
        prepared, probe = confirmed()
        op = probe['status']['operation']
        op.update(phase='indeterminate', error='Supervisor Ready timeout')
        op['update']['phase'] = 'requested'
        state = dict(phase='needs-inspection', prepared=prepared, lastProbe=probe, updateId='update')
        operator.remember_inspection(state)
        op.update(phase='historical', error=None)
        op['update'].update(phase='failed_before_cutover', reason='No handoff')
        operator.remember_inspection(state)
        report = operator.attempt_report(state)
        self.assertEqual(report['rootPhase'], 'failed_before_cutover')
        self.assertEqual(report['error'], 'No handoff')
        self.assertEqual(report['firstInspectionReason'], 'Supervisor Ready timeout')
        state['updateId'] = 'different'
        self.assertIsNone(operator.attempt_report(state)['firstInspectionReason'])

    def test_report_keeps_unknown_outcome_and_checks_rollback_receipt(self):
        state = dict(phase='indeterminate', updateId='u', lastObservationError='idle timeout')
        self.assertEqual(operator.attempt_report(state)['error'], 'idle timeout')
        state.update(phase='rolled-back', rollbackDispatch={'request': {'operationId': 'op'}},
                     rollbackResult=dict(kind='installed_rollback_verified', updateId='u'))
        self.assertEqual(operator.attempt_report(state)['phase'], 'rollback-needs-inspection')
        state['rollbackResponse'] = {'reply': {'operation': dict(operationId='op', phase='exited', exitCode=0)}}
        self.assertEqual(operator.attempt_report(state)['phase'], 'rolled-back')


    def test_cli_watch_has_only_idle_limit_unless_caller_sets_overall_limit(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            operator.save(path, {'prepared': {}, 'tasks': [{'action': 'Start'}]})
            for command in ('start', 'resume', 'update', 'status'):
                for explicit in (False, True):
                    args = ['operator', command]
                    if command == 'update':
                        args += ['--controller-config', 'config', '--runtime', 'test', '--archive', 'source']
                    else:
                        args.append(str(path))
                    if explicit:
                        args += ['--timeout', '2400']
                    with self.subTest(command=command, explicit=explicit), patch.object(sys, 'argv', args), \
                            patch.object(operator, 'create', return_value=path), \
                            patch.object(operator.time, 'monotonic', return_value=10), \
                            patch.object(operator.Operator, 'prepare') as prepare, \
                            patch.object(operator.Operator, 'start') as start, \
                            patch.object(operator.Operator, 'observe') as observe:
                        operator.main()
                        self.assertEqual(start.call_count, int(command in ('start', 'update')))
                        if command == 'update':
                            prepare.assert_called_once_with(2410 if explicit else 1810, allow_issue=True)
                        limit = 2410 if explicit else (1810 if command == 'status' else float('inf'))
                        observe.assert_called_once_with(limit, once=command == 'status', idle_seconds=600)

    def test_resume_passes_thirty_minutes_and_stops_after_ten_idle_minutes(self):
        prepared, probe = self.journal_probe('building')
        root = probe['journalObservation']['update']
        now = [0]
        clock = SimpleNamespace(monotonic=lambda: now[0], time=lambda: now[0],
                                sleep=lambda delay: now.__setitem__(0, now[0] + delay))

        def read(task, deadline, *, window):
            root['revision'] = min(now[0] // 500, 4)
            return copy.deepcopy(probe)

        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()):
            path = Path(directory) / 'state.json'
            operator.save(path, dict(prepared=prepared, phase='waiting', updateId=root['updateId'],
                                     tasks=[{'action': 'Start'}]))
            with patch.object(sys, 'argv', ['operator', 'resume', str(path)]), \
                    patch.object(operator, 'time', clock), \
                    patch.object(operator.Operator, 'submit', return_value={}) as submit, \
                    patch.object(operator.Operator, 'await_task', side_effect=read):
                with self.assertRaisesRegex(TimeoutError, 'No update progress for 600s'):
                    operator.main()
            self.assertEqual(now[0], 2600)
            self.assertTrue(all(call.args == ('Probe',) for call in submit.call_args_list))
            self.assertEqual(json.loads(path.read_text())['phase'], 'indeterminate')

    def test_resume_rollback_keeps_finite_default(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            operator.save(path, {'rollbackDispatch': {}})
            with patch.object(sys, 'argv', ['operator', 'resume', str(path)]), \
                    patch.object(operator.time, 'monotonic', return_value=10), \
                    patch.object(operator.Operator, 'observe_rollback') as observe:
                operator.main()
                observe.assert_called_once_with(1810, once=False)

    def test_repeated_probe_error_reports_remaining_time_without_extending_watch(self):
        now = [0]
        clock = SimpleNamespace(monotonic=lambda: now[0], sleep=lambda delay: now.__setitem__(0, now[0] + delay))
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()) as output:
            path = Path(directory) / 'state.json'
            operator.save(path, {'tasks': [{'action': 'Start'}], 'updateId': 'original'})
            watcher = operator.Operator(path)
            with patch.object(operator, 'time', clock), patch.object(watcher, 'submit', side_effect=OSError('offline')):
                with self.assertRaisesRegex(TimeoutError, 'No update progress for 600s'):
                    watcher.observe(5400)
            reports = [json.loads(line) for line in output.getvalue().splitlines()]
            self.assertEqual([r['idleSecondsRemaining'] for r in reports], list(range(600, 0, -60)))
            self.assertTrue(all(r['updateId'] == 'original' and 'offline' in r['error'] for r in reports))
            self.assertEqual(now[0], 600)


    def test_watch_stops_ten_minutes_after_last_revision_even_with_fresh_replies(self):
        now = [0]
        clock = SimpleNamespace(monotonic=lambda: now[0], sleep=lambda seconds: now.__setitem__(0, now[0]+seconds))
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()), patch.object(operator, 'time', clock):
            path = Path(directory) / 'state.json'
            operator.save(path, {'phase': 'waiting', 'updateId': 'update', 'tasks': [{'action': 'Start'}]})
            instance = operator.Operator(path)
            _, probe = self.journal_probe('awaiting_controller')
            calls = []

            def read(slot, update_id, deadline):
                calls.append((now[0], deadline))
                journal = probe['journalObservation']
                journal['update']['revision'] = 2 if now[0] >= 440 else 1
                journal['info']['lastSequence'] = len(calls)
                instance.state['lastProbe'] = probe
                instance.state['lastProbeAt'] = now[0]

            instance.launcher_probe = read
            with self.assertRaisesRegex(TimeoutError, 'No update progress for 600s'):
                instance.launcher_watch('205', 'update', float('inf'))
            self.assertEqual(now[0], 1040)
            self.assertEqual(calls[-1], (1020, 1040))
            saved = json.loads(path.read_text())
            self.assertEqual(saved['phase'], 'indeterminate')
            self.assertEqual(saved['tasks'], [{'action': 'Start'}])
            self.assertEqual(saved['updateId'], 'update')
            self.assertNotIn('rollbackDispatch', saved)

    def test_commit_marker_is_only_forward_progress_for_the_exact_known_update(self):
        prepared, confirmed_probe = confirmed()
        state = dict(prepared=prepared, updateId='update', phase='waiting')
        root = dict(confirmed_probe['status']['operation']['update'], revision=17)
        def marker(data):
            return operator.PROGRESS_MARKER + json.dumps(data).encode()
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            window.observe({'journalObservation': {'update': dict(root, phase='awaiting_controller', revision=16)}})
            now.return_value = 590
            for invalid in [None, dict(root, updateId='other'), dict(root, request={}),
                            dict(root, revision=16), dict(root, revision='17'), dict(root, phase='replacing')]:
                self.assertFalse(window.observe_commit_line(marker(invalid), state))
            self.assertFalse(window.observe_commit_line(operator.PROGRESS_MARKER + b'{', state))
            self.assertEqual(window.until, 600)
            self.assertTrue(window.observe_commit_line(marker(root), state))
            now.return_value = 700
            self.assertFalse(window.observe_commit_line(marker(root), state))
            confirmed_probe['status']['operation']['update']['revision'] = 17
            self.assertFalse(window.observe(confirmed_probe))
            self.assertEqual(window.until, 1190)
            self.assertEqual(state['phase'], 'waiting')

    def test_commit_progress_survives_split_stdout_and_needs_terminal_receipt(self):
        prepared, probe = confirmed()
        root = probe['status']['operation']['update']
        root['revision'] = 17
        marker = operator.PROGRESS_MARKER + json.dumps(root).encode() + b'\r\n'
        receipt = (operator.MARKER + json.dumps(probe) + '\n').encode()
        for stream, deadline, expected in [('stdout', 100, 'done'), ('stderr', 100, 'idle'), ('stdout', 5, 'overall')]:
            with self.subTest(stream=stream, deadline=deadline), tempfile.TemporaryDirectory() as directory:
                now = [0]
                clock = SimpleNamespace(monotonic=lambda: now[0], sleep=lambda d: now.__setitem__(0, now[0]+d))
                path = Path(directory) / 'state.json'
                task = {'taskId': 'original', 'submission': {'projectId': 'fixture'}}
                entry = {'action': 'Probe', 'taskId': task['taskId'], 'request': {'request': {'request': task['submission']}}}
                operator.save(path, dict(prepared=prepared, updateId='update', phase='waiting', tasks=[entry]))
                watcher = operator.Operator(path)
                def call(request):
                    if request['method'] == 'get_task':
                        return {'task': dict(task, status='succeeded' if now[0] >= 6 else 'running', exitCode=0)}
                    parts = [(stream, marker[:9]), (stream, marker[9:]), ('stdout', receipt)]
                    i = request['afterSequence']
                    if i == 3 or now[0] < [0, 2, 6][i]:
                        return {'chunks': []}
                    return {'chunks': [dict(sequence=i+1, stream=parts[i][0], bytes=list(parts[i][1]))]}
                with patch.object(operator, 'time', clock), patch.object(watcher, 'runner_info'), \
                        patch.object(watcher, 'call', side_effect=call), redirect_stdout(StringIO()) as out:
                    window = operator.ProgressWindow(5)
                    window.observe({'journalObservation': {'update': dict(root, phase='awaiting_controller', revision=16)}})
                    if expected == 'done':
                        self.assertEqual(watcher.await_task(entry, deadline, window=window), probe)
                        progress = json.loads(out.getvalue())
                        self.assertEqual(progress['stage'], 'checking-installation')
                        self.assertEqual(progress['phase'], [None, 'committed', 'waiting'])
                    else:
                        with self.assertRaises(TimeoutError):
                            watcher.await_task(entry, deadline, window=window)
                        self.assertNotIn('terminal', entry)
                    self.assertEqual(window.until, 7 if stream == 'stdout' else 5)
                    self.assertEqual(watcher.state['phase'], 'waiting')

    def test_worker_errors_and_old_revisions_do_not_renew_progress(self):
        with patch.object(operator.time, 'monotonic', return_value=10) as now:
            window = operator.ProgressWindow(600)
            _, probe = self.journal_probe('building')
            root = probe['journalObservation']['update']
            root['revision'] = 4
            self.assertTrue(window.observe(probe))
            now.return_value = 500
            self.assertFalse(window.observe({'status': {'error': 'disconnected'}}))
            root.update(phase='preparing', revision=3)
            self.assertFalse(window.observe(probe))
            self.assertEqual(window.until, 610)
            root.update(phase='validating_candidate', revision=5)
            self.assertTrue(window.observe(probe))
            self.assertEqual(window.until, 1100)

    def test_bootstrap_progress_before_root_requires_original_key_and_forward_phase(self):
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            op = {'key': 'original', 'phase': 'starting_supervisor'}
            status = {'operation': op}
            self.assertFalse(window.observe_bootstrap(status, 'other'))
            self.assertTrue(window.observe_bootstrap(status, 'original'))
            now.return_value = 150
            op['phase'] = 'building_fresh_updater'
            self.assertTrue(window.observe_bootstrap(status, 'original'))
            now.return_value = 500
            for phase in ('starting_supervisor', 'building_fresh_updater', 'historical', 'continuing'):
                op['phase'] = phase
                self.assertFalse(window.observe_bootstrap(status, 'original'))
            self.assertEqual(window.until, 750)

    def test_save_exit_phase_advances_once_without_journal_change(self):
        _, journal = self.journal_probe('candidate_verified')
        root = journal['journalObservation']['update']
        root['revision'] = 10
        operation = {'update': root, 'phase': 'preparing_candidate'}
        probe = {'status': {'operation': operation}}
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            self.assertTrue(window.observe(probe))
            now.return_value = 440
            operation['phase'] = 'preparing_desktop'
            self.assertTrue(window.observe(probe))
            now.return_value = 900
            self.assertFalse(window.observe(journal))
            for phase in ('historical', 'starting_supervisor', 'preparing_desktop', 'indeterminate'):
                operation['phase'] = phase
                self.assertFalse(window.observe(probe))
            self.assertEqual(window.until, 1040)
            operation['phase'] = 'continuing'
            self.assertTrue(window.observe(probe))

    def test_new_coordinator_stage_counts_once_within_a_root_revision(self):
        _, journal = self.journal_probe('building')
        root = journal['journalObservation']['update']
        root['revision'] = 7
        coordinator = {'stage': 'building-candidate'}
        probe = {'status': {'operation': {'update': root, 'coordinator': coordinator}}}
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            self.assertTrue(window.observe(probe))
            now.return_value = 440
            coordinator['stage'] = 'verifying-artifacts'
            self.assertTrue(window.observe(probe))
            now.return_value = 900
            self.assertFalse(window.observe(journal))
            for stage in ('building-candidate', 'verifying-artifacts', None):
                coordinator['stage'] = stage
                self.assertFalse(window.observe(probe))
            self.assertEqual(window.until, 1040)

    def test_activation_progress_bridges_long_root_wait_but_does_not_confirm_installation(self):
        prepared, probe = self.journal_probe('awaiting_controller')
        journal = probe['journalObservation']
        journal['update']['revision'] = 16
        journal['info']['activeUpdateId'] = 'update'
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            self.assertTrue(window.observe(probe))  # old observer
            # TEST-205 on 29 December, seconds from root revision 16.
            for elapsed, stage in ((66.785, 'controller-issued'), (183.614, 'controller-confirmed'),
                                   (254.058, 'lifetime-issued'), (371.263, 'lifetime-confirmed')):
                now.return_value = elapsed
                journal['activationProgress'] = stage
                self.assertEqual(operator.classify(prepared, probe, 'update'), ('waiting', 'update'))
                self.assertEqual(operator.observed_stage({}, probe), stage)
                self.assertTrue(window.observe(probe))
                self.assertEqual(window.until, elapsed + 600)
                self.assertFalse(window.observe(probe))
            now.return_value = 636.739
            self.assertGreater(window.until, now.return_value)
            del journal['activationProgress']
            journal['info']['activeUpdateId'] = None
            journal['update'].update(phase='committed', revision=17)
            self.assertTrue(window.observe(probe))
            self.assertEqual(operator.classify(prepared, probe, 'update'), ('waiting', 'update'))

    def test_activation_progress_skipped_stages_cannot_be_replayed_or_extend_expired_wait(self):
        _, probe = self.journal_probe('awaiting_controller')
        journal = probe['journalObservation']
        journal['update']['revision'] = 16
        journal['info']['activeUpdateId'] = 'update'
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            journal['activationProgress'] = 'lifetime-issued'
            self.assertTrue(window.observe(probe))
            now.return_value = 550
            for stage in ('controller-issued', None, 'controller-confirmed', 'lifetime-issued'):
                journal['activationProgress'] = stage
                self.assertFalse(window.observe(probe))
            now.return_value = 600
            journal['activationProgress'] = 'lifetime-confirmed'
            self.assertFalse(window.observe(probe))
            self.assertEqual(window.until, 600)

    def test_only_known_progress_of_the_same_active_journal_is_accepted(self):
        prepared, probe = self.journal_probe('awaiting_controller')
        journal = probe['journalObservation']
        journal['activationProgress'] = 'controller-confirmed'
        journal['update']['revision'] = 16
        journal['info']['activeUpdateId'] = 'update'
        for obj, field, bad in ((journal, 'activationProgress', 'live'),
                                (journal, 'readOnly', False),
                                (journal['update'], 'phase', 'committed'),
                                (journal['update'], 'revision', True),
                                (journal['update'], 'updateId', 'other'),
                                (journal['info'], 'activeUpdateId', None)):
            with self.subTest(field=field), patch.dict(obj, {field: bad}):
                with self.assertRaises(ValueError):
                    operator.classify(prepared, probe, 'update')

    def test_tray_wait_counts_once_even_if_diagnostic_changes(self):
        _, probe = confirmed()
        with patch.object(operator.time, 'monotonic', return_value=0) as now:
            window = operator.ProgressWindow(600)
            self.assertTrue(window.observe(probe))
            now.return_value = 470
            probe['tray'] = {'pending': 'No receipt yet'}
            self.assertTrue(window.observe(probe))
            now.return_value = 900
            probe['tray'] = {'pending': 'Loading state'}
            self.assertFalse(window.observe(probe))
            self.assertEqual(window.until, 1070)

    def test_launcher_watch_exits_on_coordinator_error_without_waiting(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            operator.save(path, {'phase': 'waiting'})
            instance = operator.Operator(path)
            _, probe = self.journal_probe('awaiting_controller')
            probe['coordinatorObservation'] = {'error': 'capture expired'}
            instance.launcher_probe = lambda *_: instance.state.update(phase='needs-inspection', lastProbe=probe)
            with self.assertRaisesRegex(ValueError, 'capture expired'):
                instance.launcher_watch('205', 'update', time.monotonic()+1)

    def test_preflight_refusal_does_not_wait_for_a_native_update_id(self):
        prepared, probe = confirmed()
        probe['status']['operation'] = None
        reason = 'Task history changed after preparation; no Start issued'
        probe['startResult'] = dict(exitCode=1, issued=False, output='', stderr=reason)
        self.assertEqual(operator.classify(prepared, probe), ('needs-inspection', None))
        self.assertEqual(operator.inspection_reason(probe), reason)

    def test_start_reply_timeout_preserves_the_diagnostic(self):
        probe = {'status': {'operation': None}, 'startResult': {
            'exitCode': 1, 'output': '', 'stderr': 'Installed update reply unconfirmed: timed out',
        }}
        self.assertEqual(operator.inspection_reason(probe), probe['startResult']['stderr'])

    def test_rollback_handoff_requires_exact_recovered_run_and_preserved_history(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            channel = root / 'launcher-control-205'
            (channel / 'requests').mkdir(parents=True)
            operator.save(channel / 'ready.json', dict(schemaVersion=1, slot='205', launcherPid=42,
                                                        sessionId=str(uuid.uuid4())))
            path = root / 'state.json'
            update = str(uuid.uuid4())
            history = dict(through=1, tasks=1, events=2, chunks=3, outputBytes=4, sha256='a'*64)
            context = dict(instanceId='test', journalIncarnation='original')
            prepared = dict(rollbackCheckpoint={'path': 'checkpoint'}, requestSha256='a'*64,
                            before=dict(generation='initial', fencedRequests=dict(context=context)),
                            taskCheckpoint={'sha256': 'b'*64}, history=history)
            state = dict(phase='needs-inspection', updateId=update, launcherDeliveryRoot=str(root),
                         prepared=prepared, stage='K:/fixture/operator', files={}, tasks=[{'action': 'Start'}],
                         parameters=dict(runtimeDirectory=operator.TEST_BUILD_RUNTIME, verifyHistory=True))
            for slot, run, version in [('205', 8, None), ('204', 8, 1), ('205', 0, 1), ('205', 2147483647, 1)]:
                operator.save(path, dict(state, rollbackHandoffVersion=version))
                with self.assertRaisesRegex(ValueError, 'TEST-205'):
                    operator.Operator(path).rollback(slot, run)
            self.assertFalse(list((channel / 'requests').iterdir()))
            operator.Operator(path).rollback('205', 8)
            resumed = operator.Operator(path)
            resumed.rollback('205', 8)
            with self.assertRaisesRegex(ValueError, 'original rollback'):
                resumed.rollback('205', 9)
            request_file, = (channel / 'requests').glob('*.json')
            request = json.loads(request_file.read_text())
            self.assertIn('-RecoveredRun 8', (root / request['sourceDirectory'] / 'run.ps1').read_text())
            op = dict(operationId=request['operationId'], phase='exited', exitCode=0)
            handoff = dict(slot='205', launcherPid=42, recoveredRun=8, nextRun=9, workerPid=43, updateId=update)
            result = dict(kind='installed_rollback_verified', updateId=update, generation='restored',
                          context=context, rollback=dict(kind='standard_rollback_finished', updateId=update,
                                                         workerLeaseReleased=True, workerStarted=False),
                          process=dict(processId=43, birth='123'), history=history, handoff=handoff)
            resumed.state.update(phase='rolled-back', rollbackResponse={'reply': {'operation': op}},
                                 rollbackResult=result)
            report = operator.attempt_report(resumed.state)
            self.assertEqual(report['rollbackHandoff'], handoff)
            self.assertEqual(report['verifiedHistory']['sha256'], history['sha256'])
            prepared['before']['build'] = {'sourceCommit': 'original'}
            resumed.state['prepared'] = prepared
            self.assertEqual(operator.attempt_report(resumed.state)['restoredCommit'], 'original')
            for altered in (dict(context=dict(context, journalIncarnation='other')), dict(generation='initial'),
                            dict(rollback=None), dict(rollback=dict(result['rollback'], workerLeaseReleased=False)),
                            dict(rollback=dict(result['rollback'], workerStarted=True)), dict(process=None)):
                self.assertFalse(operator.confirmed_handoff(resumed.state, dict(result, **altered)))
            for altered in (None, dict(handoff, workerPid=44), dict(handoff, nextRun=10),
                            dict(handoff, launcherPid=51), dict(handoff, updateId=str(uuid.uuid4()))):
                result['handoff'] = altered
                self.assertEqual(operator.attempt_report(resumed.state)['phase'], 'rollback-needs-inspection')
            result.update(handoff=handoff, history=dict(history, outputBytes=3))
            self.assertEqual(operator.attempt_report(resumed.state)['phase'], 'rollback-needs-inspection')

    def test_v6_handoff_requires_same_writer_and_original_expiry(self):
        uid = str(uuid.uuid4())
        params = dict(expiredV6=True, creationRun=24, creationLauncherPid=77,
                      runtimeDirectory=operator.TEST_BUILD_RUNTIME)
        context = dict(instanceId='fixture', journalIncarnation='original')
        history = dict(through=1, tasks=1, events=1, chunks=1, outputBytes=1, sha256='a'*64)
        forms = dict(formsSha256='d'*64)
        prepared = dict(before=dict(generation='old', fencedRequests=dict(context=context)),
                        history=history, creationRun=24, creationDesktop=dict(birth='1', forms=forms))
        state = dict(parameters=params, updateId=uid, prepared=prepared,
                     rollbackDispatch=dict(recoverV6=True, launcherPid=77, recoveredRun=24))
        receiver = dict(processId=55, birth='2')
        folder = operator.PureWindowsPath(operator.TEST_BUILD_RUNTIME).parent / '.winbridge' / 'updater' / 'archives'
        proof = dict(receiver=receiver, deadlineAtMs=100, updatedAtMs=101)
        archive = dict(updateId=uid, path=str(folder / ('test-205-unfinalized-' + uid)), sha256='a'*64, expiredV6=proof)
        writer = dict(command=dict(binding=dict(updateId=uid, physical=dict(process=receiver))),
                      state=dict(phase='confirmed'))
        native = dict(kind='unfinalized_standard_rollback_finished', updateId=uid,
                      workerLeaseReleased=True, workerStarted=False, retainedWriter=writer)
        result = dict(v6Archive=archive, context=context, history=history, rollback=native, generation='restored',
                      process=dict(processId=56, birth='3'), handoff=dict(slot='205', launcherPid=77, recoveredRun=24,
                      nextRun=25, updateId=uid, workerPid=56), desktop=dict(kind='desktop_state_observation',
                      ready=True, loaded=True, processId=57, birth='4', forms=forms))
        self.assertTrue(operator.confirmed_handoff(state, result))
        for bad in (dict(native, retainedWriter=None), dict(native, kind='standard_rollback_finished'),
                    dict(native, retainedWriter=dict(writer, state=dict(phase='issued')))):
            self.assertFalse(operator.confirmed_handoff(state, dict(result, rollback=bad)))
        for bad in (dict(proof, updatedAtMs=99), dict(proof, receiver=dict(receiver, birth='9'))):
            self.assertFalse(operator.confirmed_handoff(state, dict(result, v6Archive=dict(archive, expiredV6=bad))))

    def test_creation_probe_is_bound_to_failure_stage_scope_and_active_update(self):
        prepared, probe = self.journal_probe()
        journal = probe['journalObservation']
        journal['info']['activeUpdateId'] = 'update'
        probe['coordinatorObservation'] = dict(updateId='update', phase='indeterminate', stage='starting-worker')
        state = dict(phase='needs-inspection', updateId='update', prepared=prepared, lastProbe=probe)
        self.assertTrue(operator.creation_failure_candidate(state))
        for field, change in (('stage', 'awaiting-controller'), ('phase', 'running')):
            altered = dict(probe, coordinatorObservation=dict(probe['coordinatorObservation'], **{field: change}))
            self.assertFalse(operator.creation_failure_candidate(dict(state, lastProbe=altered)))
        for root in ('replacing', 'awaiting_controller', 'committed'):
            journal['update']['phase'] = root
            self.assertFalse(operator.creation_failure_candidate(state))
        journal['update']['phase'] = 'verifying_local'
        journal['info']['activeUpdateId'] = None
        self.assertFalse(operator.creation_failure_candidate(state))
        journal['info'].update(activeUpdateId='update', scopeSha256='other')
        with self.assertRaisesRegex(ValueError, 'identity changed'):
            operator.creation_failure_candidate(state)

    def test_partial_preparation_keeps_delivery_uuid_separate_from_launcher_run(self):
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            root = Path(tmp)
            (root / 'scripts').symlink_to(Path(__file__).resolve().parent)
            config = root / 'controller.json'
            operator.save(config, dict(stateDirectory=tmp, instanceId='runner',
                delivery=dict(root=tmp, namespace='WinBridge', peerRoot=r'K:\VMs\shared')))
            channel = root / 'WinBridge' / 'launcher-control-205'
            channel.mkdir(parents=True)
            operator.save(channel / 'ready.json', dict(schemaVersion=1, slot='205', launcherPid=55))
            name = 'winbridge-20261227T000000Z-1234567-12345678.zip'
            args = SimpleNamespace(controller_config=config, project='fixture', archive=channel / name,
                peer_root=None, runtime=operator.TEST_BUILD_RUNTIME, rollback_archive=channel / 'old.zip',
                checkpoint_updater=None, desktop='save_and_exit', verify_history=True, reason='test',
                recover_test_creation_failure=None, recover_test_partial_replacement=22, recover_test_expired_v6=None)
            info = dict(platform='windows', projects=[dict(id='fixture', allowDirectCommands=True)],
                        fencedRequests=dict(context={'runner': True}))
            stub = SimpleNamespace(call=lambda *_: dict(info=info), archive_pin=lambda path:
                dict(archiveName=path.name, archiveSha256='a'*64, manifestSha256=path.name))
            with (patch.object(operator, 'ROOT', root), patch.object(operator, 'load', return_value=stub),
                  patch.object(operator.shutil, 'disk_usage', return_value=SimpleNamespace(free=10 * 1024**3))):
                path = operator.create(args)
            state = json.loads(path.read_text())
            self.assertEqual(state['parameters']['creationRun'], 22)
            self.assertTrue(state['parameters']['partialReplacement'])
            for pin in state['files'].values():
                self.assertIn(path.parent.name, pin['peer'])

    def test_partial_start_dispatches_on_coordinator_failure_but_not_idle_timeout(self):
        prepared, probe = self.journal_probe('replacing')
        probe['journalObservation']['info']['activeUpdateId'] = 'update'
        probe['journalObservation']['update']['revision'] = 14
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            path = Path(tmp) / 'state.json'
            for failure in (TimeoutError, ValueError):
                with (self.subTest(failure=failure), patch.object(operator, 'Operator') as ctor,
                      patch.object(operator, 'require_test_recovery'),
                      patch.object(sys, 'argv', ['update-installed.py', 'start', str(path)])):
                    client = ctor.return_value
                    client.state = dict(prepared=prepared, updateId='update', lastProbe=probe,
                                        parameters=dict(creationRun=23, partialReplacement=True))
                    client.observe.side_effect = failure('interrupted')
                    if failure is TimeoutError:
                        client.state.update(phase='indeterminate', stalledReplacement=['update', 14])
                        with self.assertRaises(TimeoutError):
                            operator.main()
                        client.recover_partial.assert_not_called()
                        client.observe_rollback.assert_not_called()
                    else:
                        probe['coordinatorObservation'] = dict(phase='indeterminate', updateId='update')
                        client.state.update(phase='needs-inspection')
                        with self.assertRaisesRegex(ValueError, 'TEST update failed'):
                            operator.main()
                        client.recover_partial.assert_called_once()
                        client.observe_rollback.assert_called_once()
                    client.start.assert_called_once()
                    client.recover_creation.assert_not_called()

    def test_v6_recovery_requires_explicit_mode_and_original_lifetime_failure(self):
        prepared, probe = self.journal_probe('awaiting_controller')
        probe['journalObservation']['info']['activeUpdateId'] = 'update'
        diagnostic = dict(phase='indeterminate', stage='entering-resident-lifetime', updateId='update')
        probe['coordinatorObservation'] = diagnostic
        state = dict(parameters=dict(expiredV6=True), updateId='update', phase='needs-inspection',
                     prepared=prepared, lastProbe=probe)
        self.assertTrue(operator.expired_v6_candidate(state))
        self.assertFalse(operator.partial_candidate(state))
        self.assertFalse(operator.creation_failure_candidate(state))
        self.assertFalse(operator.expired_v6_candidate(dict(state, phase='indeterminate')))
        self.assertFalse(operator.expired_v6_candidate(dict(state, parameters={})))
        for change in (dict(phase='issued'), dict(stage='finalizing'), dict(updateId='other')):
            probe['coordinatorObservation'] = dict(diagnostic, **change)
            self.assertFalse(operator.expired_v6_candidate(state))
        probe['coordinatorObservation'] = diagnostic
        probe['journalObservation']['info']['activeUpdateId'] = None
        self.assertFalse(operator.expired_v6_candidate(state))

    def test_v6_coordinator_failure_only_auto_dispatches_from_start(self):
        prepared, probe = self.journal_probe('awaiting_controller')
        probe['journalObservation']['info']['activeUpdateId'] = 'update'
        probe['coordinatorObservation'] = dict(phase='indeterminate', updateId='update',
                                               stage='entering-resident-lifetime')
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            path = Path(tmp) / 'state.json'
            for command, exception in [('start', TimeoutError), ('resume', ValueError), ('start', ValueError)]:
                with (patch.object(operator, 'Operator') as ctor, patch.object(operator, 'require_test_recovery'),
                      patch.object(sys, 'argv', ['update-installed.py', command, str(path)])):
                    client = ctor.return_value
                    client.state = dict(prepared=prepared, phase='needs-inspection', lastProbe=probe,
                                        updateId='update', parameters=dict(expiredV6=True, creationRun=24))
                    client.observe.side_effect = exception('observation stopped')
                    if command == 'start' and exception is ValueError:
                        with self.assertRaisesRegex(ValueError, 'TEST update failed'):
                            operator.main()
                        client.recover_v6.assert_called_once()
                        client.observe_rollback.assert_called_once()
                    else:
                        with self.assertRaisesRegex(exception, 'observation stopped'):
                            operator.main()
                        client.recover_v6.assert_not_called()
                        client.observe_rollback.assert_not_called()
                    self.assertEqual(client.start.call_count, int(command == 'start'))

    def test_v6_archives_verified_previous_set_without_opening_displaced_images(self):
        archive = operator.load('archive_previous', 'archive-test-creation.py')
        uid = str(uuid.uuid4())
        with tempfile.TemporaryDirectory() as tmp, closing(sqlite3.connect(':memory:')) as db:
            runtime = Path(tmp) / 'runtime'
            previous = Path('update') / uid / 'previous-runtime'
            (runtime / previous).mkdir(parents=True)
            records = []
            for role, name in archive.FILES.items():
                old, new = runtime / previous / name, runtime / name
                old.write_bytes(b'{"old":true}')
                new.write_bytes(b'{"new":true}')
                records.append(dict(spec=dict(file=role, updateId=uid, old=dict(sha256=archive.ret['sha'](old)),
                                              prepared=dict(sha256=archive.ret['sha'](new)))))
            db.execute('CREATE TABLE runtime_replacement_records(id,record)')
            db.execute('INSERT INTO runtime_replacement_records VALUES(?,?)',
                       (uid, json.dumps(dict(batch=dict(files=records)))))
            for attempt in ('valid', 'changed'):
                saved = Path(tmp) / attempt
                saved.mkdir()
                for name in archive.FILES.values():
                    (saved / name).write_bytes((runtime / name).read_bytes())
                if attempt == 'changed':
                    (runtime / previous / archive.FILES['worker']).write_bytes(b'changed')
                    with self.assertRaisesRegex(ValueError, 'predecessor'):
                        archive.archive_v6_files(db, runtime, saved, uid)
                else:
                    archive.archive_v6_files(db, runtime, saved, uid)
                    for name in archive.FILES.values():
                        self.assertEqual((saved / previous / name).read_bytes(), b'{"old":true}')

    def test_v6_archive_checks_deadline_receiver_and_absence_of_finalization(self):
        archive = operator.load('archive_v6', 'archive-test-creation.py')
        receiver = dict(processId=11, birth='123')
        owner = dict(processId=12, birth='234')
        view = dict(worker=receiver, workerCurrentlyGone=True, currentAuthority={'epoch': 8},
                    noFinalizationDecision=True)
        intent = dict(updateId='u', inspection=view, successor=receiver, supervisorProcess=owner,
                      jobName='job', launchId='launch', journal={'ownerEpoch': 9},
                      jobState='empty', successorState='missing')
        binding = dict(updateId='u', launchId='launch', keeper=owner, jobName='job', updaterEpoch=9,
                       compatibility=dict(identity=dict(process=receiver)), authority={'epoch': 8})
        command = dict(binding=binding, commandId='v6', issuedAtMs=10, deadlineAtMs=100)
        record = dict(command=command, updatedAtMs=100, state=dict(phase='indeterminate'))
        with closing(sqlite3.connect(':memory:')) as db:
            db.executescript('CREATE TABLE updates(id,active,record); CREATE TABLE activation_lifetime_records(id,record);'
                             'CREATE TABLE activation_finalization_intents(id);')
            db.execute('INSERT INTO updates VALUES(?,1,?)',
                       ('u', json.dumps(dict(phase='awaiting_controller', request={}))))
            db.execute('INSERT INTO activation_lifetime_records VALUES(?,?)', ('u', json.dumps(record)))
            self.assertEqual(archive.expired_lifetime(db, {}, intent)['receiver'], receiver)
            for change in (dict(jobState='occupied'), dict(successor=dict(receiver,birth='555')),
                           dict(supervisorProcess=receiver), dict(inspection=dict(view, workerCurrentlyGone=False))):
                with self.assertRaises(ValueError):
                    archive.expired_lifetime(db, {}, dict(intent, **change))
            for change in (dict(updatedAtMs=99), dict(state={'phase':'issued'}), dict(state={'phase':'confirmed'})):
                db.execute('UPDATE activation_lifetime_records SET record=?', (json.dumps(dict(record, **change)),))
                with self.assertRaises(ValueError):
                    archive.expired_lifetime(db, {}, intent)
            db.execute('UPDATE activation_lifetime_records SET record=?', (json.dumps(record),))
            db.execute('INSERT INTO activation_finalization_intents VALUES(?)', ('u',))
            with self.assertRaisesRegex(ValueError, 'without finalization'):
                archive.expired_lifetime(db, {}, intent)

    def test_partial_native_exit_evidence_without_coordinator(self):
        prepared, probe = self.journal_probe('replacing')
        journal = probe['journalObservation']
        journal['info'].update(activeUpdateId='update', lastSequence=20)
        journal['update']['revision'] = 14
        probe['partialInspectionError'] = 'File in use'
        self.assertEqual(operator.classify(prepared, probe, 'update'), ('waiting', 'update'))
        del probe['partialInspectionError']
        view = dict(kind='partial_replacement_inspection', schemaVersion=1, readOnly=True,
                    grantsAuthority=False, updateId='update', key='original-key',
                    journal=journal['info'], rootRevision=14, rootPhase='replacing',
                    originalWorker=prepared['originalWorker'])
        probe['partialInspection'] = view
        self.assertEqual(operator.classify(prepared, probe, 'update'), ('needs-inspection', 'update'))
        self.assertIn('Supervisor exited', operator.inspection_reason(probe))
        state = dict(phase='needs-inspection', parameters=dict(partialReplacement=True),
                     prepared=prepared, lastProbe=probe, updateId='update')
        self.assertTrue(operator.partial_candidate(state))
        self.assertFalse(operator.partial_candidate(dict(state, parameters={})))
        for key, value in dict(kind='unknown', readOnly=False, grantsAuthority=True,
                               updateId='other', key='other', rootRevision=13, rootPhase='committed',
                               journal=dict(journal['info'], lastSequence=19), originalWorker={}).items():
            with self.subTest(field=key), self.assertRaisesRegex(ValueError, 'Partial inspection'):
                operator.classify(prepared, dict(probe, partialInspection=dict(view, **{key: value})), 'update')

    def test_partial_inspection_requires_original_active_revision_and_explicit_mode(self):
        prepared, probe = self.journal_probe('replacing')
        journal = probe['journalObservation']
        journal['info']['activeUpdateId'] = 'update'
        journal['update']['revision'] = 14
        state = dict(phase='indeterminate', parameters=dict(partialReplacement=True),
                     prepared=prepared, lastProbe=probe, updateId='update')
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'state.json'
            operator.save(path, state)
            client = operator.Operator(path)
            for seconds, expired, expected in [(599, True, False), (600, False, False),
                                                (600, True, True), (600, False, False)]:
                window = operator.ProgressWindow(seconds)
                window.observe(probe)
                if expired:
                    window.until = 0
                with self.assertRaises(TimeoutError):
                    client.observation_timeout(window)
                self.assertEqual(operator.partial_candidate(client.state), expected)
                self.assertNotIn('rollbackDispatch', client.state)
        state.update(stalledReplacement=['update', 13])
        self.assertFalse(operator.partial_candidate(state))
        probe['coordinatorObservation'] = dict(phase='indeterminate', updateId='update')
        state.update(phase='needs-inspection')
        self.assertTrue(operator.partial_candidate(state))
        self.assertFalse(operator.partial_candidate(dict(state, parameters={})))
        self.assertFalse(operator.creation_failure_candidate(state))
        journal['info']['activeUpdateId'] = None
        self.assertFalse(operator.partial_candidate(state))
        journal['info']['activeUpdateId'] = 'update'
        journal['update']['request']['idempotencyKey'] = 'changed'
        with self.assertRaises(ValueError):
            operator.partial_candidate(state)

    def test_partial_archive_checks_mixed_locations_and_rejects_activation(self):
        archive = operator.load('archive_partial', 'archive-test-creation.py')
        uid = str(uuid.uuid4())
        with tempfile.TemporaryDirectory() as tmp, closing(sqlite3.connect(':memory:')) as db:
            runtime = Path(tmp) / 'runtime'
            run = runtime / 'update' / uid
            destination = Path(tmp) / 'saved'
            destination.mkdir()
            (run / 'prepared-runtime').mkdir(parents=True)
            (run / 'displaced-runtime').mkdir()
            intent = dict(updateId=uid, rootRevision=14, replacementRevision=7, replacementAttemptId='attempt', files=[])
            records = []
            for role, name in archive.FILES.items():
                live = {'worker': 'candidate', 'fixture': 'missing'}.get(role, 'original')
                old = (runtime if live == 'original' else run / 'displaced-runtime') / name
                new = (runtime if live == 'candidate' else run / 'prepared-runtime') / name
                old.write_bytes(b'{"old":true}')
                new.write_bytes(b'{"new":true}')
                if live != 'missing':
                    (destination / name).write_bytes((runtime / name).read_bytes())
                spec = dict(file=role, updateId=uid, old=dict(sha256=archive.ret['sha'](old)),
                            prepared=dict(sha256=archive.ret['sha'](new)))
                state = dict(phase={'candidate':'installed', 'missing':'retired', 'original':'prepared'}[live])
                records.append(dict(spec=spec, state=state))
                intent['files'].append(dict(file=role, state=state, live=live, originalRetained=live!='original',
                                            candidatePrepared=live!='candidate'))
            db.executescript('CREATE TABLE updates(id,active,record); CREATE TABLE activation_intents(id);'
                             'CREATE TABLE runtime_replacement_records(id,record);')
            db.execute('INSERT INTO updates VALUES(?,1,?)', (uid,json.dumps(dict(phase='replacing', request={}, revision=14))))
            replacement = dict(revision=7, intent=dict(attemptId='attempt'), batch=dict(files=records))
            db.execute('INSERT INTO runtime_replacement_records VALUES(?,?)', (uid,json.dumps(replacement)))
            archive.archive_partial(db, runtime, destination, {}, intent)
            self.assertEqual(len([p for p in destination.rglob('*') if p.is_file()]), 10)
            with self.assertRaisesRegex(ValueError, 'Replacement changed'):
                archive.archive_partial(db, runtime, destination, {}, dict(intent, replacementRevision=8))
            (runtime / archive.FILES['worker']).write_bytes(b'changed')
            with self.assertRaisesRegex(ValueError, 'image differs'):
                archive.archive_partial(db, runtime, destination, {}, intent)
            db.execute('INSERT INTO activation_intents VALUES(?)', (uid,))
            with self.assertRaisesRegex(ValueError, 'without activation'):
                archive.archive_partial(db, runtime, destination, {}, intent)

    def test_creation_snapshot_preserves_live_wal_and_rejects_replay_or_receiver(self):
        archive = operator.load('archive_test_creation', 'archive-test-creation.py')
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            runtime = archive.RUNTIME = base / 'runtime-test-205'
            updater = base / '.winbridge' / 'updater'
            stage = updater / 'staging' / 'operator'
            checkpoint = stage / 'rollback-checkpoint'
            for path in (checkpoint, updater / 'archives', updater / 'test-launcher-205',
                         runtime / 'state', runtime / 'update-state'):
                path.mkdir(parents=True)
            uid = str(uuid.uuid4())
            request = dict(idempotencyKey='test-key')
            inspection = dict(key='test-key', originalWorker={'processId': 33}, updateId=uid,
                              successorState='not_created', supervisorProcess={'processId': 44})
            operator.save(stage / 'creation-inspection.json', inspection)
            # A tracked successor is not the initial launcher child.
            operator.save(updater / 'test-launcher-205' / 'run.json', dict(id=7, pid=22, phase='started'))
            operator.save(checkpoint / 'snapshot.json', dict(test=True))
            (checkpoint / 'source.zip').write_bytes(b'fixture')
            with closing(sqlite3.connect(checkpoint / 'updates.sqlite')) as db:
                db.execute('CREATE TABLE saved (n INTEGER)')
            sha = archive.ret['sha']
            pin = dict(receiptSha256=sha(checkpoint / 'snapshot.json'), archiveSha256=sha(checkpoint / 'source.zip'),
                       databaseSha256=sha(checkpoint / 'updates.sqlite'))
            tasks = runtime / 'state' / 'journal.sqlite'
            with closing(sqlite3.connect(tasks)) as db, closing(sqlite3.connect(runtime / 'update-state' / 'updates.sqlite')) as updates:
                db.executescript('''PRAGMA journal_mode=WAL;
                  CREATE TABLE tasks (id,project,key,payload,record,revision);
                  CREATE TABLE output (task,sequence,stream,offset,bytes);''')
                db.execute('INSERT INTO tasks VALUES(?,?,?,?,?,?)',
                           ('t','fixture','k','',json.dumps(dict(taskId='t', events=[], status='succeeded')),1))
                db.execute('INSERT INTO output VALUES(?,?,?,?,?)', ('t',1,'stdout',0,b'original'))
                db.commit()
                updates.executescript('''PRAGMA journal_mode=WAL;
                  CREATE TABLE updates (id,active,record);
                  CREATE TABLE activation_records (id,record);''')
                root = dict(request=request, phase='verifying_local')
                activation = dict(state=dict(phase='creation_failed'), intent=dict(context=dict(supervisor=inspection['supervisorProcess'])))
                updates.execute('INSERT INTO updates VALUES(?,1,?)', (uid,json.dumps(root)))
                updates.execute('INSERT INTO activation_records VALUES(?,?)', (uid,json.dumps(activation)))
                updates.commit()
                original = archive.observe(tasks)
                operator.save(stage / 'prepared.json', dict(request=dict(request=request), history=original,
                              originalWorker=inspection['originalWorker'], creationRun=7, creationRunPid=22, rollbackCheckpoint=pin))
                result = archive.snapshot(runtime, stage, uid)
                saved = Path(result['path'])
                self.assertEqual(sha(saved / 'snapshot.json'), result['sha256'])
                self.assertEqual(archive.observe(saved / 'worker.sqlite'), original)
                with self.assertRaises(FileExistsError):
                    archive.snapshot(runtime, stage, uid)
                other = str(uuid.uuid4())
                operator.save(stage / 'creation-inspection.json', dict(inspection, updateId=other))
                updates.execute('UPDATE updates SET id=?', (other,))
                updates.execute('UPDATE activation_records SET id=?,record=?',
                                (other,json.dumps(dict(activation, created={'processId': 55}))))
                updates.commit()
                with self.assertRaisesRegex(ValueError, 'Snapshot differs'):
                    archive.snapshot(runtime, stage, other)
                self.assertEqual(archive.observe(tasks), original)

    def test_partial_recovery_never_dispatches_twice_or_to_another_launcher(self):
        self.check_test_dispatch(partial=True)

    def test_creation_recovery_never_dispatches_twice_or_to_another_launcher(self):
        self.check_test_dispatch(partial=False)

    def test_v6_recovery_never_dispatches_twice_or_to_another_launcher(self):
        self.check_test_dispatch(partial=False, v6=True)

    def check_test_dispatch(self, partial, v6=False):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            channel = root / 'launcher-control-205'
            (channel / 'requests').mkdir(parents=True)
            (channel / 'responses').mkdir()
            ready = dict(schemaVersion=1, slot='205', launcherPid=9, sessionId=str(uuid.uuid4()))
            operator.save(channel / 'ready.json', ready)
            prepared, probe = self.journal_probe('awaiting_controller' if v6 else 'replacing' if partial else 'verifying_local')
            uid = str(uuid.uuid4())
            probe['coordinatorObservation'] = dict(updateId=uid, phase='indeterminate',
                                                   stage='entering-resident-lifetime' if v6 else 'starting-worker')
            probe['journalObservation']['update']['updateId'] = uid
            probe['journalObservation']['info']['activeUpdateId'] = uid
            prepared.update(taskCheckpoint={'path': 'test'}, rollbackCheckpoint={'path': 'checkpoint'},
                            history=dict(through=1, tasks=1, events=2, chunks=3, outputBytes=4, sha256='a'*64),
                            requestSha256='b'*64, creationRun=7, creationDesktop={'birth': '123'})
            path = root / 'state.json'
            operator.save(path, dict(phase='needs-inspection', prepared=prepared, lastProbe=probe, updateId=uid,
                          launcherDeliveryRoot=str(root), tasks=[dict(action='Start')], rollbackHandoffVersion=1,
                          stage='K:/fixture/operator', files={}, parameters=dict(expiredV6=v6, partialReplacement=partial, creationRun=7, creationLauncherPid=42,
                          runtimeDirectory=operator.TEST_BUILD_RUNTIME, verifyHistory=True)))
            recover = (operator.Operator.recover_v6 if v6 else
                       operator.Operator.recover_partial if partial else operator.Operator.recover_creation)
            with self.assertRaisesRegex(ValueError, 'launcher or Desktop'):
                recover(operator.Operator(path))
            self.assertFalse(list((channel / 'requests').iterdir()))
            operator.save(channel / 'ready.json', dict(ready, launcherPid=42))
            if partial:
                with self.assertRaises(ValueError):
                    operator.Operator(path).recover_creation()
            recover(operator.Operator(path))
            request_file, = (channel / 'requests').glob('*.json')
            request = json.loads(request_file.read_text())
            switch = '-RecoverV6' if v6 else '-RecoverPartial' if partial else '-RecoverCreation'
            self.assertIn('-RecoveredRun 7 ' + switch, (root / request['sourceDirectory'] / 'run.ps1').read_text())
            resumed = operator.Operator(path)
            with self.assertRaises(ValueError):
                recover(resumed)
            response = dict(request, reply=dict(operation=dict(operationId=request['operationId'], phase='running')))
            with redirect_stdout(StringIO()):
                for stage in ('inspecting', 'archiving', 'inspecting', 'archiving'):
                    response['output'] = {'stdout.log': 'WINBRIDGE_RECOVERY_STAGE=' + stage}
                    operator.save(channel / 'responses' / request_file.name, response)
                    resumed.observe_rollback(time.monotonic() + 1, once=True)
            self.assertEqual(operator.Operator(path).state['rollbackStage'], 'archiving')
            resumed.state['rollbackStage'] = 'verified'
            with redirect_stdout(StringIO()):
                resumed.observe_rollback(time.monotonic() + 1, once=True)
            self.assertEqual(resumed.state['rollbackStage'], 'verified')
            self.assertEqual(list((channel / 'requests').glob('*.json')), [request_file])

    def test_creation_report_needs_the_original_archive_and_new_desktop_with_matching_forms(self):
        uid = str(uuid.uuid4())
        forms = dict(formsSha256='a'*64)
        state = dict(updateId=uid, rollbackDispatch=dict(launcherPid=42, recoveredRun=7, recoverCreation=True),
                     parameters=dict(creationLauncherPid=42, creationRun=7, runtimeDirectory=operator.TEST_BUILD_RUNTIME),
                     prepared=dict(creationRun=7, creationDesktop=dict(birth='111', forms=forms)))
        folder = operator.PureWindowsPath(operator.TEST_BUILD_RUNTIME).parent / '.winbridge' / 'updater' / 'archives'
        archive = dict(path=str(folder / ('test-205-creation-failed-' + uid)), updateId=uid, sha256='c'*64)
        desktop = dict(kind='desktop_state_observation', ready=True, loaded=True, processId=6, birth='222', forms=forms)
        evidence = dict(creationArchive=archive, desktop=desktop)
        self.assertTrue(operator.confirmed_test_release(state, evidence))
        for change in (dict(creationArchive=None), dict(creationArchive=dict(archive, path='elsewhere')),
                       dict(creationArchive=dict(archive, updateId='other')), dict(desktop=None),
                       dict(desktop=dict(desktop, ready=False)), dict(desktop=dict(desktop, birth='111')),
                       dict(desktop=dict(desktop, forms=dict(formsSha256='b'*64)))):
            self.assertFalse(operator.confirmed_test_release(state, dict(evidence, **change)))

        state['parameters']['partialReplacement'] = True
        state['rollbackDispatch'] = dict(launcherPid=42, recoveredRun=7, recoverPartial=True)
        self.assertFalse(operator.confirmed_test_release(state, evidence))
        archive['path'] = str(folder / ('test-205-partial-' + uid))
        self.assertTrue(operator.confirmed_test_release(state, dict(partialArchive=archive, desktop=desktop)))
        state['rollbackDispatch']['recoverCreation'] = True
        self.assertFalse(operator.confirmed_test_release(state, dict(partialArchive=archive, desktop=desktop)))

    def test_creation_resume_reports_failed_update_even_after_verified_rollback(self):
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()):
            path = Path(directory) / 'state.json'
            dispatch = dict(recoverCreation=True)
            with patch.object(sys, 'argv', ['operator', 'resume', str(path)]), \
                    patch.object(operator.Operator, 'observe_rollback') as observe:
                operator.save(path, dict(phase='rollback-pending', rollbackDispatch=dispatch))
                with self.assertRaisesRegex(ValueError, 'TEST update failed'):
                    operator.main()
                observe.assert_called_once_with(float('inf'), once=False)
                operator.save(path, dict(phase='rolled-back', rollbackDispatch=dispatch, rollbackStage='verified'))
                with self.assertRaisesRegex(ValueError, 'Missing original rollback evidence'):
                    operator.main()
                self.assertIsNone(operator.attempt_report(json.loads(path.read_text()))['rollbackStage'])
                with patch.object(operator, 'attempt_report', return_value=dict(phase='rolled-back')):
                    with self.assertRaisesRegex(ValueError, 'TEST update failed'):
                        operator.main()
                observe.assert_called_once()

    def test_rollback_resumes_original_launcher_operation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            channel = root / 'launcher-control-203'
            (channel / 'requests').mkdir(parents=True)
            (channel / 'responses').mkdir()
            operator.save(channel / 'ready.json', {'schemaVersion': 1, 'slot': '203',
                          'launcherPid': 42, 'sessionId': str(uuid.uuid4())})
            state = root / 'state.json'
            update_id = str(uuid.uuid4())
            operator.save(state, {'phase': 'needs-inspection', 'updateId': update_id,
                          'launcherDeliveryRoot': str(root), 'tasks': [{'action': 'Start'}],
                          'prepared': {'rollbackCheckpoint': {'path': 'checkpoint'}, 'requestSha256': 'a' * 64},
                          'stage': 'K:/fixture/operator', 'files': {}})
            operator.Operator(state).rollback('203')
            resumed = operator.Operator(state)
            resumed.rollback('203')
            request_file, = (channel / 'requests').glob('*.json')
            request = json.loads(request_file.read_text())
            receipt = {key: request[key] for key in ('requestId', 'operationId', 'sessionId')}
            receipt['reply'] = {'operation': {'phase': 'exited', 'exitCode': 0, 'operationId': request['operationId']}}
            receipt['output'] = {'stdout.log': operator.MARKER + json.dumps({
                'kind': 'installed_rollback_verified', 'updateId': str(uuid.uuid4())})}
            operator.save(channel / 'responses' / request_file.name, receipt)
            with self.assertRaisesRegex(ValueError, 'did not confirm the original rollback'):
                resumed.observe_rollback(time.monotonic() + 1)
            self.assertEqual(json.loads(state.read_text())['phase'], 'rollback-needs-inspection')
            receipt['output']['stdout.log'] = operator.MARKER + json.dumps({
                'kind': 'installed_rollback_verified', 'updateId': update_id})
            operator.save(channel / 'responses' / request_file.name, receipt)
            with redirect_stdout(StringIO()):
                resumed.observe_rollback(time.monotonic() + 1)
            self.assertEqual(json.loads(state.read_text())['phase'], 'rolled-back')
            self.assertEqual(list((channel / 'requests').glob('*.json')), [request_file])

    def test_rollback_after_launcher_reconnect_can_only_inspect(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            channel = root / 'launcher-control-203'
            (channel / 'requests').mkdir(parents=True)
            (channel / 'responses').mkdir()
            session_id = str(uuid.uuid4())
            operator.save(channel / 'ready.json', {'schemaVersion': 1, 'slot': '203',
                          'launcherPid': 42, 'sessionId': session_id})
            state = root / 'state.json'
            original = {'requestId': str(uuid.uuid4()), 'operationId': str(uuid.uuid4()),
                        'sessionId': str(uuid.uuid4())}
            operator.save(state, {'phase': 'rollback-pending', 'rollbackDispatch': {
                'channel': str(channel), 'request': original}})
            old_response = dict(original, error='Previous launcher client disconnected')
            operator.save(channel / 'responses' / (original['requestId'] + '.json'), old_response)
            with redirect_stdout(StringIO()):
                operator.Operator(state).observe_rollback(time.monotonic() + 1, once=True)
            request_file, = (channel / 'requests').glob('*.json')
            query = json.loads(request_file.read_text())
            self.assertEqual(query['kind'], 'inspect-package')
            self.assertEqual(query['sessionId'], session_id)
            self.assertEqual(query['operationId'], original['operationId'])
            self.assertEqual(json.loads(state.read_text())['rollbackDispatch']['request'], original)
            request_file.unlink()
            with redirect_stdout(StringIO()):
                operator.Operator(state).observe_rollback(time.monotonic() + 1, once=True)
            self.assertEqual(json.loads(request_file.read_text()), query)

    def journal_probe(self, phase='verifying_local'):
        prepared, complete = confirmed()
        prepared['request']['request']['expected']['scopeSha256'] = 'scope'
        root = copy.deepcopy(complete['status']['operation']['update'])
        root['phase'] = phase
        root['reason'] = 'Native activation observation'
        return prepared, {'status': {'error': 'management IPC unavailable', 'operation': None},
                          'journalObservation': {'kind': 'update_journal', 'readOnly': True,
                                                'info': {'installationId': 'installation', 'scopeSha256': 'scope'},
                                                'update': root}}

    def test_launcher_probe_timeout_and_reconnect_only_inspect_the_first_package(self):
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()):
            root = Path(directory)
            channel = root / 'launcher-control-205'
            (channel / 'requests').mkdir(parents=True)
            (channel / 'responses').mkdir()
            ready = {'schemaVersion': 1, 'slot': '205', 'launcherPid': 7, 'sessionId': str(uuid.uuid4())}
            operator.save(channel / 'ready.json', ready)
            prepared, probe = self.journal_probe('awaiting_controller')
            update = str(uuid.uuid4())
            prepared['observerUpdaterSha256'] = 'b' * 64
            probe['journalObservation']['update']['updateId'] = update
            probe['coordinatorObservation'] = {'updateId': update, 'phase': 'indeterminate',
                                               'stage': 'finalizing-update', 'error': 'capture expired'}
            path = root / 'state.json'
            operator.save(path, {'phase': 'observing', 'tasks': [{'action': 'Start'}],
                                 'launcherDeliveryRoot': str(root), 'prepared': prepared,
                                 'files': {'session-runtime.ps1': {'sha256': 'c' * 64}},
                                 'parameters': {'runtimeDirectory': 'K:/bridge/runtime'},
                                 'stage': 'K:/bridge/operator'})
            with self.assertRaises(TimeoutError):
                operator.Operator(path).launcher_probe('205', update, time.monotonic())
            first, = (channel / 'requests').glob('*.json')
            original = json.loads(first.read_text())
            self.assertEqual(original['kind'], 'run-package')
            self.assertIn(update, (root / original['sourceDirectory'] / 'run.ps1').read_text())
            with self.assertRaisesRegex(ValueError, 'same slot'):
                operator.Operator(path).launcher_probe('205', str(uuid.uuid4()), time.monotonic())
            ready['sessionId'] = str(uuid.uuid4())
            operator.save(channel / 'ready.json', ready)
            with self.assertRaises(TimeoutError):
                operator.Operator(path).launcher_probe('205', update, time.monotonic() + .5)
            query, = [f for f in (channel / 'requests').glob('*.json') if f != first]
            request = json.loads(query.read_text())
            self.assertEqual(request['kind'], 'inspect-package')
            self.assertEqual(request['operationId'], original['operationId'])
            (channel / 'responses' / query.name).write_text('{"reply":')
            with self.assertRaises(TimeoutError):
                operator.Operator(path).launcher_probe('205', update, time.monotonic() + .05)
            self.assertEqual(set((channel / 'requests').glob('*.json')), {first, query})
            receipt = {k: request[k] for k in ('requestId', 'sessionId', 'operationId')}
            op = {'phase': 'exited', 'exitCode': 0, 'operationId': request['operationId'],
                  'manifestSha256': 'a' * 64}
            receipt.update(reply={'operation': op}, output={'stdout.log': operator.MARKER + json.dumps(probe)})
            operator.save(channel / 'responses' / query.name, receipt)
            with self.assertRaisesRegex(ValueError, 'manifest changed'):
                operator.Operator(path).launcher_probe('205', update, time.monotonic() + 1)
            op['manifestSha256'] = original['manifestSha256']
            operator.save(channel / 'responses' / query.name, receipt)
            operator.Operator(path).launcher_probe('205', update, time.monotonic() + 1)
            result = operator.cached_status(path)
            self.assertEqual(result['phase'], 'needs-inspection')
            self.assertEqual(result['coordinatorError'], 'capture expired')
            self.assertEqual(result['updateId'], update)
            self.assertEqual(len(list((channel / 'requests').glob('*.json'))), 2)

    def test_journal_only_observation_cannot_confirm_commit(self):
        for phase in ('verifying_local', 'committed'):
            prepared, probe = self.journal_probe(phase)
            self.assertEqual(operator.classify(prepared, probe, 'update'), ('waiting', 'update'))
            self.assertEqual(operator.observed_root(probe)['phase'], phase)

    def test_journal_fallback_binds_request_root_and_installation(self):
        for fault in ('request', 'root', 'installation', 'scope', 'readonly', 'kind', 'unknown-id', 'active-other'):
            prepared, probe = self.journal_probe()
            journal = probe['journalObservation']
            if fault == 'request': journal['update']['request']['idempotencyKey'] = 'foreign'
            if fault == 'root': journal['update']['updateId'] = 'foreign'
            if fault == 'installation': journal['info']['installationId'] = 'foreign'
            if fault == 'scope': journal['info']['scopeSha256'] = 'foreign'
            if fault == 'readonly': journal['readOnly'] = False
            if fault == 'kind': journal['kind'] = 'different'
            if fault == 'active-other': journal['info']['activeUpdateId'] = 'foreign'
            with self.subTest(fault=fault), self.assertRaisesRegex(ValueError, 'identity changed'):
                operator.classify(prepared, probe, None if fault == 'unknown-id' else 'update')

    def test_latched_coordinator_failure_is_visible_before_root_terminal_phase(self):
        prepared, probe = self.journal_probe()
        probe['coordinatorObservation'] = {'updateId': 'update', 'phase': 'indeterminate',
                                           'stage': 'starting-local-service', 'error': 'Supervisor IPC timeout'}
        self.assertEqual(operator.classify(prepared, probe, 'update'), ('needs-inspection', 'update'))
        self.assertEqual(operator.inspection_reason(probe), 'Supervisor IPC timeout')
        probe['journalObservation']['update']['phase'] = 'committed'
        self.assertEqual(operator.classify(prepared, probe, 'update'), ('waiting', 'update'))
        probe['coordinatorObservation']['updateId'] = 'foreign'
        with self.assertRaisesRegex(ValueError, 'another update'):
            operator.classify(prepared, probe, 'update')

    def test_journal_failure_surfaces_native_reason(self):
        prepared, probe = self.journal_probe('manual_intervention')
        self.assertEqual(operator.classify(prepared, probe, 'update'), ('needs-inspection', 'update'))
        self.assertEqual(operator.inspection_reason(probe), 'Native activation observation')

    def test_cached_status_uses_new_journal_phase_during_ipc_gap(self):
        _, probe = self.journal_probe()
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)/'state.json'
            operator.save(path, {'phase': 'waiting', 'lastProbe': probe, 'updateId': 'update', 'lastProbeAt': time.time()})
            report = operator.cached_status(path)
            self.assertEqual(report['rootPhase'], 'verifying_local')
            self.assertEqual(report['observationSource'], 'journal')
            self.assertEqual(report['managementError'], 'management IPC unavailable')

    def test_cached_activation_stage_and_revision_come_from_the_same_probe(self):
        _, probe = self.journal_probe('awaiting_controller')
        journal = probe['journalObservation']
        journal['update']['revision'] = 16
        journal['info']['activeUpdateId'] = 'update'
        journal['activationProgress'] = 'lifetime-confirmed'
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)/'state.json'
            state = {'phase': 'waiting', 'updateId': 'update'}
            operator.save(path, state)
            self.assertIsNone(operator.cached_status(path)['revision'])
            operator.save(path, dict(state, lastProbe=probe))
            report = operator.cached_status(path)
            self.assertEqual((report['revision'], report['stage']), (16, 'lifetime-confirmed'))
            self.assertEqual(report['phase'], 'waiting')

    def test_old_staged_helpers_do_not_receive_new_probe_argument(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)/'state.json'
            operator.save(path, {'stage': r'K:\stage', 'files': {}, 'updateId': '982614f0-f963-494c-b879-db69ac355022'})
            instance = operator.Operator(path)
            self.assertNotIn('-ExpectedUpdateId', instance.task_script('Probe'))
            instance.state['journalProbeVersion'] = 1
            self.assertIn('-ExpectedUpdateId', instance.task_script('Probe'))
            self.assertNotIn('-ExpectedUpdateId', instance.task_script('Start'))

    def test_commit_requires_worker_projection_connection_and_keeper(self):
        prepared, probe = confirmed()
        self.assertEqual(operator.classify(prepared, probe), ('succeeded', 'update'))
        for section in ('projection', 'runtime', 'supervisor'):
            incomplete = copy.deepcopy(probe)
            incomplete[section] = None
            self.assertEqual(operator.classify(prepared, incomplete), ('waiting', 'update'))
        probe['info']['controllerConnection']['state'] = 'disconnected'
        self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))
        probe['info']['generation'] = 'old'
        self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))

    def test_history_retains_events_binary_output_and_only_the_original_tasks(self):
        history = operator.load('installed_history', 'observe-installed-history.py')
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'journal.sqlite'
            with closing(sqlite3.connect(path)) as db:
                db.executescript("""
                    PRAGMA journal_mode=WAL;
                    CREATE TABLE tasks(id TEXT PRIMARY KEY, project TEXT, key TEXT, payload TEXT,
                                       record TEXT, revision INTEGER);
                    CREATE TABLE output(task TEXT, sequence INTEGER, stream TEXT, offset INTEGER, bytes BLOB);
                """)
                def add(task, status):
                    record = json.dumps(dict(taskId=task, events=['private-event'], status=status))
                    db.execute("INSERT INTO tasks VALUES (?, 'fixture','key','private-data',?,3)", (task, record))

                add('before', 'succeeded')
                db.execute("INSERT INTO output VALUES ('before',1,'stderr',0,X'00FF')")
                db.commit()
                baseline = history.observe(path)
                self.assertNotIn('private', json.dumps(baseline))
                self.assertEqual([baseline[k] for k in ('tasks','events','chunks','outputBytes')], [1,1,1,2])
                snapshot = path.parent / 'task-checkpoint'
                args = [sys.executable, '-I', '-B', history.__file__, str(path), '--snapshot', str(snapshot)]
                receipt = json.loads(subprocess.check_output(args))
                self.assertEqual(receipt['history'], baseline)
                saved = snapshot / 'worker.sqlite'
                self.assertEqual(operator.hashlib.sha256(saved.read_bytes()).hexdigest(), receipt['sha256'])
                self.assertEqual(history.observe(saved), baseline)
                with self.assertRaises(FileExistsError):
                    history.checkpoint(path, snapshot)
                saved.rename(snapshot / 'closed.sqlite')
                add('after', 'running')
                db.commit()
                with self.assertRaisesRegex(ValueError, 'quiescent'):
                    history.observe(path)
                with self.assertRaisesRegex(ValueError, 'quiescent'):
                    history.checkpoint(path, path.parent / 'busy')
                self.assertEqual(history.observe(snapshot / 'closed.sqlite'), baseline)
                self.assertEqual(history.observe(path, baseline['through']), baseline)
                for query in ("UPDATE output SET bytes=X'00FE'", "UPDATE output SET stream='stdout'",
                              "DELETE FROM output", "UPDATE tasks SET record=json_set(record,'$.events',json('[]'))",
                              "UPDATE tasks SET record=replace(record,'private-event','changed-event')",
                              "DELETE FROM tasks WHERE id='before'"):
                    db.execute(query)
                    db.commit()
                    self.assertNotEqual(history.observe(path, baseline['through']), baseline)
                    db.execute("DELETE FROM output")
                    db.execute("DELETE FROM tasks")
                    add('before', 'succeeded')
                    db.execute("INSERT INTO output VALUES ('before',1,'stderr',0,X'00FF')")
                    db.commit()
                    self.assertEqual(history.observe(path, baseline['through']), baseline)
            path.rename(path.with_suffix('.closed'))

    def test_requested_history_is_required_before_start(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'state.json'
            operator.save(path, {'prepared': {}, 'tasks': [], 'parameters': {'verifyHistory': True}})
            instance = operator.Operator(path)
            with self.assertRaisesRegex(ValueError, 'Missing original history'):
                instance.start()
            self.assertEqual(instance.state['tasks'], [])

    def test_probe_decision_and_report_leave_missing_history_evidence_unchanged(self):
        prepared, probe = confirmed()
        prepared['history'] = dict(through=6, tasks=5, events=13, chunks=19, outputBytes=2048, sha256='a'*64)
        state = dict(prepared=prepared, lastProbe=probe, updateId='update', phase='succeeded')
        original = copy.deepcopy(state)
        decision = operator.decide_probe(prepared, probe, 'update')
        self.assertEqual(decision.verdict, 'needs-inspection')
        self.assertEqual(decision.update_id, 'update')
        self.assertIn('tasks, events or output', decision.history_error)
        report = operator.attempt_report(state)
        self.assertEqual(report['phase'], 'needs-inspection')
        self.assertEqual(report['error'], decision.history_error)
        self.assertEqual(report, operator.attempt_report(state))
        self.assertEqual(state, original)
        probe['history'] = prepared['history'].copy()
        corrected = operator.decide_probe(prepared, probe, 'update')
        self.assertEqual(corrected.verdict, 'succeeded')
        self.assertIsNone(corrected.history_error)
        self.assertIsNone(operator.attempt_report(state)['error'])

    def test_live_observation_checkpoints_history_reason_without_another_start(self):
        prepared, probe = confirmed()
        prepared['history'] = dict(through=6, tasks=5, events=13, chunks=19, outputBytes=2048, sha256='a'*64)
        with tempfile.TemporaryDirectory() as folder, redirect_stdout(StringIO()):
            path = Path(folder) / 'state.json'
            operator.save(path, dict(phase='observing', prepared=prepared, updateId='update',
                                     tasks=[dict(action='Start', taskId='original')]))
            instance = operator.Operator(path)
            with patch.object(instance, 'submit', return_value={'taskId': 'probe'}) as submit, \
                    patch.object(instance, 'await_task', return_value=probe):
                with self.assertRaisesRegex(ValueError, 'tasks, events or output'):
                    instance.observe(time.monotonic() + 30, once=True)
                submit.assert_called_once_with('Probe')
            saved = json.loads(path.read_text())
            self.assertEqual(saved['phase'], 'needs-inspection')
            self.assertEqual(saved['lastProbe']['historyError'], operator.attempt_report(saved)['error'])
            self.assertEqual(saved['tasks'], [dict(action='Start', taskId='original')])

    def test_history_mismatch_prevents_confirmation_even_with_connected_worker(self):
        prepared, probe = confirmed()
        receipt = dict(through=6, tasks=5, events=13, chunks=19, outputBytes=2048, sha256='a'*64)
        prepared['history'] = receipt
        for observed in (None, {}, dict(receipt, sha256='b'*64), dict(receipt, tasks=4)):
            current = dict(probe, history=observed)
            self.assertEqual(operator.classify(prepared, current), ('needs-inspection', 'update'))
            self.assertIn('tasks, events or output', operator.inspection_reason(current))
        probe['history'] = receipt.copy()
        self.assertEqual(operator.classify(prepared, probe), ('succeeded', 'update'))

    def test_save_exit_with_tray_waits_for_original_loaded_desktop(self):
        prepared, probe = confirmed()
        prepared['expectTray'] = True
        self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))
        tray = dict(kind='desktop_state_observation', trayUpdateId='update', loaded=True,
                    ready=True, processId=987, birth='999', session='session')
        for key in tray:
            probe['tray'] = {k: v for k, v in tray.items() if k != key}
            self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))
        probe['tray'] = dict(tray, trayUpdateId='previous')
        self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))
        probe['tray'] = {'error': 'Desktop exited'}
        self.assertEqual(operator.classify(prepared, probe), ('needs-inspection', 'update'))
        self.assertEqual(operator.inspection_reason(probe), 'Desktop exited')
        probe['tray'] = tray
        self.assertEqual(operator.classify(prepared, probe), ('succeeded', 'update'))

    def test_other_journal_or_root_cannot_confirm(self):
        prepared, probe = confirmed()
        with self.assertRaisesRegex(ValueError, 'identity changed'):
            operator.classify(prepared, probe, 'other-update')
        probe['info']['fencedRequests']['context'] = {'instanceId': 'test', 'journalIncarnation': 'recreated'}
        with self.assertRaisesRegex(ValueError, 'context'):
            operator.classify(prepared, probe)

    def test_refusal_is_not_endless_wait_for_nonexistent_root(self):
        prepared, probe = confirmed()
        probe['status']['operation'] = None
        probe['startResult'] = {'exitCode': 1}
        self.assertEqual(operator.classify(prepared, probe), ('needs-inspection', None))
        probe['startResult'] = None
        self.assertEqual(operator.classify(prepared, probe), ('waiting', None))

    def test_native_start_refusal_reason_is_visible(self):
        _, probe = confirmed()
        probe['status']['operation'] = None
        probe['startResult'] = {'exitCode': 1, 'output': json.dumps({'error': 'Cold worker belongs to an unverified external Job'})}
        self.assertIn('external Job', operator.inspection_reason(probe))

    def test_original_keeper_binding_required(self):
        prepared, probe = confirmed()
        probe['supervisor']['record']['spec']['worker']['process'] = {'processId': 123, 'birth': 'reused'}
        self.assertEqual(operator.classify(prepared, probe), ('waiting', 'update'))

    def test_first_checkpoint_after_ack_already_has_task_id(self):
        context = {'instanceId': 'original'}
        task = {'requestId': 'ours'}
        for submission, ident in [(task, 'accepted'), ({'requestId': 'other'}, 'foreign'), (task, '')]:
            with self.subTest(ident=ident), tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'state.json'
                operator.save(path, dict(prepared={}, tasks=[], phase='starting'))
                instance = operator.Operator(path)
                reply = dict(outcome='responded', context=context, response=dict(
                    kind='task', task=dict(taskId=ident, submission=submission)))
                instance.common = SimpleNamespace(submit_fenced=lambda *args: reply)
                save = instance.checkpoint

                def interrupt_after_save():
                    save()
                    if 'acceptance' in instance.state['tasks'][0]:
                        raise InterruptedError('restart')

                if ident == 'accepted':
                    instance.checkpoint = interrupt_after_save
                    with self.assertRaises(InterruptedError):
                        instance.issue('Start', task, '/test', context)
                else:
                    with self.assertRaisesRegex(RuntimeError, 'receipt mismatch'):
                        instance.issue('Start', task, '/test', context)
                recovered = operator.Operator(path)
                entry, = recovered.state['tasks']
                self.assertEqual(entry['acceptance'], reply)
                self.assertEqual(entry['taskId'], ident if ident == 'accepted' else None)
                with self.assertRaisesRegex(ValueError, 'already issued'):
                    recovered.start()

    def test_lost_start_ack_persists_intent_and_blocks_replay_after_restart(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            state = {'prepared': {}, 'runnerContext': {'instanceId': 'original'}, 'project': 'fixture',
                     'endpoint': '/test', 'tasks': [], 'phase': 'prepared'}
            operator.save(path, state)
            instance = operator.Operator(path)
            instance.runner_info = lambda: {}
            instance.task_script = lambda action: 'Start is not replayable'

            def lose_ack(native, endpoint, envelope):
                saved = json.loads(path.read_text())
                self.assertEqual(saved['tasks'][0]['action'], 'Start')
                self.assertEqual(saved['tasks'][0]['request'], envelope)
                self.assertEqual(envelope['request']['request']['timeoutMs'], 360000)
                raise OSError('connection lost after send')

            instance.common = SimpleNamespace(submit_fenced=lose_ack)
            with self.assertRaises(OSError):
                instance.start()
            recovered = operator.Operator(path)
            with self.assertRaisesRegex(ValueError, 'already issued'):
                recovered.start()
            self.assertEqual(len(recovered.state['tasks']), 1)

    def test_slow_committed_probe_observes_one_task_with_original_idle_window(self):
        prepared, probe = confirmed()
        with tempfile.TemporaryDirectory() as directory, redirect_stdout(StringIO()):
            path = Path(directory) / 'state.json'
            operator.save(path, dict(prepared=prepared, runnerContext={}, project='fixture',
                endpoint='/test', tasks=[dict(action='Start')], phase='waiting'))
            instance = operator.Operator(path)
            instance.runner_info = lambda: {}
            instance.task_script = lambda action: action
            issued = []

            def issue(action, task, endpoint, context):
                issued.append((action, task['timeoutMs']))
                return dict(taskId='one')

            def wait(entry, deadline, window):
                self.assertEqual(entry['taskId'], 'one')
                self.assertEqual(deadline, 900)
                self.assertEqual(window.until, 610)
                return probe

            instance.issue = issue
            instance.await_task = wait
            with patch.object(operator.time, 'monotonic', return_value=10):
                instance.observe(900)
            self.assertEqual(issued, [('Probe', 360000)])
            self.assertEqual(instance.state['phase'], 'succeeded')

    def test_unconfirmed_reply_preserves_native_reason_and_blocks_start_replay(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            context = {'instanceId': 'original'}
            operator.save(path, {'prepared': {}, 'runnerContext': context, 'project': 'fixture',
                                 'endpoint': '/test', 'tasks': [], 'phase': 'prepared'})
            instance = operator.Operator(path)
            instance.runner_info = lambda: {}
            instance.task_script = lambda action: 'Start'
            instance.common = SimpleNamespace(submit_fenced=lambda *args: {
                'outcome': 'unconfirmed', 'context': context,
                'response': {'kind': 'error', 'message': 'journal mutations are frozen'}})
            with self.assertRaisesRegex(RuntimeError, 'mutations are frozen'):
                instance.start()
            with self.assertRaisesRegex(ValueError, 'already issued'):
                operator.Operator(path).start()

    def test_windows_paths_reject_ambiguous_or_traversing_paths(self):
        for value in ('K:runtime', r'K:\root\..\runtime', r'\\server\share\runtime', '/runtime',
                      r'K:\root\runtime:stream', r'K:\root\NUL.txt', 'K:\\root\\trailing.'):
            with self.subTest(value=value), self.assertRaises(ValueError):
                operator.windows_path(value)

    def test_readonly_resume_cannot_initiate_missing_preparation(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            operator.save(path, {'tasks': []})
            recovered = operator.Operator(path)
            with self.assertRaisesRegex(ValueError, 'cannot initiate'):
                recovered.prepare(time.monotonic() + 10)
            self.assertEqual(json.loads(path.read_text())['tasks'], [])

    def test_status_works_while_another_observer_holds_lock(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'state.json'
            state = {'phase': 'waiting', 'tasks': [{'action': 'Start'}], 'lastProbeAt': time.time()}
            operator.save(path, state)
            with path.with_suffix('.lock').open('a') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                result = subprocess.run([sys.executable, str(Path(operator.__file__)), 'status', str(path)],
                                        capture_output=True, text=True, timeout=5)
            self.assertEqual(result.returncode, 0, result.stderr)
            report = json.loads(result.stdout)
            self.assertTrue(report['cached'])
            self.assertEqual(report['phase'], 'waiting')
            self.assertIsNotNone(report['ageSeconds'])
            self.assertEqual(json.loads(path.read_text()), state)


if __name__ == '__main__':
    unittest.main()
