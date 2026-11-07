"""Independent Main33 queue component. A pass here is not a full updater proof."""
import importlib.util
from pathlib import Path
import re

_spec = importlib.util.spec_from_file_location('queue_finalization_reader', Path(__file__).with_name('update-activation-finalization-proof.py'))
f = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(f)
need = f.need


def revision(value):
    need(type(value) is str and re.fullmatch(r'0|[1-9][0-9]*', value) is not None and int(value) < 2**64,
         'Queue revision is not a canonical u64 string')
    return int(value)


def verify(second, previous_binding, previous_build, runtime, project_root, counter_bytes):
    q = second['queue']
    f.service.strict(q)
    f.controller.typed(q)
    need(q['completedBeforeCutover'] is True and q['singleExternalEffect'] is True and q['updaterResumedUserQueue'] is False,
         'Queue was cancelled, resumed by updater or unfinished at cutover')
    scope = second['root']['updateId']
    need(f.uuid_string(scope), 'Queue scope is not a canonical update ID')
    context = previous_binding['context']
    request = q['request']
    need(request['requestContractVersion'] == 2 and request['context'] == context and request['request']['method'] == 'submit',
         'Queue request changed its original journal/contract')
    sub = request['request']['request']
    expected_args = ['gate', f.generations.effect_file(scope, 'main33-gate-started.ready'),
                     f.generations.effect_file(scope, 'main33-gate-release.ready')]
    need(sub['protocolVersion'] == 1 and f.uuid_string(sub['requestId']) and sub['projectId'] == 'bootstrap-fixture'
         and sub['idempotencyKey'] == f.generations.effect_key(scope, 'main33-queued-once')
         and sub.get('snapshotId') is None and f.integer(sub['timeoutMs'], 90000)
         and sub['command']['kind'] == 'direct' and sub['command']['workingDirectory'] == '.'
         and f.windows_path(sub['command']['executable']) == f.windows_path(runtime)/'winbridge-fixture.exe'
         and sub['command']['arguments'] == expected_args, 'Queue request is not the single scoped gate command')
    queued, running, done = (q[key] for key in ('queued', 'running', 'doneBeforeCutover'))
    need(f.uuid_string(queued['taskId']), 'Queue task ID invalid')
    for row, status in ((queued, 'queued'), (running, 'running'), (done, 'succeeded')):
        # Worker completion stores the successful exit summary as the reason;
        # it is cleared at launch and absent in the original acceptance.
        reason = 'Команда завершилась с кодом 0' if status == 'succeeded' else None
        need(row['taskId'] == queued['taskId'] and row['submission'] == sub and row['status'] == status
             and row['acceptedAtMs'] == queued['acceptedAtMs'] and f.integer(row['acceptedAtMs'])
             and row['resolvedCommand'] == queued['resolvedCommand'] and row['cancelRequested'] is False and row['reason'] == reason,
             'Queue task identity/submission/command changed between states')
    resolved = queued['resolvedCommand']
    need(resolved['arguments'] == expected_args and resolved['timeoutMs'] == 90000
         and f.windows_path(resolved['executable']) == f.windows_path(runtime)/'winbridge-fixture.exe'
         and f.windows_path(resolved['workingDirectory']) == f.windows_path(project_root), 'Resolved gate escaped its fixture')
    need(all(queued[key] is None for key in ('startedAtMs', 'finishedAtMs', 'processId', 'exitCode'))
         and f.integer(running['processId']) and 0 < running['processId'] <= 2**32-1 and running['finishedAtMs'] is None
         and running['exitCode'] is None and f.integer(running['startedAtMs'])
         and done['processId'] == running['processId'] and done['startedAtMs'] == running['startedAtMs']
         and f.integer(done['exitCode'], 0) and f.integer(done['finishedAtMs'])
         and queued['acceptedAtMs'] <= running['startedAtMs'] <= done['finishedAtMs'], 'Gate did not follow Queued/Running/Succeeded once')
    for response, task in ((q['accepted'], queued), (q['duplicateAfterW2'], done)):
        need(response['requestContractVersion'] == 2 and response['context'] == context and response['outcome'] == 'responded'
             and response['response']['kind'] == 'task' and f.canonical(response['response']['task']) == f.canonical(task),
             'Duplicate through W2 changed the whole task or journal context')
    receipts = []
    for key, mode, command_key in (('held', 'dispatch_paused', 'main33-hold'), ('resumed', 'running', 'main33-resume'), ('paused', 'paused', 'main25-user-pause')):
        control = q[key]
        need(f.integer(control['queueControlVersion'], 1) and control['context'] == context and control['result']['kind'] == 'applied', 'Queue decision was not confirmed')
        receipt, observed = control['result']['receipt'], control['result']['observation']
        need(f.integer(observed['schemaVersion'], 1) and observed['provider'] == previous_build
             and receipt['context'] == observed['context'] == context and receipt['commandId'] == f.generations.effect_key(scope, command_key)
             and receipt['mode'] == observed['mode'] == mode and receipt['changed'] is True
             and revision(receipt['toRevision']) == revision(receipt['fromRevision'])+1
             and observed['revision'] == receipt['toRevision'] and observed['lastCommandId'] == receipt['commandId']
             and observed['readOnly'] is False and f.integer(receipt['changedAtMs'])
             and observed['changedAtMs'] == receipt['changedAtMs'], 'Queue mode/revision/decision changed')
        receipts.append(receipt)
    held, resumed, paused = receipts
    need(resumed['fromRevision'] == held['toRevision'] and paused['fromRevision'] == resumed['toRevision']
         and held['changedAtMs'] <= queued['acceptedAtMs'] <= resumed['changedAtMs'] <= running['startedAtMs']
         <= paused['changedAtMs'] <= done['finishedAtMs'], 'Explicit user decisions are not the causal queue order')
    waiting = q['waiting']
    telemetry = waiting['candidateDrain']['workerObservation']
    need(waiting['schemaVersion'] == 5 and waiting['driverActive'] is True and waiting['driverError'] is None
         and waiting['update']['updateId'] == scope and waiting['update']['phase'] == 'draining'
         and waiting['candidateDrain']['phase'] == 'waiting_accepted'
         and telemetry['context'] == context and telemetry['workerGeneration'] == previous_binding['generation']
         and telemetry['acceptedOperations'] == 1 and type(telemetry['acceptedOperations']) is int
         and telemetry['queueMode'] == 'dispatch_paused' and telemetry['queueRevision'] == held['toRevision']
         and telemetry['lease']['spec']['updateId'] == scope
         and f.integer(telemetry['observedAtMs'])
         and queued['acceptedAtMs'] <= telemetry['observedAtMs'] <= resumed['changedAtMs'], 'No actual accepted-work drain wait before user resume')
    before, after = q['runsBefore'], q['runsAfter']
    need(type(before) is list and len(before) <= 1000 and all(type(line) is str and len(line) <= 120 for line in before)
         and after == before+[str(done['processId'])+' gate'] and type(counter_bytes) is bytes
         and counter_bytes.decode('utf-8-sig').splitlines() == after, 'Actual counter file does not prove exactly one gate effect')
    output = q['outputBeforeCutover']
    need(type(output) is list and bool(output) and f.canonical(output) == f.canonical(q['outputAfterW2']),
         'Gate output was lost or changed across W2')
    sequence = 0; offsets = dict(stdout=0, stderr=0)
    for chunk in output:
        need(set(chunk) == {'sequence','stream','offset','bytes'} and f.integer(chunk['sequence']) and chunk['sequence'] > sequence
             and chunk['stream'] in offsets and f.integer(chunk['offset'], offsets[chunk['stream']])
             and type(chunk['bytes']) is list and bool(chunk['bytes'])
             and all(type(b) is int and 0 <= b <= 255 for b in chunk['bytes']), 'Invalid/truncated gate output cursor or bytes')
        sequence = chunk['sequence']; offsets[chunk['stream']] += len(chunk['bytes'])
    shutdown = second['shutdown']
    delivery = shutdown['delivery']; receipt = delivery['receipt']
    need(f.integer(shutdown['schemaVersion'], 1) and delivery['state'] == 'exited' and receipt['updateId'] == scope
         and f.integer(receipt['acceptedAtMs']) and f.integer(delivery['atMs'])
         and done['finishedAtMs'] <= receipt['acceptedAtMs'] <= delivery['atMs'],
         'Accepted task did not finish before the actual accepted shutdown/exit')
    return dict(taskId=done['taskId'], processId=done['processId'], singleEffect=True, fullRecordPreserved=True, outputPreserved=True, fullMain33=False)
