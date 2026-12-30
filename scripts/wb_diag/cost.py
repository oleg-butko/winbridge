"""Compare complete, comparable command selections, without changing test profiles."""
from collections import defaultdict
import re
from pathlib import Path
from statistics import median

from . import local, native
from .common import digest, encode, local_path, parse, require, script, utc_ms


def collect(source, *, with_tests=False):
    path = local_path(source)
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha, test_prefix='' if with_tests else None)
    if not view.summary['reportedPassed']:
        return view, None
    report = parse(files['report.json'])
    commands = report['commands']
    selection = sorted((c['name'], c.get('executable'), c['arguments']) for c in commands)
    profile = digest(encode([report['validationMode'], selection]).encode())
    rows = {}
    periods = []
    arrivals = {}
    reader = script('summarize-update-timings')
    for c in commands:
        start = utc_ms(c.get('startedAt'))
        if start is not None:
            periods.append((start, start + c['elapsedMs']))
        row = reader.summarize_command(c, files)
        # Whitelist only the values needed by compare. No command, path, raw output or argv.
        rows[c['name']] = dict(elapsedMs=row['elapsedMs'],
                               cargoReportedBuildMs=row['cargoReportedBuildMs'],
                               testBodyMs=row['reportedTestBodyMs'] if row['reportedTestCounts'] else None)
        if 'testArrival' not in c:
            continue
        # Use all observations after the existing reader validated the stdout
        # names, outcomes and timestamps. Top-15 subsets would bias the median.
        if row['sequentialTestArrivals']['status'] != 'observed':
            continue
        intervals = arrivals[c['name']] = {}
        previous = c['testArrival']['startedMs']
        for event in c['testArrival']['results']:
            name = event['name']
            if event['outcome'] == 'ok':
                require(name not in intervals and re.fullmatch('[a-zA-Z0-9_:]{1,320}', name),
                        'unsupported-test-name')
                intervals[name] = event['atMs'] - previous
            previous = event['atMs']
    window = None
    if len(periods) == len(commands):
        window = max(stop for _, stop in periods) - min(start for start, _ in periods)
    return view, dict(profile=profile, mode=report['validationMode'], window=window,
                      report=view.summary['reportSha256'], rows=rows, arrivals=arrivals)


def local_sample(path):
    """Only the local sequential runner reports command times, without a clock window."""
    raw, report = local.read_plan(local_path(path))
    require(report['passed'], 'failed-report-not-comparable')
    selection = []
    for c in report['commands']:
        require(isinstance(c['executable'], str) and c['executable']
                and isinstance(c['arguments'], list) and all(isinstance(a, str) for a in c['arguments']),
                'invalid-local-command')
        selection.append((c['name'], c['executable'], c['arguments']))
    profile = digest(encode(['local', report['mode'], selection]).encode())
    rows = {r['name']: dict(elapsedMs=r['elapsedMs']) for r in report['results']}
    return dict(profile=profile, report=digest(raw), mode=report['mode'], rows=rows,
                commandSum=sum(r['elapsedMs'] for r in rows.values()))


def test_intervals(runs, focus, prefix):
    per_test = defaultdict(list)
    for run in runs:
        for name, interval in run['arrivals'].get(focus, {}).items():
            if prefix is None or name.startswith(prefix):
                per_test[name].append(interval)
    return per_test


def delta(values, split):
    """Compare cohorts independently. Missing observations must never become zero."""
    if None in values:
        return None
    before, after = median(values[:split]), median(values[split:])
    return dict(baselineMs=before, currentMs=after, deltaMs=after - before)


def differences(runs, split, focus, limit, is_local, test_prefix):
    def ranked(rows):
        return sorted(rows, key=lambda r: -abs(r['deltaMs']))[:limit]

    names = [focus] if focus else sorted(runs[0]['rows'])
    changes = []
    for name in names:
        rows = [run['rows'][name] for run in runs]
        change = dict(command=name, **delta([r['elapsedMs'] for r in rows], split))
        if not is_local:
            # A zero build time in v1 also means there was no Cargo Finished line.
            builds = [r['cargoReportedBuildMs'] or None for r in rows]
            change.update(cargoReported=delta(builds, split),
                          testBody=delta([r['testBodyMs'] for r in rows], split))
        changes.append(change)
    result = dict(baselineSamples=split, currentSamples=len(runs) - split, costs=ranked(changes))
    if is_local:
        result['commandSum'] = delta([run['commandSum'] for run in runs], split)
        return result
    result['commandWindow'] = delta([run['window'] for run in runs], split)
    if focus:
        per_test = test_intervals(runs, focus, test_prefix)
        intervals = [dict(test=name, **delta(values, split)) for name, values in per_test.items()
                     if len(values) == len(runs)]
        result.update(missingArrivalSamples=sum(focus not in run['arrivals'] for run in runs),
                      commonTests=len(intervals), incompleteTests=len(per_test) - len(intervals),
                      arrivalIntervals=ranked(intervals))
    return result


