"""Debian-local, advisory responsibility ledger for storage_review snapshots."""
import argparse
from collections import Counter
from contextlib import contextmanager
from datetime import datetime, timedelta, timezone
import fcntl
import hashlib
import json
import os
from pathlib import Path, PureWindowsPath
import re
import secrets
import stat
import subprocess
import sys

from agent_tmp import directory, require
import storage_review as review

ROOT = Path(__file__).resolve().parents[1]
LEDGER = 'storage-owners-v1'
TRANSFERS = 'storage-transfers-v1'
GROWTH = 'storage-growth-v1'
ID = r'[0-9a-f]{24}'
EVENT = re.compile(rf'({ID})-([1-9][0-9]*)\.json')
ROUTING = ('id', 'revision', 'zone', 'path', 'owner', 'recipient', 'purpose',
           'condition', 'pin', 'reviewUtc', 'nonce')


def now():
    return datetime.now(timezone.utc)


def agent(value):
    require(isinstance(value, str) and re.fullmatch('[1-9][0-9]{0,2}', value), 'invalid agent')
    return value


def label(value):
    require(isinstance(value, str) and value.strip() and len(value) <= 200
            and value.isprintable(), 'expected 1..200 printable characters')
    return value.strip()


@contextmanager
def locked(create, write, *, root=None, nonblocking=False, namespace=LEDGER):
    require(namespace in (LEDGER, TRANSFERS, GROWTH), "invalid ledger namespace")
    with directory(None, root or ROOT) as root:
        if '.winbridge' not in os.listdir(root):
            if not create:
                yield None
                return
            try:
                os.mkdir('.winbridge', mode=0o700, dir_fd=root)
            except FileExistsError:
                pass
        with directory(root, '.winbridge') as state:
            if not create and namespace not in os.listdir(state):
                yield None
                return
            if create:
                try:
                    os.mkdir(namespace, 0o700, dir_fd=state)
                except FileExistsError:
                    pass
            with directory(state, namespace, private=True) as fd:
                mode = fcntl.LOCK_EX if write else fcntl.LOCK_SH
                fcntl.flock(fd, mode | (fcntl.LOCK_NB if nonblocking else 0))
                yield fd


def events_by_id(fd):
    records = {}
    if fd is None:
        return records
    for name in os.listdir(fd):
        if name.startswith('.pending-'):
            continue
        match = EVENT.fullmatch(name)
        require(match, 'unknown ledger entry')
        key, rev = match.groups()
        file = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
        with os.fdopen(file, 'rb') as stream:
            s = os.fstat(file)
            require(stat.S_ISREG(s.st_mode) and s.st_uid == os.getuid()
                    and s.st_size < 32768, 'invalid ledger file')
            row = json.loads(stream.read(32768))
        require(row['id'] == key and type(row['revision']) is int
                and row['revision'] == int(rev), 'wrong event identity')
        records.setdefault(key, []).append(row)
    for events in records.values():
        events.sort(key=lambda r: r['revision'])
        require(all(row['revision'] == i for i, row in enumerate(events, 1)), 'missing revision')
    return records


def load(fd):
    records = events_by_id(fd)
    seen = set()
    for events in records.values():
        first = events[0]
        address = first['zone'], first['path']
        require(address not in seen, 'duplicate registration')
        seen.add(address)
        for rev, row in enumerate(events, 1):
            require(row['revision'] == rev and address == (row['zone'], row['path'])
                    and row['state'] in ('active', 'offered', 'released'), 'invalid history')
            agent(row['owner'])
            require(row['zone'] in ('shared', 'installation') and row['path']
                    and row['path'].isprintable(), 'invalid scope')
            for field in ('atUtc', 'reviewUtc', 'snapshotUtc'):
                require(datetime.fromisoformat(row[field]).tzinfo is not None, 'invalid date')
            if row['state'] == 'offered':
                require(agent(row['recipient']) != row['owner'] and re.fullmatch(ID, row['nonce']),
                        'invalid pending transfer')
            else:
                require(row['recipient'] is None and row['nonce'] is None, 'unexpected transfer')
            if rev == 1:
                require(row['action'] == 'register' and row['actor'] == row['owner'], 'invalid registration')
            else:
                prev = events[rev-2]
                expected = prev['recipient'] if row['action'] == 'accept' else prev['owner']
                require(row['actor'] == prev['owner'] and row['owner'] == expected, 'invalid owner history')
    return records


