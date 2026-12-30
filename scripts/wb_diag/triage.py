"""Bounded first read of one snapshot. A recorded signal does not establish causality."""
from collections import Counter

from .common import encode, require


FIELDS = {
    'windows-result': ('reportedPassed', 'commands', 'failedCommands'),
    'local-result': ('reportedPassed', 'commands', 'blockedBefore', 'firstMissing'),
    'local-partial': ('reportedPassed', 'files', 'newestLog'),
    'local-log': ('reportedPassed', 'bytes'),
    'bootstrap': ('startAttempted', 'binding', 'launchId'),
    'observations': ('observedStatus', 'terminal', 'exitCode', 'flags', 'outputDrainedAtObservation'),
    'operator': ('phase', 'stage', 'rootPhase', 'revision', 'lastProbeVerdict', 'cycleCompleted',
                 'startIntents', 'unconfirmedStart', 'errorCode', 'firstInspectionCode',
                 'missingTaskIds', 'tasksWithoutTerminal'),
}


def select(rows):
    """Prefer the first recorded failing command over unrelated log prefixes."""
    command = next((e for e in rows if e['actor'] == 'runner' and e.get('exitCode')), None)
    if command is not None:
        for row in rows:
            if (row['phase'] == command['phase'] and row['level'] == 'error'
                    and row['actor'] in ('cargo', 'libtest', 'log')):
                return row, command
        return command, None
    for level in ('error', 'warning', 'unknown'):
        for row in rows:
            if row['level'] == level:
                return row, None
    return None, None


def task_context(rows, signal):
    """Only adjacent distinct states of the same task, in source order."""
    task = signal.get('taskId')
    if not task:
        return []
    changes = []
    anchor = None
    last = None
    for row in rows:
        if row.get('taskId') != task:
            continue
        state = row.get('status'), row.get('flags'), row.get('exitCode')
        if state != last:
            changes.append(row)
            last = state
        if row is signal:
            anchor = len(changes) - 1
    return [changes[i] for i in (anchor - 1, anchor + 1) if 0 <= i < len(changes)]


def describe(snapshot):
    rows = snapshot.events
    summary = snapshot.summary
    facts = {key: summary[key] for key in FIELDS[snapshot.kind] if key in summary}
    counts = Counter(e['level'] for e in rows)
    signal, command = select(rows)
    result = dict(**snapshot.header(), coverage=summary['coverage'], facts=facts,
                  levels=dict(counts), signal=signal)
    missing = Counter(e['status'] for e in rows
                      if e.get('status') in ('incomplete-arrivals', 'missing-events', 'missing', 'acceptance-unknown'))
    if missing:
        result['gaps'] = dict(missing)
    if command is not None:
        result['commandResult'] = command
    elif signal and signal.get('status') == 'slow-test':
        # A duration warning survives a later successful run of the same command.
        end = next((e for e in rows if e['actor'] == 'runner' and e['phase'] == signal['phase']
                    and 'exitCode' in e), None)
        if end:
            result['commandResult'] = end
    if signal and signal.get('taskId'):
        result['adjacentStates'] = task_context(rows, signal)
    if snapshot.kind == 'observations':
        # A quiet run can still contain thousands of identical running samples.
        recent = []
        count = 0
        for row in rows:
            if not recent or row['status'] != recent[-1][1]:
                recent = recent[-2:] + [[row['line'], row['status']]]
                count += 1
        result['statusChanges'] = count - 1
        result['recentStates'] = recent
    if len(encode(result)) + 1 > 2048:
        result.pop('adjacentStates', None)
        result['contextLimited'] = True
    require(len(encode(result)) + 1 <= 2048, 'triage-too-large')
    return result
