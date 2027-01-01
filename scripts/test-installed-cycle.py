"""Lifecycle checks for a completed or restored TEST-205 attempt."""
from contextlib import redirect_stdout
import importlib.util
from io import StringIO
from pathlib import Path
import tempfile
import time
import unittest
from unittest.mock import Mock, patch

spec = importlib.util.spec_from_file_location('installed', Path(__file__).with_name('update-installed.py'))
installed = importlib.util.module_from_spec(spec)
spec.loader.exec_module(installed)
cycle = installed.cycle


class CycleTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name) / 'state.json'
        self.context = dict(instanceId='test', journalIncarnation='journal')
        self.original = dict(creationRun=27, creationDesktop=dict(forms=dict(formsSha256='forms')),
                             before=dict(fencedRequests=dict(context=self.context)))
        self.state = dict(updateId='id', cycleEndpoint='test.sock', prepared=self.original, tasks=[], runnerContext={'instanceId':'runner'},
                          parameters=dict(runtimeDirectory=installed.TEST_BUILD_RUNTIME),
                          lastProbe=dict(info=dict(generation='new'), tray=dict(forms=dict(formsSha256='forms'))))
        installed.save(self.path, self.state)
        self.op = installed.Operator(self.path)
        self.report = dict(phase='succeeded', verifiedHistory={'tasks': 827}, observedCommit='new-code',
                           trayFormsSha256='forms', updateId='id')
        self.info = dict(generation='new', fencedRequests=dict(context=self.context),
                         controllerConnection=dict(state='connected'), build=dict(sourceCommit='new-code'),
                         maintenanceAvailable=True, projects=[dict(id='fixture', recipes=[
                             dict(id='fixture-success', command=dict(arguments=['success'],
                                  executable=installed.TEST_BUILD_RUNTIME + r'\winbridge-fixture.exe'))])])
        self.op.native.call = Mock(return_value={'info':self.info})
        self.op.submit = Mock(side_effect=self.issue)
        self.receipts = dict(TrackSuccessor=dict(kind='tracked', updateId='id', generation='new', run=27),
                             Fixture=dict(kind='fixture-success'),
                             RotateArchives=dict(kind='updater_archive_retention', schemaVersion=1,
                                                applied=True, completed=True, kept=[], removed=[]))
        self.streams = dict(stdout='stdout: success Привет ✓\n'.encode(), stderr=b'stderr: diagnostic\n')
        self.size = sum(map(len, self.streams.values()))
        self.receipts['Fixture'] = cycle.fixture_receipt(dict(outputBytes=self.size), self.streams)
        self.op.await_task = Mock(side_effect=lambda e, d: self.receipts[e['action']])

    def issue(self, action):
        task = dict(taskId=action+'-task', status='succeeded', exitCode=0, outputBytes=self.size, submission={})
        entry = dict(action=action, taskId=task['taskId'], terminal=task, request=dict(request=dict(request={})))
        self.op.state['tasks'].append(entry)
        return entry

    def finish(self):
        with redirect_stdout(StringIO()):
            cycle.finish(self.op, self.report, time.monotonic() + 60)

    def test_full_cycle_and_second_finish(self):
        self.finish()
        self.finish()
        self.assertEqual([e['action'] for e in self.op.state['tasks']], ['TrackSuccessor', 'Fixture', 'RotateArchives'])
        self.assertTrue(installed.Operator(self.path).state['cycle']['completed'])

    def test_cached_proof_requires_matching_task_and_generation(self):
        self.finish()
        state = self.op.state
        self.assertTrue(cycle.summary(state, 'succeeded')['completed'])
        for target, bad in [(state['cycle'], dict(generation='stale')),
                            (state['lastProbe']['tray']['forms'], dict(formsSha256='changed')),
                            (state['tasks'][1]['terminal'], dict(taskId='other')),
                            (state['tasks'][2]['terminal'], dict(status='failed')),
                            (state['cycle']['checks']['Fixture']['result'], dict(stderr=''))]:
            with patch.dict(target, bad):
                self.assertFalse(cycle.summary(state, 'succeeded')['completed'])
                with self.assertRaises(ValueError):
                    self.finish()
        del state['cycle']['checks']['RotateArchives']
        self.assertFalse(cycle.summary(state, 'succeeded')['completed'])
        self.assertEqual(self.op.submit.call_count, 3)

    def test_working_cycle_never_tracks_test_successor(self):
        state = self.op.state
        state['parameters'].update(workingCycle=True, runtimeDirectory=installed.WORKING_RUNTIME)
        state['prepared']['workingDesktop'] = state['prepared'].pop('creationDesktop')
        state['prepared'].pop('creationRun')
        self.info['projects'][0]['recipes'][0]['command']['executable'] = (
            installed.WORKING_RUNTIME + r'\winbridge-fixture.exe')
        self.finish()
        self.assertTrue(cycle.summary(state, 'succeeded')['completed'])
        self.assertEqual([e['action'] for e in state['tasks']], ['Fixture', 'RotateArchives'])
        with self.assertRaises(ValueError):
            cycle.actions_for(state, 'rolled-back')
        state['parameters']['creationRun'] = 27
        with self.assertRaises(ValueError):
            cycle.actions_for(state, 'succeeded')

    def test_test_fixture_cannot_verify_working_cycle(self):
        state = self.op.state
        state['parameters'].update(workingCycle=True, runtimeDirectory=installed.WORKING_RUNTIME)
        state['prepared']['workingDesktop'] = state['prepared'].pop('creationDesktop')
        with self.assertRaisesRegex(ValueError, 'fixture-success'):
            self.finish()
        self.op.submit.assert_not_called()

    def test_rollback_skips_tracking(self):
        self.report.update(phase='rolled-back', rollbackStage='verified', restoredCommit='new-code',
                           rollbackDesktop=self.original['creationDesktop'])
        self.op.state['rollbackResult'] = dict(generation='new', desktop=self.original['creationDesktop'])
        self.finish()
        self.assertEqual([e['action'] for e in self.op.state['tasks']], ['Fixture', 'RotateArchives'])

    def test_no_dispatch_on_missing_proof(self):
        for key, value in [('phase','needs-inspection'), ('verifiedHistory',None)]:
            with self.subTest(key=key), patch.dict(self.report, {key:value}), self.assertRaises(ValueError):
                self.finish()
        self.op.state['lastProbe']['tray']['forms']['formsSha256'] = 'changed'
        with self.assertRaisesRegex(ValueError, 'forms differ'):
            self.finish()
        self.op.submit.assert_not_called()

    def test_target_changed(self):
        for key, value in [('generation','other'), ('fencedRequests',dict(context={})),
                           ('maintenanceAvailable',False), ('projects',[]), ('build',dict(sourceCommit='other'))]:
            with self.subTest(key=key), patch.dict(self.info, {key:value}), self.assertRaises(ValueError):
                self.finish()
        self.op.submit.assert_not_called()

    def test_tracking_mismatch_stops_before_fixture(self):
        self.receipts['TrackSuccessor']['updateId'] = 'other'
        with self.assertRaises(ValueError):
            self.finish()
        self.op.submit.assert_called_once_with('TrackSuccessor')

    def failed_rotation(self):
        self.finish()
        state = self.op.state
        state['cycle']['checks'].pop('RotateArchives')
        state['cycle'].update(completed=False, stage='RotateArchives')
        entry = state['tasks'][-1]
        entry['request']['context'] = state['runnerContext']
        entry['terminal'].update(status='failed', exitCode=1, cancelRequested=False)
        entry['terminal']['submission']['command'] = dict(arguments=['pinned'])
        entry['request']['request']['request'] = entry['terminal']['submission'].copy()
        self.op.task_script = Mock(return_value='pinned')
        self.op.runner_info = Mock()
        self.op.call = Mock(return_value=dict(task=entry['terminal'].copy()))
        self.op.submit.reset_mock()
        return entry

    def retry(self, task_id):
        with redirect_stdout(StringIO()):
            cycle.finish(self.op, self.report, time.monotonic()+60, retry_rotation=task_id)

    def test_explicit_rotation_retry_preserves_failure_and_never_repeats_other_actions(self):
        old = self.failed_rotation()
        def submit(action, retry_of):
            entry = self.issue(action)
            entry.update(taskId='new', retryOf=retry_of)
            entry['terminal']['taskId'] = 'new'
            return entry
        self.op.submit.side_effect = submit
        self.retry(old['taskId'])
        self.finish()
        self.op.submit.assert_called_once_with('RotateArchives', retry_of=old['taskId'])
        self.assertTrue(cycle.summary(self.op.state, 'succeeded')['completed'])
        old['terminal']['status'] = 'succeeded'
        self.assertFalse(cycle.summary(self.op.state, 'succeeded')['completed'])

    def test_reject_stale_unknown_or_different_rotation(self):
        old = self.failed_rotation()
        with self.assertRaises(ValueError):
            self.retry('earlier')
        for change in [dict(status='running'), dict(status='succeeded'), dict(cancelRequested=True),
                       dict(taskId='other'), dict(exitCode=None), dict(submission={})]:
            self.op.call.return_value = dict(task=dict(old['terminal'], **change))
            with self.assertRaises(ValueError):
                self.retry(old['taskId'])
        self.op.call.return_value = dict(task=old['terminal'])
        self.op.state['tasks'].append(dict(action='RotateArchives', taskId=None, retryOf=old['taskId']))
        with self.assertRaises(ValueError):
            self.retry(old['taskId'])
        self.op.submit.assert_not_called()

    def test_retry_link_is_durable_before_lost_ack(self):
        old = self.failed_rotation()
        self.op.common.submit_fenced = Mock(side_effect=OSError('lost response'))
        with self.assertRaises(OSError):
            self.op.issue('RotateArchives', {}, 'runner.sock', {}, retry_of=old['taskId'])
        latest = installed.Operator(self.path).state['tasks'][-1]
        self.assertEqual(latest['retryOf'], old['taskId'])
        self.assertIsNone(latest['taskId'])
        with self.assertRaises(ValueError):
            self.retry(old['taskId'])
        self.op.submit.assert_not_called()

    def test_observe_original_rotation_after_missing_reply(self):
        self.receipts['RotateArchives']['completed'] = False
        with self.assertRaises(ValueError):
            self.finish()
        self.assertFalse(self.op.state['cycle']['completed'])
        self.receipts['RotateArchives']['completed'] = True
        self.finish()
        self.assertEqual(self.op.submit.call_count, 3)
        self.assertEqual(self.op.await_task.call_count, 4)

    def test_new_cycle_requires_matching_rotation_without_reissuing(self):
        self.op.state['files'] = {'maintain-update-attempts.ps1': {}}
        with self.assertRaisesRegex(ValueError, 'attempt rotation'):
            self.finish()
        proof = dict(kind='update_attempt_retention', runtime='runtime-test-205',
                     applied=True, completed=True, removed=['old'], candidates={'old': 50})
        self.receipts['RotateArchives']['attempts'] = proof
        self.finish()
        self.assertEqual(self.op.submit.call_count, 3)
        self.assertTrue(cycle.summary(self.op.state, 'succeeded')['completed'])
        proof['runtime'] = 'runtime'
        self.assertFalse(cycle.summary(self.op.state, 'succeeded')['completed'])

    def test_no_replay_after_unknown_acceptance(self):
        self.op.state['tasks'].append(dict(action='TrackSuccessor', taskId=None))
        del self.op.await_task
        with self.assertRaisesRegex(RuntimeError, 'acceptance unknown'):
            self.finish()
        self.op.submit.assert_not_called()

    def test_fixture_streams_and_fenced_acceptance(self):
        self.op.common.submit_fenced = Mock(side_effect=OSError('lost response'))
        with self.assertRaises(OSError):
            installed.Operator.submit(self.op, 'Fixture')
        saved = installed.Operator(self.path).state['tasks'][0]
        self.assertIsNone(saved['taskId'])
        self.assertEqual(saved['request']['context'], self.context)
        self.assertEqual(self.op.common.submit_fenced.call_args.args[1], 'test.sock')
        streams = dict(stdout='stdout: success Привет ✓\n'.encode(), stderr=b'stderr: diagnostic\n')
        task = dict(outputBytes=sum(map(len, streams.values())))
        self.assertEqual(cycle.fixture_receipt(task, streams)['bytes'], task['outputBytes'])
        for changed in (dict(outputTruncated=True), dict(outputBytes=0), dict(outputRemovedAtMs=55)):
            with self.assertRaises(ValueError):
                cycle.fixture_receipt(dict(task, **changed), streams)
        with self.assertRaises(ValueError):
            cycle.fixture_receipt(task, dict(stdout=streams['stderr'], stderr=streams['stdout']))


if __name__ == '__main__':
    unittest.main()
