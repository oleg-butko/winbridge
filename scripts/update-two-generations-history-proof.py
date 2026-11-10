"""Cross-generation identities, epochs and history. Data never becomes custody."""
import importlib.util
from pathlib import Path
import re

spec = importlib.util.spec_from_file_location('history_finalization', Path(__file__).with_name('update-activation-finalization-proof.py'))
f = importlib.util.module_from_spec(spec)
spec.loader.exec_module(f)
need = f.need
_traces_spec = importlib.util.spec_from_file_location('history_traces', Path(__file__).with_name('update-native-trace-proof.py'))
traces = importlib.util.module_from_spec(_traces_spec)
_traces_spec.loader.exec_module(traces)


def same(left, right):
    return f.canonical(left) == f.canonical(right)


def authority(value):
    need(set(value) == {'incarnation', 'epoch', 'fingerprintSha256'} and f.uuid_string(value['incarnation'])
         and f.integer(value['epoch']) and value['epoch'] > 0 and type(value['fingerprintSha256']) is str
         and re.fullmatch(r'[0-9a-f]{64}', value['fingerprintSha256']) is not None, 'Invalid saved authority evidence')


def history(rows):
    need(type(rows) is list and 0 < len(rows) <= 1000, 'Missing/bounded task history')
    result = {}
    for row in rows:
        tid = row['taskId']
        need(f.uuid_string(tid) and tid == row['task']['taskId'] and tid not in result
             and row['mutationRefused'] is True and type(row['output']) is list, 'Repeated or mutable task history')
        result[tid] = row
    return result


def verify(first, second, baseline, target, files, *, producer=None, require_parent_prefix=False):
    return _verify(first,second,baseline,target,files,producer=producer,require_parent_prefix=require_parent_prefix,preserved_final=False)

def verify_parent5(first,second,baseline,target,files,*,producer):
    need(second['activationKeeper']['selection']['selected']['ownerEpoch']==5,'Parent5 history requires actual selected keeper5')
    return _verify(first,second,baseline,target,files,producer=producer,require_parent_prefix=True,preserved_final=True)

