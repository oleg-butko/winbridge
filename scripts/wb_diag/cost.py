"""Compare complete, comparable command selections, without changing test profiles."""
from collections import defaultdict
import re
from pathlib import Path
from statistics import median

from . import local, native
from .common import digest, encode, local_path, parse, require, script, utc_ms


def selection_digest(report):
    selection = sorted((c['name'], c.get('executable'), c['arguments']) for c in report['commands'])
    return digest(encode([report['validationMode'], selection]).encode())


def collect(source, *, with_tests=False):
    path = local_path(source)
    require(path.name == 'result' and path.is_dir(), 'result-required')
    files, sha = native.verified(path)
    view = native.project(path, files, sha, test_prefix='' if with_tests else None)
    if not view.summary['reportedPassed']:
        return view, None
    report = parse(files['report.json'])
    commands = report['commands']
    profile = selection_digest(report)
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


def slowdown(values, split, thresholds):
    """Classify increases relative to the baseline median, not statistical significance."""
    before, after = values[:split], values[split:]
    ms, pct = thresholds
    base = median(before)

    def meets(value):
        growth = value - base
        # At zero baseline the absolute minimum alone applies.
        return growth >= ms and growth * 100 >= base * pct

    hits = sum(meets(value) for value in after)
    if not hits:
        return None
    peak = max(after)
    return dict(signal='median' if meets(median(after)) else 'peak-only',
                hits=hits, baselineMaxMs=max(before), currentMaxMs=peak,
                peakSample=after.index(peak) + 1)


def differences(runs, split, focus, limit, is_local, test_prefix, slowdowns=None, scan_tests=None):
    totals = {}
    if slowdowns is not None:
        totals.update(minMs=slowdowns[0], minPct=slowdowns[1], smallSample=min(split, len(runs) - split) < 3)
        if focus:
            totals['focus'] = focus

    def ranked(rows, key):
        if slowdowns is None:
            return sorted(rows, key=lambda r: -abs(r['deltaMs']))[:limit]
        flagged = [row for row in rows if 'signal' in row]
        totals[key] = dict(checked=len(rows), median=sum(r['signal'] == 'median' for r in flagged),
                           peakOnly=sum(r['signal'] == 'peak-only' for r in flagged))

        def priority(row):
            peak = row['signal'] == 'peak-only'
            growth = row['currentMaxMs'] - row['baselineMs'] if peak else row['deltaMs']
            return peak, -growth, row.get('command', ''), row.get('test', '')

        return sorted(flagged, key=priority)[:limit]

    def measured(values, thresholds=slowdowns):
        change = delta(values, split)
        if thresholds is not None and change is not None:
            change.update(slowdown(values, split, thresholds) or {})
        return change

    names = [focus] if focus else sorted(runs[0]['rows'])
    changes = []
    for name in names:
        rows = [run['rows'][name] for run in runs]
        change = dict(command=name, **measured([r['elapsedMs'] for r in rows]))
        if not is_local:
            # A zero build time in v1 also means there was no Cargo Finished line.
            builds = [r['cargoReportedBuildMs'] or None for r in rows]
            change.update(cargoReported=delta(builds, split),
                          testBody=delta([r['testBodyMs'] for r in rows], split))
            if 'peakSample' in change:
                # Both values must describe the SAME run as the command peak.
                pos = split + change['peakSample'] - 1
                change.update(peakCargoMs=builds[pos], peakTestBodyMs=rows[pos]['testBodyMs'])
        changes.append(change)
    result = dict(baselineSamples=split, currentSamples=len(runs) - split, costs=ranked(changes, 'commands'))
    if slowdowns is not None:
        result['slowdowns'] = totals
    if is_local:
        result['commandSum'] = measured([run['commandSum'] for run in runs])
        return result
    result['commandWindow'] = measured([run['window'] for run in runs])
    if scan_tests is not None:
        # Keep phase identity even when two executables report the same test name.
        phases = sorted({phase for run in runs for phase in run['arrivals']})
        totals['intervalMinMs'] = scan_tests
        result['arrivalPhases'] = len(phases)
        result['commandsWithoutArrivals'] = len(names) - len(phases)
    elif focus:
        phases = [focus]
    else:
        return result
    thresholds = slowdowns if scan_tests is None else (scan_tests, slowdowns[1])
    intervals = []
    missing = incomplete = 0
    for phase in phases:
        missing += sum(phase not in run['arrivals'] for run in runs)
        for name, values in test_intervals(runs, phase, test_prefix).items():
            if len(values) != len(runs):
                incomplete += 1
                continue
            row = dict(test=name)
            if scan_tests is not None:
                row['command'] = phase
            row.update(measured(values, thresholds))
            intervals.append(row)
    result.update(missingArrivalSamples=missing, commonTests=len(intervals), incompleteTests=incomplete,
                  arrivalIntervals=ranked(intervals, 'intervals'))
    return result


