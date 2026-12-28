#!/usr/bin/env python3
"""Check two existing Standard cycles across a Debian reboot without issuing Windows tasks."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import sys
import time
import uuid

HERE = Path(__file__).resolve().parent
operator = runpy.run_path(str(HERE / 'update-installed.py'))


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read_worker(op):
    state = op.state
    report = operator['attempt_report'](state)
    require(report['phase'] == 'succeeded' and (report.get('cycle') or {}).get('completed') is True,
            'Expected a verified successful cycle')
    cycle = report['cycle']
    check = cycle['checks']['Fixture']
    endpoint = state['cycleEndpoint']

    def call(method, **kwargs):
        return op.native.call(endpoint, dict(method=method, **kwargs))

    status = call('controller_status')['status']
    require(status['connected'] and status['workerGeneration'] == cycle['generation']
            and status['sessionId'] and status['generation'], 'Worker disconnected or replaced')
    info = operator['cycle'].target_info(op, cycle['generation'], report['targetCommit'])
    require(not info['activeTaskCount'], 'Active tasks on worker')
    task_id = check['taskId']
    task = call('get_task', taskId=task_id)['task']
    original = next(t['terminal'] for t in state['tasks'] if t['action'] == 'Fixture')
    require(task == original, 'Stored fixture task changed')
    streams = dict(stdout=bytearray(), stderr=bytearray())
    cursor = 0
    while True:
        chunks = call('read_output', taskId=task_id, afterSequence=cursor)['chunks']
        if not chunks:
            break
        for chunk in chunks:
            require(chunk['sequence'] > cursor, 'Non-advancing output sequence')
            cursor = chunk['sequence']
            streams[chunk['stream']].extend(chunk['bytes'])
            require(sum(map(len, streams.values())) <= task['outputBytes'], 'Unexpected output length')
    require(operator['cycle'].fixture_receipt(task, streams) == check['result'], 'Fixture output changed')
    end = call('controller_status')['status']
    fields = ('instanceId', 'listenAddress', 'nodeId', 'workerNodeId', 'workerGeneration', 'generation', 'sessionId')
    require(end['connected'] and all(status[k] == end[k] for k in fields), 'Session changed during check')
    return dict({k: status[k] for k in fields}, taskId=task_id, outputBytes=task['outputBytes'],
                updateId=report['updateId'], context=info['fencedRequests']['context'])


def inspect_launcher(op, operation):
    state = op.state
    channel = Path(state['launcherDeliveryRoot']) / 'launcher-control-205'
    ready = json.loads((channel / 'ready.json').read_bytes())
    require(ready['slot'] == '205' and ready['schemaVersion'] == 1 and
            ready['launcherPid'] == state['parameters']['creationLauncherPid'] and
            ready['clientSha256'] == hashlib.sha256((HERE / 'launcher-control.py').read_bytes()).hexdigest(),
            'Unexpected launcher or control client')
    rid = str(uuid.uuid4())
    request = dict(schemaVersion=1, kind='inspect-package', sessionId=ready['sessionId'],
                   operationId=operation, requestId=rid)
    response = channel / 'responses' / (rid + '.json')
    require(not response.exists(), 'Existing response')
    # HGFS is shared with the Windows client. Publish only a completed read request.
    temp = channel / 'requests' / (rid + '.tmp')
    with temp.open('x') as stream:
        json.dump(request, stream)
    temp.rename(temp.with_suffix('.json'))
    deadline = time.monotonic() + 120
    while not response.is_file():
        if time.monotonic() >= deadline:
            raise TimeoutError('No reply to launcher inspection ' + rid)
        time.sleep(1)
    result = json.loads(response.read_bytes())
    require(all(result[k] == request[k] for k in ('requestId', 'sessionId', 'operationId'))
            and not result.get('error'), 'Unexpected launcher response')
    reply = result['reply']
    receipt = reply['operation']
    require(not reply.get('error') and receipt['operationId'] == operation
            and receipt['phase'] == 'exited' and receipt['exitCode'] == 0, 'Previous package unconfirmed')
    require(reply['run']['id'] == state['prepared']['creationRun']
            and reply['run']['pid'] == state['prepared']['creationRunPid']
            and reply['trackedUpdates'] == state['prepared']['creationTracked'] + [state['updateId']],
            'TEST launcher run or tracked successor changed')
    return dict(requestId=rid, operationId=operation, sessionId=ready['sessionId'],
                launcherPid=ready['launcherPid'], processId=ready['processId'],
                run=reply['run'], trackedUpdates=reply['trackedUpdates'])


def compare(before, after):
    require(before['bootId'] != after['bootId'], 'Debian boot ID did not change')
    for role in ('working', 'test'):
        old, new = before[role], after[role]
        for key in ('generation', 'sessionId'):
            require(old[key] and new[key] and old[key] != new[key], role + ' controller or session was not renewed')
        require(new == dict(old, generation=new['generation'], sessionId=new['sessionId']),
                role + ' worker or task changed')
    old, new = before['launcher'], after['launcher']
    require(new['requestId'] != old['requestId'] and
            new == dict(old, requestId=new['requestId']), 'Launcher continuity unconfirmed')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest='mode', required=True)
    initial = modes.add_parser('before')
    initial.add_argument('working', type=Path)
    initial.add_argument('test', type=Path)
    initial.add_argument('operation', type=uuid.UUID, help='Previously verified launcher package ID')
    modes.add_parser('after').add_argument('baseline', type=Path)
    args = parser.parse_args()
    boot = Path('/proc/sys/kernel/random/boot_id').read_text().strip()
    if args.mode == 'before':
        paths = {k: str(getattr(args, k).resolve()) for k in ('working', 'test')}
        operation = str(args.operation)
    else:
        baseline = json.loads(args.baseline.read_bytes())
        require(baseline['mode'] == 'before' and str(uuid.UUID(baseline['bootId'])) != boot, 'Expected a different Debian boot')
        paths = baseline['paths']
        operation = str(uuid.UUID(baseline['launcher']['operationId']))
    ops = {k: operator['Operator'](Path(paths[k])) for k in ('working', 'test')}
    require(ops['working'].state['parameters'].get('workingCycle') is True and
            ops['test'].state['parameters'].get('creationRun'), 'Expected working and TEST-205 cycles')
    evidence = dict(mode=args.mode, bootId=boot, paths=paths)
    for role, op in ops.items():
        evidence[role] = read_worker(op)
    evidence['launcher'] = inspect_launcher(ops['test'], operation)
    if args.mode == 'after':
        compare(baseline, evidence)
    print(json.dumps(evidence, indent=2))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, KeyError, OSError, RuntimeError, TypeError, AttributeError) as error:
        sys.exit('Reboot check incomplete: ' + str(error))
