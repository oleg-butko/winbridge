"""Offline retention review. A review queue never authorizes deletion."""
import argparse
from collections import Counter
import csv
from dataclasses import asdict, dataclass
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import sys

import storage_audit as audit


# These are questions for the owner, not inferred answers from directory names.
CHECKS = {
    'incomplete': 'repeat full scan and inspect omissions',
    'clock': 'check snapshot time and concurrent writers',
    'pin': 'identify pin owner, purpose and release condition',
    'state': 'preserve database, configuration or repository and inspect owner',
    'archive': 'use updater archive retention and verify recovery references',
    'runtime': 'preserve runtime, journal, output and recovery data',
    'operator': 'verify final receipt, history, observer processes and rollback dependencies',
    'unknown': 'identify owner and purpose',
    'recent': 'recheck age after seven days without changes',
    'target': 'verify terminal TEST attempt, processes, jobs, references and rebuild cost',
    'cache': 'verify layout, compiler leases, active images and cold build cost',
    'transfer': 'verify manifest, recipient ACK, all readers and release time',
    'workspace': 'verify workspace users, task references and reproducibility',
    'staging': 'verify attempt status, configured sources and recovery references',
}
PREFIXES = {tuple(path.split('/')): key for key, path in audit.AREAS.items()}
for slot in ('runtime-test', 'runtime-test-204'):
    PREFIXES[(slot, 'update')] = 'runtime'


@dataclass
class Entry:
    area: str
    path: str
    size: int = 0
    files: int = 0
    latest: int = -10**18
    target: int = 0
    pin: str = ''
    state: bool = False
    targetState: bool = False


def location(parts, shared):
    if shared:
        return ('shared', 1) if len(parts) > 1 else ('loose', 0)
    for depth in (2, 3):
        area = PREFIXES.get(tuple(parts[:depth]))
        if area and len(parts) > depth:
            return (area, depth + 1) if len(parts) > depth + 1 else ('loose', depth)
    if len(parts) == 1:
        return 'loose', 0
    # Remainders contain only files not already assigned to specific areas.
    return 'remainder', 1


def collect(rows, shared):
    groups = {}
    pins = set()
    for parts, size, last in rows:
        area, depth = location(parts, shared)
        path = '/'.join(parts[:depth])
        key = (area, path)
        if key not in groups:
            groups[key] = Entry(area, path)
        entry = groups[key]
        entry.size += size
        entry.files += 1
        entry.latest = max(entry.latest, int(last.timestamp() * 1_000_000))
        tail = parts[depth:]
        in_target = (area == 'staging' and parts[depth-1].startswith('standard205-')
                     and len(tail) > 1 and tail[0] == 'target')
        if in_target:
            entry.target += size
        if parts[-1] == '.keep':
            pins.add(tuple(parts[:-1]))
        if '.keep' in parts and entry.pin != 'direct':
            entry.pin = 'direct' if tail == ['.keep'] else 'nested'
        name = parts[-1]
        if ('.sqlite' in name or name.endswith(('.local.json', '.db', '.db-wal', '.db-shm', '.db-journal'))
                or name in ('.env', 'state.json', 'config.json') or name.startswith('.env.') or '.git' in parts):
            entry.state = True
            entry.targetState |= in_target
    for entry in groups.values():
        path = tuple(entry.path.split('/')) if entry.path else ()
        if any(path[:i] in pins for i in range(len(path))):
            entry.pin = 'ancestor'
    return list(groups.values())


def snapshot(source, path, as_of=None):
    if source == 'csv':
        before = path.stat()
        as_of = as_of or datetime.fromtimestamp(before.st_mtime, timezone.utc)
        rows = audit.csv_rows(path, before)
        scan = dict(errors=0, skipped=0, ageBasis='creationOrWrite', coverage='csvOnly')
    else:
        as_of = as_of or datetime.now(timezone.utc)
        scan = dict(errors=0, skipped=0, directoriesVisited=0,
                    ageBasis='creationOrWrite' if os.name == 'nt' else 'write')
        root = path.lstat()
        rows = audit.live_rows(path, scan)
    entries = collect(rows, source == 'shared')
    if source != 'csv':
        if not os.path.samestat(root, path.lstat()):
            raise ValueError('root changed during scan')
        scan['rootId'] = [root.st_dev, root.st_ino]
    if source == 'csv' and not entries:
        raise ValueError('empty inventory')
    return dict(schema='storage-review-v1', source=source, asOfUtc=as_of.isoformat(),
                scan=scan, entries=[asdict(e) for e in entries])


