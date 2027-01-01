"""Read the existing local check-updater.py output, without guessing process state."""
from hashlib import sha256
from io import BytesIO
from json import JSONDecodeError
import os
import re
import stat
import time

from .common import TEST_NAME, MIB, Snapshot, digest, encode, number, parse, read_file, require

NAME = re.compile(r'[a-z][a-z0-9:_-]{0,95}')
RESULT = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;')
OUTCOME = re.compile(r'^test (' + TEST_NAME.pattern + r') \.\.\. (FAILED|ok|ignored)(?:,.*)?$')
SLOW = re.compile(r'^test (' + TEST_NAME.pattern + r') has been running for over ([0-9]{1,9}) seconds$')
SIGNAL = re.compile(r'^(warning|error)(?:\[([A-Za-z0-9_-]{1,48})\])?:')


def log_events(name, raw, test_prefix=None):
    for line_no, data in enumerate(BytesIO(raw), 1):
        if not data.startswith((b'test ', b'warning', b'error')):
            continue
        line = data.rstrip(b'\r\n').decode('utf-8', 'replace')
        outcome = OUTCOME.match(line)
        slow = SLOW.match(line)
        signal = SIGNAL.match(line)
        counts = RESULT.match(line)
        if outcome:
            failed = outcome[2] == 'FAILED'
            if failed or (test_prefix is not None and outcome[1].startswith(test_prefix)):
                yield dict(actor='libtest', level='error' if failed else 'info', status=outcome[2].lower(),
                           phase=name, line=line_no, atMs=None, test=outcome[1])
        elif slow:
            yield dict(actor='libtest', level='warning', status='slow-test', phase=name, line=line_no,
                       atMs=None, test=slow[1], overSeconds=int(slow[2]))
        elif counts:
            yield dict(actor='libtest', level='info' if counts[1] == 'ok' else 'error',
                       phase=name, line=line_no, atMs=None, status='test-result',
                       passed=number(int(counts[2])), failed=number(int(counts[3])),
                       ignored=number(int(counts[4])))
        elif signal:
            # A log prefix is a hint. Never use it to set the runner's verdict.
            yield dict(actor='log', level=signal[1], phase=name, line=line_no,
                       atMs=None, status='line-prefix', code=signal[2])


def log_snapshot(path, test_prefix=None):
    """Inspect a single runner log without assuming the process is still alive."""
    require(local_run(path.parent) and NAME.fullmatch(path.stem), 'invalid-local-log')
    origin = directory_id(path.parent)
    raw = read_file(path, 16 * MIB)
    require(directory_id(path.parent) == origin, 'source-changed')
    complete = raw.rfind(b'\n') + 1
    events = []
    for event in log_events(path.stem, raw[:complete], test_prefix):
        events.append(event)
        require(len(events) <= 10000, 'too-many-events')
    stamp = digest(encode([origin, path.name, digest(raw)]).encode())
    scope = dict(evidence='log-markers-only', releaseValidated=False, phase=path.stem,
                 incompleteTail=complete != len(raw))
    return Snapshot('local-log', stamp, scope, dict(reportedPassed=None, bytes=len(raw),
                    coverage='complete-lines-only'), events)


def read_plan(path):
    raw = read_file(path, 4 * MIB)
    r = parse(raw)
    require(type(r['schemaVersion']) is int and r['schemaVersion'] == 1
            and r['kind'] == 'updater_development_checks' and r['platform'] == 'local'
            and r['mode'] in ('updater-dev', 'full') and type(r['passed']) is bool
            and r['endToEndUpdateValidated'] is False, 'unsupported-local-report')
    names = [c['name'] for c in r['commands']]
    results = r['results']
    require(0 < len(names) <= 512 and len(set(names)) == len(names)
            and all(NAME.fullmatch(n) for n in names), 'invalid-local-plan')
    require([c['name'] for c in results] == names[:len(results)], 'unexpected-results')
    blocked = r.get('blockedBefore')
    if blocked is not None:
        require(names[len(results):len(results)+1] == [blocked], 'invalid-blocked-command')
    if r['passed']:
        require(len(results) == len(names) and not blocked and all(c['exitCode'] == 0 for c in results),
                'contradictory-report')
    for command in results:
        code = command['exitCode']
        require(type(code) is int and -(2**31) <= code < 2**31)
        number(command['elapsedMs'])
    return raw, r


