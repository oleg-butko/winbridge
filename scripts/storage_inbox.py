"""Local Debian reminders. No implicit sweep or payload traversal."""
import argparse
from collections import Counter
from contextlib import ExitStack
import fcntl
from itertools import islice
import json
import os
import re
from pathlib import Path
import sys
import stat
import subprocess
import time
import tempfile
from datetime import datetime, timezone

import agent_tmp as tmp
import storage_owners as ledger
import storage_growth as snapshots

BRIEF_LIMIT = 256


def names(fd, limit):
    with os.scandir(fd) as stream:
        items = [item.name for item in islice(stream, limit + 1 if limit else None)]
    tmp.require(not limit or len(items) <= limit, 'limit')
    return sorted(items)


def scratch(root, agent, limit):
    rows = []
    with ExitStack() as stack:
        parent = stack.enter_context(tmp.directory(None, root))
        for part in (*tmp.PREFIX, agent):
            try:
                parent = stack.enter_context(tmp.directory(parent, part, private=part != '.winbridge'))
            except FileNotFoundError:
                return []
        fcntl.flock(parent, fcntl.LOCK_SH | fcntl.LOCK_NB)
        for name in names(parent, limit):
            if not re.fullmatch(tmp.JOB, name):
                rows.append(dict(status='unknown'))
                continue
            try:
                with tmp.directory(parent, name, private=True) as job:
                    _, _, row = tmp.job_state(job, agent, name)
                    rows.append(row)
            except (OSError, ValueError, RecursionError):
                rows.append(dict(status='invalid', id=name))
    return rows


def obligations(root, agent, limit):
    with ledger.locked(False, False, root=root, nonblocking=True) as fd:
        if fd is None:
            return []
        if limit:
            names(fd, limit)
        records = ledger.load(fd)
    now = ledger.now()
    rows = []
    for events in records.values():
        row = events[-1]
        if agent not in (row['owner'], row['recipient']):
            continue
        when = datetime.fromisoformat(row['reviewUtc'])
        if row['state'] == 'offered' or when <= now:
            rows.append(dict(id=row['id'], revision=row['revision'], state=row['state'],
                             due=when <= now, reviewUtc=row['reviewUtc'],
                             owner=row['owner'], recipient=row['recipient']))
    return sorted(rows, key=lambda row: (row['reviewUtc'], row['id']))


def overdue_transfers(root, agent, limit):
    with ledger.locked(False, False, root=root, namespace=ledger.TRANSFERS, nonblocking=True) as fd:
        if fd is None:
            return []
        if limit:
            names(fd, limit)
        records = ledger.events_by_id(fd)
    import transfer_ledger
    rows = []
    for events in records.values():
        ticket, _, state = transfer_ledger.replay(events)
        if (ticket['sender'] == agent and not state['allConfirmed']
                and time.time_ns() >= events[0]['at'] + transfer_ledger.WEEK):
            rows.append(dict(transfer=ticket['transfer'], waiting=state['waiting'], received=state['received']))
    return sorted(rows, key=lambda row: row['transfer'])


def inbox(root, agent, top=5, *, brief=False):
    result = local_queues(root, agent, top, brief=brief)
    try:
        notices = snapshots.growth_notices(root, agent)
        if notices:
            result['growth'] = notices
    except (OSError, ValueError, TypeError, KeyError, RecursionError, OverflowError, AttributeError):
        result['problems']['growth'] = 'unavailable'
    return result


def local_queues(root, agent, top, *, brief):
    ledger.agent(agent)
    result = dict(agent=agent, problems={}, deletionAuthorized=False)
    for key, reader in [('scratch', scratch), ('registry', obligations), ('transfers', overdue_transfers)]:
        try:
            rows = reader(root, agent, BRIEF_LIMIT if brief else None)
        except (BlockingIOError, tmp.Refused, OSError, ValueError, TypeError, KeyError,
                RecursionError, AttributeError, OverflowError) as exc:
            result['problems'][key] = ('busy' if isinstance(exc, BlockingIOError) else
                                       'limit' if isinstance(exc, tmp.Refused) and str(exc) == 'limit'
                                       else 'unavailable')
            continue
        if key == 'transfers':
            result[key] = dict(pending=len(rows), rows=rows[:top])
        elif key == 'scratch':
            counts = Counter(row['status'] for row in rows)
            rows.sort(key=lambda row: (row['status'] in ('waiting', 'held'), row.get('dueNs', 0)))
            pending = len(rows) - counts['held'] - counts['waiting']
            for row in rows[:top]:
                if 'dueNs' in row:
                    row['dueUtc'] = datetime.fromtimestamp(row.pop('dueNs') / 1e9, timezone.utc).isoformat()
            result[key] = dict(counts=dict(counts), pending=pending, rows=rows[:top])
        else:
            result[key] = dict(due=sum(r['due'] for r in rows),
                               offers=sum(r['state'] == 'offered' for r in rows),
                               pending=len(rows), rows=rows[:top])
    return result


