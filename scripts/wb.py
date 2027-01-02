#!/usr/bin/env python3
"""WinBridge offline diagnostics. Index and review sessions write only on explicit request."""

import argparse
from functools import lru_cache
import sqlite3
import subprocess
import sys

from wb_diag import brief, check_plan, guide, observations
from wb_diag.common import DiagnosticError, encode, identifier, parse, require


@lru_cache(maxsize=1)
def _parser():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True, metavar='COMMAND',
                                     title='Choose a task (COMMAND --help for options)')
    storage = commands.add_parser('storage', help='Debian: local storage summary or disposable self-test')
    mode = storage.add_mutually_exclusive_group(required=True)
    mode.add_argument('--agent', help='local VM number, e.g. 203')
    mode.add_argument('--selftest', action='store_true', help='run an isolated scenario under /tmp')
    manual = commands.add_parser('guide', help='[TOPIC] list topics or read one section')
    manual.add_argument('topic', nargs='?', help='short topic name from guide')
    source = commands.add_parser('source', help='NAME ... read committed Rust lines around identifiers')
    source.add_argument('names', nargs='*', metavar='NAME', help='1..8 ASCII identifiers, any match')
    source.add_argument('--rev', default='HEAD', help='HEAD or commit SHA (8..40 lowercase hex digits)')
    source.add_argument('--path', help='directory or Rust file under apps, crates or modules')
    source.add_argument('--around', type=int, help='0..20 context lines on each side (default 2)')
    order = source.add_mutually_exclusive_group()
    order.add_argument('--lines', action='append', metavar='PATH:FIRST-LAST',
                       help='read 1..8 exact Rust ranges, inclusive, instead of searching names')
    order.add_argument('--focus', action='store_true', help='show blocks with more distinct queried names first')
    order.add_argument('--terms', action='store_true', help='rank by words in snake_case and CamelCase names')
    order.add_argument('--map', action='store_true', help='rank files by distinct names, show first hit per name')
    source.add_argument('--from-page', action='store_true',
                        help='reuse matching lines from source or investigate --code REV --body on stdin')
    source.add_argument('--after', help='next from the previous page of this query')
    docs = commands.add_parser('docs-map', help='audit document links in HEAD')
    docs.add_argument('--omit', action='append', metavar='PATH',
                      help='simulate removing a tracked document, repeat up to 32 times')
    docs.add_argument('--limit', type=int, default=8, help='1..64 samples per list')
    rust = commands.add_parser('plan-rust', help='review function hints for one committed Rust diff')
    rust.add_argument('path', help='repository-relative .rs file')
    rust.add_argument('--related', action='store_true', help='include calls in directly declared Rust test modules')
    rust.add_argument('--tests', action='store_true', help='same-file test hints per revision')
    rust.add_argument('--ref', default='HEAD', help='commit to compare with its first parent')
    rust.add_argument('--limit', type=int, default=8, help='1..20 functions per side')
    history = commands.add_parser('plan-history', help='audit first-parent path coverage without executing checks')
    history.add_argument('--ref', default='HEAD')
    history.add_argument('--count', type=int, default=500, help='1..1000 commits')
    history.add_argument('--limit', type=int, default=8, help='1..20 rows per ranking')
    briefing = commands.add_parser('plan-review', help='compact Git plan, committed Rust hints and optional timing evidence')
    briefing.add_argument('--base', default='origin/main', help='same comparison ref as check-plan')
    briefing.add_argument('--context', action='append', choices=check_plan.CONTEXTS)
    briefing.add_argument('--file', help='one Rust file for hints only, does not narrow checks')
    briefing.add_argument('--limit', type=int, default=2, help='1..4 Rust files')
    briefing.add_argument('--working', action='store_true', help='review current Rust files against the merge base')
    briefing.add_argument('--why', action='append', metavar='CHECK',
                          help='explain up to four checks from the same plan, repeat per check')
    briefing.add_argument('--failures', action='store_true', help='look up previous indexed updater test failures')
    briefing.add_argument('--session-full', action='store_true', help='emit full session view instead of a delta')
    prior = briefing.add_mutually_exclusive_group()
    prior.add_argument('--session', metavar='AGENT:new|AGENT:follow|TOKEN',
                       help='save one review, follow returns a new token and recovers missed replies')
    prior.add_argument('--from-review', action='store_true', help='read full review plus optional deltas from stdin')
    timings = briefing.add_mutually_exclusive_group()
    timings.add_argument('--auto-cost', action='store_true', help='match successful Windows runs in the local index')
    timings.add_argument('--cost', action='append', metavar='SOURCE', help='repeat for comparable saved runs')
    plan = commands.add_parser('check-plan', help='suggest checks for local Git changes')
    view = plan.add_mutually_exclusive_group()
    view.add_argument('--why', help='explain focus, full, updater-dev or an exact check from required')
    view.add_argument('--compact', action='store_true', help='required checks and review gates only')
    plan.add_argument('--base', default='origin/main', help='local comparison ref, default origin/main')
    plan.add_argument('--context', action='append', choices=check_plan.CONTEXTS,
                      help='additional mandatory full trigger, repeat for multiple reasons')
    entry = commands.add_parser('brief', help='--compact start a session or resume with --after')
    entry.add_argument('--task', action='store_true', help='follow-up: HEAD, handoff and roadmap only')
    entry.add_argument('--agent', help='also include docs/agents/<number>.md')
    entry.add_argument('--inbox-agent', help='Linux: read local reminders for this VM without requiring its page')
    entry.add_argument('--compact', action='store_true',
                       help='reference exact roadmap updates already printed in the local handoff')
    entry.add_argument('--after', help='briefToken from this session, omit unchanged checkout documents')
    entry.add_argument('--peer', action='append',
                       help='compare with origin/<branch>, repeat for additional peers')
    index = commands.add_parser('index', help='RESULT cache a verified report locally')
    index.add_argument('sources', nargs='+')
    index.add_argument('--with-tests', action='store_true', help='also retain verified named libtest outcomes')
    listing = commands.add_parser('catalog', help='list indexed @RUNs and filter events')
    listing.add_argument('--failed', action='store_true')
    details = listing.add_mutually_exclusive_group()
    details.add_argument('--test-prefix', help='search named outcomes retained by index --with-tests')
    details.add_argument('--without-test-details', action='store_true',
                         help='list only runs not yet extended by index --with-tests')
    history = commands.add_parser('test-history', help='PHASE TEST trace one test by mode')
    history.add_argument('phase', help='exact command name')
    history.add_argument('test', help='fully qualified libtest name')
    task = commands.add_parser('run-task', help='read local check-updater task receipts without the report index')
    task.add_argument('run', metavar='@RUN')
    case = commands.add_parser('investigate', help='unknown run? trace an indexed error')
    case.add_argument('--context', action='store_true', help='include command, sibling results and local task receipts')
    case.add_argument('--snapshot', help='require this indexed report digest with --run')
    case.add_argument('--run', metavar='@RUN', help='pin the signal to one run, keep history paging independent')
    case.add_argument('--test-prefix', help='restrict to verified named outcomes from index --with-tests')
    case.add_argument('--code', metavar='REV', help='failed updater test at HEAD, commit SHA or receipt (implies --context)')
    case.add_argument('--body', action='store_true', help='include bounded committed test lines with --code')
    for target in (listing, history, case):
        target.add_argument('--limit', type=int, default=10, help='scan up to 1..32 run names')
        target.add_argument('--before', metavar='@RUN', help='continue before this run name (exclusive)')
    review = commands.add_parser('test-review', help='PHASE find recurring failures and gaps')
    diff = commands.add_parser('test-diff', help='PHASE OLD NEW compare test outcomes')
    for target in (review, diff):
        target.add_argument('phase', help='exact command name')
        target.add_argument('sources', nargs='*' if target is review else 2, metavar='SOURCE',
                            help='result directory or @run, in order. Review defaults to latest indexed names')
        target.add_argument('--test-prefix', help='restrict libtest names before counting')
        target.add_argument('--limit', type=int, default=10, help='1..32 example rows')
        target.add_argument('--cursor', help='nextCursor for the same sources and filters')
    outcomes = ('ok', 'failed', 'ignored', 'unknown')
    diff.add_argument('--from-status', choices=outcomes, help='filter changed names by earlier observation')
    diff.add_argument('--to-status', choices=outcomes, help='filter changed names by later observation')
    review.add_argument('--before', metavar='@RUN', help='continue index scan at nextBefore')
    review.add_argument('--show', choices=('failed', 'gaps', 'ignored', 'required'), default='failed',
                        help='required compares recorded outcomes to the current Windows profile')
    joined = commands.add_parser('attempt-view', help='STATE correlate one attempt with other records')
    joined.add_argument('source', help='state.json or acceptance.json')
    joined.add_argument('--handoff', help='bootstrap-handoff.json bound by supervisor update and launch IDs')
    joined.add_argument('--observations', help='observations.jsonl for one accepted task')
    joined.add_argument('--request', help='original request.json for --observations')
    joined.add_argument('--snapshot', help='require the same combined snapshot')
    repeat = joined.add_mutually_exclusive_group()
    repeat.add_argument('--track', action='store_true', help='include a position for subsequent reads')
    repeat.add_argument('--from-view', action='store_true', help='read a tracked view from stdin and emit changes')
    joined.add_argument('--wait-seconds', type=int, default=0,
                        help='with --from-view: wait up to 900s for task or status changes')
    pair = commands.add_parser('attempts', help='OLD NEW compare attempts on one installation')
    pair.add_argument('before', help='earlier state.json')
    pair.add_argument('after', help='later state.json')
    views = {}
    for name, hint in (
        ('triage', 'SOURCE --auto trace a known source or @RUN'),
        ('summary', 'SOURCE read status and coverage'),
        ('events', 'SOURCE filter rows or count with --totals'),
    ):
        views[name] = view = commands.add_parser(name, help=hint)
        view.add_argument('source', help='result, local-* directory or its command.log, @run, state.json, observations.jsonl or bootstrap-{failure,handoff}.json')
        view.add_argument('--update-id', help='require this exact bound update UUID')
        view.add_argument('--snapshot', help='require this exact snapshot digest from an earlier read')
    diagnosis = views['triage'].add_mutually_exclusive_group()
    diagnosis.add_argument('--auto', action='store_true',
                           help='select evidence and suggest one snapshot-bound offline query')
    diagnosis.add_argument('--focus', action='store_true',
                           help='include one source-specific detail from the same snapshot')
    view = views['events']
    for target in (listing, case, view):
        actors = ('runner', 'cargo', 'libtest')
        if target is view:
            actors += ('worker', 'operator', 'observer', 'log')
        target.add_argument('--actor', action='append', choices=actors)
        target.add_argument('--phase', action='append', help='exact command, operator action or bootstrap phase')
        target.add_argument('--status', action='append', help='exact saved status or phase outcome')
        target.add_argument('--level', action='append', choices=('info', 'warning', 'error', 'unknown'),
                            help='default error, repeat to include other levels' if target is case else None)
        target.add_argument('--since', help='inclusive ISO timestamp with timezone')
        target.add_argument('--until', help='exclusive ISO timestamp with timezone')
    view.add_argument('--test-prefix', help='read named outcomes from a result, detailed @run or local command.log')
    view.add_argument('--task-id')
    view.add_argument('--lines', nargs=2, type=int, metavar=('FIRST', 'LAST'),
                      help='inclusive source lines in observations.jsonl or a single local log')
    view.add_argument('--flag', action='append', choices=observations.FLAGS,
                      help='observations.jsonl: require a recorded diagnostic flag')
    layout = view.add_mutually_exclusive_group()
    layout.add_argument('--changed', action='append', choices=('any', *observations.STATE_FIELDS, 'clockRegressed'),
                        help='observations.jsonl: transitions since the preceding line, as in watch')
    layout.add_argument('--timeline', action='store_true',
                        help='observations.jsonl: collapse consecutive identical measurements')
    layout.add_argument('--group', action='store_true', help='group filtered events by actor, phase, level and cause')
    layout.add_argument('--totals', action='store_true',
                        help='only matched severity and time coverage, no event rows or continuation')
    layout.add_argument('--count-by', choices=('actor', 'phase', 'status', 'level'),
                        help='count filtered rows by one field, retaining severity and time coverage')
    view.add_argument('--tail', type=int, metavar='N',
                      help='last 1..100 matching events, transitions or intervals in source order')
    view.add_argument('--compact', action='store_true',
                      help='move repeated event fields to common on each page, preserving individual rows')
    view.add_argument('--limit', type=int, help='1..100 events per page (default 20)')
    view.add_argument('--max-bytes', type=int, default=8192)
    view.add_argument('--after-observation', help='return only lines appended since afterObservation')
    view.add_argument('--cursor', help='nextCursor from the same snapshot and filters')
    wait = commands.add_parser('watch', help='SOURCE wait for local evidence to change')
    wait.add_argument('source', help='state.json, observations.jsonl or local-* check directory')
    initial = wait.add_mutually_exclusive_group()
    initial.add_argument('--after', help='changeToken returned by summary or watch')
    initial.add_argument('--from-summary', action='store_true', help='compare with an earlier JSON summary on stdin')
    wait.add_argument('--delta', action='store_true',
                      help='with --from-summary: only changed summary fields on quiet polls')
    wait.add_argument('--until-report', action='store_true',
                      help='local-* only: skip intermediate log notifications, keeping the same deadline')
    wait.add_argument('--seconds', type=int, default=30, help='0..900, independent of the operator')
    build = commands.add_parser('build-review', help='RESULT --pairs find repeated Cargo builds')
    build.add_argument('sources', nargs='+', help='saved result directory with original Cargo stdout')
    build.add_argument('--snapshot', help='require the snapshot of an earlier read')
    build_view = build.add_mutually_exclusive_group()
    build_view.add_argument('--phase', help='compare the same Cargo command across up to 32 Windows results')
    build_view.add_argument('--pairs', action='store_true',
                            help='rank command pairs by repeated rebuilds, configuration and output differences')
    build_view.add_argument('--compare', nargs=2, metavar=('LEFT', 'RIGHT'),
                            help='contrast two Cargo commands in one successful result')
    build_view.add_argument('--target', help='show observed variants of one exact Cargo target')
    build.add_argument('--limit', type=int, default=8, help='1..32 rows')
    compare = commands.add_parser('cost', help='SOURCE compare timings on one platform')
    compare.add_argument('sources', nargs='+', help='Windows result or @run, or local-* or local report.json (32 total)')
    compare.add_argument('--baseline', action='append', metavar='SOURCE',
                         help='compare against this earlier result or @run, repeat for multiple samples')
    selection = compare.add_mutually_exclusive_group()
    selection.add_argument('--top-command', action='store_true',
                           help='focus on largest summed elapsedMs in current samples, excluding baseline')
    selection.add_argument('--scan-tests', type=int, metavar='MS',
                           help='with --slowdowns: also check verified Windows test intervals at this ms minimum')
    selection.add_argument('--focus', help='select one command and include test intervals if available')
    compare.add_argument('--slowdowns', type=int, nargs=2, metavar=('MS', 'PCT'),
                         help='with --baseline: flag median or peak growth meeting both minimums')
    compare.add_argument('--overlap', action='store_true',
                         help='measure concurrent Windows command intervals per sample, baseline first')
    compare.add_argument('--test-prefix', help='Windows with --focus: filter libtest names before ranking')
    compare.add_argument('--limit', type=int, default=3, help='1..10 rows')
    return parser


