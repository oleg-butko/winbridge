#!/usr/bin/env python3
"""Bounded updater backups. Invoke on Windows through maintain-updater-archives.ps1."""
import argparse
from contextlib import closing
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import sqlite3
import stat
import sys
import time
import zipfile

KINDS = {'recovery': 1, 'history': 3, 'diagnostic': 3}
IMAGES = ('winbridge-worker.exe', 'winbridge-fixture.exe', 'winbridge-desktop.exe', 'winbridge-update.exe')
CONFIGS = ('winbridge-worker.local.json', 'winbridge-update.local.json', 'winbridge-desktop.local.json')
MARKER = 'archive.json'
SOURCE_ARCHIVE_FORMAT = 'winbridge-source-v1'
SOURCE_ARCHIVE_PREFIX = 'winbridge/'


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def save(path, value):
    with path.open('x', encoding='utf-8') as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.flush()
        os.fsync(stream.fileno())


def safe(path):
    for ancestor in (path, *path.parents):
        if ancestor.exists() and (ancestor.is_symlink() or
                getattr(ancestor.stat(follow_symlinks=False), 'st_file_attributes', 0) & 0x400):
            raise ValueError('Linked archive path: '+str(ancestor))


def relative(name):
    p = PurePosixPath(name)
    if (not name or p.is_absolute() or '\\' in name or ':' in name or
            any(s in ('', '.', '..') or s.endswith((' ', '.')) or
                re.fullmatch(r'(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?', s, re.I)
                for s in name.split('/'))):
        raise ValueError('Unsafe archive member')
    return p


def inventory(path):
    safe(path)
    result = []
    pending = [path]
    while pending:
        p = pending.pop()
        st = p.stat(follow_symlinks=False)
        if stat.S_ISLNK(st.st_mode) or getattr(st, 'st_file_attributes', 0) & 0x400:
            raise ValueError('Linked archive entry: '+str(p))
        if stat.S_ISDIR(st.st_mode):
            pending.extend(p.iterdir())
        elif stat.S_ISREG(st.st_mode):
            result.append((p.relative_to(path).as_posix() if p != path else '',
                           st.st_size, st.st_mtime_ns, st.st_ino))
        else:
            raise ValueError('Unsupported archive entry: '+str(p))
    return sorted(result)


def fingerprint(path):
    return hashlib.sha256(json.dumps([r for r in inventory(path) if not r[0].endswith("-shm")
                                          and not (r[0].endswith("-wal") and r[1] == 0)], separators=(',', ':')).encode()).hexdigest()


def backup(source, target, *, immutable=False):
    safe(source)
    # The readonly source may be live/WAL. backup() obtains a consistent snapshot.
    with closing(sqlite3.connect(source.as_uri()+'?mode=ro'+('&immutable=1' if immutable else ''), uri=True, timeout=10)) as src:
        with closing(sqlite3.connect(target)) as dst:
            deadline = time.monotonic()+120
            def progress(status, remaining, total):
                if time.monotonic() >= deadline:
                    raise TimeoutError('SQLite snapshot exceeded 120s; old backups preserved')
            src.backup(dst, pages=256, progress=progress)
            if dst.execute('PRAGMA integrity_check').fetchall() != [('ok',)]:
                raise ValueError('SQLite backup failed integrity check')
            dst.commit()
    # All handles MUST be closed before publishing/rotating the directory.
    probe = target.with_suffix(target.suffix+'.closed')
    target.rename(probe)
    probe.rename(target)


def no_credentials(value, location):
    if isinstance(value, dict):
        for key, item in value.items():
            normalized = re.sub('[^a-z0-9]', '', key.lower())
            if item and any(w in normalized for w in
                    ('password', 'secret', 'credential', 'privatekey', 'authtoken', 'apikey', 'accesstoken')):
                raise ValueError('Sensitive config requires an approved encrypted backup: '+location)
            no_credentials(item, location)
    elif isinstance(value, list):
        for item in value:
            no_credentials(item, location)


def copy(source, target):
    safe(source)
    target.parent.mkdir(parents=True, exist_ok=True)
    digest = sha(source)
    with source.open('rb') as src, target.open('xb') as dst:
        shutil.copyfileobj(src, dst)
    if sha(source) != digest or sha(target) != digest:
        raise ValueError('Backup source changed: '+str(source))


def publish(pending, destination, kind, **details):
    files = []
    for p in sorted(pending.rglob('*')):
        if p.is_file():
            files.append(dict(path=p.relative_to(pending).as_posix(), bytes=p.stat().st_size, sha256=sha(p)))
    save(pending/MARKER, dict(schemaVersion=1, kind='winbridge_retained_archive', category=kind,
                              createdAt=datetime.now(timezone.utc).isoformat(), files=files, **details))
    verify(pending)
    pending.rename(destination)
    verify(destination)
    return destination


