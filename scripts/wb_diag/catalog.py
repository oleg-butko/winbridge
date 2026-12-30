"""Explicit local cache of small projections, never a fallback for unavailable evidence."""
from contextlib import closing, contextmanager
import os
from pathlib import Path
import re
import sqlite3
import stat
import time

from . import ROOT, cost, native, query
from .common import MIB, Snapshot, digest, encode, label, local_path, parse, require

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
            yield conn


def checksum(run, marker, mode, passed, data):
    return digest(encode([run, marker, mode, passed]).encode() + data)


def add(sources):
    require(1 <= len(sources) <= 32, 'invalid-budget')
    rows = []
    size = 0
    # Avoid keeping an SQLite write lock during HGFS verification.
    for source in sources:
        view, sample = cost.collect(source)
        run = view.scope['runDirectory']
        require(run and RUN.fullmatch(run), 'invalid-run-directory')
        data = encode(dict(summary=view.summary, events=view.events, sample=sample)).encode()
        size += len(data)
        require(len(data) <= 8 * MIB and size <= 32 * MIB, 'index-batch-too-large')
        mode, passed = view.scope['mode'], int(view.summary['reportedPassed'])
        rows.append((run, view.sha, time.time_ns() // 1000000, mode, passed,
                     checksum(run, view.sha, mode, passed, data), data))
    added = 0
    with database(write=True) as conn:
        for row in rows:
            prior = conn.execute('SELECT run,marker,checksum,data FROM snapshots WHERE run=? OR marker=?',
                                 row[:2]).fetchall()
            if prior:
                require(prior == [(row[0], row[1], row[5], row[6])], 'index-conflict')
            else:
                conn.execute('INSERT INTO snapshots VALUES (?,?,?,?,?,?,?)', row)
                added += 1
    return dict(added=added, unchanged=len(rows) - added, refs=['@' + r[0] for r in rows],
                live=False, releaseValidated=False)


def read(ref):
    run = ref[1:]
    require(ref.startswith('@') and RUN.fullmatch(run), 'invalid-run-reference')
    with database() as conn:
        row = conn.execute('SELECT marker,indexed_ms,mode,passed,checksum,data FROM snapshots WHERE run=?',
                           (run,)).fetchone()
    require(row, 'not-indexed')
    return decode(run, *row)


def decode(run, sha, stamp, mode, passed, expected, data):
    require(checksum(run, sha, mode, passed, data) == expected, 'index-corrupt')
    projection = parse(data)
    summary = projection['summary']
    sample = projection['sample']
    require(re.fullmatch('[a-f0-9]{64}', sha) and mode in ('full', 'updater-dev')
            and type(stamp) is int and passed in (0, 1) and summary['reportedPassed'] is bool(passed)
            and (sample is not None) == bool(passed), 'index-corrupt')
    scope = dict(runDirectory=run, mode=mode, evidence='local-index', releaseValidated=False,
                 indexedAtMs=stamp, sourceRechecked=False)
    return Snapshot('windows-result', sha, scope, summary, projection['events']), sample


def scan(conn, limit, before, failed=False):
    require(1 <= limit <= 32, 'invalid-budget')
    require(before is None or (before.startswith('@') and RUN.fullmatch(before[1:])),
            'invalid-run-reference')
    boundary = before[1:] if before else None
    return conn.execute('''SELECT run,marker,indexed_ms,mode,passed,checksum,data
                           FROM snapshots WHERE (?=0 OR passed=0) AND (? IS NULL OR run < ?)
                           ORDER BY run DESC LIMIT ?''', (int(failed), boundary, boundary, limit + 1))


def phase_outcomes(view, sample, phase):
    """Named outcomes plus the reason an absent name cannot be classified."""
    indexed = view.scope['evidence'] == 'local-index'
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
    if not indexed:
        return outcomes, None if view.scope['phaseHasArrivals'] else 'no-arrivals'
    if sample is None:
        return outcomes, 'failures-only'
    if phase not in sample['arrivals']:
        return {}, 'no-arrivals'
    return dict.fromkeys(sample['arrivals'][phase], 'ok'), 'no-indexed-outcome'


def test_history(phase, test, limit, before):
    label(phase)
    require(re.fullmatch('[a-zA-Z0-9_:]{1,320}', test), 'invalid-test-name')
    entries, counts = [], {}
    result = dict(phase=phase, test=test, runs=entries, countsByMode=counts, more=False,
                  evidence='local-index', live=False, sourceRechecked=False, releaseValidated=False)
    with database() as conn:
        for index, (run, *data) in enumerate(scan(conn, limit, before)):
            if index == limit:
                result.update(more=True, nextBefore=entries[-1]['ref'])
                break
            require(RUN.fullmatch(run), 'index-corrupt')
            view, sample = decode(run, *data)
            mode = view.scope['mode']
            outcomes, gap = phase_outcomes(view, sample, phase)
            outcome = outcomes.get(test, 'unknown')
            entry = dict(ref='@' + run, mode=mode, indexedAtMs=view.scope['indexedAtMs'],
                         reportedPassed=view.summary['reportedPassed'], outcome=outcome)
            if outcome == 'unknown':
                entry['reason'] = gap
            entries.append(entry)
            counts.setdefault(mode, dict(ok=0, failed=0, unknown=0))[outcome] += 1
    require(len(encode(result)) + 1 <= 8192, 'history-too-large')
    return result


def listing(limit, failed, before=None, filters=None):
    search = filters is not None and filters != ({}, None, None)
    entries = []
    result = dict(runs=entries, more=False, live=False, sourceRechecked=False)
    if search:
        result.update(scanned=0, excludedUnknownTime=0, unknownLevelInScope=0,
                      coverage=native.COVERAGE, releaseValidated=False)
    last = None
    with database() as conn:
        rows = scan(conn, limit, before, failed)
        for index, (run, marker, stamp, mode, passed, expected, data) in enumerate(rows):
            if index == limit:
                result['more'] = True
                break
            require(RUN.fullmatch(run), 'index-corrupt')
            entry = dict(ref='@' + run, mode=mode, reportedPassed=bool(passed), indexedAtMs=stamp)
            if search:
                view, _ = decode(run, marker, stamp, mode, passed, expected, data)
                require(view.summary['coverage'] == result['coverage'], 'index-corrupt')
                matches, unknown_time, unknown_level = query.select_events(view.events, *filters)
                if matches:
                    entry.update(matched=len(matches), first=matches[0])
                    # Reserve space for coverage, counters and the continuation boundary.
                    if len(encode(entries + [entry])) + 512 > 8192:
                        require(last is not None, 'catalog-entry-too-large')
                        result['more'] = True
                        break
                    entries.append(entry)
                result['scanned'] += 1
                result['excludedUnknownTime'] += unknown_time
                result['unknownLevelInScope'] += unknown_level
            else:
                require(mode in ('full', 'updater-dev') and passed in (0, 1)
                        and type(stamp) is int and checksum(run, marker, mode, passed, data) == expected,
                        'index-corrupt')
                entries.append(entry)
            last = entry['ref']
    if result['more']:
        result['nextBefore'] = last
    require(len(encode(result)) + 1 <= 8192, 'catalog-too-large')
    return result
