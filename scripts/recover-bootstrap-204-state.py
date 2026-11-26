"""One-off consistent archive/verification for recovery9038; no live DB writes."""
import contextlib
import hashlib
import json
import os
import shutil
from pathlib import Path
import sqlite3
import sys

ROOT = Path(r'K:\_proj-26\winbridge')
UPDATE = '9038f0f0-4134-4e7d-8592-ae0c4e7dccbd'
INSTALLATION = 'ba610a3a-a384-42cb-913e-e5aac3a7f16c'
SCOPE = '2e9ea5f8c20b6a988f76968fb850bf323e390d7fd2800b10a7a2526177bf61f2'
INCARNATION = '48f843d5-a748-457f-bd7b-a4cb9da56a94'


def require(value, message):
    if not value:
        raise RuntimeError(message)


def sha(path):
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def ro(path):
    return sqlite3.connect(path.resolve().as_uri() + '?mode=ro', uri=True)


def save(path, value):
    with path.open('x', encoding='utf-8') as stream:
        json.dump(value, stream, indent=2, ensure_ascii=False)
        stream.flush()
        os.fsync(stream.fileno())


def backup(source, target):
    # Reserve the destination without overwriting a prior archive. SQLite,
    # rather than copying journal/WAL files, produces the consistent snapshot.
    with target.open('xb'):
        pass
    with contextlib.closing(ro(source)) as original, contextlib.closing(sqlite3.connect(target)) as copy:
        original.backup(copy)
        require(copy.execute('PRAGMA quick_check').fetchall() == [('ok',)], 'Backup integrity failed')
        copy.execute('PRAGMA journal_mode=DELETE')


def row_hash(row):
    digest = hashlib.sha256()
    for value in row:
        data = value if isinstance(value, bytes) else json.dumps(value, ensure_ascii=False).encode()
        digest.update(b'b' if isinstance(value, bytes) else b'j')
        digest.update(len(data).to_bytes(8, 'little'))
        digest.update(data)
    return digest.hexdigest()


def history(path):
    with contextlib.closing(ro(path)) as database:
        database.execute('BEGIN')
        incarnation = database.execute('SELECT incarnation FROM journal_authority WHERE singleton=1').fetchone()[0]
        tasks = {row[0]: row_hash(row) for row in database.execute('SELECT * FROM tasks ORDER BY id')}
        output = {f'{row[0]}:{row[1]}': row_hash(row) for row in database.execute('SELECT * FROM output ORDER BY task,sequence')}
        active = {}
        for table in ('tasks', 'imports', 'workflows', 'applications'):
            terminal = ('stopped', 'exited', 'failed', 'indeterminate') if table == 'applications' else ('succeeded', 'failed', 'cancelled', 'interrupted', 'indeterminate')
            placeholders = ','.join('?' for _ in terminal)
            active[table] = database.execute(
                "SELECT count(*) FROM " + table + " WHERE coalesce(json_extract(record,'$.status'),'') NOT IN (" + placeholders + ")", terminal
            ).fetchone()[0]
    return dict(incarnation=incarnation, tasks=tasks, output=output, active=active)


def run(mode, archive):
    require(archive.parent.resolve() == (ROOT / '.winbridge/updater/archives').resolve(), 'Different archive namespace')
    runtime = ROOT / 'runtime'
    worker = runtime / 'state/journal.sqlite'
    updater = runtime / 'update-state/updates.sqlite'
    if mode == 'archive':
        needed = sum(path.stat().st_size for path in (worker, updater, Path(str(worker) + '-wal'), Path(str(updater) + '-wal')) if path.exists())
        require(shutil.disk_usage(archive.parent).free > needed + 6 * 1024**3, 'Insufficient free space for consistent archives and reserve')
        archive.mkdir(exist_ok=False)
        with contextlib.closing(ro(updater)) as database:
            database.execute('BEGIN')
            info = database.execute('SELECT installation,scope,epoch FROM installation WHERE singleton=1').fetchone()
            require(info == (INSTALLATION, SCOPE, 10), 'Original updater identity/epoch changed')
            root = json.loads(database.execute('SELECT record FROM updates WHERE id=?', (UPDATE,)).fetchone()[0])
            require(root['phase'] == 'requested' and root['revision'] == 0, 'Original root changed')
        backup(worker, archive / 'worker.sqlite')
        backup(updater, archive / 'updates.sqlite')
        baseline = history(archive / 'worker.sqlite')
        require(baseline['incarnation'] == INCARNATION, 'Different worker journal')
        save(archive / 'history-baseline.json', baseline)
        result = dict(updateId=UPDATE, installationId=INSTALLATION, scopeSha256=SCOPE,
                      workerBackupSha256=sha(archive / 'worker.sqlite'), updaterBackupSha256=sha(archive / 'updates.sqlite'),
                      originalTaskCount=len(baseline['tasks']), originalOutputRows=len(baseline['output']), consistentBackup=True)
        save(archive / 'archive-ready.json', result)
    elif mode in ('idle', 'verify'):
        current = history(worker)
        require(current['incarnation'] == INCARNATION, 'Different worker journal')
        if mode == 'idle':
            require(not any(current['active'].values()), 'Accepted work still exists; no stop permitted')
            result = dict(idle=True, active=current['active'])
        else:
            baseline = json.loads((archive / 'history-baseline.json').read_text())
            for table in ('tasks', 'output'):
                for key, value in baseline[table].items():
                    require(current[table].get(key) == value, f'Historical {table} changed: {key}')
            result = dict(passed=True, originalTasksVerified=len(baseline['tasks']),
                          originalOutputRowsVerified=len(baseline['output']), currentTaskCount=len(current['tasks']))
            save(archive / 'history-verified.json', result)
    else:
        raise ValueError('archive, idle or verify required')
    print(json.dumps(result))


if __name__ == '__main__':
    require(len(sys.argv) == 3, 'Use MODE ARCHIVE')
    run(sys.argv[1], Path(sys.argv[2]))