def command_spans(view, sample):
    """Reconstruct declared intervals from existing runner events, including v1 indexes."""
    spans = {}
    for row in view.events:
        if row['actor'] != 'runner' or 'elapsedMs' not in row:
            continue
        name, end, elapsed = row['phase'], row['atMs'], row['elapsedMs']
        require(type(end) is int, 'command-clock-required')
        require(name not in spans and name in sample['rows'] and
                elapsed == sample['rows'][name]['elapsedMs'], 'inconsistent-command-clock')
        spans[name] = (end - elapsed, end)
    require(spans and spans.keys() == sample['rows'].keys(), 'inconsistent-command-clock')
    width = max(b for _, b in spans.values()) - min(a for a, _ in spans.values())
    require(width == sample['window'], 'inconsistent-command-clock')
    return spans


def overlap_stats(spans, focus):
    """Sweep half-open intervals. A three-way overlap is counted once."""
    changes = defaultdict(int)
    for begin, end in spans.values():
        changes[begin] += 1
        changes[end] -= 1
    first = prev = min(changes)
    active = covered = parallel = peak = solo = 0
    for at in sorted(changes):
        duration = at - prev
        if active:
            covered += duration
        if active > 1:
            parallel += duration
        if active == 1 and focus and spans[focus][0] <= prev < spans[focus][1]:
            solo += duration
        active += changes[at]
        peak = max(peak, active)
        prev = at
    width = prev - first
    result = dict(windowMs=width, coveredMs=covered, gapMs=width - covered,
                  parallelMs=parallel, peakCommands=peak)
    if focus:
        start, end = spans[focus]
        result.update(focusSoloMs=solo, focusSharedMs=end - start - solo)
    return result


def compare(sources, focus, limit, read=collect, *, baseline=(), test_prefix=None, top_command=False,
            overlap=False, slowdowns=None, scan_tests=None):
    require(sources and len(sources) + len(baseline) <= 32 and 1 <= limit <= 10, 'invalid-budget')
    if scan_tests is not None:
        require(slowdowns is not None and focus is None and not top_command, 'scan-requires-slowdowns')
        require(type(scan_tests) is int and 1 <= scan_tests <= 2**63 - 1, 'invalid-slowdown-threshold')
    if slowdowns is not None:
        require(baseline, 'baseline-required')
        require(len(slowdowns) == 2 and all(type(n) is int for n in slowdowns)
                and 1 <= slowdowns[0] <= 2**63 - 1 and 0 <= slowdowns[1] <= 2**31 - 1,
                'invalid-slowdown-threshold')
    if test_prefix is not None:
        require(focus and re.fullmatch('[a-zA-Z0-9_:]{1,320}', test_prefix), 'invalid-test-prefix')
    runs, spans = [], []
    indexed = 0
    for source in (*baseline, *sources):
        path = Path(source)
        if not str(source).startswith('@') and (path.name == 'report.json' or local.local_run(path)):
            require(not overlap, 'command-clock-required')
            require(test_prefix is None and scan_tests is None, 'windows-arrivals-required')
            runs.append(local_sample(path if path.name == 'report.json' else path / 'report.json'))
            continue
        view, sample = read(source)
        require(sample is not None, 'failed-report-not-comparable')
        if overlap:
            spans.append(command_spans(view, sample))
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
    if overlap:
        metadata['overlap'] = dict(baselineCount=len(baseline), focus=focus,
                                   samples=[overlap_stats(s, focus) for s in spans])
    total = sum(row['elapsedMs'] for run in runs for row in run['rows'].values())
    require(total > 0, 'empty-duration')
    is_local = 'commandSum' in runs[0]
    if is_local:
        metadata.update(platform='local', evidence='local-report-no-manifest', releaseValidated=False)
    if test_prefix is not None:
        metadata['testPrefix'] = test_prefix
    if baseline:
        return metadata | differences(runs, len(baseline), focus, limit, is_local, test_prefix,
                                      slowdowns, scan_tests)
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
