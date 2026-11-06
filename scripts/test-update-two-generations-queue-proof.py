"""Synthetic causal queue reader tests; these do not execute Windows commands."""
import copy
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('queue_proof', Path(__file__).with_name('update-two-generations-queue-proof.py'))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)


def fixture(*, scope='11111111-1111-4111-8111-111111111111', previous=None, build=None,
            project_root=r'K:\fixture\bootstrap-fixture', time_offset=0):
    previous = previous or dict(context=dict(instanceId='fixture', journalIncarnation='22222222-2222-4222-8222-222222222222'), generation='previous-worker')
    context = previous['context']
    build = build or dict(buildId='previous-build')
    runtime = r'K:\_proj-26\winbridge\runtime-test-204'
    args = ['gate', p.f.generations.effect_file(scope, 'main33-gate-started.ready'), p.f.generations.effect_file(scope, 'main33-gate-release.ready')]
    sub = dict(protocolVersion=1, requestId='33333333-3333-4333-8333-333333333333', projectId='bootstrap-fixture',
               idempotencyKey=p.f.generations.effect_key(scope, 'main33-queued-once'), timeoutMs=90000,
               command=dict(kind='direct', executable=runtime+'\\winbridge-fixture.exe', arguments=args, workingDirectory='.'))
    resolved = dict(executable=sub['command']['executable'], arguments=args, workingDirectory=project_root, timeoutMs=90000)
    queued = dict(taskId='44444444-4444-4444-8444-444444444444', submission=sub, resolvedCommand=resolved,
                  acceptedAtMs=20, startedAtMs=None, finishedAtMs=None, processId=None, exitCode=None,
                  status='queued', cancelRequested=False, reason=None, events=[])
    running = dict(copy.deepcopy(queued), status='running', processId=100, startedAtMs=40)
    done = dict(copy.deepcopy(running), status='succeeded', exitCode=0, finishedAtMs=60,
                reason='Команда завершилась с кодом 0')
    def response(task):
        return dict(requestContractVersion=2, context=context, outcome='responded', response=dict(kind='task', task=copy.deepcopy(task)))
    def control(mode, key, before, at):
        command = p.f.generations.effect_key(scope, key)
        receipt = dict(context=context, commandId=command, fromRevision=str(before), toRevision=str(before+1), mode=mode, changed=True, changedAtMs=at)
        observation = dict(schemaVersion=1, provider=build, context=context, mode=mode, revision=str(before+1), lastCommandId=command, readOnly=False, changedAtMs=at)
        return dict(queueControlVersion=1, context=context, result=dict(kind='applied', receipt=receipt, observation=observation))
    waiting = dict(schemaVersion=5, driverActive=True, driverError=None, update=dict(updateId=scope, phase='draining'),
                   candidateDrain=dict(phase='waiting_accepted', workerObservation=dict(context=context, workerGeneration=previous['generation'],
                       acceptedOperations=1, queueMode='dispatch_paused', queueRevision='1', observedAtMs=25, lease=dict(spec=dict(updateId=scope)))))
    q = dict(request=dict(requestContractVersion=2, context=context, request=dict(method='submit', request=sub)),
             queued=queued, running=running, doneBeforeCutover=done, accepted=response(queued), duplicateAfterW2=response(done),
             held=control('dispatch_paused', 'main33-hold', 0, 10), resumed=control('running', 'main33-resume', 1, 30),
             paused=control('paused', 'main25-user-pause', 2, 50), waiting=waiting, runsBefore=[], runsAfter=['100 gate'],
             completedBeforeCutover=True, singleExternalEffect=True, updaterResumedUserQueue=False)
    q['outputBeforeCutover'] = [dict(sequence=1, stream='stdout', offset=0, bytes=list(b'gate output\n'))]
    q['outputAfterW2'] = copy.deepcopy(q['outputBeforeCutover'])
    second = dict(queue=q, root=dict(updateId=scope), shutdown=dict(schemaVersion=1,
                  delivery=dict(state='exited', atMs=80, receipt=dict(updateId=scope, acceptedAtMs=70))))
    def shifted(value):
        if isinstance(value, dict):
            return {k:(v+time_offset if (k.endswith('AtMs') or k == 'atMs') and type(v) is int else shifted(v)) for k,v in value.items()}
        if isinstance(value, list):
            return [shifted(v) for v in value]
        return value
    return shifted(second), previous, build, runtime, project_root, b'100 gate\r\n'


def mutate(value, path, replacement):
    parts = path.split('/')
    for part in parts[:-1]:
        value = value[int(part)] if isinstance(value, list) else value[part]
    value[int(parts[-1]) if isinstance(value, list) else parts[-1]] = replacement


