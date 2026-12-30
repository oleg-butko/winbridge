"""Correlate explicitly selected receipts without synthesizing a verdict or timeline."""
from collections import Counter
import json

from . import checkpoint, observations, triage
from .common import MIB, digest, encode, identifier, label, local_path, parse, read_file, require


def same(a, b):
    # Preserve JSON types (True == 1 in Python) while ignoring object field order.
    return json.dumps(a, sort_keys=True, allow_nan=False) == json.dumps(b, sort_keys=True, allow_nan=False)


def worker_summary(events, tasks):
    workers = [e for e in events if e['actor'] == 'worker']
    last = {e['taskId']: e for e in workers}
    starts = [e for e in last.values() if e['phase'] == 'Start']
    result = dict(events=len(workers), tasksWithEvents=len(last),
                  lastLevels=dict(Counter(e['level'] for e in last.values())))
    statuses = Counter(e['status'] for e in last.values())
    result['lastStatuses'] = dict(statuses.most_common(8))
    result['otherStatuses'] = len(last) - sum(result['lastStatuses'].values())
    if starts:
        event = starts[0]
        result['start'] = {key: event[key] for key in ('taskId', 'status', 'sequence')}
        result['start']['terminalReceipt'] = bool(tasks[event['entry']].get('terminal'))
    return result


def attach_handoff(path, state, result, hashes):
    path = local_path(path)
    require(path.name == 'bootstrap-handoff.json', 'handoff-required')
    view = checkpoint.bootstrap(path)
    probe = state.get('lastProbe') or {}
    spec = (((probe.get('supervisor') or {}).get('record') or {}).get('spec') or {})
    require(result['updateId'] and spec.get('updateId') == result['updateId'] == view.scope['updateId'],
            'update-id-mismatch')
    require(spec.get('launchId') == view.summary['launchId'], 'launch-id-mismatch')
    hashes['bootstrap'] = view.sha
    fields = ('phase', 'status', 'elapsedMs', 'storeWaitMs', 'storeHeldMs', 'storeOperationEntered')
    result['bootstrap'] = dict(launchId=view.summary['launchId'], binding='update-and-launch',
                               phases=[{k: e[k] for k in fields if k in e} for e in view.events])


def attach_observations(args, source, result, hashes):
    request, log = local_path(args.request), local_path(args.observations)
    require(request.name == 'request.json' and log.name == 'observations.jsonl', 'task-files-required')
    raw = read_file(request, 32 * MIB)
    envelope = parse(raw)
    hashes['request'] = digest(raw)
    binding = dict(requestSha256=hashes['request'])
    if 'acceptance' in hashes:
        binding['acceptanceSha256'] = hashes['acceptance']
    view = observations.observations(log, binding=binding)
    require('context-mismatch' not in view.summary['flags'], 'observation-context-mismatch')
    task_id = view.scope['taskId']
    if 'operator' in hashes:
        entry = next((t for t in source['tasks'] if t.get('taskId') == task_id), None)
        require(entry is not None, 'unrelated-task')
        require(same(entry['request'], envelope), 'submission-mismatch')
        reply = entry['acceptance']
        action = entry['action']
    else:
        reply = source
        action = None
    require(type(envelope['requestContractVersion']) is int and envelope['requestContractVersion'] == 2
            and envelope['request']['method'] == 'submit' and isinstance(envelope['request']['request'], dict)
            and type(reply['requestContractVersion']) is int and reply['requestContractVersion'] == 2
            and reply['outcome'] == 'responded' and reply['response']['kind'] == 'task'
            and isinstance(reply['context'], dict) and reply['context']
            and same(reply['context'], envelope['context']), 'task-context-mismatch')
    task = reply['response']['task']
    require(identifier(task['taskId']) == task_id and same(task['submission'], envelope['request']['request']),
            'task-identity-mismatch')
    hashes['observations'] = view.sha
    result['task'] = dict(taskId=task_id, action=action, acceptedStatus=label(task['status']),
                          binding='operator-task-request' if action else 'acceptance-request')
    fields = ('observedStatus', 'terminal', 'exitCode', 'outputDrainedAtObservation')
    result['observer'] = dict(**{k: view.summary[k] for k in fields},
                              incompleteTail=view.scope['incompleteTail'], **triage.observation_stats(view.events))


def describe(args):
    path = local_path(args.source)
    require(path.name in ('state.json', 'acceptance.json'), 'attempt-source-required')
    operator = path.name == 'state.json'
    require((args.request is None) == (args.observations is None), 'request-and-observations-required')
    require(operator or (args.observations and args.handoff is None), 'operator-required')
    raw = read_file(path, 32 * MIB)
    source = parse(raw)
    hashes = {'operator' if operator else 'acceptance': digest(raw)}
    result = dict(source='attempt-view', live=False, authorityEvidence=False, snapshots=hashes)
    if operator:
        view = checkpoint.project_state(source, hashes['operator'])
        result.update(attempt=view.scope['attempt'], updateId=view.scope['updateId'],
                      operator=triage.describe(view)['facts'], worker=worker_summary(view.events, source['tasks']))
        if args.handoff is not None:
            attach_handoff(args.handoff, source, result, hashes)
    if args.observations is not None:
        attach_observations(args, source, result, hashes)
    result['snapshot'] = digest(encode(hashes).encode())
    require(args.snapshot is None or args.snapshot == result['snapshot'], 'source-changed')
    require(len(encode(result)) + 1 <= 4096, 'attempt-view-too-large')
    return result
