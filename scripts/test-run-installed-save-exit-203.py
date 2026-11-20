import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    'dispatch', Path(__file__).with_name('run-installed-save-exit-203.py'))
dispatch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dispatch)
runner = dispatch.load('run-update-service-main-native.py')
observer = dispatch.load('observe-updater-run-native.py')

FIXTURE_ID = '00000000-0000-4000-8000-000000000003'
GENERATION = '00000000-0000-4000-8000-000000000001'
INCARNATION = '00000000-0000-4000-8000-000000000002'


class DispatchTests(unittest.TestCase):
    def setUp(self):
        self.sent = []
        self.ready = True
        self.lose_ack = False

    def call(self, endpoint, request):
        if request['method'] == 'info':
            if endpoint == 'test' and not self.ready:
                raise RuntimeError('Windows worker is offline')
            instance, port = (dispatch.TEST_INSTANCE, 1144) if endpoint == 'test' else ('local-development', 1143)
            return {'info': dict(instanceId=instance, generation=GENERATION, activeTaskCount=0,
                                 fencedRequests=dict(context=dict(instanceId=instance, journalIncarnation=INCARNATION)),
                                 controllerConnection=dict(state='connected', url=f'ws://192.168.44.203:{port}'),
                                 build=dict(sourceCommit=dispatch.WORKER_COMMIT, sourceDirty=False,
                                            sourceManifestSha256=dispatch.WORKER_MANIFEST))}
        if request['method'] == 'get_task':
            return {'task': dict(taskId=FIXTURE_ID, status='succeeded', exitCode=0, outputBytes=2,
                                 outputTruncated=False, outputRemovedAtMs=None, submission=dict(
                                     projectId='fixture', command=dict(kind='recipe', recipeId='fixture-success', arguments=[])))}
        self.assertEqual(request, {'method': 'read_output', 'taskId': FIXTURE_ID, 'afterSequence': 0})
        return {'chunks': [dict(sequence=1, stream='stdout', bytes=[65]), dict(sequence=2, stream='stderr', bytes=[66])]}

    def send(self, native, endpoint, request):
        self.assertEqual(endpoint, 'working')
        self.assertEqual(json.loads((self.record / 'request.json').read_bytes()), request)
        self.assertTrue((self.record / 'baseline-fixture.json').is_file())
        self.sent.append(copy.deepcopy(request))
        if self.lose_ack:
            raise OSError('Simulated loss of the original reply')
        return dict(requestContractVersion=2, context=request['context'], outcome='responded',
                    response=dict(kind='task', task=dict(taskId=FIXTURE_ID, status='queued', exitCode=None,
                                                        submission=request['request']['request'])))

    def start(self):
        transport = SimpleNamespace(write_new=runner.write_new, submit_fenced=self.send)
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.dispatch(SimpleNamespace(call=self.call), transport, observer, 'working', 'test',
                              '__BASELINE_GENERATION__ __BASELINE_INCARNATION__', FIXTURE_ID, self.record)

    def test_saves_fixture_and_binds_original_target_before_sending(self):
        with tempfile.TemporaryDirectory() as directory:
            self.record = Path(directory) / 'run'
            self.start()
            meta, submission, _, _ = observer.load_acceptance(self.record / 'acceptance.json')
            self.assertEqual(meta['taskId'], FIXTURE_ID)
            self.assertEqual(submission['command']['arguments'][-1], f'{GENERATION} {INCARNATION}')
            self.assertEqual(self.sent[0]['context']['instanceId'], 'local-development')

    def test_offline_worker_does_not_send_or_record_a_submission(self):
        with tempfile.TemporaryDirectory() as directory:
            self.record = Path(directory) / 'run'
            self.ready = False
            with self.assertRaisesRegex(RuntimeError, 'offline'):
                self.start()
            self.assertFalse(self.record.exists())
            self.assertEqual(self.sent, [])

    def test_lost_reply_keeps_request_and_disallows_a_second_send(self):
        with tempfile.TemporaryDirectory() as directory:
            self.record = Path(directory) / 'run'
            self.lose_ack = True
            with self.assertRaisesRegex(OSError, 'original reply'):
                self.start()
            self.assertTrue((self.record / 'request.json').exists())
            self.assertFalse((self.record / 'acceptance.json').exists())
            with self.assertRaisesRegex(ValueError, 'Saved attempt already exists'):
                self.start()
            self.assertEqual(len(self.sent), 1)

    def test_low_shared_capacity_stops_before_the_runner_loads_rpc(self):
        with patch.object(dispatch.shutil, 'disk_usage', return_value=SimpleNamespace(free=4 * 1024**3)), \
                patch.object(dispatch, 'check_package'), patch.object(dispatch, 'load') as load, \
                patch('sys.argv', ['runner', '--submit', '--fixture-task-id', FIXTURE_ID]):
            with self.assertRaisesRegex(ValueError, 'at least 6 GiB before dispatch'):
                dispatch.main()
        load.assert_not_called()


if __name__ == '__main__':
    unittest.main()
