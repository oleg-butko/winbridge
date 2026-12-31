"""One bounded investigation of an indexed page. No source reads or RPC."""
from collections import Counter

from . import catalog, native, query, triage
from .common import encode, require


def focus(view, matches, prefix):
    signal, _ = triage.select(matches)
    signal = signal or matches[0]
    phase = signal['phase']
    selected = dict(ref='@' + view.scope['runDirectory'], mode=view.scope['mode'],
                    indexedAtMs=view.scope['indexedAtMs'], reportedPassed=view.summary['reportedPassed'],
                    snapshot=view.sha, matched=len(matches), signal=signal)
    # A command can end outside the requested interval. Keep this context
    # separate from matches, and never bind the synthetic report to a command.
    if signal['actor'] != 'runner' and 'command' in signal:
        command = next((row for row in view.events if row['actor'] == 'runner'
                        and row.get('command') == signal['command'] and row['phase'] == phase), None)
        if command is not None:
            selected['commandContext'] = dict(exitCode=command['exitCode'], elapsedMs=command['elapsedMs'])
    options = ['--phase=' + phase]
    if prefix is not None:
        options.extend(['--test-prefix', prefix])
    selected['next'] = dict(command='events', reason='phase-context',
                            options=[*options, '--compact', '--limit', '5', '--snapshot', view.sha])
    return selected


def history(conn, selected, args):
    signal = selected['signal']
    page = catalog.history_page(conn, signal['phase'], signal['test'], args.limit, args.before)
    entries = page['runs']
    # Names order the page, not task times. Other modes cannot confirm recovery.
    newer = Counter(row['outcome'] for row in entries
                    if row['mode'] == selected['mode'] and row['ref'] > selected['ref'])
    gaps = Counter(row['reason'] for row in entries if 'reason' in row)
    return dict(countsByMode=page['countsByMode'], newerNamesSameMode=newer, unknownReasons=gaps)


def review(args):
    filters = query.event_filters(args)
    levels = filters[0].setdefault('level', ['error'])
    result = dict(evidence='local-index', live=False, sourceRechecked=False, releaseValidated=False,
                  coverage=native.COVERAGE, levels=levels, scanned=0, matchingRuns=0,
                  excludedUnknownTime=0, unknownLevelInScope=0, more=False, selected=None)
    catalog.search_scope(result, args.test_prefix)
    with catalog.database() as conn:
        for index, (run, *data) in enumerate(catalog.scan(conn, args.limit, args.before)):
            if index == args.limit:
                result.update(more=True, nextBefore=last)
                break
            require(catalog.RUN.fullmatch(run), 'index-corrupt')
            view, matches, gap, untimed, unknown = catalog.search_view(conn, run, data, filters, args.test_prefix)
            result['scanned'] += 1
            last = '@' + run
            result['excludedUnknownTime'] += untimed
            result['unknownLevelInScope'] += unknown
            if gap:
                result[gap] += 1
            if matches:
                result['matchingRuns'] += 1
                if result['selected'] is None:
                    result['selected'] = focus(view, matches, args.test_prefix)
        selected = result['selected']
        if selected and 'test' in selected['signal']:
            result['testHistory'] = history(conn, selected, args)
    require(len(encode(result)) + 1 <= 4096, 'investigation-too-large')
    return result