def verify(directory):
    safe(directory)
    data = json.loads((directory/MARKER).read_text(encoding='utf-8'))
    if data['schemaVersion'] != 1 or data['kind'] != 'winbridge_retained_archive' or data['category'] not in KINDS:
        raise ValueError('Unknown retained archive marker')
    expected = {MARKER}
    if (directory/".keep").is_file():
        expected.add(".keep")
    for item in data['files']:
        name = str(relative(item['path']))
        if name in expected:
            raise ValueError('Duplicate archive member')
        expected.add(name)
        p = directory/name
        safe(p)
        if p.stat().st_size != item['bytes'] or sha(p) != item['sha256']:
            raise ValueError('Retained archive hash differs: '+str(p))
    actual = {r[0] for r in inventory(directory)}
    # Read-only SQLite connections can leave an empty WAL and a shared-memory
    # cache next to an otherwise unchanged consistent snapshot.
    for name in actual - expected:
        if name.endswith(('-wal', '-shm')):
            base = name[:-4]
            wal = directory/(base+'-wal')
            if (base in expected and base.endswith(('.sqlite', '.db'))
                    and (base+'-wal' in expected or not wal.exists() or wal.stat().st_size == 0)):
                actual.discard(name)
    if actual != expected:
        raise ValueError('Unexpected retained archive files')
    return data


def database_candidates(entry):
    # Keep top-level state, not duplicated health-worker/preimage databases.
    names = ('journal.sqlite', 'updates.sqlite', 'updater.sqlite', 'worker.sqlite', 'worker-current.sqlite',
             'worker-before.sqlite', 'updater-before.sqlite', 'updater-failed.sqlite', 'retired-updates.sqlite')
    result = []
    for parent in ('', 'state', 'update-state', 'databases', 'runtime/state', 'runtime/update-state'):
        for name in names:
            p = entry/parent/name
            if p.is_file():
                result.append(p)
    return result


def protected_entry(archives, value):
    try:
        p = Path(value)
        if not p.is_absolute():
            return None
        parts = p.relative_to(archives).parts
        return parts[0] if parts else '*'
    except (TypeError, ValueError):
        return None