class QueueReader(unittest.TestCase):
    def test_consistent_causal_queue_and_whole_record_after_w2(self):
        result = p.verify(*fixture())
        self.assertTrue(result['singleEffect'])
        self.assertTrue(result['fullRecordPreserved'])
        self.assertFalse(result['fullMain33'])

    def test_terminal_reason_matches_worker_success_and_survives_dedup(self):
        for reason in (None, '', 'Команда завершилась с кодом 1', True):
            values = fixture(); q = values[0]['queue']
            q['doneBeforeCutover']['reason'] = reason
            q['duplicateAfterW2']['response']['task']['reason'] = reason
            with self.subTest(reason=reason), self.assertRaises(ValueError):
                p.verify(*values)
        for key in ('queued', 'running'):
            values = fixture(); values[0]['queue'][key]['reason'] = 'unexpected'
            with self.subTest(state=key), self.assertRaises(ValueError):
                p.verify(*values)

    def test_incomplete_foreign_resumed_cancelled_and_replayed_work_is_rejected(self):
        faults = [
            ('queue/completedBeforeCutover', False), ('queue/singleExternalEffect', 1), ('queue/updaterResumedUserQueue', True),
            ('queue/request/context/instanceId', 'foreign'), ('queue/request/requestContractVersion', 1),
            ('queue/request/request/request/projectId', 'source'), ('queue/request/request/request/idempotencyKey', 'legacy'),
            ('queue/request/request/request/command/arguments/0', 'success'), ('queue/request/request/request/command/executable', r'K:\foreign.exe'),
            ('queue/request/request/request/command/workingDirectory', '..'), ('queue/request/request/request/timeoutMs', 1),
            ('queue/queued/status', 'running'), ('queue/queued/processId', 100), ('queue/running/processId', True),
            ('queue/running/finishedAtMs', 60), ('queue/doneBeforeCutover/status', 'cancelled'), ('queue/doneBeforeCutover/exitCode', True),
            ('queue/doneBeforeCutover/cancelRequested', True), ('queue/doneBeforeCutover/acceptedAtMs', 21),
            ('queue/doneBeforeCutover/processId', 101), ('queue/doneBeforeCutover/startedAtMs', 41),
            ('queue/duplicateAfterW2/response/task/reason', 'changed'), ('queue/duplicateAfterW2/outcome', 'unconfirmed'),
            ('queue/held/result/receipt/changed', 1), ('queue/resumed/queueControlVersion', True),
            ('queue/resumed/result/receipt/fromRevision', '0'), ('queue/paused/result/observation/readOnly', True),
            ('queue/paused/result/observation/provider/buildId', 'foreign'), ('queue/paused/result/receipt/changedAtMs', 61),
            ('queue/waiting/candidateDrain/phase', 'quiesced'), ('queue/waiting/driverActive', False),
            ('queue/waiting/driverError', 'failed'), ('queue/waiting/candidateDrain/workerObservation/acceptedOperations', True),
            ('queue/waiting/candidateDrain/workerObservation/workerGeneration', 'other'),
            ('queue/waiting/candidateDrain/workerObservation/queueMode', 'running'),
            ('queue/waiting/candidateDrain/workerObservation/observedAtMs', 31),
            ('queue/runsAfter', ['100 gate', '100 gate']), ('shutdown/delivery/receipt/acceptedAtMs', 59),
            ('shutdown/delivery/atMs', 69), ('shutdown/delivery/state', 'acknowledged'),
            ('shutdown/delivery/receipt/updateId', 'foreign'),
            ('queue/outputBeforeCutover', []), ('queue/outputAfterW2/0/bytes/0', 0),
        ]
        for path, replacement in faults:
            values = fixture()
            mutate(values[0], path, replacement)
            with self.assertRaises(ValueError, msg=path):
                p.verify(*values)

    def test_actual_counter_bytes_and_canonical_revisions_are_required(self):
        for raw in (b'', b'100 gate\n100 gate\n', b'101 gate\n'):
            values = list(fixture()); values[-1] = raw
            with self.assertRaises(ValueError):
                p.verify(*values)
        for value in ('01', 1, True, '-1', str(2**64)):
            values = fixture()
            values[0]['queue']['held']['result']['receipt']['toRevision'] = value
            with self.assertRaises(ValueError):
                p.verify(*values)

    def test_coherent_foreign_project_and_changed_submission_are_rejected(self):
        for fault in ('cwd', 'submission'):
            values = fixture()
            q = values[0]['queue']
            rows = [q['queued'], q['running'], q['doneBeforeCutover'], q['accepted']['response']['task'], q['duplicateAfterW2']['response']['task']]
            for row in rows:
                if fault == 'cwd':
                    row['resolvedCommand']['workingDirectory'] = r'K:\foreign\bootstrap-fixture'
                else:
                    row['submission']['idempotencyKey'] = 'wrong-but-consistent'
            with self.assertRaises(ValueError):
                p.verify(*values)

    def test_coherently_rebound_invalid_output_is_still_rejected(self):
        for key, bad in (('sequence', True), ('sequence', 0), ('offset', 1), ('stream', 'other'), ('bytes', [True]), ('bytes', [])):
            values = fixture(); q = values[0]['queue']
            q['outputBeforeCutover'][0][key] = bad
            q['outputAfterW2'] = copy.deepcopy(q['outputBeforeCutover'])
            with self.subTest(key=key), self.assertRaises(ValueError):
                p.verify(*values)


if __name__ == '__main__':
    unittest.main()