def reminder(root, agent):
    data = inbox(root, agent, top=0, brief=True)
    parts = []
    for key, label in [('scratch', 'временные'), ('registry', 'реестр'), ('transfers', 'передачи')]:
        if key in data['problems']:
            parts.append(f"{label} {data['problems'][key]}")
        elif data[key]['pending']:
            parts.append(f"{label} {data[key]['pending']}")
    if 'growth' in data['problems']:
        parts.append('рост unavailable')
    for row in data.get('growth', []):
        if row['stale']:
            parts.append(row['zone'] + ' · обновить замер')
        elif row['newUnregistered'] or row['growingGroups']:
            signals = []
            if row['newUnregistered']:
                signals.append(f"без регистрации +{row['newUnregistered']}")
            if row['growingGroups']:
                signals.append(f"достигли порога {row['growingGroups']}")
            parts.append(row['zone'] + ' · ' + ', '.join(signals))
    if not parts:
        return ''
    return 'Хранение · ' + ', '.join(parts) + f' · python3 scripts/storage_inbox.py --agent {agent}'


def references(root):
    rev = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
    result = subprocess.run(['git', 'grep', '-I', '-i', '-h', '-F', '-e', '.winbridge/',
                             '-e', '.winbridge\\', rev, '--', 'docs/*.md'],
                            cwd=root, stdout=subprocess.PIPE)
    tmp.require(result.returncode in (0, 1), 'reference-check-failed')
    text = result.stdout.decode().lower().replace('\\', '/')
    return rev, set(re.findall(r'\.winbridge/([\w.-]+)', text))


def legacy(root, top):
    """Inspect unregistered top-level directories, never assume they are disposable."""
    rev, mentioned = references(root)
    rows = []
    skipped = Counter()
    now = time.time_ns()
    retained = {'controller-artifacts', 'controller-runtime-updates', 'releases', 'workflow-validation'}

    def walk(fd, data):
        here = os.fstat(fd)
        data['latest'] = max(data['latest'], here.st_mtime_ns, here.st_ctime_ns)
        for name in os.listdir(fd):
            key = name.lower()
            if key in tmp.PROTECTED or key.startswith('.env.') or key.endswith('.local.json') or \
                    re.search(r'\.(sqlite3?|db)(-|$)', key):
                data['protected'] = True
            try:
                info = os.stat(name, dir_fd=fd, follow_symlinks=False)
                if stat.S_ISDIR(info.st_mode):
                    with tmp.directory(fd, name) as child:
                        walk(child, data)
                elif stat.S_ISREG(info.st_mode):
                    data['files'] += 1
                    data['bytes'] += info.st_size
                    data['latest'] = max(data['latest'], info.st_mtime_ns, info.st_ctime_ns)
                else:
                    skipped['link' if stat.S_ISLNK(info.st_mode) else
                            'socket' if stat.S_ISSOCK(info.st_mode) else 'special'] += 1
                    data['skipped'] += 1
            except (OSError, ValueError, RecursionError):
                skipped['error'] += 1
                data['skipped'] += 1

    with tmp.directory(None, root) as repo, tmp.directory(repo, '.winbridge') as base:
        for name in os.listdir(base):
            if name in (tmp.PREFIX[-1], ledger.LEDGER, ledger.TRANSFERS, ledger.GROWTH):
                continue
            documented = name.lower() in mentioned
            data = dict(name=name, files=0, bytes=0, skipped=0, documented=documented,
                        protected=documented or name in retained, latest=0)
            try:
                info = os.stat(name, dir_fd=base, follow_symlinks=False)
                if stat.S_ISREG(info.st_mode):
                    continue
                with tmp.directory(base, name) as child:
                    walk(child, data)
            except (ValueError, OSError, RecursionError):
                skipped['error'] += 1
                data['skipped'] += 1
            age = (now - data.pop('latest')) // tmp.DAY
            data['ageDays'] = None if data['skipped'] else age
            if data['skipped']:
                status = 'incomplete'
            elif data['protected']:
                status = 'protected'
            else:
                status = 'review' if age >= 7 else 'recent'
            data['status'] = status
            rows.append(data)
    rows.sort(key=lambda r: (-r['bytes'], r['name']))
    return dict(deletionAuthorized=False, commit=rev, documented=sum(r['documented'] for r in rows),
                skipped=sum(skipped.values()), skippedByType=dict(skipped), directories=len(rows),
                categories={key: dict(groups=len(items), bytes=sum(r['bytes'] for r in items),
                                      largest=items[:top])
                            for key in ('review', 'protected', 'recent', 'incomplete')
                            if (items := [r for r in rows if r['status'] == key])})


