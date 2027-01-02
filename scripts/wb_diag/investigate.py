"""One bounded investigation of an indexed page. Optional committed test hints."""
from collections import Counter
import re

from . import catalog, native, query, triage
from .common import encode, require

PHASE = 'updater-unit-tests'


class OutcomeWindow:
    """Keep only one phase until the search identifies the exact test."""
    def __init__(self):
        self.rows = []
        self.remaining = 32768

    def observe(self, view, sample):
        if self.remaining < 0:
            return
        outcomes, gap = catalog.phase_outcomes(view, sample, PHASE)
        self.remaining -= len(outcomes)
        if self.remaining < 0:
            # A large window still works via the regular streaming history reader.
            self.rows.clear()
            return
        self.rows.append(('@' + view.scope['runDirectory'], view.scope['mode'], outcomes, gap))

    def history(self, test):
        counts = {}
        entries = [catalog.history_entry(counts, *row, test) for row in self.rows]
        return dict(runs=entries, countsByMode=counts)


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


def history(conn, selected, args, window, pinned):
    signal = selected['signal']
    if window and window.remaining >= 0:
        page = window.history(signal['test'])
    else:
        page = catalog.history_page(conn, signal['phase'], signal['test'], args.limit, args.before, pinned=pinned)
    entries = page['runs']
    # Names order the page, not task times. Other modes cannot confirm recovery.
    newer = Counter(row['outcome'] for row in entries
                    if row['mode'] == selected['mode'] and row['ref'] > selected['ref'])
    gaps = Counter(row['reason'] for row in entries if 'reason' in row)
    result = dict(countsByMode=page['countsByMode'], newerNamesSameMode=newer, unknownReasons=gaps)
    if pinned:
        result.update(scanned=len(entries), includesSelected=any(row['ref'] == selected['ref'] for row in entries),
                      more=page['more'])
        if page['more']:
            result['nextBefore'] = page['nextBefore']
    if args.code is not None:
        latest = result['latestKnownByMode'] = {}
        for row in entries:
            if row['outcome'] in ('ok', 'failed'):
                latest.setdefault(row['mode'], dict(ref=row['ref'], outcome=row['outcome']))
    return result


def review(args):
    filters = query.event_filters(args)
    levels = filters[0].setdefault('level', ['error'])
    require(not args.body or args.code is not None, 'code-revision-required')
    window = None
    if args.code is not None:
        require(re.fullmatch(r'HEAD|[0-9a-f]{8,40}', args.code), 'invalid-source-revision')
        for key, value in dict(actor='libtest', phase=PHASE, status='failed', level='error').items():
            require(filters[0].setdefault(key, [value]) == [value], 'incompatible-code-filter')
        if args.run is None:
            window = OutcomeWindow()
    result = dict(evidence='local-index', live=False, sourceRechecked=False, releaseValidated=False,
                  coverage=native.COVERAGE, levels=levels, scanned=0, matchingRuns=0,
                  excludedUnknownTime=0, unknownLevelInScope=0, more=False, selected=None)
    catalog.search_scope(result, args.test_prefix)

    def select(view, matches):
        result['matchingRuns'] += 1
        if result['selected'] is None:
            result['selected'] = focus(view, matches, args.test_prefix)
        return True

    pinned = None

    def remember(view, sample):
        nonlocal pinned
        pinned = view, sample

    with catalog.database() as conn:
        if args.run is not None:
            catalog.validate_page(args.limit, args.before)
            rows = [catalog.lookup(conn, catalog.run_name(args.run))]
            result['target'] = args.run
            observe = remember
        else:
            rows = catalog.scan(conn, args.limit, args.before)
            observe = window.observe if window else None
        catalog.search_page(conn, rows, args.limit, filters, args.test_prefix, result, select, observe=observe)
        selected = result['selected']
        if selected and 'test' in selected['signal']:
            result['testHistory'] = history(conn, selected, args, window, pinned)
    if args.code is not None:
        from . import failure_source
        result['code'] = dict(phase=PHASE, sameBuildVerified=False, status='no-matching-failure')
        if selected:
            code = result['code']
            code.update(failure_source.locate(args.code, selected['signal']['test'], args.body))
            if code.get('lines') and len(encode(result)) + 1 > 8192:
                # Long names or prefixes must never crowd out the failure evidence.
                code.pop('lines')
                code['remaining'] = f"{code['path']}:{code['first']}-{code['last']}"
    require(len(encode(result)) + 1 <= (8192 if args.code is not None else 4096), 'investigation-too-large')
    return result
