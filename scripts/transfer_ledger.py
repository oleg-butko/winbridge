"""Debian sender ledger. Only publish writes to the transfer root. Never authorizes removal."""
import argparse
from contextlib import ExitStack
import fcntl
import re
from collections import Counter, defaultdict
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import subprocess
import sys
import time

import agent_tmp
import storage_owners as store
import storage_transfers as tx
from storage_audit import directory_info

WEEK = 604800 * 10**9


def binding(root):
    tx.require('..' not in root.parts, 'unsafe-root')
    root = root.absolute()
    for parent in reversed(root.parents):
        directory_info(parent)
    info = directory_info(root)
    tx.require(not (store.ROOT / '.winbridge').is_relative_to(root)
               and not root.is_relative_to(store.ROOT / '.winbridge' / store.TRANSFERS),
               'ledger overlaps transfer root')
    return [str(root), info.st_dev, info.st_ino]


def replay(events):
    first = events[0]
    ticket = first['ticket']
    tx.validate(ticket)
    tx.require(first['id'] == ticket['transfer'], 'wrong transfer id')
    receipts = []
    last = 0
    for row in events:
        tx.require(type(row['at']) is int and row['at'] >= last and row['at'] > 0, 'invalid event time')
        last = row['at']
        if row['revision'] != 1:
            receipts.append(row['receipt'])
    return ticket, receipts, tx.receipt_status(ticket, receipts)


def pinned(root, key):
    path = root / key
    folder = path if key.startswith('deliveries/') else path.parent
    while True:
        try:
            (folder / '.keep').lstat()
            return True
        except FileNotFoundError:
            pass
        if folder == root:
            break
        folder = folder.parent
    if key.startswith('deliveries/'):
        return set(os.listdir(path)) != {'manifest.json', 'payload.zip', 'ready.json'}
    try:
        path.with_suffix('.zip.keep').lstat()
        return True
    except FileNotFoundError:
        return False


def owner_status(root, row):
    if not row:
        return 'unregistered'
    if row['pin']:
        return 'pinned'
    if row['state'] != 'released':
        return row['state']
    name = row['path']
    info = directory_info(root)
    scan = dict(errors=0, skipped=0, directoriesVisited=0)
    stamp = datetime.now(timezone.utc)
    rows = store.review.audit.live_rows(root / name, scan)
    entries = store.review.collect((([name] + parts, n, last) for parts, n, last in rows), True)
    if scan['errors'] or scan['skipped'] or not os.path.samestat(info, directory_info(root)):
        return 'incomplete'
    index = ('shared', stamp, {e.path: e for e in entries}, [info.st_dev, info.st_ino])
    check = store.check_index(row, index)
    if check != 'same-summary':
        return check
    return 'protected' if any(e.pin or e.state for e in entries) else 'released'


def export_ticket(root, args):
    tx.reader(args.sender)
    tx.require(1 <= len(args.reader) <= 64 and len(set(args.reader)) == len(args.reader), 'invalid-readers')
    for agent in args.reader:
        tx.reader(agent)
    tx.require(not root.is_relative_to(store.ROOT), 'export inside checkout')
    output = root / 'source-archives'
    output.mkdir(exist_ok=True)
    directory_info(output)
    cmd = [sys.executable, '-B', str(store.ROOT / 'scripts/export-source.py'),
           '--output-directory', str(output)]
    if args.include_built_ui:
        cmd.append('--include-built-ui')
    result = json.loads(subprocess.check_output(cmd, cwd=store.ROOT))
    path = Path(result['archivePath'])
    tx.require(path.parent == output and path.name == result['archive'], 'unexpected export path')
    ticket = tx.ticket(root, str(path.relative_to(root)), args.sender, args.reader)
    tx.require(all(ticket['package'][k] == result[k] for k in ('bytes', 'sha256')), 'export changed')
    return ticket, result


