#!/usr/bin/env python3
"""Summarize verified terminal native logs; never submit, build or replay work."""
import argparse
from collections import defaultdict
from datetime import datetime, timedelta
import hashlib
import json
from pathlib import Path
import re


def verified_files(directory):
    marker = directory/'report.ready.json'
    raw = marker.read_bytes()
    ready = json.loads(raw.decode('utf-8-sig'))
    if type(ready.get('schemaVersion')) is not int or ready['schemaVersion'] != 1:
        raise ValueError('Unsupported ready schema')
    files = {}
    for item in ready['files']:
        name = item['path']
        if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]*', name) or name in files or (directory/name).is_symlink():
            raise ValueError('Unsafe or duplicate report filename')
        data = (directory/name).read_bytes()
        if type(item['bytes']) is not int or len(data) != item['bytes'] or hashlib.sha256(data).hexdigest() != item['sha256']:
            raise ValueError('Report bytes changed: '+name)
        files[name] = data
    if marker.read_bytes() != raw or any((directory/name).read_bytes() != data for name, data in files.items()):
        raise ValueError('Ready/report bytes changed on second read')
    return files


def summarize_test_arrivals(command, output):
    arrival = command['testArrival']
    starts = re.findall(r'^running (\d+) tests?$', output, re.M)
    results = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)(?:,.*)?$', output, re.M)
    samples = arrival['results']
    previous = arrival['startedMs']
    if (len(starts) != 1 or int(starts[0]) != len(samples) or type(previous) is not int
            or not 0 <= previous <= command['elapsedMs']
            or [(row['name'], row['outcome']) for row in samples] != results):
        return dict(status='incomplete')

    intervals = []
    for row in samples:
        at = row['atMs']
        if type(at) is not int or not previous <= at <= command['elapsedMs']:
            return dict(status='incomplete')
        if row['outcome'] != 'ignored':
            intervals.append(dict(name=row['name'], outcome=row['outcome'], betweenResultsMs=at-previous))
        previous = at
    return dict(status='observed', observedResults=len(samples),
                slowest=sorted(intervals, key=lambda row: row['betweenResultsMs'], reverse=True)[:15])


def summarize_command(command, files):
    if 'log' in command:
        output = compiler = files[command['log']].decode('utf-8-sig', errors='replace')
    else:
        output = files[command['stdout']].decode('utf-8-sig', errors='replace')
        compiler = files[command['stderr']].decode('utf-8-sig', errors='replace')
    clean = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', compiler)
    builds = list(re.finditer(r'Finished [^\r\n]*? in (?:(\d+)m )?([0-9.]+)s', clean))

    def build_ms(matches):
        return round(sum(60 * int(m[1] or 0) + float(m[2]) for m in matches) * 1000)

    before_ms = after_ms = None
    if 'log' in command:
        first_test = re.search(r'^running \d+ tests?\s*$', clean, re.M)
        boundary = first_test.start() if first_test is not None else len(clean)
        before_ms = build_ms(m for m in builds if m.start() < boundary)
        after_ms = build_ms(m for m in builds if m.start() >= boundary)
    bodies = re.findall(r'test result: [^\r\n]*?finished in ([0-9.]+)s', output)
    summary = dict(name=command['name'], exitCode=command['exitCode'], elapsedMs=command.get('elapsedMs'),
                   cargoReportedBuildMs=build_ms(builds),
                   cargoReportedBeforeFirstTestMs=before_ms, cargoReportedAfterFirstTestMs=after_ms,
                   reportedTestBodyMs=round(sum(map(float, bodies))*1000))
    counts = re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; '
                        r'(\d+) measured; (\d+) filtered out;', output)
    summary['reportedTestCounts'] = [dict(status=status, passed=int(passed), failed=int(failed),
        ignored=int(ignored), measured=int(measured), filteredOut=int(filtered))
        for status, passed, failed, ignored, measured, filtered in counts]
    if 'testArrival' in command:
        summary['sequentialTestArrivals'] = summarize_test_arrivals(command, output.replace('\r\n', '\n'))
    if 'availableBytesBefore' in command or 'availableBytesAfter' in command:
        summary['diskFreeSpace'] = disk_free_space(command)
    return summary


def disk_free_space(record):
    before, after = record.get('availableBytesBefore'), record.get('availableBytesAfter')
    if any(value is not None and (type(value) is not int or value < 0) for value in (before, after)):
        raise ValueError('Invalid disk free-space measurement')
    return dict(beforeBytes=before, afterBytes=after,
                dropBytes=before-after if before is not None and after is not None else None)


