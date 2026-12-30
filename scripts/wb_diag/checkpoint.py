"""Offline views of an operator checkpoint and of separate bootstrap snapshots."""
import re

from .common import (MIB, Snapshot, digest, encode, identifier, label, number,
                     parse, read_file, require, script)


def millis(value):
    if value is None:
        return None
    require(type(value) in (int, float) and 0 <= value < 1e11)
    return int(value * 1000)


def level(status):
    if status in ('failed', 'interrupted', 'needs-inspection', 'rollback-needs-inspection',
                  'failed_before_cutover', 'manual_intervention'):
        return 'error'
    if status in ('indeterminate', 'cancelled', 'build-failed-recovered', 'deferred'):
        return 'warning'
    return 'info'


def task_events(state):
    seen = set()
    for i, entry in enumerate(state['tasks']):
        action = label(entry['action'])
        task_id = identifier(entry.get('taskId'))
        when = millis(entry['issuedAt'])
        if not task_id:
            require(not entry.get('terminal'), 'unbound-terminal')
            yield dict(actor='operator', phase=action, status='acceptance-unknown',
                       level='warning', atMs=when, entry=i)
            continue
        require(task_id not in seen, 'duplicate-task')
        seen.add(task_id)
        envelope, reply = entry['request'], entry['acceptance']
        context = (state['prepared']['before']['fencedRequests']['context'] if action == 'Fixture'
                   else state['runnerContext'])
        require(type(envelope['requestContractVersion']) is int and envelope['requestContractVersion'] == 2
                and envelope['request']['method'] == 'submit' and reply['outcome'] == 'responded'
                and reply['context'] == envelope['context'] == context
                and reply['response']['kind'] == 'task', 'task-context-mismatch')
        accepted = reply['response']['task']
        terminal = entry.get('terminal')
        for task in (accepted, terminal) if terminal is not None else (accepted,):
            require(task['taskId'] == task_id and task['submission'] == envelope['request']['request'],
                    'task-identity-mismatch')
        events = (terminal or accepted).get('events', [])
        if not events:
            yield dict(actor='operator', phase=action, level='unknown', atMs=when,
                       entry=i, taskId=task_id, status='missing-events')
        prev = None
        for event in events:
            seq = number(event['sequence'])
            require(prev is None or seq > prev, 'non-monotonic-events')
            prev = seq
            status = label(event['status'])
            yield dict(actor='worker', phase=action, status=status, level=level(status),
                       atMs=number(event['occurredAtMs']), taskId=task_id, sequence=seq, entry=i)


def error_code(reason):
    # Keep error messages, submitted payloads and idempotency keys private.
    if not reason:
        return None
    if reason == 'Previous tasks, events or output differ or could not be confirmed':
        return 'history-unconfirmed'
    if 'Bootstrap Store busy' in reason:
        return 'bootstrap-store-busy'
    if 'timeout' in reason.lower() or 'No update progress' in reason:
        return 'timeout'
    return 'details-withheld'


def checkpoint(path):
    raw = read_file(path, 32 * MIB)
    return project_state(parse(raw), digest(raw))


