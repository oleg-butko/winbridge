"""Debian sender ledger. Never writes to the transfer root or authorizes removal."""
import argparse
from collections import Counter, defaultdict
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sys
import time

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


def preview(root, records, top):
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
        counts[status] += 1
        rows.append(dict(path=key, transfers=len(attempts), pending=pending, status=status,
                         payloadBytes=package['bytes'],
                         reviewUtc=datetime.fromtimestamp(due / 10**9, timezone.utc).isoformat() if due else None))
    rows.sort(key=lambda r: (-r['payloadBytes'], r['path']))
    return dict(registeredOnly=True, packages=len(rows), transfers=len(records), counts=dict(counts),
                reviewBytes=sum(r['payloadBytes'] for r in rows if r['status'] == 'review'),
                largest=rows[:top])


def execute(args):
    action = args.command
    root = args.root.absolute()
    scope = binding(args.root)
    with store.locked(action == 'issue', action in ('issue', 'record'),
                      namespace=store.TRANSFERS, nonblocking=True) as fd:
        records = store.events_by_id(fd)
        for events in records.values():
            tx.require(events[0]['root'] == scope, 'different shared root')
        if action == 'preview':
            return preview(root, records, args.top)
        if action == 'issue':
            ticket = tx.ticket(root, args.package, args.sender, args.reader)
            tx.require(ticket['transfer'] not in records, 'duplicate transfer id')
            store.publish(fd, dict(id=ticket['transfer'], revision=1, root=scope, ticket=ticket,
                                   at=time.time_ns()))
            return dict(ticket=ticket)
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
    try:
        print(json.dumps(dict(deletionAuthorized=False, **execute(parser.parse_args())), separators=(',', ':')))
    except (OSError, ValueError, KeyError, TypeError, RecursionError, OverflowError, AttributeError) as exc:
        sys.exit(f'transfer ledger: {exc}')


if __name__ == '__main__':
    main()