def compare(sources, focus, limit, read=collect, *, baseline=(), test_prefix=None, top_command=False):
    require(sources and len(sources) + len(baseline) <= 32 and 1 <= limit <= 10, 'invalid-budget')
    if test_prefix is not None:
        require(focus and re.fullmatch('[a-zA-Z0-9_:]{1,320}', test_prefix), 'invalid-test-prefix')
    runs = []
    indexed = 0
    for source in (*baseline, *sources):
        path = Path(source)
        if not str(source).startswith('@') and (path.name == 'report.json' or local.local_run(path)):
            require(test_prefix is None, 'windows-arrivals-required')
            runs.append(local_sample(path if path.name == 'report.json' else path / 'report.json'))
            continue
        view, sample = read(source)
        require(sample is not None, 'failed-report-not-comparable')
        indexed += int('indexedAtMs' in view.scope)
        runs.append(sample)
    require(len({run['report'] for run in runs}) == len(runs), 'duplicate-report')
    require(len({run['profile'] for run in runs}) == 1, 'different-command-selections')
    names = runs[0]['rows'].keys()
    require(focus is None or focus in names, 'unknown-command')
    metadata = dict(mode=runs[0]['mode'], indexedSamples=indexed, samples=len(runs),
                    selection=runs[0]['profile'], sameSourceAndCacheVerified=False,
                    durationsAreAdditive=False)
    if top_command:
        require(focus is None, 'conflicting-focus')
        # Compare exact totals before percentage rounding. A baseline can
        # describe the change, but must not choose the current bottleneck.
        current = runs[len(baseline):]
        totals = {name: sum(run['rows'][name]['elapsedMs'] for run in current) for name in names}
        require(any(totals.values()), 'empty-duration')
        focus = max(sorted(names), key=totals.get)
        metadata['focusSelection'] = dict(command=focus, by='current-sum-elapsed-ms',
                                          tied=sum(t == totals[focus] for t in totals.values()))
    total = sum(row['elapsedMs'] for run in runs for row in run['rows'].values())
    require(total > 0, 'empty-duration')
    is_local = 'commandSum' in runs[0]
    if is_local:
        metadata.update(platform='local', evidence='local-report-no-manifest', releaseValidated=False)
    if test_prefix is not None:
        metadata['testPrefix'] = test_prefix
    if baseline:
        return metadata | differences(runs, len(baseline), focus, limit, is_local, test_prefix)
    costs = []
    for name in [focus] if focus else names:
        rows = [run['rows'][name] for run in runs]
        times = [row['elapsedMs'] for row in rows]
        row = dict(command=name, medianMs=median(times), maxMs=max(times),
                   commandSumPct=round(sum(times) * 100 / total, 2))
        if not is_local:
            bodies = [r['testBodyMs'] for r in rows if r['testBodyMs'] is not None]
            row.update(medianTestBodyMs=median(bodies) if len(bodies) == len(rows) else None,
                       medianCargoReportedMs=median(r['cargoReportedBuildMs'] for r in rows))
        costs.append(row)
    result = dict(**metadata, costs=sorted(costs, key=lambda c: -c['commandSumPct'])[:limit])
    if is_local:
        result['medianCommandSumMs'] = median(run['commandSum'] for run in runs)
        return result
    windows = [run['window'] for run in runs]
    result['medianCommandWindowMs'] = median(windows) if None not in windows else None
    if focus:
        per_test = test_intervals(runs, focus, test_prefix)
        common = [dict(test=k, medianBetweenResultsMs=median(v), maxBetweenResultsMs=max(v))
                  for k, v in per_test.items() if len(v) == len(runs)]
        partial = [dict(test=k, samples=len(v)) for k, v in per_test.items() if len(v) != len(runs)]
        result.update(arrivalSamples=sum(focus in run['arrivals'] for run in runs),
                      commonTests=len(common), incompleteTests=len(partial), firstIncomplete=partial[:2],
                      arrivalIntervals=sorted(common, key=lambda t: -t['medianBetweenResultsMs'])[:limit])
    return result