def project_state(state, sha):
    require(type(state['schemaVersion']) is int and state['schemaVersion'] == 1
            and isinstance(state['tasks'], list), 'unsupported-state')
    context = state['runnerContext']
    require(context['instanceId'] and context['journalIncarnation'] and millis(state['createdAt']) is not None,
            'unbound-attempt')
    identity = [context['instanceId'], context['journalIncarnation'], state['createdAt']]
    # The operator's own classifier downgrades unsupported success/rollback evidence.
    operator = script('update-installed')
    report = operator.attempt_report(state)
    probe = state.get('lastProbe') or {}
    operation = (probe.get('status') or {}).get('operation') or {}
    # A progress marker alone does not bind the journal to this request.
    observed_stage = None
    if not probe.get('journalObservation') or report['lastProbeVerdict'] == 'waiting':
        observed_stage = operator.observed_stage(operation, probe)
    observed_id = operator.observed_root(probe).get('updateId')
    if observed_id and report['updateId']:
        require(observed_id == report['updateId'], 'update-id-mismatch')
    phase = label(report['phase'])
    observed = millis(report['observedAt'])
    cycle = report['cycle'] or {}
    root = report.get('rootPhase')
    revision = report.get('revision')
    if revision is not None:
        number(revision)
    commits = {}
    for key in ('originalCommit', 'targetCommit', 'observedCommit', 'restoredCommit'):
        commit = report.get(key)
        if commit is not None:
            require(re.fullmatch('[0-9a-f]{40}', commit), 'invalid-commit')
            commits[key] = commit
    events = list(task_events(state))
    reason = error_code(report['error'])
    current = dict(actor='operator', phase=phase, level='error' if reason else level(phase),
                   atMs=None, reason=reason)
    events.append(current)
    verdict = report['lastProbeVerdict']
    if verdict is not None:
        require(verdict in ('waiting', 'needs-inspection', 'succeeded'), 'unknown-verdict')
        events.append(dict(actor='operator', phase='Probe', status=verdict,
                           level=level(verdict), atMs=observed))
    history = report['verifiedHistory']
    if history is not None:
        history = {k: number(history[k]) for k in ('tasks', 'events', 'chunks', 'outputBytes')}
    if root:
        events.append(dict(actor='operator', phase=label(root), level=level(root), atMs=observed,
                           status='observed-root', revision=revision))
    if cycle.get('error'):
        events.append(dict(actor='operator', phase='cycle', level='error', atMs=None))
    start_count = len(report['startTasks'])
    require(start_count <= 1, 'duplicate-start-intent')
    scope = dict(attempt=digest(encode(identity).encode()), updateId=identifier(report['updateId']),
                 evidence='cached-operator', observedAtMs=observed)
    summary = dict(phase=phase, lastProbeVerdict=verdict, verifiedHistory=history,
                   stage=label(observed_stage) if observed_stage else None,
                   managementPhase=label(operation['phase']) if operation.get('phase') else None,
                   rootPhase=label(root) if root else None, revision=revision,
                   cycleCompleted=cycle.get('completed') is True if cycle else None,
                   cycleStage=label(cycle['stage']) if cycle.get('stage') else None,
                   startIntents=start_count, missingTaskIds=sum(not t.get('taskId') for t in state['tasks']),
                   tasksWithoutTerminal=sum(not t.get('terminal') for t in state['tasks']),
                   errorCode=reason, firstInspectionCode=error_code(report['firstInspectionReason']),
                   coverage='saved-task-events-and-last-probe', **commits)
    # Do not wake a long poll merely because another routine Probe was issued.
    summary['lastFailedTask'] = next((e['taskId'] for e in reversed(events)
                                      if e.get('taskId') and e['level'] in ('error', 'warning')), None)
    summary['unconfirmedStart'] = any(t['action'] == 'Start' and not t.get('taskId') for t in state['tasks'])
    changes = {k: v for k, v in summary.items() if k not in ('tasksWithoutTerminal', 'missingTaskIds')}
    summary['changeToken'] = '.'.join((scope['attempt'], scope['updateId'] or '-',
                                       digest(encode(changes).encode())))
    return Snapshot('operator', sha, scope, summary, events)


def bootstrap(path):
    raw = read_file(path, MIB)
    row = parse(raw)
    require(row['authorityEvidence'] is False, 'unexpected-authority')
    handoff = path.name == 'bootstrap-handoff.json'
    if handoff:
        require(type(row['schemaVersion']) is int and row['schemaVersion'] == 1
                and identifier(row['updateId']) and identifier(row['launchId']), 'unbound-handoff')
    else:
        require(type(row['startAttempted']) is bool and 'updateId' not in row, 'unsupported-failure')
    scope = dict(updateId=row['updateId'] if handoff else None, authorityEvidence=False,
                 evidence='handoff-timing' if handoff else 'unbound-failure')
    diagnostics = row['diagnostics']
    if diagnostics is None:
        require(not handoff, 'missing-diagnostics')
        phases = {}
    elif not handoff and diagnostics.get('phase') == 'admission':
        # Preparation can fail before the trace is added to the phase map.
        require(diagnostics['processWideCounters'] is True)
        phases = {'admission': diagnostics}
    else:
        require(diagnostics['authorityEvidence'] is False and diagnostics['processWideCounters'] is True)
        phases = diagnostics['phases']
    require(isinstance(phases, dict) and len(phases) <= 8)
    timings = diagnostics.get('storeTimings', {}) if handoff else {}
    require(isinstance(timings, dict) and timings.keys() <= {'admission', 'publish_spawned'}
            and timings.keys() <= phases.keys(), 'invalid-store-phases')
    events = []
    # Map keys are phase names, not a timeline. The start trace uses a longer label.
    for name, trace in phases.items():
        require(label(name) == trace['phase'] or (name == 'start' and
                trace['phase'] == 'start_preflight_and_exchange'), 'trace-phase-mismatch')
        outcome = trace['outcome']
        severity = {'ok': 'info', 'failed': 'error', 'interrupted_or_unfinished': 'warning'}[outcome]
        final = trace['final']
        events.append(dict(actor='worker', phase=name, status=outcome, level=severity,
                           atMs=None, elapsedMs=number(final['elapsedMs']),
                           hashBytes=number(final['processHashBytesDelta']),
                           hashCalls=number(final['processHashCallsDelta'])))
        if name in timings:
            sample = timings[name]
            require(isinstance(sample, dict) and sample.get('released') is True
                    and type(sample.get('operationEntered')) is bool, 'invalid-store-sample')
            events[-1].update(storeWaitMs=number(sample.get('waitMs')),
                              storeHeldMs=number(sample.get('heldMs')),
                              storeOperationEntered=sample['operationEntered'])
    if not handoff:
        events.append(dict(actor='worker', phase=label(row['phase']), level='error',
                           status='failure-record', atMs=None))
    summary = dict(phaseCount=len(phases), processWideCounters=True, coverage='snapshot-no-wall-clock')
    if handoff:
        summary['launchId'] = row['launchId']
    else:
        summary.update(startAttempted=row['startAttempted'], binding='no-update-id')
    return Snapshot('bootstrap', digest(raw), scope, summary, events)