def fetch(root, args):
    ticket = tx.decode(tx.read(args.ticket))['ticket']
    tx.validate(ticket)
    tx.require(tx.reader(args.agent) in ticket['readers'], 'unknown-reader')
    package = ticket['package']
    key = package['path']
    tx.require(not root.is_relative_to(agent_tmp.ROOT), 'transfer root inside checkout')
    work = agent_tmp.allocate(args.agent, 'scratch', 'transfer-' + ticket['transfer'])
    part = work / 'payload.zip.part'
    final = work / 'payload.zip'
    try:
        with part.open('xb') as out:
            tx.inspect(root, key, copy_to=out, expected=package)
            out.flush()
            os.fsync(out.fileno())
        tx.require(tx.check_file(part).st_size == package['bytes']
                   and tx.read(part, digest=True) == package['sha256'], 'copy-mismatch')
        receipt = dict(ticket=ticket, reader=args.agent, phase='received')
        os.link(part, final)
        part.unlink()
    except Exception as exc:
        raise ValueError(f'held scratch {work}: {exc}') from exc
    return dict(receipt=receipt, scratch=dict(id=work.parent.name, copy=str(final)))


def preview(root, records, top, owners):
    decisions = {}
    groups = defaultdict(list)
    for events in records.values():
        t, _, state = replay(events)
        groups[t['package']['path'].casefold()].append((t, state, events[-1]['at']))
    counts = Counter()
    rows = []
    now = time.time_ns()
    for attempts in groups.values():
        package = attempts[0][0]['package']
        key = package['path']
        pending = sum(len(state['waiting']) + len(state['received']) for _, state, _ in attempts)
        last = max(at for _, _, at in attempts)
        group = key.split('/')[0].lower()
        tx.require(group in ('deliveries', 'source-archives'), 'unsupported group')
        if group not in decisions:
            decisions[group] = owner_status(root, owners.get(group))
        owner = decisions[group]
        due = None
        try:
            if any(t['package'] != package for t, _, _ in attempts):
                status = 'conflicting-identity'
            elif tx.inspect(root, key) != package:
                status = 'changed'
            elif pinned(root, key):
                status = 'protected'
            elif last > now:
                status = 'clock'
            elif pending:
                status = 'waiting-readers'
            else:
                due = last + WEEK
                status = 'review' if now >= due else 'retained'
        except (OSError, ValueError, KeyError, TypeError, RecursionError):
            status = 'unverified'
        if status == 'review' and owner not in ('unregistered', 'released'):
            status = 'owner-hold'
        counts[status] += 1
        rows.append(dict(path=key, ownerStatus=owner, transfers=len(attempts), pending=pending, status=status,
                         payloadBytes=package['bytes'],
                         reviewUtc=datetime.fromtimestamp(due / 10**9, timezone.utc).isoformat() if due else None))
    rows.sort(key=lambda r: (-r['payloadBytes'], r['path']))
    return dict(registeredOnly=True, packages=len(rows), transfers=len(records), counts=dict(counts),
                reviewBytes=sum(r['payloadBytes'] for r in rows if r['status'] == 'review'),
                largest=rows[:top])


