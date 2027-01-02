"""Explicit local cache of small projections, never a fallback for unavailable evidence."""
from contextlib import closing, contextmanager
import os
from pathlib import Path
import re
import sqlite3
import stat
import time

from . import ROOT, arrivals, native, query
from .common import TEST_NAME, MIB, Snapshot, digest, encode, label, local_path, parse, require

RUN = re.compile(r'[0-9]{8}-[0-9]{6}-[0-9a-f]{8}')
SCHEMA = """
CREATE TABLE IF NOT EXISTS snapshots (
    run TEXT PRIMARY KEY, marker TEXT NOT NULL UNIQUE, indexed_ms INTEGER NOT NULL,
    mode TEXT NOT NULL, passed INTEGER NOT NULL, checksum TEXT NOT NULL, data BLOB NOT NULL
) WITHOUT ROWID
"""


@contextmanager
def database(write=False):
    # Independent disposable DB per checkout. No shared folder or user-provided db path.
    require(not ROOT.is_relative_to(Path('/mnt/hgfs')), 'non-local-index')
    parent = ROOT / '.winbridge'
    directory = parent / 'diagnostics'
    if write:
        parent.mkdir(exist_ok=True)
        local_path(parent)
        directory.mkdir(mode=0o700, exist_ok=True)
    info = local_path(directory).stat()
    require(info.st_uid == os.getuid() and info.st_mode & 0o077 == 0 and info.st_dev == ROOT.stat().st_dev,
            'unsafe-index-directory')
    path = directory / 'reports-v1.sqlite3'
    if write:
        try:
            os.close(os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600))
        except FileExistsError:
            pass
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and info.st_uid == os.getuid()
            and info.st_mode & 0o077 == 0, 'unsafe-index-file')
    for suffix in ('-journal', '-shm', '-wal'):
        sidecar = path.with_name(path.name + suffix)
        require(not sidecar.is_symlink(), 'unsafe-index-file')
    uri = path.as_uri() + ('?mode=rw' if write else '?mode=ro')
    with closing(sqlite3.connect(uri, uri=True, timeout=3)) as conn:
        conn.execute('PRAGMA trusted_schema = OFF')
        conn.setlimit(sqlite3.SQLITE_LIMIT_LENGTH, 10 * MIB)
        with conn:
            if write:
                conn.execute('BEGIN IMMEDIATE')
                conn.execute(SCHEMA)
            else:
                conn.execute('BEGIN')
            yield conn


def checksum(run, marker, mode, passed, data):
    return digest(encode([run, marker, mode, passed]).encode() + data)


def add(sources, *, with_tests=False):
    from . import cost

    require(1 <= len(sources) <= 32, 'invalid-budget')
    rows = []
    details = []
    size = 0
    # Avoid keeping an SQLite write lock during HGFS verification.
    for source in sources:
        view, sample = cost.collect(source, with_tests=with_tests)
        if with_tests:
            extra = arrivals.pack(view)
            require(len(extra) <= 8 * MIB, 'index-batch-too-large')
            details.append(extra)
            size += len(extra)
        run = view.scope['runDirectory']
        require(run and RUN.fullmatch(run), 'invalid-run-directory')
        data = encode(dict(summary=view.summary, events=view.events, sample=sample)).encode()
        size += len(data)
        require(len(data) <= 8 * MIB and size <= 32 * MIB, 'index-batch-too-large')
        mode, passed = view.scope['mode'], int(view.summary['reportedPassed'])
        rows.append((run, view.sha, time.time_ns() // 1000000, mode, passed,
                     checksum(run, view.sha, mode, passed, data), data))
    added = extended = 0
    with database(write=True) as conn:
        if with_tests:
            conn.execute(arrivals.SCHEMA)
        for index, row in enumerate(rows):
            prior = conn.execute('SELECT run,marker,mode,passed,checksum,data FROM snapshots WHERE run=? OR marker=?',
                                 row[:2]).fetchall()
            if prior:
                require(prior == [row[:2] + row[3:]], 'index-conflict')
            else:
                conn.execute('INSERT INTO snapshots VALUES (?,?,?,?,?,?,?)', row)
                added += 1
            if with_tests:
                extended += arrivals.store(conn, row[0], row[5], details[index])
    result = dict(added=added, unchanged=len(rows) - added, refs=['@' + r[0] for r in rows],
                  live=False, releaseValidated=False)
    if with_tests:
        result['testDetailsAdded'] = extended
    return result


def run_name(ref):
    run = ref[1:]
    require(ref.startswith('@') and RUN.fullmatch(run), 'invalid-run-reference')
    return run