CONTROLLER_JOB = re.compile(r'(wb-rel|wbmc|wb2[5-9]|wb3[0-3])-[a-z0-9_]{8}')


def controller_references(base, candidates):
    """Best-effort same-user Linux references. Absence is never proof of exit."""
    refs = {}
    errors = 0

    def note(target, kind):
        name = target.removeprefix(str(base) + '/').split('/', 1)[0]
        if target.startswith(str(base) + '/') and name in candidates:
            refs.setdefault(name, set()).add(kind)

    try:
        with open('/proc/net/unix', encoding='utf-8', errors='replace') as sockets:
            for line in sockets:
                fields = line.rstrip('\n').split(None, 7)
                if len(fields) == 8:
                    note(fields[-1], 'unix')
    except OSError:
        errors += 1
    for proc in Path('/proc').iterdir():
        if not proc.name.isdecimal():
            continue
        try:
            if proc.stat().st_uid != os.getuid():
                continue
            note(os.readlink(proc / 'cwd'), 'cwd')
            for link in (proc / 'fd').iterdir():
                try:
                    note(os.readlink(link), 'fd')
                except FileNotFoundError:
                    continue
        except (FileNotFoundError, ProcessLookupError):
            continue
        except OSError:
            errors += 1
    return refs, errors


def controller_inventory(base, top):
    base = base.absolute()
    tmp.require('..' not in base.parts and base.resolve() == base, 'unsafe temporary root')
    rows = []
    now = time.time_ns()
    with os.scandir(base) as stream:
        names = sorted(item.name for item in stream if CONTROLLER_JOB.fullmatch(item.name))
    refs, errors = controller_references(base, set(names)) if names else ({}, 0)
    for name in names:
        size = files = 0
        latest = 0
        signals = set(refs.get(name, ()))

        def walk(fd):
            nonlocal size, files, latest
            folder = os.fstat(fd)
            latest = max(latest, folder.st_ctime_ns, folder.st_mtime_ns)
            for item in os.listdir(fd):
                info = os.stat(item, dir_fd=fd, follow_symlinks=False)
                tmp.require(info.st_uid == os.getuid(), 'foreign file')
                latest = max(latest, info.st_mtime_ns, info.st_ctime_ns)
                key = item.lower()
                if key in tmp.PROTECTED or key.startswith('.env.') or key.endswith('.local.json'):
                    signals.add('protected')
                if re.search(r'\.(sqlite3?|db)(-|$)', key):
                    signals.add('database')
                if stat.S_ISDIR(info.st_mode):
                    with tmp.directory(fd, item) as child:
                        walk(child)
                elif stat.S_ISSOCK(info.st_mode):
                    signals.add('socket')
                else:
                    tmp.require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, 'unsupported entry')
                    size += info.st_size
                    files += 1

        try:
            with ExitStack() as stack:
                parent = os.open(base, os.O_DIRECTORY | os.O_NOFOLLOW)
                stack.callback(os.close, parent)
                fd = stack.enter_context(tmp.directory(parent, name, private=True))
                cfg = os.stat('controller.json', dir_fd=fd, follow_symlinks=False)
                tmp.require(stat.S_ISREG(cfg.st_mode), 'unknown controller')
                walk(fd)
                tmp.require(os.path.samestat(os.fstat(fd), (base / name).lstat()), 'changed')
            age = (now - latest) // tmp.DAY
            if refs.get(name):
                status = 'referenced'
            elif errors or age < 0:
                status = 'incomplete'
            elif signals:
                status = 'protected'
            else:
                status = 'review' if age >= 7 else 'recent'
        except (ValueError, OSError, RecursionError):
            status, age = 'incomplete', None
        rows.append(dict(name=name, status=status, ageDays=age, bytes=size, files=files, signals=sorted(signals)))
    rows.sort(key=lambda r: (-r['bytes'], r['name']))
    counts = Counter(row['status'] for row in rows)
    return dict(deletionAuthorized=False, groups=len(rows), observedBytes=sum(r['bytes'] for r in rows),
                counts=dict(counts), referenceErrors=errors, skipped=counts['incomplete'], largest=rows[:top])


