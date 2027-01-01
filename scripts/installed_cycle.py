"""Completion checks for an explicitly opted-in Standard attempt."""
import json
from pathlib import PureWindowsPath
import time


def target_info(op, generation, commit):
    state = op.state
    info = op.native.call(state['cycleEndpoint'], {'method': 'info'})['info']
    context = state['prepared']['before']['fencedRequests']['context']
    if (info['fencedRequests']['context'] != context or context == state['runnerContext']
            or info['generation'] != generation or info['build']['sourceCommit'] != commit
            or info.get('maintenanceAvailable') is not True or info.get('maintenanceError')
            or info.get('journalRecoveryRequired') or info['controllerConnection']['state'] != 'connected'):
        raise ValueError('Target controller context, generation, build or readiness differs')
    fixture = PureWindowsPath(state['parameters']['runtimeDirectory']) / 'winbridge-fixture.exe'
    if not any(PureWindowsPath(r['command']['executable']) == fixture and r['command']['arguments'] == ['success']
               for p in info['projects'] if p['id'] == 'fixture'
               for r in p['recipes'] if r['id'] == 'fixture-success'):
        raise ValueError('Expected fixture-success from the selected runtime')
    return info


def fixture_receipt(task, streams):
    out, err = (bytes(streams[s]).decode('utf-8') for s in ('stdout', 'stderr'))
    if (task.get('outputTruncated') or task.get('outputRemovedAtMs') or
            task['outputBytes'] != sum(map(len, streams.values())) or
            'stdout: success Привет ✓' not in out.splitlines() or 'stderr: diagnostic' not in err.splitlines()):
        raise ValueError('Incomplete fixture output')
    return dict(kind='fixture-success', stdout=out, stderr=err, bytes=task['outputBytes'])


def actions_for(state, phase):
    params = state['parameters']
    if params.get('workingCycle'):
        if (params['runtimeDirectory'] != r'K:\_proj-26\winbridge\runtime' or params.get('creationRun')
                or phase != 'succeeded'):
            raise ValueError('Working cycle requires confirmed Standard without TEST recovery')
        return ['Fixture', 'RotateArchives']
    if params['runtimeDirectory'] != r'K:\_proj-26\winbridge\runtime-test-205':
        raise ValueError('Expected prepared TEST-205 runtime')
    return ([] if phase == 'rolled-back' else ['TrackSuccessor']) + ['Fixture', 'RotateArchives']


def validate_check(state, action, check):
    entries = [e for e in state['tasks'] if e['action'] == action]
    if len(entries) != 1 or not check.get('taskId'):
        raise ValueError('Expected exactly one accepted cycle task')
    entry = entries[0]
    task = entry['terminal']
    if (entry['taskId'] != check['taskId'] or task['taskId'] != entry['taskId']
            or task['submission'] != entry['request']['request']['request']
            or task['status'] != 'succeeded' or task['exitCode'] != 0 or check['exitCode'] != 0):
        raise ValueError('Cycle task receipt differs from the issued command')
    receipt = check['result']
    if action == 'TrackSuccessor':
        if receipt != dict(kind='tracked', run=state['prepared']['creationRun'],
                           generation=state['cycle']['generation'], updateId=state['updateId']):
            raise ValueError('Missing matching successor tracking receipt')
    elif action == 'Fixture':
        streams = {k: receipt[k].encode('utf-8') for k in ('stdout', 'stderr')}
        if receipt != fixture_receipt(task, streams):
            raise ValueError('Invalid saved fixture output')
    elif (receipt.get('completed') is not True or
          not all(isinstance(receipt.get(k), list) for k in ('kept', 'removed'))):
        raise ValueError('Incomplete archive maintenance receipt')
    elif 'maintain-update-attempts.ps1' in state.get('files', {}):
        attempts = receipt.get('attempts') or {}
        slot = PureWindowsPath(state['parameters']['runtimeDirectory']).name
        if (attempts.get('kind') != 'update_attempt_retention' or attempts.get('runtime') != slot
                or attempts.get('applied') is not True or attempts.get('completed') is not True
                or not isinstance(attempts.get('removed'), list)
                or not isinstance(attempts.get('candidates'), dict)
                or sorted(attempts['removed']) != sorted(attempts['candidates'])
                or state['updateId'] in attempts['removed']):
            raise ValueError('Invalid update attempt rotation receipt')


