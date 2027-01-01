"""Reconcile successive offline projections. Never replay a saved request."""
import json
from collections import Counter

from . import observations
from .common import digest, encode, number, require


def checksum(data):
    return digest(json.dumps(data, sort_keys=True, allow_nan=False, separators=(',', ':')).encode())


def combined_snapshot(hashes):
    # Preserve the original attempt-view digest even after a JSON key reorder.
    order = ('operator', 'acceptance', 'bootstrap', 'request', 'observations')
    return digest(encode({k: hashes[k] for k in order if k in hashes}).encode())


def stage(task):
    # Operator checkpoints intent, acceptance, task ID and terminal reply separately.
    if task.get('terminal') is not None:
        return 3
    if task.get('taskId'):
        return 2
    return int('acceptance' in task)


def receipt(task, step):
    keys = ('action', 'issuedAt', 'request', 'acceptance', 'taskId', 'terminal')
    return [task.get(k) for k in keys[:3 + step]]


def position(tasks):
    steps = [stage(task) for task in tasks]
    return dict(count=len(tasks), pending={str(i): s for i, s in enumerate(steps) if s < 3},
                sha=checksum([receipt(t, s) for t, s in zip(tasks, steps)]))


def worker_changes(tasks, view, old):
    count = number(old['count'])
    require(count <= len(tasks), 'task-history-changed')
    steps = [old['pending'].get(str(i), 3) for i in range(count)]
    prior = []
    for i, step in enumerate(steps):
        require(number(step) <= stage(tasks[i]), 'task-history-changed')
        prior.append(receipt(tasks[i], step))
    require(checksum(prior) == old['sha'], 'task-history-changed')
    # A terminal reply can extend a previously accepted task before later entries.
    offsets = {}
    for i, step in enumerate(steps):
        if step == 2 and stage(tasks[i]) == 3:
            previous = tasks[i]['acceptance']['response']['task'].get('events', [])
            current = tasks[i]['terminal'].get('events', [])
            require(checksum(current[:len(previous)]) == checksum(previous), 'task-events-rewritten')
            offsets[i] = len(previous)
    rows = []
    for event in view.events:
        if 'entry' not in event:
            continue
        i = event['entry']
        if i < count:
            if steps[i] == stage(tasks[i]) or (steps[i] < 2 and stage(tasks[i]) < 2):
                continue
            if steps[i] == 2 and event.get('status') == 'missing-events':
                continue
            if offsets.get(i, 0):
                offsets[i] -= 1
                continue
        rows.append(event)
    return rows


def observer_changes(view, token):
    start = observations.verify_position(view, token)
    rows = []
    for i in range(start, len(view.events)):
        previous, current = view.events[i - 1], view.events[i]
        fields = observations.changed_fields(previous, current)
        if fields:
            rows.append(dict(line=current['line'], status=current['status'], level=current['level'],
                             fields=fields, flags=current['flags'], exitCode=current['exitCode']))
    return rows


def sample(rows):
    # Keep all counts, then prioritize problems over ordinary transitions.
    order = {'error': 0, 'warning': 1, 'unknown': 2, 'info': 3}
    first = sorted(rows, key=lambda row: order[row['level']])[:3]
    return dict(total=len(rows), levels=dict(Counter(r['level'] for r in rows)), items=first)


def validate(view):
    require(view.get('source') == 'attempt-view' and view.get('live') is False
            and view.get('authorityEvidence') is False and 'position' in view
            and view.get('check') == checksum({k: v for k, v in view.items() if k != 'check'}),
            'invalid-baseline')


def track(result, tasks, operator, observer, before):
    pos = result['position'] = {}
    if operator:
        pos['tasks'] = position(tasks)
    if observer:
        pos['observations'] = observer.summary['changeToken']
        result['observer']['outputSequence'] = observer.summary['outputSequence']
    result['check'] = checksum(result)
    require(len(encode(result)) + 1 <= 8192, 'attempt-view-too-large')
    if before is None:
        return result
    validate(before)
    hashes = result['snapshots']
    require(before['snapshots'].keys() == hashes.keys() and all(
        before['snapshots'][key] == hashes[key] for key in ('acceptance', 'request', 'bootstrap')
        if key in hashes), 'different-sources')
    require(before.get('attempt') == result.get('attempt') and
            (before.get('updateId') is None or before['updateId'] == result.get('updateId')),
            'different-attempt')
    old = before['position']
    delta = dict(source='attempt-delta', live=False, authorityEvidence=False, base=before['check'])
    if operator:
        events = worker_changes(tasks, operator, old['tasks'])
        if events:
            delta['taskEvents'] = sample(events)
        a, b = before['operator']['revision'], result['operator']['revision']
        if type(a) is int and type(b) is int and b < a:
            delta['revisionRegressed'] = True
    if observer:
        changes = observer_changes(observer, old['observations'])
        if changes:
            delta['transitions'] = sample(changes)
    # Replace entire changed fields, including nulls. Only split stable sections.
    patch = delta['patch'] = {}
    for key, value in result.items():
        if key in ('operator', 'worker', 'observer', 'snapshots', 'position'):
            patch.update({key + '.' + k: v for k, v in value.items()
                          if k not in before[key] or encode(v) != encode(before[key][k])})
        elif value != before[key]:
            patch[key] = value
    # The combined digest is derived. With no partial line the prefix digest
    # also equals the observation snapshot. Restore both in apply_delta.
    patch.pop('snapshot', None)
    if observer and not observer.scope['incompleteTail']:
        patch.pop('position.observations', None)
    # Reserve space for the optional wait outcome.
    require(len(encode(delta)) + 1 <= 8160, 'attempt-delta-too-large')
    return delta


def apply_delta(before, delta):
    """Return the next verified baseline without modifying the previous one."""
    validate(before)
    require(delta['source'] == 'attempt-delta' and delta['base'] == before['check'], 'invalid-baseline')
    result = dict(before)
    for name, value in delta['patch'].items():
        section, dot, field = name.partition('.')
        if dot:
            result[section] = {**result[section], field: value}
        else:
            result[name] = value
    hashes = result['snapshots']
    result['snapshot'] = combined_snapshot(hashes)
    if 'observer' in result and not result['observer']['incompleteTail']:
        token = f"obs1.{result['observer']['records']}.{hashes['observations']}"
        result['position'] = dict(result['position'], observations=token)
    validate(result)
    return result
