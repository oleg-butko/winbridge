"""Observation never turns history or a different task into permission to replay."""
import contextlib
import copy
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('observer',
                                             Path(__file__).with_name('observe-updater-run-native.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)


def fixture():
    context = dict(instanceId='test', journalIncarnation='original')
    submission = dict(idempotencyKey='original-key', timeoutMs=10, command=dict(executable='fixture.exe'))
    before = dict(generation='original-generation', fencedRequests=dict(context=context))
    task = dict(taskId='00000000-0000-4000-8000-000000000001', submission=submission,
                status='running', exitCode=None, processId=123, outputBytes=1)
    return dict(taskId=task['taskId']), submission, before, task


class ObserverTests(unittest.TestCase):
    def test_modified_saved_request_is_rejected_before_any_rpc(self):
        meta, submission, before, _ = fixture()
        request = dict(requestContractVersion=2, context=before['fencedRequests']['context'],
                       request=dict(method='submit', request=submission))
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw = json.dumps(request).encode()
            meta['requestSha256'] = hashlib.sha256(raw).hexdigest()
            (root/'request.json').write_bytes(raw)
            (root/'info-before.json').write_text(json.dumps(before))
            (root/'run-info.json').write_text(json.dumps(meta))
            observer.load_context(root/'run-info.json')
            (root/'request.json').write_bytes(raw + b' ')
            with self.assertRaisesRegex(ValueError, 'Saved request changed'):
                observer.load_context(root/'run-info.json')

    def test_saved_acceptance_without_run_metadata_is_a_read_only_origin(self):
        meta, submission, before, task = fixture()
        context = before['fencedRequests']['context']
        request = dict(requestContractVersion=2, context=context,
                       request=dict(method='submit', request=submission))
        reply = dict(requestContractVersion=2, outcome='responded', context=context,
                     response=dict(kind='task', task=task))
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            receipt = root/'acceptance.json'
            (root/'request.json').write_text(json.dumps(request))
            receipt.write_text(json.dumps(reply))
            accepted, sent, original, _ = observer.load_acceptance(receipt)
            self.assertEqual(accepted['taskId'], meta['taskId'])
            task.update(status='succeeded', exitCode=0)

            def call(endpoint, message):
                if message['method'] == 'info':
                    return dict(info=before)
                if message['method'] == 'get_task':
                    self.assertEqual(message['taskId'], meta['taskId'])
                    return dict(task=task)
                self.assertEqual(message['method'], 'read_output')
                return dict(chunks=[])

            result = observer.observe(call, 'unused', accepted, sent, original, root)
            self.assertTrue(result['originalContextMatches'])
            self.assertIsNone(result['originalWorkerGeneration'])
            self.assertIsNone(result['originalWorkerGenerationMatches'])
            self.assertFalse(result['liveAuthorityGranted'])
            self.assertIsNone(result['validationPassed'])

    def test_unconfirmed_or_unrelated_acceptance_is_rejected(self):
        _, submission, before, task = fixture()
        context = before['fencedRequests']['context']
        request = dict(requestContractVersion=2, context=context,
                       request=dict(method='submit', request=submission))
        reply = dict(requestContractVersion=2, outcome='responded', context=context,
                     response=dict(kind='task', task=task))
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            receipt = root/'acceptance.json'
            (root/'request.json').write_text(json.dumps(request))
            for fault in ('outcome', 'version', 'context', 'response', 'submission', 'taskId'):
                changed = copy.deepcopy(reply)
                if fault == 'outcome':
                    changed['outcome'] = 'unconfirmed'
                elif fault == 'version':
                    changed['requestContractVersion'] = 2.0
                elif fault == 'context':
                    changed['context']['journalIncarnation'] = 'other'
                elif fault == 'response':
                    changed['response']['kind'] = 'error'
                elif fault == 'submission':
                    changed['response']['task']['submission']['idempotencyKey'] = 'other'
                else:
                    changed['response']['task']['taskId'] = 'other'
                receipt.write_text(json.dumps(changed))
                with self.subTest(fault=fault), self.assertRaises(ValueError):
                    observer.load_acceptance(receipt)

    def test_wrong_task_key_command_or_numeric_type_is_rejected(self):
        meta, submission, _, task = fixture()
        for fault in range(5):
            changed = copy.deepcopy(task)
            if fault == 0: changed['taskId'] = 'other'
            elif fault == 1: changed['submission']['idempotencyKey'] = 'other-key'
            elif fault == 2: changed['submission']['command']['executable'] = 'other.exe'
            elif fault == 3: changed['submission']['timeoutMs'] = 10.0
            else: changed['exitCode'] = False
            with self.subTest(fault=fault), self.assertRaises(ValueError):
                observer.check_task(changed, meta, submission)

    def test_restarted_worker_history_is_explicit_and_never_grants_custody(self):
        meta, submission, before, task = fixture()
        current = dict(generation='new-generation',
                       fencedRequests=dict(context=dict(instanceId='test', journalIncarnation='restored')))
        task['status'] = 'interrupted'
        task['reason'] = 'Worker stopped'
        calls = []

        def call(endpoint, request):
            calls.append(request['method'])
            if request['method'] == 'info': return dict(info=current)
            if request['method'] == 'get_task': return dict(task=task)
            self.assertEqual(request['method'], 'read_output')
            return dict(chunks=[] if request['afterSequence'] else [dict(sequence=7, bytes=[65])])

        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            result = observer.observe(call, 'unused', meta, submission, before, Path(directory), follow=True)
            self.assertTrue(result['terminal'])
            self.assertEqual(result['status'], 'interrupted')
            self.assertFalse(result['originalContextMatches'])
            self.assertFalse(result['originalWorkerGenerationMatches'])
            self.assertFalse(result['liveAuthorityGranted'])
            self.assertFalse(result['processOwnershipConfirmed'])
            self.assertIsNone(result['validationPassed'])
            self.assertEqual(result['outputSequence'], 7)
            self.assertEqual(len((Path(directory)/'output.jsonl').read_text().splitlines()), 1)
        self.assertEqual(set(calls), {'info', 'get_task', 'read_output'})

    def test_malformed_or_repeated_output_is_rejected(self):
        for chunks in ([dict(sequence=True, bytes=[])], [dict(sequence=2, bytes=[False])],
                       [dict(sequence=1, bytes=[])],
                       [dict(sequence=2, bytes=[]), dict(sequence=2, bytes=[])]):
            with self.subTest(chunks=chunks), self.assertRaises(ValueError):
                observer.check_chunks(chunks, 1)

    def test_continuous_output_respects_budget_without_cancelling(self):
        meta, submission, before, task = fixture()
        methods = []

        def call(endpoint, request):
            methods.append(request['method'])
            if request['method'] == 'info': return dict(info=before)
            if request['method'] == 'get_task': return dict(task=task)
            self.assertEqual(request['method'], 'read_output')
            return dict(chunks=[dict(sequence=request['afterSequence']+1, bytes=[65])])

        ticks = iter((0, 61, 61))
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            result = observer.observe(call, 'unused', meta, submission, before, Path(directory),
                                      follow=True, monotonic=lambda: next(ticks))
            self.assertFalse(result['terminal'])
            self.assertFalse(result['outputDrainedAtObservation'])
        self.assertEqual(methods, ['info', 'get_task', 'read_output'])


if __name__ == '__main__':
    unittest.main()