def paths_in(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for item in value.values():
            yield from paths_in(item)
    elif isinstance(value, list):
        for item in value:
            yield from paths_in(item)


def config(root):
    runtime = root/'runtime'
    worker = json.loads((runtime/CONFIGS[0]).read_text(encoding='utf-8-sig'))
    updater = json.loads((runtime/CONFIGS[1]).read_text(encoding='utf-8-sig'))
    for name in CONFIGS:
        p = runtime/name
        if p.exists():
            no_credentials(json.loads(p.read_text(encoding='utf-8-sig')), name)
    return runtime, worker, updater


def verify_recovery_source(kit, expected):
    # A cancelled build may leave candidate sources in the workspace.
    # Only the installed manifest can identify a reusable recovery ZIP.
    entry = SOURCE_ARCHIVE_PREFIX + 'winbridge-source-manifest.json'
    with zipfile.ZipFile(kit/'source.zip') as z:
        raw = z.read(entry)
        if hashlib.sha256(raw).hexdigest() != expected:
            raise ValueError('Recovery source manifest differs from installed set')
        files = json.loads(raw.decode('utf-8-sig'))['files']
        names = [SOURCE_ARCHIVE_PREFIX + str(relative(item['path'])) for item in files]
        if len(set(names + [entry])) != len(names) + 1 or sorted(z.namelist()) != sorted(names + [entry]):
            raise ValueError('Recovery ZIP membership differs')
        for name, item in zip(names, files):
            with z.open(name) as member:
                if z.getinfo(name).file_size != item['bytes'] or hashlib.file_digest(member, 'sha256').hexdigest() != item['sha256']:
                    raise ValueError('Recovery ZIP content differs: '+name)


def make_recovery(root, archives, timestamp, runtime, updater):
    manifest_path = runtime/'winbridge-installed-set.json'
    manifest = json.loads(manifest_path.read_text(encoding='utf-8-sig'))
    if (manifest.get('kind') != 'winbridge_installed_set' or manifest.get('schemaVersion') != 1 or
            [a['name'] for a in manifest['artifacts']] != list(IMAGES)):
        raise ValueError('Installed set differs')
    for a in manifest['artifacts']:
        if sha(runtime/a['name']) != a['sha256'] or (runtime/a['name']).stat().st_size != a['bytes']:
            raise ValueError('Installed image differs: '+a['name'])
    source = Path(updater['sourceDirectory'])
    source_manifest = source/'winbridge-source-manifest.json'
    expected = manifest['artifacts'][0]['descriptor']['build']['sourceManifestSha256']
    current_source_matches = sha(source_manifest) == expected
    identity = hashlib.sha256(json.dumps([sha(manifest_path), expected,
        [(name, sha(runtime/name)) for name in CONFIGS if (runtime/name).exists()]], sort_keys=True).encode()).hexdigest()
    for existing in sorted(archives.glob('recovery-*'), reverse=True):
        if (existing/MARKER).is_file():
            data = verify(existing)
            if (data.get('installationFingerprint') == identity and
                    data.get('sourceArchiveFormat') == SOURCE_ARCHIVE_FORMAT):
                if not current_source_matches:
                    verify_recovery_source(existing, expected)
                    print('Archives: workspace differs, verified installed recovery ZIP', file=sys.stderr, flush=True)
                return existing
    if not current_source_matches:
        raise ValueError('Current source manifest differs from installed set')
    pending = archives/('.pending-recovery-'+timestamp)
    pending.mkdir()
    try:
        for name in (*IMAGES, 'winbridge-installed-set.json', *CONFIGS):
            if (runtime/name).exists():
                copy(runtime/name, pending/'runtime'/name)
        source_data = json.loads(source_manifest.read_text(encoding='utf-8-sig'))
        names = [str(relative(item['path'])) for item in source_data['files']]
        if len(names) != len(set(names)) or 'winbridge-source-manifest.json' in names:
            raise ValueError('Duplicate source manifest member')
        manifest_entry = SOURCE_ARCHIVE_PREFIX + 'winbridge-source-manifest.json'
        with zipfile.ZipFile(pending/'source.zip', 'x', zipfile.ZIP_DEFLATED, allowZip64=False) as z:
            z.write(source_manifest, manifest_entry)
            for item in source_data['files']:
                name = str(relative(item['path']))
                p = source/name
                safe(p)
                if p.stat().st_size != item['bytes'] or sha(p) != item['sha256']:
                    raise ValueError('Current source changed: '+name)
                if p.name.lower().startswith('.env'):
                    raise ValueError('Environment file cannot enter recovery source')
                z.write(p, SOURCE_ARCHIVE_PREFIX + name)
        with zipfile.ZipFile(pending/'source.zip') as z:
            if hashlib.sha256(z.read(manifest_entry)).hexdigest() != expected:
                raise ValueError('Source manifest changed while creating ZIP')
            for item in source_data['files']:
                with z.open(SOURCE_ARCHIVE_PREFIX + item['path']) as member:
                    if hashlib.file_digest(member, 'sha256').hexdigest() != item['sha256']:
                        raise ValueError('Source ZIP verification failed')
        backup(Path(json.loads((runtime/CONFIGS[0]).read_text(encoding='utf-8-sig'))['stateDirectory'])/'journal.sqlite', pending/'worker-history.sqlite')
        backup(runtime/'update-state/updates.sqlite', pending/'updater-history.sqlite')
        save(pending/'restore-policy.json', dict(mode='preserve-current-task-database-and-output',
            configsRequireCompatibilityCheck=True, installAuthority=False,
            verification='installed-image/source hashes; restoration not executed',
            installationId=manifest['installationId'], scopeSha256=manifest['scopeSha256']))
        return publish(pending, archives/('recovery-'+timestamp), 'recovery',
                       installationFingerprint=identity, sourceArchiveFormat=SOURCE_ARCHIVE_FORMAT)
    except BaseException:
        shutil.rmtree(pending)
        raise


def make_history(archives, timestamp, runtime, worker):
    pending = archives/('.pending-history-'+timestamp)
    pending.mkdir()
    try:
        backup(Path(worker['stateDirectory'])/'journal.sqlite', pending/'worker.sqlite')
        backup(runtime/'update-state/updates.sqlite', pending/'updater.sqlite')
        return publish(pending, archives/('history-'+timestamp), 'history')
    except BaseException:
        shutil.rmtree(pending)
        raise


def make_diagnostic(archives, timestamp, entry):
    ident = hashlib.sha256(entry.name.encode()).hexdigest()[:12]
    destination = archives/('diagnostic-'+timestamp+'-'+ident)
    pending = archives/('.pending-diagnostic-'+timestamp+'-'+ident)
    pending.mkdir()
    try:
        save(pending/'origin.json', dict(name=entry.name, fingerprint=fingerprint(entry)))
        for db in database_candidates(entry):
            wal = db.with_name(db.name+'-wal')
            backup(db, pending/('db-'+db.relative_to(entry).as_posix().replace('/', '--')),
                   immutable=not wal.exists() or wal.stat().st_size == 0)
        # Reports/logs directly in the archive or its log folder; no source trees,
        # private capability files, raw runtime or nested old update payloads.
        candidates = list(entry.glob('*')) + list((entry/'logs').glob('*'))
        for p in candidates:
            if (p.is_file() and p.suffix.lower() in ('.json', '.jsonl', '.log', '.txt') and
                    '.private' not in p.name.lower() and not p.name.endswith('.local.json') and
                    p.name not in (MARKER, 'test-control.json')):
                if p.suffix.lower() == '.json':
                    try:
                        no_credentials(json.loads(p.read_text(encoding='utf-8-sig')), p.name)
                    except (ValueError, UnicodeError):
                        continue
                # Plain logs can contain command arguments; only existing public
                # diagnostic artifacts belong here, never auth/key stores.
                copy(p, pending/('report-'+p.relative_to(entry).as_posix().replace('/', '--')))
        return publish(pending, destination, 'diagnostic', origin=entry.name)
    except BaseException:
        shutil.rmtree(pending)
        raise


def maintain(root, apply=False, protected=()):
    archives = root/'.winbridge/updater/archives'
    safe(archives)
    runtime, worker, updater = config(root)
    with closing(sqlite3.connect((runtime/'update-state/updates.sqlite').as_uri()+'?mode=ro', uri=True)) as db:
        if db.execute('SELECT COUNT(*) FROM updates WHERE active=1').fetchone()[0]:
            raise ValueError('Unfinished production update; archives preserved')
    pinned = set(protected)
    for value in paths_in([worker, updater]):
        name = protected_entry(archives, value)
        if name:
            pinned.add(name)
    if '*' in pinned:
        raise ValueError('Current configuration references the whole archive root')
    entries = [p for p in archives.iterdir() if p.name != 'retention.json']
    # Preflight EVERY tree before creating/deleting anything; reject links globally.
    print('Archives: checking '+str(len(entries))+' existing entries', file=sys.stderr, flush=True)
    before = {p.name: fingerprint(p) for p in entries}
    for p in entries:
        if p.is_dir() and (p/'.keep').exists():
            pinned.add(p.name)
    managed = {}
    legacy = []
    for p in entries:
        if p.name in pinned:
            continue
        if p.is_dir() and (p/MARKER).is_file():
            managed[p] = verify(p)
        else:
            legacy.append(p)
    timestamp = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ')
    selected = sorted((p for p in legacy if p.is_dir() and database_candidates(p)),
                      key=lambda p: (p.stat().st_mtime_ns, p.name), reverse=True)[:KINDS['diagnostic']]
    report = dict(schemaVersion=1, kind='updater_archive_retention', applied=False,
                  completed=False, policy=KINDS, protected=sorted(pinned), legacy=[p.name for p in legacy],
                  diagnosticOrigins=[p.name for p in selected], removed=[], kept=[])
    if not apply:
        return report
    print('Archives: creating/verifying recovery kit and journal snapshots', file=sys.stderr, flush=True)
    recovery = make_recovery(root, archives, timestamp, runtime, updater)
    history = make_history(archives, timestamp, runtime, worker)
    for p in selected:
        make_diagnostic(archives, timestamp, p)
    # Publish/verify ALL new snapshots first. Never prune on backup failure.
    managed = {p: verify(p) for p in archives.iterdir()
               if p.is_dir() and (p/MARKER).is_file() and p.name not in pinned}
    keep = {recovery, history}
    for category, count in KINDS.items():
        if category == "recovery":
            continue # Keep exactly the verified kit for the CURRENT installation.
        candidates = sorted((p for p, m in managed.items() if m['category'] == category),
                            key=lambda p: (managed[p]['createdAt'], p.name), reverse=True)
        keep.update(candidates[:count])
    expired = sorted(set(legacy) | (set(managed)-keep))
    report['kept'] = sorted(p.name for p in keep)
    report['applied'] = True
    report_path = archives/'retention.json'
    def checkpoint():
        temporary = archives/('.retention-'+timestamp+'.json')
        save(temporary, report)
        temporary.replace(report_path)
    checkpoint()
    for p in expired:
        print('Archives: rotating '+p.name, file=sys.stderr, flush=True)
        if p.name in before and fingerprint(p) != before[p.name]:
            raise ValueError('Archive changed before deletion: '+p.name)
        inventory(p)
        if p.is_dir():
            shutil.rmtree(p)
        else:
            p.unlink()
        report['removed'].append(p.name)
        checkpoint()
    report['completed'] = True
    checkpoint()
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--installation-root', type=Path, required=True)
    parser.add_argument('--apply', action='store_true')
    parser.add_argument('--protected-json', type=Path)
    args = parser.parse_args()
    if os.name == 'nt' and os.environ.get('WINBRIDGE_ARCHIVES_GUARDED') != '1':
        raise ValueError('Use maintain-updater-archives.ps1 for native process/lease guards')
    protected = json.loads(args.protected_json.read_text()) if args.protected_json else []
    print(json.dumps(maintain(args.installation_root, args.apply, protected), ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