def publish(fd, row):
    # Link after fsync, never overwrite an earlier revision. A crash can leave
    # a hidden pending link, which is never interpreted as another event.
    name = f"{row['id']}-{row['revision']}.json"
    temp = '.pending-' + secrets.token_hex(12)
    file = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600, dir_fd=fd)
    try:
        with os.fdopen(file, 'w', encoding='utf-8') as out:
            json.dump(row, out, ensure_ascii=False)
            out.flush()
            require(os.fstat(file).st_size < 32768, 'event too large')
            os.fsync(out.fileno())
        os.link(temp, name, src_dir_fd=fd, dst_dir_fd=fd, follow_symlinks=False)
        os.fsync(fd)
    finally:
        os.unlink(temp, dir_fd=fd)


def inventory(path):
    data = json.loads(path.read_text(encoding='utf-8'))
    stamp, entries = review.unpack(data)
    scan = data['scan']
    require(not scan['errors'] and not scan['skipped'], 'partial index')
    zone = 'shared' if data['source'] == 'shared' else 'installation'
    groups = {}
    for entry in entries.values():
        if entry.area in ('loose', 'remainder'):
            continue
        require(entry.path not in groups and entry.path.isprintable()
                and all(part not in ('', '.', '..') for part in entry.path.split('/')), 'invalid group')
        groups[entry.path] = entry
    return zone, stamp, groups, scan.get('rootId')


def observation(entry):
    return [entry.area, entry.size, entry.files, entry.latest, entry.pin,
            entry.state, entry.target, entry.targetState]


def check_index(row, index):
    zone, stamp, groups, root = index
    if zone != row['zone']:
        return 'different-zone'
    if stamp < datetime.fromisoformat(row['snapshotUtc']):
        return 'older-index'
    if root != row['rootId']:
        return 'different-source'
    entry = groups.get(row['path'])
    if not entry:
        return 'missing'
    return 'same-summary' if row['observed'] == observation(entry) else 'changed'


def register(args, records, index):
    zone, stamp, groups, root = index
    path = args.path.lower()
    require(path in groups, 'expected exact indexed directory')
    require(not any((r[-1]['zone'], r[-1]['path']) == (zone, path) for r in records.values()),
            'already registered')
    entry = groups[path]
    require(entry.latest <= int(stamp.timestamp() * 1_000_000), 'future group date')
    require(not any(c in path for c in ':\\') and path.isprintable()
            and all(p not in ('', '.', '..') for p in path.split('/')), 'invalid path')
    return dict(id=secrets.token_hex(12), revision=1, zone=zone, path=path,
                purpose=label(args.purpose), condition=label(args.condition), owner=agent(args.agent),
                snapshotUtc=stamp.isoformat(), rootId=root, observed=observation(entry),
                state='active', pin=None, recipient=None, nonce=None)


def offer(row):
    require(row['state'] == 'offered', 'no pending offer')
    return {key: row[key] for key in ROUTING}


def acknowledge(packet, recipient):
    require(set(packet) == set(ROUTING) and packet['recipient'] == agent(recipient)
            and agent(packet['owner']) != recipient and re.fullmatch(ID, packet['nonce'])
            and re.fullmatch(ID, packet['id']), 'wrong offer or recipient')
    return dict(offer=packet, acceptedBy=recipient)