def producers(root, top, kind=None, script=None, offset=0):
    """List syntactic allocation sites in tracked Python scripts without importing them."""
    import ast
    tmp.require(offset >= 0, 'negative offset')
    paths = subprocess.check_output(['git', 'ls-files', '-z', '--', 'scripts/*.py'], cwd=root)
    counts, rows, skipped = Counter(), [], []
    scanned = 0
    for raw in paths.split(b'\0'):
        if not raw:
            continue
        name = os.fsdecode(raw)
        if script and script != name:
            continue
        path = root / name
        try:
            if any(p.is_symlink() for p in [path, *path.parents]) or not path.is_file():
                raise ValueError('not a regular script')
            tree = ast.parse(path.read_bytes(), filename=name)
        except (SyntaxError, OSError, ValueError, RecursionError):
            skipped.append(name)
            continue
        scanned += 1
        calls = []
        for node in ast.walk(tree):
            if isinstance(node, ast.Call):
                func = node.func
                calls.append((getattr(func, 'attr', getattr(func, 'id', '')), node.lineno))
        has_cleanup = any(fn in ('rmtree', 'rmdir', 'cleanup') for fn, _ in calls)
        uses_tmp = any(isinstance(node, ast.ImportFrom) and node.module == 'agent_tmp'
                       or isinstance(node, ast.Import) and any(a.name == 'agent_tmp' for a in node.names)
                       for node in ast.walk(tree))
        for fn, line in calls:
            if fn not in ('mkdtemp', 'mkdir', 'makedirs', 'TemporaryDirectory') and not (
                    fn == 'allocate' and uses_tmp):
                continue
            counts[fn] += 1
            if not kind or fn == kind:
                rows.append(dict(script=name, line=line, call=fn, cleanupInFile=has_cleanup,
                                 agentTmpImport=uses_tmp))
    if script:
        tmp.require(scanned or skipped, 'unknown tracked Python script')
    rows.sort(key=lambda r: (r['call'] != 'mkdtemp', r['cleanupInFile'], r['script'], r['line']))
    return dict(deletionAuthorized=False, scanned=scanned, skipped=len(skipped), unreadable=skipped[:top],
                counts=dict(counts), matching=len(rows), rows=rows[offset:offset + top])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--agent', type=ledger.agent)
    mode.add_argument('--shared-status', type=ledger.agent)
    mode.add_argument('--trends', type=ledger.agent)
    parser.add_argument('--check-shared', type=Path)
    parser.add_argument('--max-age-hours', type=int)
    parser.add_argument('--min-periods', type=int)
    mode.add_argument('--controllers', action='store_true')
    mode.add_argument('--producers', action='store_true')
    parser.add_argument('--kind', choices=('mkdtemp', 'TemporaryDirectory', 'mkdir', 'makedirs', 'allocate'))
    parser.add_argument('--script')
    mode.add_argument('--refresh-shared', type=Path)
    mode.add_argument('--restore-notice', type=ledger.agent)
    mode.add_argument('--last-growth', type=ledger.agent)
    parser.add_argument('--reset-baseline', action='store_true')
    mode.add_argument('--growth', nargs=2, type=Path, metavar=('BEFORE', 'AFTER'))
    parser.add_argument('--notify', type=ledger.agent)
    parser.add_argument('--threshold-bytes', type=int)
    parser.add_argument('--offset', type=int, default=0)
    parser.add_argument('--only-new', action='store_true')
    mode.add_argument('--legacy', action='store_true', help='explicit scan of unmanaged local .winbridge directories')
    parser.add_argument('--top', type=int, default=5, choices=range(21))
    args = parser.parse_args()
    if (args.script or args.kind) and not args.producers:
        parser.error('--script and --kind require --producers')
    if args.check_shared and not args.agent:
        parser.error('--check-shared requires --agent')
    if args.max_age_hours is not None and not (args.shared_status or args.check_shared):
        parser.error('--max-age-hours requires --shared-status or --check-shared')
    if args.min_periods is not None and not args.trends:
        parser.error('--min-periods requires --trends')
    hours = 24 if args.max_age_hours is None else args.max_age_hours
    comparing = args.growth or args.refresh_shared or args.last_growth
    if args.offset and not (comparing or args.producers or args.trends):
        parser.error('--offset requires comparison, --trends or --producers')
    if args.threshold_bytes is not None and args.threshold_bytes <= 0:
        parser.error('--threshold-bytes must be positive')
    if ((args.only_new and not comparing) or
            (args.threshold_bytes is not None and not (comparing or args.trends or args.check_shared))):
        parser.error('growth filters require comparison')
    if args.notify and not (args.growth or args.refresh_shared):
        parser.error('--notify requires --growth or --refresh-shared')
    if args.refresh_shared and not args.notify:
        parser.error('--refresh-shared requires --notify AGENT')
    if args.reset_baseline and not args.refresh_shared:
        parser.error('--reset-baseline requires --refresh-shared')
    threshold = 100 * 1024 * 1024 if args.threshold_bytes is None else args.threshold_bytes
    try:
        if args.shared_status:
            saved = snapshots.local_shared(tmp.ROOT, args.shared_status)
            response = dict(deletionAuthorized=False, **snapshots.freshness(saved, hours))
        elif args.trends:
            response = snapshots.trend_report(
                snapshots.local_shared(tmp.ROOT, args.trends),
                2 if args.min_periods is None else args.min_periods,
                1 if args.threshold_bytes is None else args.threshold_bytes, args.top, args.offset)
        elif args.check_shared:
            try:
                check = snapshots.check_shared(tmp.ROOT, args.agent, args.check_shared, hours, args.top, threshold)
            except (OSError, ValueError, TypeError, KeyError, AttributeError, RecursionError, OverflowError) as exc:
                response = inbox(tmp.ROOT, args.agent, args.top)
                response['problems']['shared'] = 'busy' if isinstance(exc, BlockingIOError) else str(exc)[:160]
            else:
                response = inbox(tmp.ROOT, args.agent, args.top)
                response['shared'] = check
        elif args.restore_notice:
            response = snapshots.restore_notice(tmp.ROOT, args.restore_notice)
        elif args.controllers:
            response = controller_inventory(Path(tempfile.gettempdir()), args.top)
        elif args.producers:
            response = producers(tmp.ROOT, args.top, args.kind, args.script, args.offset)
        elif args.refresh_shared or args.last_growth:
            with ExitStack() as stack:
                if args.refresh_shared:
                    stack.enter_context(snapshots.scan_lock(tmp.ROOT, args.notify))
                response = snapshots.refresh_shared(
                    tmp.ROOT, args.notify or args.last_growth, args.refresh_shared,
                    args.top, threshold, args.only_new, args.offset, args.reset_baseline)
        elif args.growth:
            response = snapshots.growth(tmp.ROOT, *args.growth, args.top, threshold, args.only_new, args.offset)
            if args.notify:
                response['updated'] = snapshots.publish_growth(tmp.ROOT, args.notify, response)
        else:
            response = legacy(tmp.ROOT, args.top) if args.legacy else inbox(tmp.ROOT, args.agent, args.top)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, RecursionError, OverflowError, subprocess.SubprocessError) as exc:
        sys.exit(f'inbox failed: {exc}')
    print(json.dumps(response, separators=(',', ':')))
    if response.get('problems') or response.get('skipped') or response.get('referenceErrors'):
        sys.exit(2)


if __name__ == '__main__':
    main()