def report(path):
    raw, r = read_plan(path)
    results = r['results']
    blocked = r.get('blockedBefore')
    events, missing = [], []
    size = 0
    identity = sha256(raw)
    for i, command in enumerate(results):
        name = command['name']
        code = command['exitCode']
        log = path.parent / (name + '.log')
        try:
            data = read_file(log, 16 * MIB)
        except FileNotFoundError:
            missing.append(name)
            events.append(dict(actor='log', level='unknown', status='missing', phase=name, atMs=None))
            identity.update(b'missing')
        else:
            size += len(data)
            require(size <= 64 * MIB, 'logs-too-large')
            identity.update(sha256(data).digest())
            for event in log_events(name, data):
                events.append(event)
                require(len(events) <= 10000, 'too-many-events')
        events.append(dict(actor='runner', command=i, phase=name, exitCode=code, atMs=None,
                           level='error' if code else 'info', elapsedMs=command['elapsedMs']))
    require(raw == read_file(path, 4 * MIB), 'source-changed')
    if not r['passed']:
        events.append(dict(actor='runner', level='error', status='blocked' if blocked else 'failed',
                           phase=blocked or 'report', atMs=None))
    scope = dict(evidence='local-report-no-manifest', mode=r['mode'], releaseValidated=False,
                 missingLogs=len(missing))
    slow = sorted(results, key=lambda c: -c['elapsedMs'])[:3]
    summary = dict(reportedPassed=r['passed'], planned=len(r['commands']), commands=len(results),
                   blockedBefore=blocked, endToEnd=False, firstMissing=missing[:3],
                   firstFailed=[c['name'] for c in results if c['exitCode']][:3],
                   slowestMs=[[c['name'], c['elapsedMs']] for c in slow], coverage='results-and-log-markers')
    return Snapshot('local-result', identity.hexdigest(), scope, summary, events)


def local_run(path):
    return path.is_dir() and re.fullmatch(r'local-[A-Za-z0-9_-]{1,100}', path.name)


def directory_id(directory):
    info = directory.lstat()
    require(stat.S_ISDIR(info.st_mode), 'unsafe-directory')
    return digest(encode([str(directory.absolute()), info.st_dev, info.st_ino]).encode())


def observe(directory):
    origin = directory_id(directory)
    path = directory / 'report.json'
    if path.exists():
        result = report(path)
        require(directory_id(directory) == origin, 'source-changed')
        return result
    require(not path.is_symlink(), 'unsafe-file')
    logs = []
    for log in directory.glob('*.log'):
        require(NAME.fullmatch(log.stem), 'invalid-local-log')
        info = log.lstat()
        require(stat.S_ISREG(info.st_mode), 'unsafe-file')
        logs.append((info.st_mtime_ns, log.stem, info.st_size))
        require(len(logs) <= 512, 'too-many-files')
    require(directory_id(directory) == origin, 'source-changed')
    logs.sort()
    names = digest(encode(sorted(name for _, name, _ in logs)).encode())
    events = [dict(actor='log', phase=name, status='file-seen', level='unknown',
                   atMs=stamp // 1000000, bytes=size) for stamp, name, size in logs]
    return Snapshot('local-partial', digest(encode(logs).encode()),
                    dict(evidence='file-metadata-only', releaseValidated=False),
                    dict(reportedPassed=None, changeToken=f'{origin}.{len(logs)}.{names}',
                         files=len(logs), newestLog=logs[-1][1] if logs else None,
                         coverage='file-mtimes-no-report'), events)


def wait(directory, seconds, after, *, until_report=False):
    """Bounded wait for a new log name or a report. Byte growth never renews the budget."""
    require(0 <= seconds <= 900, 'invalid-timeout')
    require(local_run(directory), 'local-directory-required')
    original = directory.lstat()
    if after is not None:
        origin, count, fingerprint = after.split('.')
        require(origin == directory_id(directory), 'different-attempt')
        require(re.fullmatch('[0-9]{1,3}', count) and int(count) <= 512
                and re.fullmatch('[0-9a-f]{64}', fingerprint), 'invalid-baseline')
    deadline = time.monotonic() + seconds
    previous = None
    while True:
        try:
            snapshot = observe(directory)
        except (JSONDecodeError, UnicodeDecodeError):
            # check-updater opens report.json exclusively, then streams the JSON.
            # Allow one short retry on that file only, never renew the deadline.
            path = directory / 'report.json'
            partial = path.lstat()
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise
            time.sleep(min(0.1, remaining))
            require(os.path.samestat(partial, path.lstat()), 'source-changed')
            snapshot = observe(directory)
            require(os.path.samestat(partial, path.lstat()), 'source-changed')
        require(os.path.samestat(original, directory.lstat()), 'source-changed')
        if snapshot.kind == 'local-result':
            return 'report', snapshot
        names = {e['phase'] for e in snapshot.events}
        if previous is None:
            changed = after is not None and after != snapshot.summary['changeToken']
            if changed:
                require(len(names) > int(count), 'log-set-changed')
        else:
            require(previous.issubset(names), 'log-disappeared')
            changed = previous != names
        if changed and not until_report:
            return 'new-log', snapshot
        previous = names
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            return ('timeout' if until_report else 'unchanged'), snapshot
        time.sleep(min(1, remaining))