def transition(args, previous, index):
    require(args.revision == previous['revision'], 'stale revision')
    require(agent(args.agent) == previous['owner'], 'wrong owner')
    row = dict(previous, revision=previous['revision'] + 1)
    action = args.action
    if action in ('accept', 'cancel'):
        packet = offer(previous)
        if action == 'accept':
            receipt = json.loads(args.receipt.read_text(encoding='utf-8'))['receipt']
            require(receipt == acknowledge(packet, row['recipient']), 'receipt does not match offer')
            row['owner'] = row['recipient']
        row.update(state='active', recipient=None, nonce=None)
    elif action == 'reopen':
        require(row['state'] == 'released', 'not released')
        row['state'] = 'active'
    else:
        require(row['state'] == 'active', 'cancel pending offer or reopen first')
        if action == 'pin':
            require(not row['pin'], 'already pinned')
            row['pin'] = label(args.note)
        elif action == 'unpin':
            require(row['pin'], 'no registry pin')
            row['pin'] = None
        elif action == 'offer':
            require(agent(args.to) != row['owner'], 'same owner')
            row.update(state='offered', recipient=args.to, nonce=secrets.token_hex(12))
        elif action == 'refresh':
            require(check_index(row, index) in ('same-summary', 'changed'), 'incompatible observation')
            entry = index[2][row['path']]
            require(entry.latest <= int(index[1].timestamp() * 1_000_000), 'future group date')
            row.update(observed=observation(entry), snapshotUtc=index[1].isoformat())
        elif action == 'release':
            require(index[1] > datetime.fromisoformat(row['snapshotUtc']), 'need newer observation')
            require(not row['pin'] and check_index(row, index) == 'same-summary',
                    'pinned or changed observation')
            entry = index[2][row['path']]
            require(not entry.pin and not entry.state, 'keep or state observed')
            row.update(state='released', snapshotUtc=index[1].isoformat())
        elif action != 'renew':
            raise ValueError('unknown transition')
    return row


def update(args, records, index):
    if args.action == 'register':
        row = register(args, records, index)
    else:
        require(args.id in records, 'unknown id')
        row = transition(args, records[args.id][-1], index)
    instant = now()
    if args.action in ('register', 'renew', 'release', 'reopen', 'pin'):
        require(1 <= args.days <= 3650, 'expected 1..3650 days')
        row['reviewUtc'] = (instant + timedelta(days=args.days)).isoformat()
    row.update(action=args.action, actor=args.agent, atUtc=instant.isoformat(),
               note=label(args.note) if hasattr(args, 'note') else None)
    return row


def report(records, index, args):
    instant = now()
    counts = Counter()
    rows = []
    known = set()
    for events in records.values():
        row = events[-1]
        if index and row['zone'] != index[0]:
            continue
        known.add(row['path'])
        if args.agent and args.agent not in (row['owner'], row['recipient']):
            continue
        status = check_index(row, index) if index else 'unverified'
        due = instant >= datetime.fromisoformat(row['reviewUtc'])
        if args.due and not due:
            continue
        counts[row['state']] += 1
        counts[status] += 1
        counts['due'] += int(due)
        counts['registryPins'] += int(bool(row['pin']))
        item = {k: row[k] for k in ('id', 'revision', 'owner', 'recipient', 'path',
                                    'zone', 'state', 'reviewUtc', 'pin')}
        item.update(due=due, observation=status)
        if index and row['path'] in index[2]:
            e = index[2][row['path']]
            age = (int(index[1].timestamp() * 1_000_000) - e.latest) // 86_400_000_000
            item['inventoryReason'] = review.reason(e, age, False)
        rows.append(item)
    rows.sort(key=lambda item: (item['reviewUtc'], item['id']))
    result = dict(counts=dict(counts), total=len(rows), rows=rows[:args.top])
    if index:
        unassigned = [e for path, e in index[2].items() if path not in known]
        result['unregistered'] = dict(groups=len(unassigned), bytes=sum(e.size for e in unassigned))
        result['asOfUtc'] = index[1].isoformat()
        if args.unregistered:
            missing = []
            for entry in unassigned:
                age = (int(index[1].timestamp() * 1_000_000) - entry.latest) // 86_400_000_000
                code = review.reason(entry, age, False)
                if args.reason is None or code == args.reason:
                    missing.append(dict(path=entry.path, bytes=entry.size, inventoryReason=code))
            missing.sort(key=lambda r: (-r['bytes'], r['path']))
            result['unregistered'].update(matching=len(missing), largest=missing[:args.top])
    return result