def reconcile(root, records, args):
    registered = defaultdict(list)
    for events in records.values():
        ticket, _, state = replay(events)
        registered[ticket['package']['path'].casefold()].append((ticket, state))
    scan = dict(skipped=0, errors=0, directoriesVisited=0)
    found = defaultdict(list)
    for key, size, status, package in tx.scan_packages(root, scan):
        found[key.casefold()].append((key, size, status, package))
    counts, sizes, senders = Counter(), Counter(), Counter()
    rows = []
    for identity in sorted(registered.keys() | found.keys()):
        attempts = registered[identity]
        copies = found[identity]
        names = {t['sender'] for t, _ in attempts}
        sender = next(iter(names)) if len(names) == 1 else 'multiple' if names else 'unknown'
        if not copies:
            key = attempts[0][0]['package']['path']
            status = 'not-observed'
        elif len(copies) > 1:
            key, status = copies[0][0], 'ambiguous'
        else:
            key, _, status, package = copies[0]
            if status == 'verified':
                if not attempts:
                    status = 'unregistered'
                elif any(t['package'] != package for t, _ in attempts):
                    status = 'changed'
                elif all(s['allConfirmed'] for _, s in attempts):
                    status = 'confirmed'
                else:
                    status = 'pending'
        size = sum(item[1] for item in copies)
        zone = key.split('/')[0]
        counts[status] += 1
        sizes[zone + '/' + status] += size
        if status in ('pending', 'confirmed'):
            senders[sender] += size
        else:
            senders['unknown'] += size
        if args.status is None or status == args.status:
            rows.append(dict(path=key, status=status, bytes=size, transfers=len(attempts),
                             registeredSenders=sorted(names)))
    rows.sort(key=lambda r: (-r['bytes'], r['path']))
    return dict(scan=scan, partial=bool(scan['errors'] or scan['skipped']),
                counts=dict(counts), logicalBytes=dict(sizes), senderBytes=dict(senders),
                matching=len(rows), largest=rows[args.offset:args.offset + args.top])


def recover(root, args):
    ticket = tx.decode(tx.read(args.ticket))['ticket']
    tx.validate(ticket)
    tx.require(tx.reader(args.agent) in ticket['readers'], 'unknown-reader')
    with ExitStack() as stack:
        fd = stack.enter_context(agent_tmp.directory(None, agent_tmp.ROOT))
        for part in (*agent_tmp.PREFIX, args.agent):
            fd = stack.enter_context(agent_tmp.directory(fd, part, private=part != '.winbridge'))
        fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
        matches = []
        if args.scratch:
            tx.require(re.fullmatch(agent_tmp.JOB, args.scratch), 'invalid scratch id')
        for name in ([args.scratch] if args.scratch else sorted(os.listdir(fd))):
            if not re.fullmatch(agent_tmp.JOB, name):
                continue
            with agent_tmp.directory(fd, name, private=True) as job:
                owner = agent_tmp.identity(args.agent, name, job)
                _, snapshot, profile, label = agent_tmp.read(job, owner)
                if snapshot is not None or profile != 'scratch' or label != 'transfer-' + ticket['transfer']:
                    continue
                with agent_tmp.directory(job, 'work', private=True) as work:
                    if 'payload.zip' in os.listdir(work):
                        matches.append(name)
        tx.require(matches, 'no held copy for ticket')
        tx.require(len(matches) == 1, 'select --scratch from ' + ','.join(matches[:5]))
        name = matches[0]
        path = agent_tmp.ROOT.joinpath(*agent_tmp.PREFIX, args.agent, name, 'work', 'payload.zip')
        receipt = tx.receive(root, ticket, args.agent, path)
        return dict(receipt=receipt, scratch=dict(id=name, copy=str(path)))


def ledger_snapshot(scope):
    with store.locked(False, False, namespace=store.TRANSFERS, nonblocking=True) as fd:
        records = store.events_by_id(fd)
        for events in records.values():
            tx.require(events[0]['root'] == scope, 'different shared root')
        return records


