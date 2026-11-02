"""Synthetic cross-generation corruption tests, never physical Windows evidence."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest
import uuid

spec = importlib.util.spec_from_file_location('history_reader', Path(__file__).with_name('update-two-generations-history-proof.py'))
p = importlib.util.module_from_spec(spec)
spec.loader.exec_module(p)
uid = lambda n: str(uuid.UUID(int=n))


def fixture():
    context = dict(instanceId='fixture', journalIncarnation=uid(1))
    def stamp(n):
        return dict(processId=n, birth=str(100*n), hostId='fixture-host', sessionId=1)
    def auth(n):
        return dict(incarnation=context['journalIncarnation'], epoch=n, fingerprintSha256=str(n)*64)
    baseline = dict(sourceCommit='b'*40, manifestSha256='b'*64)
    target = dict(sourceCommit='c'*40, manifestSha256='c'*64)
    common = dict(installationId=uid(2), scopeSha256='d'*64)
    def binding(n):
        return dict(updateId=uid(n), launchId=uid(100+n), context=context, generation='worker-'+str(n),
                    worker=stamp(10+n), coordinator=stamp(20+n), jobName='Global\\Activation-'+str(n))
    old, new = binding(3), binding(4)
    def task(n):
        return dict(taskId=uid(n), status='succeeded', exitCode=0, submission=dict(idempotencyKey='task-'+str(n)))
    def row(n):
        return dict(taskId=uid(n), task=task(n), output=[], mutationRefused=True)
    seed = row(6); seed['output'] = [dict(sequence=1, stream='stderr', offset=0, bytes=list(b'preserve this'))]
    first_final_task, first_keeper_task, gate = task(7), task(8), task(9)
    gate_output = [dict(sequence=2, stream='stdout', offset=0, bytes=list(b'gate completed\n'))]
    def cycle(binding, pin, epoch, rows):
        after = auth(epoch+1)
        receipt = dict(authority=after, compatibility=dict(context=context, generation=binding['generation'],
            identity=dict(process=binding['worker'], descriptor=dict(build=dict(sourceDirty=False, sourceCommit=pin['sourceCommit'], sourceManifestSha256=pin['manifestSha256'])))))
        snapshot = dict(sha256='e'*64, tasks=len(rows), output=sum(len(r['output']) for r in rows))
        writer = dict(workerAuthorityBefore=auth(epoch), workerAuthorityAfter=after, actualWorkerReceipt=dict(authority=after),
                      oldCachedAuthorityRefused=True, preservedRowsBefore=snapshot, preservedRowsAfter=snapshot,
                      normalHistory=rows, record=dict(intent=dict(admittedAtMs=250)), actualJob=dict(jobName=binding['jobName']),
                      resourcePolicyReconciliation=dict(schemaVersion=1, normalizedColumn='resource_policy.epoch', beforeEpoch=epoch, afterEpoch=epoch+1, policyUnchanged=True))
        return dict(activationWriter=writer, activationFinalization=dict(record=dict(state=dict(receipt=receipt)), updaterBefore=[dict(common, ownerEpoch=13)]),
                    activationKeeper=dict(first=dict(binding=binding), before=common, newOwner=dict(ownerEpoch=14)))
    first = cycle(old, baseline, 2, [seed])
    first['activationFinalization']['task'] = first_final_task
    first['activationKeeper']['task'] = first_keeper_task
    first['activationKeeper']['newOwner']['ownerEpoch'] = 11
    new_rows = [seed, row(7), row(8), dict(taskId=gate['taskId'], task=gate, output=gate_output, mutationRefused=True)]
    second = cycle(new, target, 3, new_rows)
    checkpoint = dict(schemaVersion=1, observedAtMs=200, previousCoordinator=old['coordinator'], previousWorker=old['worker'],
                      coordinator=new['coordinator'], previousJob=first['activationWriter']['actualJob'],
                      originalKeeperExited=True, originalWorkerExited=True, originalActivationJobEmpty=True,
                      newCoordinatorAlive=True, beforeSecondWorkerCreated=True)
    second.update(workerAuthorityBefore=auth(3), workerAuthorityAfter=auth(4), oldAuthorityRefused=True, secondUpdaterWorkflowProved=True,
                  activationLifetime=dict(record=dict(command=dict(binding=dict(updaterOwnerId=uid(30))))),
                  bootstrap=dict(report=dict(supervisor=dict(process=new['coordinator'], ownerId=uid(30), ownerEpoch=13)),
                                 reservation=dict(intent=dict(previous=old, parentEpoch=12, update=dict(request=dict(expected=common))))),
                  previousRetirement=checkpoint, shutdownView=dict(observedAtMs=150),
                  queue=dict(doneBeforeCutover=gate, outputBeforeCutover=gate_output))
    second['root'] = dict(updateId=new['updateId'],revision=9,phase='replacing',updatedAtMs=100,request=dict(source=target))
    second['activationFinalization']['updaterBefore'][1:] = [dict(second['root'],revision=16,phase='awaiting_controller',updatedAtMs=120)]
    second['shutdown'] = dict(delivery=dict(receipt=dict(acceptedAtMs=140)))
    second['drain'] = dict(observedAtMs=130)
    second['beforeReplacement'] = dict(root=second['root'],shutdown=second['shutdown'],
        finalStateBackup=dict(record=dict(report=dict(sourceAuthority=auth(3)))))
    # Keep before-replacement observations detached from later mutations.
    second['beforeReplacement'] = json.loads(json.dumps(second['beforeReplacement']))
    files = {'None-generation-'+new['updateId']+'-previous-retirement.json': json.dumps(checkpoint).encode()}
    return (*json.loads(json.dumps([first, second, baseline, target])), files)


def change(root, path, value):
    parts = path.split('/')
    for part in parts[:-1]:
        root = root[int(part)] if isinstance(root, list) else root[part]
    root[int(parts[-1]) if isinstance(root, list) else parts[-1]] = value


class HistoryReader(unittest.TestCase):
    def test_two_increments_and_exact_old_tasks_outputs_and_original_b(self):
        result = p.verify(*fixture())
        self.assertEqual(result['workerEpochsVerified'], 2)
        self.assertEqual(result['historyTasksPreserved'], 4)
        self.assertTrue(result['originalCustodianTransitionVerified'])
        self.assertFalse(result['fullMain33'])

    def test_foreign_era_replayed_custodian_and_dropped_history_are_refused(self):
        faults = [
            ('workerAuthorityBefore/epoch', 2), ('workerAuthorityAfter/epoch', 5), ('oldAuthorityRefused', 1),
            ('activationWriter/workerAuthorityAfter/incarnation', uid(90)),
            ('activationWriter/workerAuthorityAfter/epoch', True), ('activationWriter/workerAuthorityAfter/fingerprintSha256', '3'*64),
            ('activationWriter/preservedRowsAfter/sha256', 'f'*64), ('activationWriter/preservedRowsBefore/tasks', True),
            ('activationWriter/oldCachedAuthorityRefused', False), ('activationWriter/resourcePolicyReconciliation/normalizedColumn', '*'),
            ('activationWriter/resourcePolicyReconciliation/policyUnchanged', False),
            ('activationKeeper/first/binding/updateId', uid(3)), ('activationKeeper/first/binding/launchId', uid(103)),
            ('activationKeeper/first/binding/generation', 'worker-3'), ('activationKeeper/first/binding/context/instanceId', 'foreign'),
            ('activationKeeper/newOwner/ownerEpoch', 15), ('activationKeeper/before/installationId', uid(90)),
            ('activationFinalization/record/state/receipt/authority/epoch', 3),
            ('activationFinalization/record/state/receipt/compatibility/identity/descriptor/build/sourceCommit', 'b'*40),
            ('activationFinalization/updaterBefore/0/ownerEpoch', 12),
            ('bootstrap/report/supervisor/ownerId', uid(90)), ('bootstrap/report/supervisor/process/birth', '9999'),
            ('bootstrap/reservation/intent/parentEpoch', 11), ('bootstrap/reservation/intent/previous/updateId', uid(90)),
            ('previousRetirement/originalKeeperExited', False), ('previousRetirement/beforeSecondWorkerCreated', 1),
            ('previousRetirement/previousCoordinator/birth', '1'), ('previousRetirement/previousWorker/processId', 1),
            ('previousRetirement/previousJob/jobName', 'foreign'), ('previousRetirement/observedAtMs', 149),
            ('previousRetirement/observedAtMs', 251), ('secondUpdaterWorkflowProved', False),
            ('activationWriter/normalHistory/0/output/0/bytes/0', 0),
            ('activationWriter/normalHistory/1/task/status', 'cancelled'),
            ('activationWriter/normalHistory/2/task/submission/idempotencyKey', 'changed'),
            ('activationWriter/normalHistory/3/output', []), ('activationWriter/normalHistory/0/mutationRefused', False),
        ]
        for path, value in faults:
            args = list(fixture()); change(args[1], path, value)
            with self.subTest(path=path, value=value), self.assertRaises((ValueError, KeyError, TypeError)):
                p.verify(*args)

    def test_coherent_duplicate_missing_added_and_replaced_task_history_refused(self):
        for fault in ('duplicate', 'missing', 'added', 'renumber', 'output', 'checkpoint'):
            args = list(fixture()); second = args[1]; rows = second['activationWriter']['normalHistory']
            if fault == 'duplicate':
                rows.append(copy.deepcopy(rows[0]))
            elif fault == 'missing':
                rows.pop()
            elif fault == 'added':
                extra = copy.deepcopy(rows[0]); extra['taskId'] = extra['task']['taskId'] = uid(99); rows.append(extra)
            elif fault == 'renumber':
                rows[0]['taskId'] = rows[0]['task']['taskId'] = uid(99)
            elif fault == 'output':
                rows[0]['output'][0]['bytes'] = [0]
            else:
                second['previousRetirement']['originalActivationJobEmpty'] = False
                name, = args[-1]
                args[-1][name] = json.dumps(second['previousRetirement']).encode()
            for snapshot in ('preservedRowsBefore', 'preservedRowsAfter'):
                second['activationWriter'][snapshot]['tasks'] = len(rows)
            with self.subTest(fault=fault), self.assertRaises(ValueError):
                p.verify(*args)

    def test_b_c_pins_and_actual_checkpoint_export_required(self):
        args = list(fixture()); args[3] = copy.deepcopy(args[2])
        with self.assertRaises(ValueError):
            p.verify(*args)
        args = list(fixture()); args[-1].clear()
        with self.assertRaises(KeyError):
            p.verify(*args)


if __name__ == '__main__':
    unittest.main()