def references(index, mode, top):
    """Locate historical name mentions only, never infer ownership or read markers."""
    require(index[0] == 'installation', 'need installation index')
    pins = {e.path.rsplit('/', 1)[-1]: e for e in index[2].values() if e.area == 'archives' and e.pin}
    rev = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    rows = []
    counts = Counter()
    hits = {name: {} for name in pins}
    if pins:
        result = subprocess.run(['git', 'grep', '-z', '-n', '-i', '-F', '-I', '-f', '-', rev, '--', 'docs/*.md'],
                                input=('\n'.join(pins) + '\n').encode(), cwd=ROOT, stdout=subprocess.PIPE)
        require(result.returncode in (0, 1), 'git grep failed')
        pattern = re.compile(r'(?<![a-z0-9_-])(' + '|'.join(map(re.escape, pins)) + r')(?![a-z0-9_-])')
        for line in result.stdout.decode().split('\n'):
            if not line:
                continue
            path, number, content = line.split('\0', 2)
            for name in pattern.findall(content.lower()):
                hits[name].setdefault(path.removeprefix(rev + ':'), int(number))
    for name, docs in hits.items():
        group = 'handoff' if 'docs/handoff.md' in docs else 'other' if docs else 'missing'
        counts[group] += 1
        if mode in ('all', group):
            sources = sorted(docs, key=lambda d: (d != 'docs/handoff.md', d))
            rows.append(dict(name=name, bytes=pins[name].size, status=group, documents=len(docs),
                             examples=[f'{doc}:{docs[doc]}' for doc in sources[:2]]))
    rows.sort(key=lambda r: (-r['bytes'], r['name']))
    return dict(commit=rev, counts=dict(counts), matching=len(rows),
                bytes=sum(r['bytes'] for r in rows), rows=rows[:top])


def pins_report(records, index, args):
    zone, stamp, groups, _ = index
    owners = {events[-1]['path']: events[-1] for events in records.values()
              if events[-1]['zone'] == zone}
    counts, sizes, markers = Counter(), Counter(), Counter()
    rows = []
    for path, entry in groups.items():
        if not entry.pin or (args.area and entry.area != args.area):
            continue
        owner = owners.get(path)
        status = 'unregistered'
        details = {}
        if owner:
            status = check_index(owner, index)
            if status == 'same-summary':
                status = 'released' if owner['state'] == 'released' else (
                    'documented' if owner['pin'] else 'needs-reason')
            details = dict(id=owner['id'], revision=owner['revision'], owner=owner['owner'],
                           state=owner['state'], purpose=owner['purpose'], condition=owner['condition'],
                           registryReason=owner['pin'], reviewUtc=owner['reviewUtc'])
        counts[status] += 1
        sizes[status] += entry.size
        markers[entry.pin] += 1
        if ((not args.status or args.status == status) and
                (not args.marker or args.marker == entry.pin)):
            rows.append(dict(path=path, marker=entry.pin, bytes=entry.size, status=status, **details))
    rows.sort(key=lambda r: (-r['bytes'], r['path']))
    return dict(zone=zone, asOfUtc=stamp.isoformat(), groups=sum(counts.values()), markers=dict(markers),
                counts=dict(counts), logicalBytes=dict(sizes), matching=len(rows),
                rows=rows[args.offset:args.offset + args.top])


def receipt_links(path):
    """Read a named local receipt, never follow paths contained in the JSON."""
    import storage_transfers as tx
    raw = tx.read(path)
    data = tx.decode(raw)
    kind = data['kind']
    links = {}

    def add(name, role):
        require(isinstance(name, str) and name.isprintable() and name not in ('', '.', '..')
                and not any(c in name for c in '/\\:'), 'invalid archive name')
        key = name.lower()
        require(key not in links, 'conflicting receipt entries')
        links[key] = role

    if kind == 'updater_archive_retention':
        require(type(data['schemaVersion']) is int and data['schemaVersion'] == 1
                and data['completed'] is True and data['applied'] is True, 'incomplete retention')
        for field in ('protected', 'kept', 'removed'):
            require(type(data[field]) is list, 'invalid retention list')
            for name in data[field]:
                add(name, field)
    elif kind == 'winbridge_offline_repair_applied':
        require(type(data['createdKeepMarkers']) is list, 'invalid marker list')
        created = [PureWindowsPath(item) for item in data['createdKeepMarkers']]
        require(len(set(created)) == len(created), 'duplicate marker')
        parents = set()
        for role in ('recovery', 'history'):
            folder = PureWindowsPath(data[role])
            require('..' not in folder.parts and folder.is_absolute()
                    and tuple(x.lower() for x in folder.parent.parts[-3:]) ==
                    ('.winbridge', 'updater', 'archives'), 'invalid repair archive')
            parents.add(folder.parent)
            marker = folder / '.keep'
            made = marker in created
            if made:
                created.remove(marker)
            add(folder.name, role + ('-created-pin' if made else '-referenced'))
        require(len(parents) == 1 and not created, 'unrelated repair paths')
    else:
        raise ValueError('unsupported receipt')
    return dict(kind=kind, sha256=hashlib.sha256(raw).hexdigest()), links