def lookup(conn, run):
    row = conn.execute('SELECT run,marker,indexed_ms,mode,passed,checksum,data FROM snapshots WHERE run=?',
                       (run,)).fetchone()
    require(row, 'not-indexed')
    return row


def read(ref, *, with_tests=False):
    run = run_name(ref)
    with database() as conn:
        return decode(*lookup(conn, run), tests_conn=conn if with_tests else None)


def decode(run, sha, stamp, mode, passed, expected, data, *, tests_conn=None):
    require(checksum(run, sha, mode, passed, data) == expected, 'index-corrupt')
    projection = parse(data)
    summary = projection['summary']
    sample = projection['sample']
    require(re.fullmatch('[a-f0-9]{64}', sha) and mode in ('full', 'updater-dev')
            and type(stamp) is int and passed in (0, 1) and summary['reportedPassed'] is bool(passed)
            and (sample is not None) == bool(passed), 'index-corrupt')
    scope = dict(runDirectory=run, mode=mode, evidence='local-index', releaseValidated=False,
                 indexedAtMs=stamp, sourceRechecked=False)
    view = Snapshot('windows-result', sha, scope, summary, projection['events'])
    if tests_conn is not None:
        arrivals.attach(tests_conn, view, expected)
    return view, sample


def validate_page(limit, before):
    require(1 <= limit <= 32, 'invalid-budget')
    require(before is None or (before.startswith('@') and RUN.fullmatch(before[1:])),
            'invalid-run-reference')


def scan(conn, limit, before, failed=False, *, missing=False):
    validate_page(limit, before)
    boundary = before[1:] if before else None
    sql = """SELECT run,marker,indexed_ms,mode,passed,checksum,data
             FROM snapshots WHERE (?=0 OR passed=0) AND (? IS NULL OR run < ?)"""
    if missing and arrivals.available(conn):
        sql += ' AND NOT EXISTS (SELECT 1 FROM test_arrivals WHERE test_arrivals.run=snapshots.run)'
    return conn.execute(sql + ' ORDER BY run DESC LIMIT ?', (int(failed), boundary, boundary, limit + 1))


def phase_outcomes(view, sample, phase):
    """Named outcomes plus the reason an absent name cannot be classified."""
    outcomes = {}
    command = False
    for event in view.events:
        if event['phase'] != phase:
            continue
        if event['actor'] == 'runner' and 'command' in event:
            command = True
        if event['actor'] != 'libtest':
            continue
        if event['status'] == 'incomplete-arrivals':
            return {}, 'incomplete-arrivals'
        name = event['test']
        require(name not in outcomes, 'duplicate-test-result')
        outcomes[name] = event['status']
    if not command:
        return {}, 'command-absent'
    if view.arrival_phases is not None:
        return outcomes, None if phase in view.arrival_phases else 'no-arrivals'
    if sample is None:
        return outcomes, 'failures-only'
    if phase not in sample['arrivals']:
        return {}, 'no-arrivals'
    return dict.fromkeys(sample['arrivals'][phase], 'ok'), 'no-indexed-outcome'


def test_history(phase, test, limit, before):
    label(phase)
    require(TEST_NAME.fullmatch(test), 'invalid-test-name')
    with database() as conn:
        result = history_page(conn, phase, test, limit, before)
    require(len(encode(result)) + 1 <= 8192, 'history-too-large')
    return result


def history_entry(counts, ref, mode, outcomes, gap, test):
    outcome = outcomes.get(test, 'unknown')
    entry = dict(ref=ref, mode=mode, outcome=outcome)
    if outcome == 'unknown':
        entry['reason'] = gap or 'name-absent'
    totals = counts.setdefault(mode, dict(ok=0, failed=0, unknown=0))
    totals[outcome] = totals.get(outcome, 0) + 1
    return entry


def history_page(conn, phase, test, limit, before, *, pinned=None):
    entries, counts = [], {}
    result = dict(phase=phase, test=test, runs=entries, countsByMode=counts, more=False,
                  evidence='local-index', live=False, sourceRechecked=False, releaseValidated=False)
    for index, (run, *data) in enumerate(scan(conn, limit, before)):
        if index == limit:
            result.update(more=True, nextBefore=entries[-1]['ref'])
            break
        require(RUN.fullmatch(run), 'index-corrupt')
        if pinned and pinned[0].scope['runDirectory'] == run:
            view, sample = pinned
        else:
            view, sample = decode(run, *data, tests_conn=conn)
        mode = view.scope['mode']
        outcomes, gap = phase_outcomes(view, sample, phase)
        entry = history_entry(counts, '@' + run, mode, outcomes, gap, test)
        entry.update(indexedAtMs=view.scope['indexedAtMs'], reportedPassed=view.summary['reportedPassed'])
        if view.arrival_phases is not None:
            entry['testDetails'] = True
        entries.append(entry)
    return result


