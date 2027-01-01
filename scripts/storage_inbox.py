"""Local Debian reminders. No implicit sweep or payload traversal."""
import argparse
from collections import Counter
from contextlib import ExitStack
import fcntl
from itertools import islice
import json
import os
import re
import sys
import stat
import subprocess
import time
from datetime import datetime, timezone

import agent_tmp as tmp
import storage_owners as ledger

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
            if name in (tmp.PREFIX[-1], ledger.LEDGER, ledger.TRANSFERS):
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--agent', type=ledger.agent)
    mode.add_argument('--legacy', action='store_true', help='explicit scan of unmanaged local .winbridge directories')
    parser.add_argument('--top', type=int, default=5, choices=range(21))
    args = parser.parse_args()
    try:
        response = legacy(tmp.ROOT, args.top) if args.legacy else inbox(tmp.ROOT, args.agent, args.top)
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        sys.exit(f'inbox failed: {exc}')
    print(json.dumps(response, separators=(',', ':')))
    if response.get('problems') or response.get('skipped'):
        sys.exit(2)


if __name__ == '__main__':
    main()
