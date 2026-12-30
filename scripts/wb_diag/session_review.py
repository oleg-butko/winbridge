"""Compare two read-only CLI routes on one saved source, including session entry."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parents[2]


class ReviewError(Exception):
    """Only constant diagnostic codes may cross the CLI boundary."""


def check(ok, reason):
    if not ok:
        raise ReviewError(reason)


class Session:
    def __init__(self, source):
        self.source = source
        self.calls = self.size = 0
        self.start = time.monotonic()
        self.entry = self.call('brief', '--agent', '203')

    def call(self, *args):
        left = 300 - (time.monotonic() - self.start)
        check(left > 0, 'timeout')
        process = subprocess.run([sys.executable, 'scripts/wb.py', *args], cwd=ROOT,
                                 capture_output=True, timeout=left)
        check(process.returncode == 0 and not process.stderr, 'cli-failed')
        self.calls += 1
        self.size += len(process.stdout)
        return process.stdout

    def read(self, command, *args):
        result = json.loads(self.call(command, self.source, *args))
        check(result['live'] is False, 'unexpected-live')
        return result

    def events(self, snapshot, *options):
        cursor = []
        while True:
            page = self.read('events', '--snapshot', snapshot, '--compact', '--limit', '100',
                             '--max-bytes', '65536', *options, *cursor)
            check(page['snapshot'] == snapshot, 'snapshot-mismatch')
            for row in page['events']:
                yield page.get('common', {}) | row
            if not page['nextCursor']:
                return
            cursor = ['--cursor', page['nextCursor']]


def operator(session, compact):
    if compact:
        view = session.read('attempt-view')
        worker = view['worker']
        check(not worker['otherStatuses'] and view['authorityEvidence'] is False, 'incomplete-worker')
        return (view['snapshots']['operator'], view['operator'], worker['events'], worker['tasksWithEvents'],
                worker['lastStatuses'], start_event(worker.get('start')))
    view = session.read('triage')
    check(view['source'] == 'operator', 'operator-required')
    last = {}
    count = 0
    for row in session.events(view['snapshot'], '--actor', 'worker'):
        count += 1
        last[row['taskId']] = row
    start = next((r for r in last.values() if r['phase'] == 'Start'), None)
    return (view['snapshot'], view['facts'], count, len(last),
            dict(Counter(r['status'] for r in last.values())), start_event(start))


def start_event(row):
    if row:
        return [row[k] for k in ('taskId', 'sequence', 'status')]


def observation(session, compact):
    view = session.read('triage', '--auto' if compact else '--focus')
    sha = view['snapshot']
    check(view['source'] == 'observations' and view['signal'], 'signal-required')
    line = view['signal']['line']
    if compact:
        stats = view['observations']
        count, flags = stats['records'], stats['flagCounts']
        gap = (stats['largestGap'] or {}).get('ms', 0)
        regressions = stats['clockRegressions']
        follow = view['next']
        check(follow['command'] == 'events' and follow['reason'] == 'signal-window', 'unexpected-followup')
        options = follow['options']
    else:
        flags = Counter()
        count = gap = regressions = 0
        for row in session.events(sha, '--timeline'):
            count += row['count']
            gap = max(gap, row['maxGapMs'], row.get('gapBeforeMs', 0))
            regressions += bool(row.get('clockRegressed'))
            for flag in row['flags']:
                flags[flag] += row['count']
        options = ['--lines', str(max(1, line - 2)), str(line + 2), '--compact', '--limit', '5', '--snapshot', sha]
    window = session.read('events', *options)
    check(window['snapshot'] == sha and not window['nextCursor'] and window['matched'], 'incomplete-window')
    return sha, view['facts'], view['signal'], count, dict(flags), gap, regressions, window


def cargo(session, compact):
    view = session.read('triage', '--auto' if compact else '--focus')
    sha = view['snapshot']
    check(view['focus']['kind'] == 'command-time' and view['source'] == 'windows-result', 'quiet-result-required')
    if compact:
        scan = pair = view['cargo']
        follow = view['next']
        check(follow['command'] == 'build-review' and follow['reason'] == 'repeated-build', 'repeat-required')
        options = follow['options']
    else:
        scan = session.read('build-review', '--pairs', '--limit', '1', '--snapshot', sha)
        check(scan['pairsWithRebuilds'] and scan['snapshot'] == sha, 'repeat-required')
        pair = scan['items'][0]
        options = ['--compare', pair['left'], pair['right'], '--limit', '5', '--snapshot', sha]
    detail = session.read('build-review', *options)
    check(detail['snapshot'] == sha and not detail['causeVerified'] and not detail['releaseValidated'],
          'unexpected-evidence')
    fields = ('left', 'right', 'shared', 'rebuiltInBoth', 'changedConfigurations', 'outputsOnly')
    check(all(pair[k] == detail[k] for k in fields), 'pair-mismatch')
    return sha, view['facts'], view['focus'], scan['pairsChecked'], scan['pairsWithRebuilds'], pair['firstTargets'], detail


CASES = dict(operator=operator, observation=observation, cargo=cargo)


def benchmark(case, source):
    reference = None
    rows = []
    for arm in 'ABBA':
        session = Session(source)
        answer = CASES[case](session, arm == 'B')
        elapsed = round((time.monotonic() - session.start) * 1000)
        evidence = json.dumps(answer, sort_keys=True, allow_nan=False)
        if reference is None:
            reference = session.entry, evidence
        check(session.entry == reference[0], 'brief-changed')
        check(evidence == reference[1], 'answers-differ')
        rows.append(dict(arm=arm, calls=session.calls, stdoutBytes=session.size, elapsedMs=elapsed))
    return dict(case=case, live=False, answersMatch=True, snapshot=answer[0], briefBytes=len(session.entry),
                briefSha256=sha256(session.entry).hexdigest(), runs=rows)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('case', choices=CASES)
    parser.add_argument('source', type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(benchmark(args.case, args.source.absolute()), separators=(',', ':')))
    except (OSError, ValueError, KeyError, TypeError, ReviewError, subprocess.TimeoutExpired) as exc:
        # Never forward paths or the subprocess exception, even on a failed sample.
        reason = str(exc) if isinstance(exc, ReviewError) else 'review-failed'
        print(json.dumps(dict(error=reason, live=False)), file=sys.stderr)
        sys.exit(2)
