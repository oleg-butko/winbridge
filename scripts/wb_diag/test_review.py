"""Compare named libtest observations without inferring outcomes from a report verdict."""
from collections import Counter
from pathlib import Path
import re

from . import catalog, native
from .common import MIB, digest, encode, label, local_path, parse, read_file, require, script


def sources(args):
    if args.sources:
        require(not getattr(args, 'before', None) and len(args.sources) <= 32, 'invalid-source-selection')
        for source in args.sources:
            if source.startswith('@'):
                yield catalog.read(source, with_tests=True)
            else:
                path = local_path(Path(source))
                require(path.name == 'result' and path.is_dir(), 'result-required')
                yield native.native(path, test_prefix='', test_phase=args.phase), None
        return
    with catalog.database() as conn:
        for i, (run, *row) in enumerate(catalog.scan(conn, 32, args.before)):
            if i == 32:
                yield None
                return
            require(catalog.RUN.fullmatch(run), 'index-corrupt')
            yield catalog.decode(run, *row, tests_conn=conn)


def load(args):
    require(1 <= args.limit <= 32, 'invalid-budget')
    label(args.phase)
    prefix = args.test_prefix
    require(prefix is None or re.fullmatch('[a-zA-Z0-9_:]{1,320}', prefix), 'invalid-test-prefix')
    result = dict(phase=args.phase, runs=[], live=False, releaseValidated=False,
                  sameSourceAndCacheVerified=False)
    if prefix:
        result['testPrefix'] = prefix
    identities, reports, names, records = [], set(), set(), []
    for item in sources(args):
        if item is None:
            result['nextBefore'] = result['runs'][-1]['ref']
            break
        view, sample = item
        report = view.summary['reportSha256']
        run = view.scope['runDirectory']
        require(report not in reports, 'duplicate-report')
        require(run is None or run not in names, 'duplicate-run')
        reports.add(report)
        names.add(run)
        indexed = view.scope['evidence'] == 'local-index'
        outcomes, gap = catalog.phase_outcomes(view, sample, args.phase)
        if prefix:
            outcomes = {k: v for k, v in outcomes.items() if k.startswith(prefix)}
        coverage = {'no-indexed-outcome': 'ok-only', None: 'verified-arrivals'}.get(gap, gap)
        entry = dict(mode=view.scope['mode'], reportedPassed=view.summary['reportedPassed'],
                     coverage=coverage, counts=dict(Counter(outcomes.values())))
        if indexed:
            entry['ref'] = '@' + run
        else:
            entry['runDirectory'] = run
        result['runs'].append(entry)
        records.append(outcomes)
        identities.append((run, view.sha, indexed, view.scope.get('testDetailsSha256')))
    result['snapshot'] = digest(encode([args.phase, prefix, identities]).encode())
    return result, records


def page(args, result, rows, layout, project=None):
    key = digest(encode([1, layout, result['snapshot']]).encode())
    start = 0
    if args.cursor is not None:
        token, _, offset = args.cursor.partition('.')
        require(token == key and re.fullmatch('[0-9]{1,6}', offset)
                and int(offset) < len(rows), 'cursor-source-or-filter-changed')
        start = int(offset)
    result.update(total=len(rows), tests=[], nextCursor=None)
    for i in range(start, min(start + args.limit, len(rows))):
        result['tests'].append(project(rows[i]) if project else rows[i])
        result['nextCursor'] = f'{key}.{i+1}' if i + 1 < len(rows) else None
        if len(encode(result)) + 1 > 8192:
            result['tests'].pop()
            require(result['tests'], 'review-too-large')
            result['nextCursor'] = f'{key}.{i}'
            break
    require(len(encode(result)) + 1 <= 8192, 'review-too-large')
    return result