def arguments(argv=None):
    # Share the grammar across repeated offline calls, never a parsed namespace.
    args = _parser().parse_args(argv)
    if args.command == 'brief' and args.peer is None:
        args.peer = []
    if args.command == 'cost' and args.baseline is None:
        args.baseline = []
    return args


def read_baseline(limit):
    raw = sys.stdin.buffer.read(limit + 1)
    require(len(raw) <= limit, 'invalid-baseline')
    value = parse(raw)
    require(isinstance(value, dict), 'invalid-baseline')
    return value


def run(args):
    # Keep optional analyzers off the startup path of unrelated commands.
    if args.command == 'storage':
        require(sys.platform == 'linux', 'storage-requires-linux')
        from wb_diag import storage
        return storage.run(args)
    if args.command == 'source':
        from wb_diag import source
        if args.from_page:
            require(not args.map, 'source-blocks-required')
            from wb_diag import source_delta
            before = read_baseline(8192)
            return source_delta.compact(before, source.read(args))
        return source.read(args)
    if args.command == 'docs-map':
        from wb_diag import doc_map
        return doc_map.audit(args.omit or [], args.limit)
    if args.command == 'plan-rust':
        from wb_diag import plan_rust
        return plan_rust.report(args.ref, args.path, args.limit, tests=args.tests, related=args.related)
    if args.command == 'plan-history':
        from wb_diag import plan_history
        return plan_history.report(args.ref, args.count, args.limit)
    if args.command == 'plan-review':
        from wb_diag import plan_review
        def collect_review():
            return plan_review.report(args.base, args.context, args.limit, args.cost or [], args.file,
                                      working=args.working, auto_cost=args.auto_cost, failures=args.failures,
                                      why=args.why or ())

        if args.session is not None:
            from wb_diag import review_session
            return review_session.update(args.session, collect_review, args.session_full)
        require(not args.session_full, 'review-session-required')
        before = plan_review.baseline(sys.stdin.buffer) if args.from_review else None
        result = collect_review()
        return plan_review.delta(before, result) if before is not None else result
    if args.command == 'check-plan':
        report = check_plan.plan(args.base, args.context, include_iteration=not args.compact)
        if args.why is not None:
            return check_plan.explain(report, args.why)
        return check_plan.compact(report) if args.compact else report
    if args.command == 'attempt-view':
        from wb_diag import attempt_view
        before = read_baseline(8192) if args.from_view else None
        return attempt_view.read(args, before)
    if args.command == 'attempts':
        from wb_diag import attempts
        return attempts.compare(args.before, args.after)

    from wb_diag import catalog, query

    if args.command == 'index':
        return catalog.add(args.sources, with_tests=args.with_tests)
    if args.command in ('test-review', 'test-diff'):
        from wb_diag import test_review
        return test_review.review(args) if args.command == 'test-review' else test_review.compare(args)
    if args.command == 'run-task':
        from wb_diag import run_task
        return run_task.read(args.run)
    if args.command == 'investigate':
        from wb_diag import investigate
        return investigate.review(args)
    if args.command == 'test-history':
        return catalog.test_history(args.phase, args.test, args.limit, args.before)
    if args.command == 'catalog':
        return catalog.listing(args.limit, args.failed, args.before, query.event_filters(args),
                               prefix=args.test_prefix, missing=args.without_test_details)
    if args.command == 'build-review':
        from wb_diag import build_review
        return build_review.review(args)
    if args.command == 'cost':
        from wb_diag import cost
        return cost.compare(args.sources, args.focus, args.limit,
                            lambda src: catalog.read(src) if src.startswith('@') else cost.collect(src),
                            baseline=args.baseline, test_prefix=args.test_prefix, top_command=args.top_command,
                            overlap=args.overlap, slowdowns=args.slowdowns, scan_tests=args.scan_tests)
    if args.command == 'watch':
        before = read_baseline(4096) if args.from_summary else None
        if args.delta:
            require(before is not None and 'delta' not in before
                    and isinstance(before.get('snapshot'), str), 'delta-requires-summary')
        result = query.watch(args.source, args.after, args.seconds, before, until_report=args.until_report)
        return query.watch_delta(result, before) if args.delta else result
    automatic = args.command == 'triage' and args.auto
    result_files = {} if automatic else None
    if args.command == 'events' and (args.timeline or args.changed):
        require(args.test_prefix is None, 'test-source-required')
        snapshot = query.observer_state(args.source)
    elif args.command == 'events' and args.test_prefix is not None:
        snapshot = query.test_events(args.source, args.test_prefix, catalog.read)
    elif args.source.startswith('@'):
        snapshot = catalog.read(args.source)[0]
    else:
        snapshot = query.load(args.source, result_files=result_files)
    if args.snapshot is not None:
        require(args.snapshot == snapshot.sha, 'source-changed')
    if args.update_id is not None:
        require(snapshot.scope.get('updateId') == identifier(args.update_id), 'update-id-mismatch')
    if args.command == 'triage':
        from wb_diag import triage
        if automatic:
            return triage.automatic(snapshot, result_files)
        return triage.describe(snapshot, focus=args.focus)
    return query.summary(snapshot) if args.command == 'summary' else query.page(snapshot, args)


