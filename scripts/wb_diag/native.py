"""Projections of the native Windows measurement. No release validation."""
import re
import stat

from .common import (MIB, Snapshot, digest, label, number, parse, read_file, require,
                     script, utc_ms)


COVERAGE = 'commands-cargo-and-recorded-test-failures'


def verified(directory):
    marker = directory / 'report.ready.json'
    raw = read_file(marker, MIB)
    manifest = parse(raw)
    require(type(manifest['schemaVersion']) is int and manifest['schemaVersion'] == 1,
            'unsupported-ready')
    items = manifest['files']
    require(type(items) is list and 1 <= len(items) <= 512, 'invalid-manifest')
    total = 0
    names = set()
    for item in items:
        name = item['path']
        require(re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]{0,254}', name) and name not in names,
                'unsafe-manifest')
        names.add(name)
        info = (directory / name).lstat()
        require(stat.S_ISREG(info.st_mode) and info.st_size == number(item['bytes']),
                'invalid-artifact')
        total += info.st_size
        require(total <= 128 * MIB, 'report-too-large')
    require('report.json' in names, 'missing-report')
    # Reuse the runner's original double-read and SHA checks. Parse the same bytes.
    files = script('summarize-update-timings').verified_files(directory)
    require(raw == read_file(marker, MIB) and set(files) == names, 'source-changed')
    # Bind the returned bytes to *our* marker, even if a different complete
    # report briefly replaced it inside the reader's verification window.
    for item in items:
        require(digest(files[item['path']]) == item['sha256'], 'source-changed')
    return files, digest(raw)


def command_events(index, command, files, test_prefix=None):
    name = label(command['name'])
    code = command['exitCode']
    require(type(code) is int and -(2**31) <= code < 2**32)
    start = utc_ms(command.get('startedAt'))
    elapsed = number(command['elapsedMs'])
    row = dict(actor='runner', phase=name, level='error' if code else 'info', command=index,
               atMs=None if start is None else start + elapsed, elapsedMs=elapsed, exitCode=code)
    events = []
    # Only Cargo JSON has a typed severity. Plain stderr is not proof of failure.
    for key in ('stdout', 'stderr', 'log'):
        if key not in command:
            continue
        path = command[key]
        require(path in files and path != 'report.json', 'missing-command-log')
        if not path.endswith('.jsonl'):
            continue
        for line_no, line in enumerate(files[path].splitlines(), 1):
            line = line.removeprefix(b'\xef\xbb\xbf').lstrip()
            if not line.startswith(b'{') or b'compiler-message' not in line:
                continue
            msg = parse(line)
            if msg.get('reason') != 'compiler-message':
                continue
            level = msg['message'].get('level')
            if level not in ('warning', 'error', 'failure-note'):
                level = 'unknown'
            elif level == 'failure-note':
                level = 'info'
            events.append(dict(actor='cargo', phase=name, level=level, atMs=None,
                               command=index, stream=key, line=line_no))
            require(len(events) < 10000, 'too-many-events')
    if 'testArrival' in command:
        stream = 'stdout' if 'stdout' in command else 'log'
        output = files[command[stream]].decode('utf-8-sig', errors='replace').replace('\r\n', '\n')
        arrival = script('summarize-update-timings').summarize_test_arrivals(command, output)
        if arrival['status'] != 'observed':
            events.append(dict(actor='libtest', phase=name, command=index,
                               level='unknown', atMs=None, status='incomplete-arrivals'))
        else:
            for position, item in enumerate(command['testArrival']['results']):
                failed = item['outcome'] == 'FAILED'
                if failed or (test_prefix is not None and item['name'].startswith(test_prefix)):
                    require(re.fullmatch('[a-zA-Z0-9_:]{1,320}', item['name']), 'unsupported-test-name')
                    events.append(dict(actor='libtest', phase=name, command=index,
                                       level='error' if failed else 'info',
                                       test=item['name'], result=position, status=item['outcome'].lower(),
                                       atMs=None if start is None else start + item['atMs']))
    return row, events


def native(directory, test_prefix=None, *, test_phase=None):
    return project(directory, *verified(directory), test_prefix=test_prefix, test_phase=test_phase)


def project(directory, files, sha, *, test_prefix=None, test_phase=None):
    r = parse(files['report.json'])
    require(type(r['schemaVersion']) is int and r['schemaVersion'] == 1
            and r['kind'] == 'compiler_cache_native_measurement' and r['platform'] == 'windows'
            and r['validationMode'] in ('updater-dev', 'full')
            and type(r['passed']) is bool and r['runtimeApplied'] is False
            and r['endToEndUpdateValidated'] is False, 'unsupported-report')
    commands = r['commands']
    require(type(commands) is list and len(commands) <= 512)
    require(len({c['name'] for c in commands}) == len(commands), 'duplicate-command')
    rows, events = [], []
    for i, command in enumerate(commands):
        prefix = test_prefix if test_phase is None or command['name'] == test_phase else None
        row, messages = command_events(i, command, files, prefix)
        rows.append(row)
        events.extend(messages)
        events.append(row)
        require(len(events) <= 10000, 'too-many-events')
    failed = [row['phase'] for row in rows if row['exitCode']]
    if r['passed']:
        require(rows and not failed and not r.get('error')
                and not any(e['level'] == 'error' for e in events), 'contradictory-report')
    else:
        events.append(dict(actor='runner', phase='report', level='error', atMs=None))
    slow = sorted(rows, key=lambda c: -c['elapsedMs'])[:3]
    # The path is a locator only. A ready file cannot bind the controller task or source.
    run = directory.parent.name
    scope = dict(runDirectory=run if re.fullmatch(r'\d{8}-\d{6}-[0-9a-f]{8}', run) else None,
                 mode=r['validationMode'], evidence='manifest-only', releaseValidated=False)
    summary = dict(reportedPassed=r['passed'], runtimeApplied=False, endToEnd=False,
                   reportSha256=digest(files['report.json']), files=len(files), commands=len(rows),
                   failedCommands=len(failed), firstFailed=failed[:3],
                   slowestMs=[[c['phase'], c['elapsedMs']] for c in slow],
                   coverage=COVERAGE)
    if test_prefix is not None:
        scope['commandsWithArrivals'] = sum('testArrival' in c for c in commands)
        scope['incompleteArrivals'] = sum(e.get('status') == 'incomplete-arrivals' for e in events)
    phases = None
    if test_prefix == '':
        phases = {c['name'] for c in commands if 'testArrival' in c
                  and (test_phase is None or c['name'] == test_phase)}
    return Snapshot('windows-result', sha, scope, summary, events, arrival_phases=phases)