def required_review(args, result, records):
    # Historical reports may predate the named checks. Compare evidence only,
    # without claiming that the original profile had the same requirements.
    runner = script('check-updater')
    raw = read_file(runner.PROFILES, MIB)
    profile = parse(raw)
    require(type(profile['schemaVersion']) is int and profile['schemaVersion'] == 1, 'invalid-profile')
    result.update(profileSha256=digest(raw), profileSource='current-checkout', show='required', byMode={})
    result['snapshot'] = digest(encode([result['snapshot'], result['profileSha256']]).encode())
    rows = []
    for mode in sorted({r['mode'] for r in result['runs']}):
        specs = [s for s in runner.test_specs(profile['modes'][mode], 'windows') if s['name'] == args.phase]
        require(len(specs) <= 1, 'invalid-profile')
        names = []
        if specs and 'requiredPasses' in specs[0]:
            names = specs[0]['requiredPasses']
            require(isinstance(names, list) and names and all(
                isinstance(n, str) and re.fullmatch('[a-zA-Z0-9_:]{1,320}', n) for n in names)
                and len(set(names)) == len(names), 'invalid-profile')
        indexes = [i for i, entry in enumerate(result['runs']) if entry['mode'] == mode]
        stats = result['byMode'][mode] = dict(
            runs=len(indexes), inProfile=bool(specs), requiredNames=len(names), allRunsOkNames=0,
            limitedRuns=sum(result['runs'][i]['coverage'] != 'verified-arrivals' for i in indexes))
        for name in names:
            count = Counter(records[i].get(name) for i in indexes)
            gaps = [i for i in indexes if records[i].get(name) != 'ok']
            stats['allRunsOkNames'] += not gaps
            rows.append(dict(mode=mode, test=name, ok=count['ok'], failed=count['failed'],
                             ignored=count['ignored'], unknown=count[None], runIndexes=gaps))
    rows.sort(key=lambda row: (-len(row['runIndexes']), row['mode'], row['test']))
    return page(args, result, rows, args.show)


def review(args):
    require(args.show != 'required' or args.test_prefix is None, 'required-requires-whole-phase')
    result, records = load(args)
    if args.show == 'required':
        return required_review(args, result, records)
    rows = []
    totals = result['byMode'] = {}
    result['show'] = args.show
    for mode in sorted({r['mode'] for r in result['runs']}):
        indexes = [i for i, r in enumerate(result['runs']) if r['mode'] == mode]
        counts = {}
        for i in indexes:
            for name, status in records[i].items():
                counts.setdefault(name, Counter())[status] += 1
        limited = sum(result['runs'][i]['coverage'] != 'verified-arrivals' for i in indexes)
        stats = totals[mode] = dict(runs=len(indexes), limitedRuns=limited, named=len(counts),
                                    failed=0, repeatedFailures=0, ignored=0, gaps=0)
        for name, count in counts.items():
            missing = len(indexes) - sum(count.values())
            stats['failed'] += count['failed'] > 0
            stats['repeatedFailures'] += count['failed'] > 1
            stats['ignored'] += count['ignored'] > 0
            stats['gaps'] += missing > 0
            selected = missing if args.show == 'gaps' else count[args.show]
            if selected:
                rows.append(dict(mode=mode, test=name, failed=count['failed'], ok=count['ok'],
                                 ignored=count['ignored'], unknown=missing))
    rank = 'unknown' if args.show == 'gaps' else args.show
    rows.sort(key=lambda row: (-row[rank], row['mode'], row['test']))

    # Expand references only for rows that can fit on the requested page.
    def locate(row):
        wanted = None if args.show == 'gaps' else args.show
        return dict(**row, runIndexes=[i for i, run in enumerate(result['runs'])
                                      if run['mode'] == row['mode'] and records[i].get(row['test']) == wanted])

    return page(args, result, rows, args.show, locate)


def compare(args):
    result, (before, after) = load(args)
    result['sameMode'] = result['runs'][0]['mode'] == result['runs'][1]['mode']
    rows = []
    transitions = result['transitions'] = {}
    if args.from_status or args.to_status:
        result['filter'] = dict(before=args.from_status, after=args.to_status)
    for name in sorted(before.keys() | after.keys()):
        old, new = before.get(name, 'unknown'), after.get(name, 'unknown')
        counts = transitions.setdefault(old, {})
        counts[new] = counts.get(new, 0) + 1
        if old == new or (args.from_status and old != args.from_status):
            continue
        if args.to_status and new != args.to_status:
            continue
        rows.append(dict(test=name, before=old, after=new))
    # Known failures first, then other confirmed transitions before coverage gaps.
    rows.sort(key=lambda r: (r['after'] != 'failed', 'unknown' in (r['before'], r['after'])))
    return page(args, result, rows, ['diff', args.from_status, args.to_status])