def main(argv=None):
    args = arguments(argv)
    if args.command == 'brief':
        try:
            if args.task:
                if args.peer or args.after is not None or args.agent is not None or args.inbox_agent is not None or args.compact:
                    raise ValueError('--task используется отдельно от параметров входа в сессию')
                sys.stdout.write(brief.task_context())
                return 0
            sys.stdout.write(brief.render(args.agent, args.peer, args.after, compact=args.compact,
                                          inbox_agent=args.inbox_agent))
            return 0
        except ValueError as exc:
            print(str(exc), file=sys.stderr)
        except (OSError, subprocess.SubprocessError):
            print('Проверьте checkout, документы и локальные refs. Прочитайте исходные файлы.', file=sys.stderr)
        return 2
    try:
        if args.command == 'guide':
            sys.stdout.write(guide.render(args.topic))
        else:
            result = run(args)
            print(encode(result))
            if args.command == 'storage' and result.get('problems'):
                return 2
        return 0
    except DiagnosticError as exc:
        reason = str(exc)
    except sqlite3.Error:
        reason = 'index-unavailable'
    except OSError:
        reason = 'source-unavailable'
    except (ValueError, KeyError, TypeError, AttributeError, IndexError, OverflowError, RecursionError):
        reason = 'invalid-or-incomplete-evidence'
    # No traceback containing command lines, payloads or private paths.
    print(encode(dict(error=reason, live=False, outcome='indeterminate')), file=sys.stderr)
    return 2


if __name__ == '__main__':
    sys.exit(main())