def reason(e, age, partial):
    if partial:
        return 'incomplete'
    if e.pin:
        return 'pin'
    if age < 0:
        return 'clock'
    if e.area == 'archives':
        return 'archive'
    name = e.path.split('/')[-1]
    if (e.area in ('runtime', 'test205') or
            (e.area == 'remainder' and name.startswith('runtime'))):
        return 'runtime'
    if e.area == 'staging' and name.startswith('operator-'):
        return 'operator'
    if e.state:
        return 'state'
    if e.area in ('loose', 'remainder'):
        return 'unknown'
    if age < 7:
        return 'recent'
    if e.area == 'staging':
        return 'target' if e.target else 'staging'
    if e.area in ('validation', 'installed') and name in ('runtime', 'desktop', 'tests'):
        return 'cache'
    return {'snapshots': 'workspace', 'shared': 'transfer'}.get(e.area, 'unknown')


def unpack(data):
    if data['schema'] != 'storage-review-v1' or data['source'] not in ('csv', 'scan', 'shared'):
        raise ValueError('unexpected index format')
    scan = data['scan']
    if (any(type(scan[k]) is not int or scan[k] < 0 for k in ('errors', 'skipped'))
            or scan['ageBasis'] not in ('write', 'creationOrWrite')):
        raise ValueError('invalid scan counters')
    as_of = datetime.fromisoformat(data['asOfUtc'])
    if as_of.tzinfo is None or not isinstance(data['entries'], list):
        raise ValueError('invalid snapshot')
    entries = {}
    for item in data['entries']:
        e = Entry(**item)
        key = e.area, e.path
        if (key in entries or not isinstance(e.path, str)
                or e.area not in {*audit.AREAS, 'shared', 'remainder', 'loose'}
                or not e.path and e.area != 'loose'
                or any(type(n) is not int for n in (e.files, e.latest, e.size, e.target))
                or e.files < 1 or not 0 <= e.target <= e.size
                or type(e.state) is not bool or type(e.targetState) is not bool
                or e.targetState and not e.state or e.pin not in ('', 'direct', 'nested', 'ancestor')):
            raise ValueError('invalid index entry')
        entries[key] = e
    return as_of, entries


def compatible_snapshots(before, after):
    old_time, old = unpack(before)
    new_time, new = unpack(after)
    for data in (before, after):
        if data['scan']['errors'] or data['scan']['skipped']:
            raise ValueError('cannot compare partial scans')
    if (before['source'] != after['source'] or before['scan']['ageBasis'] != after['scan']['ageBasis']
            or (before['source'] != 'csv' and before['scan']['rootId'] != after['scan']['rootId'])
            or new_time < old_time):
        raise ValueError('incompatible source, root, date basis or snapshot order')
    return old_time, old, new_time, new


def compare(before, after, top):
    _, old, _, new = compatible_snapshots(before, after)
    changes = []
    pins_added = pins_gone = 0
    for key in old.keys() | new.keys():
        a, b = old.get(key), new.get(key)
        delta = (b.size if b else 0) - (a.size if a else 0)
        pins_added += bool(b and b.pin) and not bool(a and a.pin)
        pins_gone += bool(a and a.pin) and not bool(b and b.pin)
        if delta:
            changes.append((delta, key))
    changes.sort(key=lambda item: (-abs(item[0]), item[1]))
    return dict(previousUtc=before['asOfUtc'], newGroups=len(new.keys() - old.keys()),
                absentGroups=len(old.keys() - new.keys()), newlyPinned=pins_added,
                pinsNoLongerObserved=pins_gone, logicalBytesDelta=sum(d for d, _ in changes),
                largestChanges=[dict(area=k[0], path=k[1], deltaBytes=d) for d, k in changes[:top]])