def test_gap(view, phases):
    """Classify each scanned run once. Missing phases do not imply negative evidence."""
    if view.arrival_phases is None:
        return 'withoutTestDetails'
    selected = set(phases) if phases else view.arrival_phases
    if any(e.get('status') == 'incomplete-arrivals' and e['phase'] in selected for e in view.events):
        return 'incompleteArrivals'
    if not selected or not selected.issubset(view.arrival_phases):
        return 'withoutArrivals'


def search_scope(result, prefix):
    if prefix is not None:
        require(TEST_NAME.fullmatch(prefix), 'invalid-test-prefix')
        result.update(coverage='matching-verified-arrivals', withoutTestDetails=0,
                      withoutArrivals=0, incompleteArrivals=0)


def search_page(conn, rows, limit, filters, prefix, result, accept, *, observe=None):
    """Only advance past a matching run if the caller can fit it on this page."""
    last = None
    for index, (run, marker, stamp, mode, passed, expected, payload) in enumerate(rows):
        if index == limit:
            result.update(more=True, nextBefore=last)
            break
        require(RUN.fullmatch(run), 'index-corrupt')
        view, sample = decode(run, marker, stamp, mode, passed, expected, payload,
                              tests_conn=conn if prefix is not None else None)
        require(view.summary['coverage'] == native.COVERAGE, 'index-corrupt')
        events = view.events
        gap = None
        if prefix is not None:
            gap = test_gap(view, filters[0].get('phase'))
            events = ([e for e in events if e.get('test', '').startswith(prefix)]
                      if view.arrival_phases is not None else [])
        matches, untimed, unknown = query.select_events(events, *filters)
        if matches and not accept(view, matches):
            require(last is not None, 'catalog-entry-too-large')
            result.update(more=True, nextBefore=last)
            break
        if gap:
            result[gap] += 1
        if observe:
            # The base search must not see successes from the optional projection.
            if prefix is None:
                arrivals.attach(conn, view, expected)
            observe(view, sample)
        result['scanned'] += 1
        result['excludedUnknownTime'] += untimed
        result['unknownLevelInScope'] += unknown
        last = '@' + run


def list_refs(rows, limit, result):
    entries = result['runs']
    for index, (run, marker, stamp, mode, passed, expected, data) in enumerate(rows):
        if index == limit:
            result.update(more=True, nextBefore=entries[-1]['ref'])
            break
        require(RUN.fullmatch(run) and mode in ('full', 'updater-dev') and passed in (0, 1)
                and type(stamp) is int and checksum(run, marker, mode, passed, data) == expected,
                'index-corrupt')
        entries.append(dict(ref='@' + run, mode=mode, reportedPassed=bool(passed), indexedAtMs=stamp))


def listing(limit, failed, before=None, filters=None, *, prefix=None, missing=False):
    filters = filters or ({}, None, None)
    search = prefix is not None or filters != ({}, None, None)
    entries = []
    result = dict(runs=entries, more=False, live=False, sourceRechecked=False)
    if search:
        result.update(scanned=0, excludedUnknownTime=0, unknownLevelInScope=0,
                      coverage=native.COVERAGE, releaseValidated=False)
        search_scope(result, prefix)

    # encode uses compact ASCII JSON. Count brackets once and reserve 512 bytes
    # for the envelope, including coverage counters and a possible continuation.
    remaining = 8192 - 512 - 2

    def append(view, matches):
        nonlocal remaining
        scope = view.scope
        entry = dict(ref='@' + scope['runDirectory'], mode=scope['mode'],
                     reportedPassed=view.summary['reportedPassed'], indexedAtMs=scope['indexedAtMs'],
                     matched=len(matches), first=matches[0])
        size = len(encode(entry)) + bool(entries)
        if size > remaining:
            return False
        entries.append(entry)
        remaining -= size
        return True

    with database() as conn:
        rows = scan(conn, limit, before, failed, missing=missing)
        if search:
            search_page(conn, rows, limit, filters, prefix, result, append)
        else:
            list_refs(rows, limit, result)
    require(len(encode(result)) + 1 <= 8192, 'catalog-too-large')
    return result