def summary(state, phase):
    saved = state.get('cycle')
    if not saved:
        return None
    try:
        if phase not in ('succeeded', 'rolled-back'):
            raise ValueError('Missing confirmed update or recovery')
        source = state['rollbackResult'] if phase == 'rolled-back' else state['lastProbe']['info']
        if saved['updateId'] != state['updateId'] or saved['generation'] != source['generation']:
            raise ValueError('Cycle belongs to another activation')
        desktop = 'workingDesktop' if state['parameters'].get('workingCycle') else 'creationDesktop'
        tray = state['rollbackResult']['desktop'] if phase == 'rolled-back' else state['lastProbe']['tray']
        forms = state['prepared'][desktop]['forms']['formsSha256']
        if not forms or tray['forms']['formsSha256'] != forms:
            raise ValueError('Restored Desktop forms differ')
        actions = actions_for(state, phase)
        checks = saved['checks']
        if set(checks) != set(actions[:len(checks)]):
            raise ValueError('Cycle checks are out of order')
        for action, check in checks.items():
            validate_check(state, action, check)
        if saved.get('completed') and (saved.get('completed') is not True or saved.get('stage') != 'verified'
                                       or len(checks) != len(actions) or saved.get('error')):
            raise ValueError('Cycle proof incomplete')
    except (KeyError, TypeError, AttributeError, ValueError) as error:
        return dict(stage='needs-inspection', completed=False, error=str(error))
    return saved


def finish(op, report, deadline):
    state = op.state
    restored = report['phase'] == 'rolled-back'
    if (not state.get('cycleEndpoint') or not report.get('verifiedHistory') or
            report['phase'] not in ('succeeded', 'rolled-back') or
            (restored and report.get('rollbackStage') != 'verified')):
        raise ValueError('Expected an opted-in, confirmed update or verified rollback')
    generation = (state['rollbackResult'] if restored else state['lastProbe']['info'])['generation']
    commit = report['restoredCommit'] if restored else report['observedCommit']
    cycle = state.setdefault('cycle', dict(updateId=report['updateId'], generation=generation, checks={},
                                          stage='checking-desktop', completed=False))
    if cycle['updateId'] != report['updateId'] or cycle['generation'] != generation:
        raise ValueError('Cycle belongs to another activation')
    checks = cycle['checks']
    validated = summary(state, report['phase'])
    if validated.get('stage') == 'needs-inspection':
        raise ValueError(validated['error'])
    if validated.get('completed') is True:
        return
    actions = actions_for(state, report['phase'])
    for action in actions:
        if action in checks:
            continue
        cycle.update(stage=action, completed=False)
        cycle.pop('error', None)
        op.checkpoint()
        print(json.dumps(dict(cycleStage=action, updateId=report['updateId'])), flush=True)
        end = min(deadline, time.monotonic() + 600)
        target_info(op, generation, commit)
        entries = [t for t in state['tasks'] if t['action'] == action]
        if len(entries) > 1:
            raise ValueError('Duplicate cycle task intent')
        if time.monotonic() >= end:
            raise TimeoutError('Cycle deadline reached')
        entry = entries[0] if entries else op.submit(action)
        receipt = op.await_task(entry, end)
        if action == 'RotateArchives':
            if (receipt.get('kind') != 'updater_archive_retention' or receipt.get('schemaVersion') != 1
                    or receipt.get('applied') is not True or receipt.get('completed') is not True):
                raise ValueError('Archive rotation not verified')
            receipt = {k: receipt[k] for k in ('completed', 'kept', 'removed', 'attempts') if k in receipt}
        target_info(op, generation, commit)
        check = dict(taskId=entry['taskId'], exitCode=entry['terminal']['exitCode'], result=receipt)
        validate_check(state, action, check)
        checks[action] = check
        op.checkpoint()
    cycle.update(stage='verified', completed=True)
    op.checkpoint()