def summarize(directory):
    files = verified_files(directory)
    report = json.loads(files['report.json'].decode('utf-8-sig'))
    commands = [summarize_command(command, files) for command in report['commands']]
    disk = disk_free_space(report.get('storage') or {})
    drops = [dict(name=c['name'], **c['diskFreeSpace']) for c in commands
             if (c.get('diskFreeSpace', {}).get('dropBytes') or 0) > 0]
    disk['largestDropsByCommand'] = sorted(drops, key=lambda row: row['dropBytes'], reverse=True)[:5]

    def total(field):
        values = [c[field] for c in commands]
        return sum(values) if all(type(v) is int and v >= 0 for v in values) else None

    elapsed_ms = total('elapsedMs')
    window_ms = None
    if elapsed_ms is not None and report['commands'] and all(
            isinstance(c.get('startedAt'), str) for c in report['commands']):
        starts = [datetime.fromisoformat(c['startedAt'].replace('Z', '+00:00')) for c in report['commands']]
        if any(start.utcoffset() is None for start in starts):
            raise ValueError('Command timestamps must include their timezone')
        ends = [start + timedelta(milliseconds=c['elapsedMs']) for start, c in zip(starts, report['commands'])]
        window_ms = round((max(ends) - min(starts)).total_seconds() * 1000)
    totals = dict(commandWindowMs=window_ms,
                  recordedCommandElapsedMs=elapsed_ms,
                  cargoReportedBuildMs=total('cargoReportedBuildMs'),
                  cargoReportedBeforeFirstTestMs=total('cargoReportedBeforeFirstTestMs'),
                  cargoReportedAfterFirstTestMs=total('cargoReportedAfterFirstTestMs'),
                  reportedTestBodyMs=total('reportedTestBodyMs'),
                  reportedDurationsAreAdditive=False)
    edges = defaultdict(lambda: dict(count=0, totalStepMs=0, maxStepMs=0, artifactHashBytes=None, artifactHashMs=None))
    spans = []
    for name, data in files.items():
        # The supervisor exports receiver timing once. Other case output files
        # can contain the same captured diagnostics; don't add those again.
        if name != 'shutdown-main-pipeline.log' and not name.endswith('-supervisor-stderr.log'):
            continue
        for line in data.decode('utf-8-sig', errors='replace').splitlines():
            if not line.startswith('WinBridge activation timing '):
                continue
            value = json.loads(line[len('WinBridge activation timing '):])
            key = (name, value.get('processId'), value['operation'], value['previousPhase'], value['phase'])
            if any(type(value[k]) is not int or value[k] < 0 for k in ('stepMs', 'elapsedMs')):
                raise ValueError('Invalid timing counter')
            edge = edges[key]
            edge['count'] += 1
            edge['totalStepMs'] += value['stepMs']
            edge['maxStepMs'] = max(edge['maxStepMs'], value['stepMs'])
            for output, field in [('artifactHashBytes', 'processArtifactHashBytesDelta'),
                                  ('artifactHashMs', 'processArtifactHashMsDelta')]:
                if field in value:
                    if type(value[field]) is not int or value[field] < 0:
                        raise ValueError('Invalid artifact timing counter')
                    edge[output] = (edge[output] or 0) + value[field]
            if value['phase'] == 'trace_end':
                spans.append(dict(log=name, processId=value.get('processId'), operation=value['operation'],
                                  elapsedMs=value['elapsedMs'], remainingMs=value['remainingMs']))
    ranked = [dict(log=k[0], processId=k[1], operation=k[2], previousPhase=k[3], phase=k[4], **v)
              for k, v in sorted(edges.items(), key=lambda item: item[1]['totalStepMs'], reverse=True)]
    nested_builds = []
    proof_bytes = files.get('candidate-health-actor-proof.json')
    if proof_bytes:
        proof = json.loads(proof_bytes.decode('utf-8-sig'))
        for case in proof.get('cases', []):
            build = case.get('beforeReplacement', {}).get('beforeMainExit', {}).get('duplicate', {}).get('build')
            if build:
                accepted, completed = build['spec']['acceptedAtMs'], build['updatedAtMs']
                if any(type(v) is not int or v < 0 for v in (accepted, completed)) or completed < accepted:
                    raise ValueError('Invalid durable compiler interval')
                nested_builds.append(dict(attemptId=build['spec']['attemptId'], phase=build['phase'],
                                          outcome=build['outcome'], acceptedToLastUpdateMs=completed-accepted))
    return dict(run=directory.name, passed=report['passed'], filesVerifiedTwice=len(files),
                reportSha256=hashlib.sha256(files['report.json']).hexdigest(), commands=commands,
                durationTotals=totals, diskFreeSpace=disk,
                completedSpans=spans, slowestEdges=ranked[:25], nestedCompilerIntervals=nested_builds,
                interpretation='Command elapsed is wall time; reported build/test times and nested spans overlap. '
                               'Before/after-first-test build times distinguish logged nested work; child builds '
                               'whose output is captured elsewhere may be absent. Split streams leave this ordering unknown. '
                               'Sequential test result intervals use stdout line arrival; buffering and scheduler '
                               'delays can shift intervals between tests. '
                               'Disk free-space changes include other activity on the same drive. '
                               'Command window requires recorded start times and excludes '
                               'preparation before the first command and cleanup after the last. '
                               'Do not add different timing operations or build and test-body totals as disjoint time. '
                               'Artifact counters cover artifact::pin in that process, not every platform hash. '
                               'Nested compiler intervals are durable wall-clock admission-to-completion observations, '
                               'including coordination/cleanup; they are inside the Main test body.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report_directory', type=Path)
    args = parser.parse_args()
    print(json.dumps(summarize(args.report_directory), ensure_ascii=False, indent=2))