def evidence(index, args):
    require(args.offset >= 0 and len(args.receipt) <= 32, 'invalid offset or receipt count')
    refs = references(index, 'all', None)
    receipts = []
    archive_names = {row['name'] for row in refs["rows"]}
    sources = {}
    for path in args.receipt:
        info, links = receipt_links(path)
        require(all(prev['sha256'] != info['sha256'] for prev in receipts), 'duplicate receipt')
        info['matchingNames'] = len(archive_names.intersection(links))
        receipts.append(info)
        for name, role in links.items():
            sources.setdefault(name, []).append(dict(receipt=len(receipts), role=role))
    rows = []
    counts, sizes = Counter(), Counter()
    for row in refs['rows']:
        hits = sources.get(row['name'], [])
        roles = {item['role'] for item in hits}
        if 'removed' in roles:
            group = 'check-removal'
        elif any(role.endswith('-created-pin') for role in roles):
            group = 'created-pin'
        elif hits:
            group = 'receipt'
        else:
            group = 'docs' if row['documents'] else 'missing'
        counts[group] += 1
        sizes[group] += row['bytes']
        if (not args.name or args.name.lower() == row['name']) and (not args.group or args.group == group):
            rows.append(dict(**row, group=group, links=hits))
    return dict(commit=refs['commit'], asOfUtc=index[1].isoformat(), receipts=receipts,
                counts=dict(counts), logicalBytes=dict(sizes), matching=len(rows),
                rows=rows[args.offset:args.offset + args.top])


def zone_summary(path, expected, previous):
    data = json.loads(path.read_text(encoding='utf-8'))
    stamp, entries = review.unpack(data)
    require((data['source'] == 'shared') == (expected == 'shared'), 'wrong storage zone')
    report = review.review(data)
    root = data['scan'].get('rootId')
    if data['source'] != 'csv':
        require(type(root) is list and len(root) == 2 and all(type(n) is int for n in root),
                f'{expected}: missing or invalid rootId')
    result = dict(source=data['source'], asOfUtc=stamp.isoformat(), partial=report['partial'],
                  rootId=root, errors=data['scan']['errors'], skipped=data['scan']['skipped'],
                  logicalBytes=report['logicalBytes'], files=report['files'],
                  pinnedGroups=sum(bool(e.pin) for e in entries.values()),
                  pinnedGroupBytes=sum(e.size for e in entries.values() if e.pin),
                  targetBytes=sum(e.target for e in entries.values()),
                  reasons={k: v['groups'] for k, v in report['decisions'].items()})
    if previous:
        before = json.loads(previous.read_text(encoding='utf-8'))
        require(before['source'] == data['source'], f'{expected}: incompatible source')
        if data['source'] != 'csv':
            require(before['scan'].get('rootId') == root, f'{expected}: incompatible rootId, take a new baseline')
        result['delta'] = review.compare(before, data, 1)
    return result


def overview(args):
    import storage_inbox
    local = storage_inbox.inbox(ROOT, args.agent, top=0, brief=True)
    disk = os.statvfs(ROOT)
    local['availableBytes'] = disk.f_bavail * disk.f_frsize
    windows = zone_summary(args.installation, 'installation', args.previous_installation)
    shared = zone_summary(args.shared, 'shared', args.previous_shared)
    return dict(observedUtc=now().isoformat(), debian=local, installation=windows, shared=shared,
                partial=bool(local['problems'] or windows['partial'] or shared['partial']))


