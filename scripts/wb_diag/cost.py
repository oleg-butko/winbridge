"""Compare complete, comparable command selections, without changing test profiles."""
from collections import defaultdict
import re
from statistics import median

from . import native
from .common import digest, encode, local_path, parse, require, script, utc_ms


def collect(source):
    path = local_path(source)
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha)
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


def test_intervals(runs, focus):
    per_test = defaultdict(list)
    for run in runs:
        for name, interval in run['arrivals'].get(focus, {}).items():
            per_test[name].append(interval)
    return per_test


def delta(values, split):
    """Compare cohorts independently. Missing observations must never become zero."""
    if None in values:
        return None
    before, after = median(values[:split]), median(values[split:])
    return dict(baselineMs=before, currentMs=after, deltaMs=after - before)


def differences(runs, split, focus, limit):
    def ranked(rows):
        return sorted(rows, key=lambda r: -abs(r['deltaMs']))[:limit]

    names = [focus] if focus else sorted(runs[0]['rows'])
    changes = []
    for name in names:
        rows = [run['rows'][name] for run in runs]
        # A zero build time in v1 also means there was no Cargo Finished line.
        builds = [r['cargoReportedBuildMs'] or None for r in rows]
        changes.append(dict(command=name, **delta([r['elapsedMs'] for r in rows], split),
                            cargoReported=delta(builds, split),
                            testBody=delta([r['testBodyMs'] for r in rows], split)))
    result = dict(baselineSamples=split, currentSamples=len(runs) - split,
                  commandWindow=delta([run['window'] for run in runs], split),
                  costs=ranked(changes))
    if focus:
        per_test = test_intervals(runs, focus)
        intervals = [dict(test=name, **delta(values, split)) for name, values in per_test.items()
                     if len(values) == len(runs)]
        result.update(missingArrivalSamples=sum(focus not in run['arrivals'] for run in runs),
                      commonTests=len(intervals), incompleteTests=len(per_test) - len(intervals),
                      arrivalIntervals=ranked(intervals))
    return result


def compare(sources, focus, limit, read=collect, *, baseline=()):
    require(sources and len(sources) + len(baseline) <= 32 and 1 <= limit <= 10, 'invalid-budget')
    runs = []
    indexed = 0
    for source in (*baseline, *sources):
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
    total = sum(row['elapsedMs'] for run in runs for row in run['rows'].values())
    require(total > 0, 'empty-duration')
    if baseline:
        return metadata | differences(runs, len(baseline), focus, limit)
    costs = []
    for name in [focus] if focus else names:
        rows = [run['rows'][name] for run in runs]
        times = [row['elapsedMs'] for row in rows]
        bodies = [r['testBodyMs'] for r in rows if r['testBodyMs'] is not None]
        costs.append(dict(command=name, medianMs=median(times), maxMs=max(times),
                          commandSumPct=round(sum(times) * 100 / total, 2),
                          medianTestBodyMs=median(bodies) if len(bodies) == len(rows) else None,
                          medianCargoReportedMs=median(r['cargoReportedBuildMs'] for r in rows)))
    windows = [run['window'] for run in runs]
    result = dict(**metadata, medianCommandWindowMs=median(windows) if None not in windows else None,
                  costs=sorted(costs, key=lambda c: -c['commandSumPct'])[:limit])
    if focus:
        per_test = test_intervals(runs, focus)
        common = [dict(test=k, medianBetweenResultsMs=median(v), maxBetweenResultsMs=max(v))
                  for k, v in per_test.items() if len(v) == len(runs)]
        partial = [dict(test=k, samples=len(v)) for k, v in per_test.items() if len(v) != len(runs)]
        result.update(arrivalSamples=sum(focus in run['arrivals'] for run in runs),
                      commonTests=len(common), incompleteTests=len(partial), firstIncomplete=partial[:2],
                      arrivalIntervals=sorted(common, key=lambda t: -t['medianBetweenResultsMs'])[:limit])
    return result
