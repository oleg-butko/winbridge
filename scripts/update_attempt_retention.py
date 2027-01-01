"""Rotate completed per-runtime update workspaces under the native owner lock."""
import argparse
from contextlib import closing
import json
import os
from pathlib import Path
import re
import shutil
import sqlite3
import stat
import sys

UUID = r'[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}'
SLOTS = ('runtime-test-205', 'runtime-test-204', 'runtime-test', 'runtime')
DIRECTORIES = {'archive', 'candidate', 'compiler', 'displaced-runtime', 'health',
               'prepared-runtime', 'previous-runtime', 'rollback-files',
               'source-transaction', 'supervisor'}


def checked(path):
    s = path.lstat()
    if stat.S_ISLNK(s.st_mode) or getattr(s, 'st_file_attributes', 0) & 0x400:
        raise ValueError(f'Linked path: {path}')
    return s


def journal(path, table):
    for suffix in ('', '-wal', '-shm', '-journal'):
        file = Path(str(path) + suffix)
        if not suffix or os.path.lexists(file):
            checked(file)
    with closing(sqlite3.connect(path.as_uri() + '?mode=ro', uri=True)) as db:
        rows = db.execute(f'SELECT id,phase,active FROM {table} ORDER BY rowid DESC').fetchall()
    if any(active != 0 for _, _, active in rows):
        raise ValueError(f'Active update in {table}')
    return {key: json.loads(phase) for key, phase, _ in rows}


def inspect_tree(path):
    """Validate the entire disposable attempt before unlinking any part of it."""
    total = 0
    pending = [path]
    while pending:
        directory = pending.pop()
        checked(directory)
        with os.scandir(directory) as items:
            for item in items:
                s = item.stat(follow_symlinks=False)
                if (item.name.casefold() == '.keep' or stat.S_ISLNK(s.st_mode)
                        or getattr(s, 'st_file_attributes', 0) & 0x400):
                    return None
                if stat.S_ISDIR(s.st_mode):
                    if directory == path and item.name not in DIRECTORIES:
                        return None
                    pending.append(Path(item.path))
                elif stat.S_ISREG(s.st_mode) and (s.st_nlink or os.lstat(item.path).st_nlink) == 1:
                    if directory == path and not re.fullmatch(
                            rf'state-backup-{UUID}\.(json|sqlite(-wal|-shm)?)', item.name):
                        return None
                    total += s.st_size
                else:
                    return None
    return total


def plan(runtime, protected):
    if runtime.name not in SLOTS:
        raise ValueError('Unknown runtime')
    update = runtime / 'update'
    for path in (runtime, update, runtime / 'state', runtime / 'update-state'):
        checked(path)
        if os.path.lexists(path / '.keep'):
            raise ValueError(f'Pinned: {path}')
    updates = journal(runtime / 'update-state/updates.sqlite', 'updates')
    leases = journal(runtime / 'state/journal.sqlite', 'worker_update_leases')
    recent = set(list(updates)[:3] + list(leases)[:3])
    recent.update([key for key in updates if updates[key] == 'committed'][:2])
    keep, candidates = {}, {}
    for p in sorted(update.iterdir()):
        key = p.name
        if not re.fullmatch(UUID, key) or not stat.S_ISDIR(checked(p).st_mode):
            continue
        if key in protected:
            keep[key] = 'referenced'
        elif key in recent:
            keep[key] = 'recent'
        elif leases.get(key) != 'released':
            keep[key] = 'no release receipt'
        elif key in updates and updates[key] not in ('committed', 'failed_before_cutover'):
            keep[key] = 'nonterminal'
        else:
            size = inspect_tree(p)
            if size is None:
                keep[key] = 'pinned, linked or unexpected content'
            else:
                candidates[key] = size
    return keep, candidates


def rotate(runtime, protected, apply=False):
    before = shutil.disk_usage(runtime).free
    keep, candidates = plan(runtime, protected)
    removed = []
    if apply:
        for key in candidates:
            path = runtime / 'update' / key
            current = inspect_tree(path)
            if current != candidates[key]:
                after = 'pinned, linked or unexpected content' if current is None else f'{current} bytes'
                raise ValueError(f'Attempt changed: {path}; planned {candidates[key]} bytes, recheck {after}')
            print(f'Rotating {runtime.name}/update/{key}', file=sys.stderr, flush=True)
            shutil.rmtree(path)
            removed.append(key)
    return dict(kind='update_attempt_retention', runtime=runtime.name, applied=apply,
                kept=keep, candidates=candidates, bytes=sum(candidates.values()),
                removed=removed, freeBefore=before, freeAfter=shutil.disk_usage(runtime).free,
                completed=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('runtime', type=Path)
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args()
    if os.name != 'nt' or os.environ.get('WINBRIDGE_ATTEMPTS_GUARDED') != str(args.runtime):
        parser.error('Use maintain-update-attempts.ps1')
    print(json.dumps(rotate(args.runtime, set(json.load(sys.stdin)), args.apply)))