def execute(args):
    action = args.command
    root = args.root.absolute()
    scope = binding(args.root)
    if action == 'recover':
        return recover(root, args)
    if action == 'fetch':
        return fetch(root, args)
    if action == 'reconcile':
        records = ledger_snapshot(scope)
        result = reconcile(root, records, args)
        tx.require(binding(root) == scope, 'shared root changed')
        result['ledgerChanged'] = records != ledger_snapshot(scope)
        result['partial'] |= result['ledgerChanged']
        return result
    issuing = action in ('issue', 'publish')
    with store.locked(issuing, issuing or action == 'record',
                      namespace=store.TRANSFERS, nonblocking=True) as fd:
        records = store.events_by_id(fd)
        for events in records.values():
            tx.require(events[0]['root'] == scope, 'different shared root')
        if action == 'preview':
            with store.locked(False, False, nonblocking=True) as owner_fd:
                owners = {e[-1]['path']: e[-1] for e in store.load(owner_fd).values()
                          if e[-1]['zone'] == 'shared'}
                return preview(root, records, args.top, owners)
        if issuing:
            extra = {}
            if action == 'publish':
                ticket, extra['export'] = export_ticket(root, args)
            else:
                ticket = tx.ticket(root, args.package, args.sender, args.reader)
            tx.require(ticket['transfer'] not in records, 'duplicate transfer id')
            store.publish(fd, dict(id=ticket['transfer'], revision=1, root=scope, ticket=ticket,
                                   at=time.time_ns()))
            return dict(ticket=ticket, **extra)
        if action == 'list':
            rows = []
            for events in records.values():
                t, _, state = replay(events)
                if args.package and args.package.casefold() != t['package']['path'].casefold():
                    continue
                rows.append(dict(transfer=t['transfer'], path=t['package']['path'], sender=t['sender'],
                                 **state))
            rows.sort(key=lambda r: (r['allConfirmed'], r['path'], r['transfer']))
            return dict(total=len(rows), rows=rows[:args.top])
        tx.require(args.transfer in records, 'unknown transfer')
        events = records[args.transfer]
        t, receipts, state = replay(events)
        if action == 'get':
            return dict(ticket=t)
        receipt = tx.decode(tx.read(args.receipt))['receipt']
        current = tx.status(root, t, [*receipts, receipt])
        if current != state:
            at = time.time_ns()
            tx.require(at >= events[-1]['at'], 'clock moved backwards')
            store.publish(fd, dict(id=args.transfer, revision=len(events)+1, at=at, receipt=receipt))
        return dict(updated=current != state, **current)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True)
    commands = parser.add_subparsers(dest='command', required=True)
    fetch_cmd = commands.add_parser('fetch')
    fetch_cmd.add_argument('--agent', required=True)
    fetch_cmd.add_argument('--ticket', type=Path, required=True)
    recover_cmd = commands.add_parser('recover')
    recover_cmd.add_argument('--agent', required=True)
    recover_cmd.add_argument('--ticket', type=Path, required=True)
    recover_cmd.add_argument('--scratch')
    audit = commands.add_parser('reconcile')
    audit.add_argument('--status')
    audit.add_argument('--offset', type=int, default=0)
    audit.add_argument('--top', type=int, choices=range(21), default=5)
    publish = commands.add_parser('publish')
    publish.add_argument('--sender', required=True)
    publish.add_argument('--reader', required=True, action='append')
    publish.add_argument('--include-built-ui', action='store_true')
    issue = commands.add_parser('issue')
    issue.add_argument('--package', required=True)
    issue.add_argument('--sender', required=True)
    issue.add_argument('--reader', required=True, action='append')
    for name in ('get', 'record'):
        cmd = commands.add_parser(name)
        cmd.add_argument('--transfer', required=True)
        if name == 'record':
            cmd.add_argument('--receipt', type=Path, required=True)
    for name in ('list', 'preview'):
        cmd = commands.add_parser(name)
        cmd.add_argument('--top', type=int, choices=range(21), default=5)
        if name == 'list':
            cmd.add_argument('--package')
    args = parser.parse_args()
    if getattr(args, 'offset', 0) < 0:
        parser.error('negative offset')
    try:
        print(json.dumps(dict(deletionAuthorized=False, **execute(args)), separators=(',', ':')))
    except (OSError, ValueError, KeyError, TypeError, RecursionError, OverflowError,
            AttributeError, subprocess.CalledProcessError) as exc:
        if args.command == 'publish':
            print('Check list and source-archives before retrying. Recover via get or issue.', file=sys.stderr)
        sys.exit(f'transfer ledger: {exc}')


if __name__ == '__main__':
    main()