def review(data, only=None, contains='', top=0, targets_only=False):
    as_of, entries = unpack(data)
    scan = data['scan']
    partial = bool(scan['errors'] or scan['skipped'])
    now = int(as_of.timestamp() * 1_000_000)
    counts, sizes, files = Counter(), Counter(), Counter()
    rows = []
    for entry in entries.values():
        if targets_only and not entry.target:
            continue
        age = (now - entry.latest) // 86_400_000_000
        code = reason(entry, age, partial)
        if (only and only != code) or contains.lower() not in entry.path:
            continue
        # For target reviews, only count the target subtree as the focus.
        focus = entry.target if code == 'target' or targets_only else entry.size
        counts[code] += 1
        sizes[code] += entry.size
        files[code] += entry.files
        rows.append((focus, entry, age, code))
    decisions = {}
    for code in sorted(counts):
        decisions[code] = dict(groups=counts[code], bytes=sizes[code], check=CHECKS[code])
        if code == 'target' or targets_only:
            decisions[code]['targetBytes'] = sum(size for size, _, _, c in rows if c == code)
    result = dict(schema=1, deletionAuthorized=False, source=data['source'], asOfUtc=data['asOfUtc'],
                  scan=scan, partial=partial, groups=len(rows), files=sum(files.values()),
                  logicalBytes=sum(sizes.values()), decisions=decisions)
    if only == 'pin':
        families = {}
        for _, entry, _, _ in rows:
            family = entry.area
            if family == 'archives':
                prefix = entry.path.rsplit('/', 1)[-1].split('-', 1)[0]
                known = ('test', 'working', 'history', 'recovery', 'unfinalized', 'released', 'diagnostic')
                family += '/' + (prefix if prefix in known else 'other')
            group = families.setdefault(family, dict(groups=0, bytes=0))
            group['groups'] += 1
            group['bytes'] += entry.size
        result['pinFamilies'] = families
    if top:
        rows.sort(key=lambda row: (-row[0], row[1].path, row[1].area))
        result['largest'] = [
            dict(area=e.area, path=e.path, reason=code, bytes=e.size, targetBytes=e.target,
                 ageDays=None if partial else age, keep=e.pin or None, stateSeen=e.state, targetStateSeen=e.targetState)
            for _, e, age, code in rows[:top]]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sources = parser.add_mutually_exclusive_group(required=True)
    for key in ('csv', 'scan', 'shared', 'index'):
        sources.add_argument('--' + key, type=Path)
    outputs = parser.add_mutually_exclusive_group()
    outputs.add_argument('--save', type=Path, help='new local JSON index, never overwrite')
    outputs.add_argument('--scratch-agent', help='Debian: allocate a held inventory directory and save there')
    parser.add_argument('--as-of', type=audit.timestamp, help='UTC inventory time, ending in Z')
    parser.add_argument('--compare', type=Path, help='earlier index of the same tree, no partial scans')
    parser.add_argument('--targets-only', action='store_true', help='review standard205 runs with nonempty target')
    parser.add_argument('--reason', choices=CHECKS)
    parser.add_argument('--contains', default='', help='literal substring of relative group path')
    parser.add_argument('--top', type=int, choices=range(21), default=0)
    args = parser.parse_args()
    if args.save and os.path.lexists(args.save):
        parser.error('index destination already exists')
    if args.save and (args.scan or args.shared):
        if args.save.resolve().is_relative_to((args.scan or args.shared).resolve()):
            parser.error('store the index outside the scanned tree')
    if args.compare and (args.reason or args.contains or args.targets_only):
        parser.error('--compare requires unfiltered snapshots')
    if args.scratch_agent is not None:
        if sys.platform != 'linux' or args.index:
            parser.error('--scratch-agent needs Linux and a new inventory')
        import agent_tmp
        try:
            agent_id = args.scratch_agent
            if not (agent_id.isascii() and agent_id.isdecimal() and 1 <= len(agent_id) <= 3
                    and not agent_id.startswith('0')):
                parser.error('invalid scratch agent')
            if args.scan or args.shared:
                root = (args.scan or args.shared).resolve()
                if agent_tmp.ROOT.joinpath(*agent_tmp.PREFIX, agent_id).resolve().is_relative_to(root):
                    parser.error('scratch storage must be outside the scanned tree')
        except OSError as exc:
            parser.error(str(exc))
    if args.index and (args.save or args.as_of):
        parser.error('an existing index retains the original snapshot time and cannot be re-saved')
    try:
        if args.index:
            data = json.loads(args.index.read_text(encoding='utf-8'))
        else:
            source = 'csv' if args.csv else 'shared' if args.shared else 'scan'
            data = snapshot(source, getattr(args, source), args.as_of)
        result = review(data, args.reason, args.contains, args.top, args.targets_only)
        if args.compare:
            before = json.loads(args.compare.read_text(encoding='utf-8'))
            result['comparison'] = compare(before, data, args.top)
        if args.scratch_agent:
            work = agent_tmp.allocate(args.scratch_agent, 'inventory', 'storage-review-' + source)
            args.save = work / 'index.json'
            result['scratch'] = dict(agent=args.scratch_agent, id=work.parent.name, index=str(args.save))
        if args.save:
            fd = os.open(args.save, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            with os.fdopen(fd, 'w', encoding='utf-8') as out:
                json.dump(data, out, separators=(',', ':'))
        print(json.dumps(result, separators=(',', ':')))
        if result['partial']:
            sys.exit(2)
    except (OSError, ValueError, TypeError, KeyError, csv.Error, OverflowError, AttributeError) as exc:
        sys.exit(f'storage review failed: {exc}')


if __name__ == '__main__':
    main()