def parse(argv):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    actions = parser.add_subparsers(dest='action', required=True)
    summary = actions.add_parser('overview', allow_abbrev=False)
    summary.add_argument('--agent', type=agent, required=True)
    for zone in ('installation', 'shared'):
        summary.add_argument('--' + zone, type=Path, required=True)
        summary.add_argument('--previous-' + zone, type=Path)
    lookup = actions.add_parser('evidence', allow_abbrev=False)
    lookup.add_argument('--index', type=Path, required=True)
    lookup.add_argument('--receipt', type=Path, action='append', default=[])
    lookup.add_argument('--name')
    lookup.add_argument('--group', choices=('check-removal', 'created-pin', 'receipt', 'docs', 'missing'))
    lookup.add_argument('--top', type=int, choices=range(21), default=5)
    lookup.add_argument('--offset', type=int, default=0)
    pins = actions.add_parser('pins', allow_abbrev=False)
    pins.add_argument('--index', type=Path, required=True)
    pins.add_argument('--area', choices=sorted({*review.audit.AREAS, 'shared'}))
    pins.add_argument('--marker', choices=('direct', 'nested', 'ancestor'))
    pins.add_argument('--status')
    pins.add_argument('--offset', type=int, default=0)
    pins.add_argument('--top', type=int, choices=range(21), default=5)
    refs = actions.add_parser('references', allow_abbrev=False)
    refs.add_argument('--index', type=Path, required=True)
    refs.add_argument('--mode', choices=('all', 'handoff', 'other', 'missing'), default='all')
    refs.add_argument('--top', type=int, choices=range(1, 21), default=5)
    for name in ('register', 'renew', 'pin', 'unpin', 'offer', 'ack', 'accept',
                 'cancel', 'release', 'refresh', 'reopen', 'report', 'history'):
        cmd = actions.add_parser(name, allow_abbrev=False)
        if name != 'history':
            cmd.add_argument('--agent', type=agent, required=name != 'report')
        if name not in ('register', 'report', 'ack'):
            cmd.add_argument('id')
            if name != 'history':
                cmd.add_argument('--revision', required=True, type=int)
        if name in ('register', 'refresh', 'release', 'report'):
            cmd.add_argument('--index', type=Path, required=name != 'report')
        if name in ('register', 'release', 'renew', 'reopen', 'pin'):
            cmd.add_argument('--days', type=int, default=7)
        if name in ('pin', 'unpin', 'release', 'reopen', 'cancel', 'refresh', 'renew'):
            cmd.add_argument('--note', required=True)
        if name in ('report', 'history'):
            cmd.add_argument('--top', type=int, choices=range(1, 21), default=5)
        if name == 'register':
            for option in ('path', 'purpose', 'condition'):
                cmd.add_argument('--' + option, required=True)
        elif name == 'report':
            cmd.add_argument('--due', action='store_true')
            cmd.add_argument('--unregistered', action='store_true')
            cmd.add_argument('--reason', choices=review.CHECKS)
        elif name == 'offer':
            cmd.add_argument('--to', required=True, type=agent)
        elif name == 'ack':
            cmd.add_argument('--offer', type=Path, required=True)
        elif name == 'accept':
            cmd.add_argument('--receipt', type=Path, required=True)
    args = parser.parse_args(argv)
    if args.action == 'report':
        if args.reason and not args.unregistered:
            parser.error('--reason needs --unregistered')
        if args.unregistered and (not args.index or args.agent or args.due):
            parser.error('--unregistered needs --index without --agent or --due')
    return args


def run(args):
    if args.action == 'overview':
        return overview(args)
    if args.action == 'evidence':
        return evidence(inventory(args.index), args)
    if args.action == 'ack':
        packet = json.loads(args.offer.read_text(encoding='utf-8'))['offer']
        return dict(receipt=acknowledge(packet, args.agent))
    index = inventory(args.index) if getattr(args, 'index', None) else None
    if args.action == 'pins':
        require(args.offset >= 0, 'negative offset')
        with locked(False, False, nonblocking=True) as fd:
            return pins_report(load(fd), index, args)
    if args.action == 'references':
        return references(index, args.mode, args.top)
    with locked(args.action == 'register', args.action not in ('report', 'history')) as fd:
        records = load(fd)
        if args.action == 'report':
            return report(records, index, args)
        if args.action == 'history':
            require(args.id in records, 'unknown id')
            events = records[args.id]
            return dict(total=len(events), events=events[-args.top:])
        row = update(args, records, index)
        publish(fd, row)
        result = {k: row[k] for k in ('id', 'revision', 'owner', 'state', 'reviewUtc')}
        if row['state'] == 'offered':
            result['offer'] = offer(row)
        return result


def main():
    try:
        result = run(parse(None))
        print(json.dumps(dict(deletionAuthorized=False, **result), separators=(',', ':')))
    except (OSError, ValueError, KeyError, TypeError, AttributeError, OverflowError, RecursionError, subprocess.SubprocessError) as exc:
        sys.exit(f'storage owners: {exc}')


if __name__ == '__main__':
    main()