def _verify(first,second,baseline,target,files,*,producer,require_parent_prefix,preserved_final):
    for case in (first, second):
        f.service.strict(case); f.controller.typed(case)
    for pin in (baseline, target):
        need(type(pin['sourceCommit']) is str and re.fullmatch(r'[0-9a-f]{40}', pin['sourceCommit']) is not None
             and re.fullmatch(r'[0-9a-f]{64}', pin['manifestSha256']) is not None, 'Invalid immutable source pin')
    need(baseline['sourceCommit'] != target['sourceCommit'] and baseline['manifestSha256'] != target['manifestSha256'], 'B/C generations not distinct')
    old_binding = first['activationKeeper']['first']['binding']
    new_binding = second['activationKeeper']['first']['binding']
    need(old_binding['updateId'] != new_binding['updateId'] and old_binding['launchId'] != new_binding['launchId']
         and same(old_binding['context'], new_binding['context']) and old_binding['generation'] != new_binding['generation'],
         'New workflow reused previous operation, worker generation or lost journal context')
    for case, binding, pin in ((first, old_binding, baseline), (second, new_binding, target)):
        receipt = case['activationFinalization']['record']['state']['receipt']
        compat = receipt['compatibility']; build = compat['identity']['descriptor']['build']
        need(same(compat['context'], binding['context']) and compat['generation'] == binding['generation']
             and same(compat['identity']['process'], binding['worker']) and build['sourceDirty'] is False
             and build['sourceCommit'] == pin['sourceCommit'] and build['sourceManifestSha256'] == pin['manifestSha256'], 'Final worker receipt not bound to B/C')
        writer = case['activationWriter']; before = writer['workerAuthorityBefore']; after = writer['workerAuthorityAfter']
        authority(before); authority(after)
        need(before['incarnation'] == after['incarnation'] == binding['context']['journalIncarnation']
             and after['epoch'] == before['epoch']+1 and before['fingerprintSha256'] != after['fingerprintSha256']
             and same(after, receipt['authority']) and same(after, writer['actualWorkerReceipt']['authority'])
             and writer['oldCachedAuthorityRefused'] is True, 'Writer/Active receipt did not preserve one fenced epoch increment')
        need(same(writer['preservedRowsBefore'], writer['preservedRowsAfter'])
             and re.fullmatch(r'[0-9a-f]{64}', writer['preservedRowsBefore']['sha256']) is not None
             and f.integer(writer['preservedRowsBefore']['tasks']) and f.integer(writer['preservedRowsBefore']['output']), 'History/earlier activation receipts changed during startup')
        f.service.require_resource_policy_reconciliation(writer['resourcePolicyReconciliation'], before['epoch'], after['epoch'])
    before = second['workerAuthorityBefore']; after = second['workerAuthorityAfter']
    need(same(before, first['activationWriter']['workerAuthorityAfter']) and same(before, second['activationWriter']['workerAuthorityBefore'])
         and same(after, second['activationWriter']['workerAuthorityAfter']) and second['oldAuthorityRefused'] is True,
         'Second cycle did not fence the actual W1 authority')
    need(same(second['beforeReplacement']['shutdown'], second['shutdown'])
         and same(second['beforeReplacement']['root'], second['root'])
         and same(second['beforeReplacement']['finalStateBackup']['record']['report']['sourceAuthority'], before),
         'Final backup/replacement lost the original W1 shutdown/root/authority')
    awaiting = second['activationFinalization']['updaterBefore'][1]
    def immutable(root):
        return {k:v for k,v in root.items() if k not in ('phase','revision','updatedAtMs','reason')}
    need(same(immutable(awaiting), immutable(second['root']))
         and awaiting['revision'] > second['root']['revision'] and awaiting['updatedAtMs'] >= second['root']['updatedAtMs']
         and second['drain']['observedAtMs'] <= second['shutdown']['delivery']['receipt']['acceptedAtMs']
             <= second['shutdownView']['observedAtMs'], 'Second root/shutdown timeline detached from the completed pipeline')
    old_keeper = first['activationKeeper']; new_keeper = second['activationKeeper']
    sup = second['bootstrap']['report']['supervisor']; intent = second['bootstrap']['reservation']['intent']
    need(same(new_binding['coordinator'], sup['process']) and same(intent['previous'], old_binding)
         and f.integer(intent['parentEpoch'], old_keeper['newOwner']['ownerEpoch']+1)
         and f.integer(sup['ownerEpoch'], intent['parentEpoch']+1)
         and sup['ownerId'] == second['activationLifetime']['record']['command']['binding']['updaterOwnerId']
         and f.integer(second['activationFinalization']['updaterBefore'][0]['ownerEpoch'], sup['ownerEpoch'])
         and ((preserved_final and new_keeper['newOwner']is None and new_keeper['actualNewOwnerAcquired']is False
                and new_keeper['ownerProbe']['before']==new_keeper['ownerProbe']['after']==new_keeper['before'])
              or (not preserved_final and f.integer(new_keeper['newOwner']['ownerEpoch'], sup['ownerEpoch']+1))),
         'Updater owner epochs rebound or skipped')
    for key in ('installationId', 'scopeSha256'):
        need(old_keeper['before'][key] == new_keeper['before'][key] == intent['update']['request']['expected'][key], 'Two cycles changed installation/scope')
    # The same original B changes role to K1. K0 is already gone before W2 is
    # created; there is no second keeper spawn or JSON-based custody adoption.
    checkpoint = second['previousRetirement']
    need(f.integer(checkpoint['schemaVersion'], 1)
         and same(checkpoint['previousCoordinator'], old_binding['coordinator'])
         and same(checkpoint['previousWorker'], old_binding['worker'])
         and same(checkpoint['coordinator'], new_binding['coordinator'])
         and same(checkpoint['previousJob'], first['activationWriter']['actualJob'])
         and all(checkpoint[key] is True for key in ('originalKeeperExited','originalWorkerExited','originalActivationJobEmpty','newCoordinatorAlive','beforeSecondWorkerCreated'))
         and f.integer(checkpoint['observedAtMs'])
         and second['shutdownView']['observedAtMs'] <= checkpoint['observedAtMs'] <= second['activationWriter']['record']['intent']['admittedAtMs'],
         'Original predecessor retirement not sampled before creating W2')
    need(same(traces.read_json(files, 'None-generation-'+new_binding['updateId']+'-previous-retirement.json'), checkpoint), 'Missing exact retirement checkpoint export')
    old_rows = history(first['activationWriter']['normalHistory'])
    new_rows = history(second['activationWriter']['normalHistory'])
    expected = dict(old_rows)
    for part in ('activationFinalization', 'activationKeeper'):
        task = first[part]['task']; tid = task['taskId']
        need(f.uuid_string(tid) and tid not in expected, 'An Active/keeper task reused a previous ID')
        expected[tid] = dict(taskId=tid, task=task, output=[], mutationRefused=True)
    q = second['queue']; task = q['doneBeforeCutover']; tid = task['taskId']
    need(f.uuid_string(tid) and tid not in expected, 'Gate reused a task ID')
    expected[tid] = dict(taskId=tid, task=task, output=q['outputBeforeCutover'], mutationRefused=True)
    need(same(expected, new_rows) and f.integer(second['activationWriter']['preservedRowsBefore']['tasks'], len(expected))
         and f.integer(first['activationWriter']['preservedRowsBefore']['tasks'], len(old_rows)),
         'W2 task/output history not the exact W1 history plus three accepted tasks')
    need(second['secondUpdaterWorkflowProved'] is True, 'Second workflow not completed')
    prefixes=[]
    if require_parent_prefix:
        spec=importlib.util.spec_from_file_location('parent_prefix',Path(__file__).with_name('update-parent-prefix-proof.py'))
        parent=importlib.util.module_from_spec(spec);spec.loader.exec_module(parent)
        need(producer is not None,'SDK25 prefix producer pin missing')
        prefixes=[parent.verify(case,producer,files) for case in (first,second)]
        need([p['ownerEpoch'] for p in prefixes]==[2,5], 'Main33 must export genuine epochs2 and5 before diagnostic claims')
    return dict(historyTasksPreserved=len(expected), workerEpochsVerified=2,
                originalCustodianTransitionVerified=True, parentPrefixes=prefixes, fullMain33=False)
