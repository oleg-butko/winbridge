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


def detail(snapshot, result):
    """Select one bounded projection. No new reads, commands or authority."""
    rows, summary = snapshot.events, snapshot.summary
    if snapshot.kind == 'operator':
        fields = ('originalCommit', 'targetCommit', 'observedCommit', 'restoredCommit',
                  'cycleStage', 'managementPhase', 'lastFailedTask', 'verifiedHistory')
        return dict(kind='checkpoint', **{k: summary[k] for k in fields if k in summary})
    if snapshot.kind == 'observations':
        # The last status may span many polls. Use the actual predecessor, not
        # the first sample of the preceding status or a timestamp sort.
        start = result['recentStates'][-1][0] - 1

        def sample(row):
            return {k: row[k] for k in ('line', 'atMs', 'status', 'outputSequence')}

        return dict(kind='last-status', previous=sample(rows[start - 1]) if start else None,
                    first=sample(rows[start]), throughLine=rows[-1]['line'],
                    throughMs=rows[-1]['atMs'], outputSequence=rows[-1]['outputSequence'],
                    clockRegressed=any(a['atMs'] > b['atMs'] for a, b in zip(rows, rows[1:])))
    if snapshot.kind == 'local-partial':
        return dict(kind='file-metadata', bytes=sum(r['bytes'] for r in rows),
                    newestAtMs=rows[-1]['atMs'] if rows else None)
    signal = result['signal']
    if signal:
        # Count evidence, not causes. Exclude the synthetic report failure
        # when drilling down on a command that happens to be named "report".
        levels = Counter()
        actors = Counter()
        for row in rows:
            if row['phase'] != signal['phase'] or row['level'] == 'info':
                continue
            if snapshot.kind in ('windows-result', 'local-result'):
                # Command names are unique. Local log markers have a phase
                # but no command index, unlike their runner event.
                synthetic = row['actor'] == 'runner' and 'command' not in row
                if synthetic != (signal['actor'] == 'runner' and 'command' not in signal):
                    continue
            levels[row['level']] += 1
            actors[row['actor']] += 1
        return dict(kind='phase-signals', phase=signal['phase'], levels=dict(levels), actors=dict(actors))
    if snapshot.kind in ('windows-result', 'local-result') and summary['reportedPassed']:
        timed = [r for r in rows if r['actor'] == 'runner' and 'elapsedMs' in r]
        if timed:
            longest = max(timed, key=lambda row: row['elapsedMs'])
            return dict(kind='command-time', phase=longest['phase'], elapsedMs=longest['elapsedMs'],
                        sumElapsedMs=sum(r['elapsedMs'] for r in timed), timedCommands=len(timed))
    return dict(kind='no-additional-evidence')


def describe(snapshot, *, focus=False):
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
    if focus:
        result['focus'] = detail(snapshot, result)
        require(len(encode(result)) + 1 <= 3072, 'triage-too-large')
    return result


def observation_stats(rows):
    """Adjacent completed observations only. A gap is not a measured worker delay."""
    largest = regression = None
    backwards = 0
    for previous, row in zip(rows, rows[1:]):
        gap = row['atMs'] - previous['atMs']
        if gap < 0:
            backwards += 1
            if regression is None:
                regression = row['line']
        elif largest is None or gap > largest['ms']:
            largest = dict(ms=gap, fromLine=previous['line'], throughLine=row['line'])
    flags = Counter(flag for row in rows for flag in row['flags'])
    return dict(records=len(rows), largestGap=largest, clockRegressions=backwards,
                firstRegressionLine=regression, flaggedRecords=sum(bool(r['flags']) for r in rows),
                flagCounts=dict(flags))


def automatic(snapshot, result_files):
    """One bounded drill-down plan. The caller supplies the same source separately."""
    result = describe(snapshot, focus=True)
    focus, signal = result['focus'], result['signal']
    kind = snapshot.kind

    def suggest(reason, *options, command='events'):
        suffix = ['--compact', '--limit', '5'] if command == 'events' else []
        result['next'] = dict(reason=reason, command=command,
                              options=[*options, *suffix, '--snapshot', snapshot.sha])

    if kind == 'observations':
        result['observations'] = observation_stats(snapshot.events)
    if signal and kind in ('observations', 'local-log') and 'line' in signal:
        line = signal['line']
        suggest('signal-window', '--lines', str(max(1, line - 2)), str(line + 2))
    elif kind == 'observations':
        if result['observations']['clockRegressions']:
            suggest('clock-regression', '--changed', 'clockRegressed')
        else:
            suggest('recent-intervals', '--timeline', '--tail', '3')
    elif kind == 'local-partial' and snapshot.events:
        suggest('recent-files', '--tail', '3')
    elif signal and signal.get('taskId'):
        suggest('task-history', '--task-id', signal['taskId'])
    elif signal:
        suggest('phase-signals', '--phase=' + signal['phase'], '--group')
    elif kind == 'bootstrap' and snapshot.events:
        slowest = max(snapshot.events, key=lambda e: e['elapsedMs'])
        result['focus'] = dict(kind='longest-phase', **slowest)
        suggest('longest-phase', '--phase=' + slowest['phase'])
    elif focus['kind'] == 'command-time':
        if kind == 'windows-result' and result_files:
            from . import build_review
            commands = build_review.checked_report(result_files)['commands']
            scan = build_review.rank_pairs({}, commands, result_files, 1, optional=True)
            result['cargo'] = {k: scan[k] for k in ('commandsWithArtifacts', 'pairsChecked', 'pairsWithRebuilds')}
            if scan['pairsWithRebuilds']:
                pair = scan['items'][0]
                result['cargo'].update(pair, causeVerified=False)
                if any(pair[key].startswith('-') for key in ('left', 'right')):
                    suggest('repeated-build', '--pairs', '--limit', '5', command='build-review')
                else:
                    suggest('repeated-build', '--compare', pair['left'], pair['right'], '--limit', '5',
                            command='build-review')
        elif kind == 'windows-result':
            result['cargo'] = dict(unavailable='not-indexed')
        if 'next' not in result:
            suggest('longest-command', '--phase=' + focus['phase'])
    elif snapshot.events:
        suggest('recent-events', '--tail', '3')
    else:
        result['next'] = None
    require(len(encode(result)) + 1 <= 4096, 'triage-too-large')
    return result
