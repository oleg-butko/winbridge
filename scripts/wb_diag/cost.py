"""Compare complete, comparable command selections, without changing test profiles."""
from collections import defaultdict
import re
from statistics import median

from . import native
from .common import digest, encode, local_path, parse, require, script, utc_ms


def sample(source, focus):
    path = local_path(source)
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha)
    require(view.summary['reportedPassed'], 'failed-report-not-comparable')
    report = parse(files['report.json'])
    commands = report['commands']
    selection = sorted((c['name'], c.get('executable'), c['arguments']) for c in commands)
    profile = digest(encode([report['validationMode'], selection]).encode())
    rows = {}
    periods = []
    intervals = {}
    status = 'unavailable'
    reader = script('summarize-update-timings')
    for c in commands:
        start = utc_ms(c.get('startedAt'))
        if start is not None:
            periods.append((start, start + c['elapsedMs']))
        row = reader.summarize_command(c, files)
        rows[c['name']] = row
        if c['name'] != focus or 'testArrival' not in c:
            continue
        # Use all observations after the existing reader validated the stdout
        # names, outcomes and timestamps. Top-15 subsets would bias the median.
        status = row['sequentialTestArrivals']['status']
        if status != 'observed':
            continue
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
    return dict(profile=profile, mode=report['validationMode'], window=window,
                report=view.summary['reportSha256'], rows=rows, intervals=intervals, arrival=status)


def compare(sources, focus, limit):
    require(1 <= len(sources) <= 32 and 1 <= limit <= 10, 'invalid-budget')
    runs = [sample(source, focus) for source in sources]
    require(len({run['report'] for run in runs}) == len(runs), 'duplicate-report')
    require(len({run['profile'] for run in runs}) == 1, 'different-command-selections')
    names = runs[0]['rows'].keys()
    require(focus is None or focus in names, 'unknown-command')
    total = sum(row['elapsedMs'] for run in runs for row in run['rows'].values())
    require(total > 0, 'empty-duration')
    costs = []
    for name in [focus] if focus else names:
        rows = [run['rows'][name] for run in runs]
        times = [row['elapsedMs'] for row in rows]
        bodies = [r['reportedTestBodyMs'] for r in rows if r['reportedTestCounts']]
        costs.append(dict(command=name, medianMs=median(times), maxMs=max(times),
                          commandSumPct=round(sum(times) * 100 / total, 2),
                          medianTestBodyMs=median(bodies) if len(bodies) == len(rows) else None,
                          medianCargoReportedMs=median(r['cargoReportedBuildMs'] for r in rows)))
    windows = [run['window'] for run in runs]
    result = dict(mode=runs[0]['mode'], samples=len(runs), selection=runs[0]['profile'],
                  medianCommandWindowMs=median(windows) if None not in windows else None,
                  sameSourceAndCacheVerified=False, durationsAreAdditive=False,
                  costs=sorted(costs, key=lambda c: -c['commandSumPct'])[:limit])
    if focus:
        per_test = defaultdict(list)
        for run in runs:
            for name, interval in run['intervals'].items():
                per_test[name].append(interval)
        common = [dict(test=k, medianBetweenResultsMs=median(v), maxBetweenResultsMs=max(v))
                  for k, v in per_test.items() if len(v) == len(runs)]
        partial = [dict(test=k, samples=len(v)) for k, v in per_test.items() if len(v) != len(runs)]
        result.update(arrivalSamples=sum(run['arrival'] == 'observed' for run in runs),
                      commonTests=len(common), incompleteTests=len(partial), firstIncomplete=partial[:2],
                      arrivalIntervals=sorted(common, key=lambda t: -t['medianBetweenResultsMs'])[:limit])
    return result
