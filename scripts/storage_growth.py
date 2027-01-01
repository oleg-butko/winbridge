"""Local index rotation, notices and growth comparisons for Debian agents."""
from collections import Counter
from contextlib import contextmanager
from datetime import datetime
import fcntl
import json
import os
import secrets
import stat

import agent_tmp as tmp
import storage_owners as ledger


ZONES = ('installation', 'shared')
NOTICE_FIELDS = ('newUnregistered', 'growingGroups', 'growthBytes', 'thresholdBytes')


def growth(root, before, after, top, threshold, only_new=False, offset=0):
    tmp.require(offset >= 0, 'negative offset')
    tmp.require(threshold > 0, 'positive threshold required')
    previous = json.loads(before.read_text(encoding='utf-8'))
    current = json.loads(after.read_text(encoding='utf-8'))
    return compare_growth(root, previous, current, top, threshold, only_new, offset)


def compare_growth(root, previous, current, top, threshold, only_new, offset):
    old_time, old, stamp, entries = ledger.review.compatible_snapshots(previous, current)
    net = sum(e.size for e in entries.values()) - sum(e.size for e in old.values())
    tmp.require(old_time < stamp, 'need a newer observation')
    zone = 'shared' if current['source'] == 'shared' else 'installation'
    root_id = current['scan'].get('rootId')
    if current['source'] != 'csv':
        tmp.require(type(root_id) is list and len(root_id) == 2
                    and all(type(n) is int for n in root_id), 'invalid rootId')
    with ledger.locked(False, False, root=root, nonblocking=True) as fd:
        owners = {events[-1]['path']: events[-1] for events in ledger.load(fd).values()
                  if events[-1]['zone'] == zone}
    rows = []
    new_count = large = total = 0
    by_area = Counter()
    for key, entry in entries.items():
        prior = old.get(key)
        change = entry.size - (prior.size if prior else 0)
        if change > 0:
            total += change
            by_area[entry.area] += change
        if change >= threshold:
            large += 1
        owner = owners.get(entry.path)
        if owner and owner['rootId'] != root_id:
            owner = None
        new = not prior and not owner and entry.area not in ('loose', 'remainder')
        new_count += int(new)
        if not new and (only_new or change < threshold):
            continue
        rows.append(dict(path=entry.path, area=entry.area, deltaBytes=change, newUnregistered=new,
                         owner=owner['owner'] if owner else None, state=owner['state'] if owner else None,
                         marker=entry.pin, containsState=entry.state))
    rows.sort(key=lambda r: (-r['deltaBytes'], r['path']))
    return dict(deletionAuthorized=False, zone=zone, asOfUtc=stamp.isoformat(), previousUtc=old_time.isoformat(),
                netBytes=net, growthBytes=total, growthByArea=dict(by_area),
                newUnregistered=new_count, growingGroups=large, thresholdBytes=threshold,
                matching=len(rows), rows=rows[offset:offset + top])


def read_notice(fd, name):
    if fd is None:
        return None
    try:
        file = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
    except FileNotFoundError:
        return None
    with os.fdopen(file, 'rb') as stream:
        info = os.fstat(file)
        tmp.require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid()
                    and info.st_nlink == 1 and info.st_size <= 2048, 'invalid growth notice')
        row = json.loads(stream.read(2049))
    tmp.require(row['version'] == 1 and name == f"{row['agent']}-{row['zone']}.json"
                and set(row) == {*NOTICE_FIELDS, 'agent', 'zone', 'version', 'asOfUtc', 'previousUtc'}
                and all(type(row[k]) is int and row[k] >= 0 for k in NOTICE_FIELDS), 'invalid growth notice')
    start, end = (datetime.fromisoformat(row[k]) for k in ('previousUtc', 'asOfUtc'))
    tmp.require(start.tzinfo and end.tzinfo and start < end, 'invalid growth dates')
    return row


def publish_growth(root, agent, report):
    ledger.agent(agent)
    with ledger.locked(True, True, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        return write_notice(fd, agent, report)


def write_notice(fd, agent, report):
    row = {k: report[k] for k in (*NOTICE_FIELDS, 'zone', 'asOfUtc', 'previousUtc')}
    row.update(version=1, agent=agent)
    name = f"{agent}-{row['zone']}.json"
    stamp = datetime.fromisoformat(row['asOfUtc'])
    tmp.require(row['zone'] in ZONES and stamp <= ledger.now(), 'invalid growth snapshot')
    old = read_notice(fd, name)
    if old == row:
        return False
    tmp.require(not old or datetime.fromisoformat(old['asOfUtc']) < stamp, 'older or conflicting notice')
    replace_bytes(fd, name, json.dumps(row).encode())
    return True


def replace_bytes(fd, name, raw):
    pending = '.pending-' + secrets.token_hex(12)
    file = os.open(pending, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600, dir_fd=fd)
    try:
        with os.fdopen(file, 'wb') as out:
            out.write(raw)
            out.flush()
            os.fsync(file)
        os.replace(pending, name, src_dir_fd=fd, dst_dir_fd=fd)
        os.fsync(fd)
    finally:
        try:
            os.unlink(pending, dir_fd=fd)
        except FileNotFoundError:
            pass


CACHE_LIMIT = 16 * 1024 * 1024


def read_cache(fd, agent):
    if fd is None:
        return None
    try:
        file = os.open(f'{agent}-shared-index.json', os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
    except FileNotFoundError:
        return None
    with os.fdopen(file, 'rb') as stream:
        info = os.fstat(file)
        tmp.require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1
                    and info.st_size <= CACHE_LIMIT and not info.st_mode & 0o077, 'unsafe index cache')
        raw = stream.read(CACHE_LIMIT + 1)
        tmp.require(len(raw) == info.st_size, 'index cache changed')
    data = json.loads(raw)
    tmp.require(data['version'] == 1 and data['agent'] == agent and type(data['path']) is str,
                'invalid index cache')
    tmp.require(isinstance(data['current'], dict), 'invalid current snapshot')
    current, previous = data['current'], data['previous']
    if previous is None:
        _, entries = ledger.review.unpack(current)
    else:
        start, _, end, entries = ledger.review.compatible_snapshots(previous, current)
        tmp.require(start < end, 'unordered cached snapshots')
    scan = current['scan']
    identity = scan.get('rootId')
    tmp.require(current['source'] == 'shared' and entries and not scan['errors'] and not scan['skipped']
                and type(identity) is list and len(identity) == 2 and all(type(n) is int for n in identity),
                'incomplete cached index')
    intervals = data.get('intervals', 0)
    tmp.require(type(intervals) is int and intervals >= 0 and (not intervals or data['previous']),
                'invalid interval count')
    streaks = data.get('streaks', {})
    tmp.require(type(streaks) is dict, 'invalid streaks')
    for path, streak in streaks.items():
        tmp.require(type(streak) is list and len(streak) == 3 and ('shared', path) in entries,
                    'invalid streak')
        start, count, size = streak
        tmp.require(data['previous'] and type(count) is int and count >= 1 and type(size) is int
                    and count <= intervals and count <= size <= entries['shared', path].size
                    and datetime.fromisoformat(start) <= datetime.fromisoformat(data['previous']['asOfUtc']),
                    'invalid growth history')
    return data


def restore_notice(root, agent):
    ledger.agent(agent)
    with ledger.locked(False, True, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        saved = read_cache(fd, agent)
        tmp.require(saved and saved['previous'], 'no comparison to restore')
        row = saved['notice']
        tmp.require(row['zone'] == 'shared' and row['asOfUtc'] == saved['current']['asOfUtc']
                    and row['previousUtc'] == saved['previous']['asOfUtc']
                    and all(type(row[k]) is int and 0 <= row[k] < 2**64 for k in NOTICE_FIELDS),
                    'invalid cached notice')
        return dict(deletionAuthorized=False, updated=write_notice(fd, agent, row), **row)


def refresh_shared(root, agent, path, top, threshold, only_new=False, offset=0, reset=False):
    ledger.agent(agent)
    tmp.require(threshold > 0 and offset >= 0, 'invalid threshold or offset')
    if path is None:
        with ledger.locked(False, False, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
            saved = read_cache(fd, agent)
        tmp.require(saved and saved['previous'], 'need two complete shared snapshots')
        return compare_growth(root, saved['previous'], saved['current'], top, threshold, only_new, offset)
    path = path.absolute()
    tmp.require(not (root / '.winbridge').is_relative_to(path) and not path.is_relative_to(root),
                'shared must be outside checkout')
    # No ledger lock during HGFS I/O. Reject a slower scan that lost the race.
    current = ledger.review.snapshot('shared', path)
    stamp, entries = ledger.review.unpack(current)
    tmp.require(entries and not current['scan']['errors'] and not current['scan']['skipped'],
                'empty or partial shared scan, keeping baseline')
    tmp.require(stamp <= ledger.now(), 'future snapshot')
    with ledger.locked(True, True, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        saved = read_cache(fd, agent)
        previous = saved['current'] if saved else None
        if previous:
            tmp.require(datetime.fromisoformat(previous['asOfUtc']) < stamp, 'newer snapshot already saved')
            if saved['path'] != str(path) or previous['scan']['rootId'] != current['scan']['rootId']:
                tmp.require(reset, 'shared root changed, verify mount before --reset-baseline')
        if reset:
            previous = None
        if previous:
            report = compare_growth(root, previous, current, top, threshold, only_new, offset)
            old = read_notice(fd, f'{agent}-shared.json')
            tmp.require(not old or datetime.fromisoformat(old['asOfUtc']) < stamp, 'newer notice already saved')
        else:
            report = dict(deletionAuthorized=False, asOfUtc=current['asOfUtc'], zone='shared',
                          groups=len(entries), logicalBytes=sum(e.size for e in entries.values()))
        cache = dict(version=1, agent=agent, path=str(path), current=current, previous=previous)
        if previous:
            cache['intervals'] = saved.get('intervals', 0) + 1
            cache['streaks'] = consecutive_growth(saved, entries)
            cache['notice'] = {k: report[k] for k in (*NOTICE_FIELDS, 'zone', 'asOfUtc', 'previousUtc')}
        raw = json.dumps(cache, separators=(',', ':')).encode()
        tmp.require(len(raw) <= CACHE_LIMIT, 'index cache too large')
        replace_bytes(fd, f'{agent}-shared-index.json', raw)
        if previous:
            write_notice(fd, agent, report)
        return dict(**report, baseline=previous is None, cacheBytes=len(raw))


def consecutive_growth(saved, entries):
    """A new group establishes a baseline. Only increases of existing groups count."""
    _, before = ledger.review.unpack(saved['current'])
    prior = saved.get('streaks', {})
    result = {}
    for key, entry in entries.items():
        if entry.area != 'shared' or key not in before:
            continue
        delta = entry.size - before[key].size
        if delta <= 0:
            continue
        start, count, size = prior.get(entry.path, [saved['current']['asOfUtc'], 0, 0])
        result[entry.path] = [start, count + 1, size + delta]
    return result


def trend_report(saved, periods, minimum, top, offset=0):
    tmp.require(periods >= 2 and minimum >= 1 and offset >= 0, 'invalid trend filters')
    tmp.require(saved, 'need a shared baseline')
    rows = []
    for path, (start, count, size) in saved.get('streaks', {}).items():
        if count >= periods and size >= minimum:
            rows.append(dict(path=path, sinceUtc=start, intervals=count, growthBytes=size))
    rows.sort(key=lambda r: (-r['growthBytes'], r['path']))
    intervals = saved.get('intervals', 0)
    return dict(deletionAuthorized=False, asOfUtc=saved['current']['asOfUtc'],
                observedIntervals=intervals, enoughHistory=intervals >= periods,
                matching=len(rows), growthBytes=sum(r['growthBytes'] for r in rows),
                rows=rows[offset:offset + top])


def local_shared(root, agent):
    ledger.agent(agent)
    with ledger.locked(False, False, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        return read_cache(fd, agent)


def freshness(saved, hours):
    tmp.require(1 <= hours <= 168, 'max age must be 1..168 hours')
    if not saved:
        return dict(due=True, reason='missing', maxAgeHours=hours)
    stamp = datetime.fromisoformat(saved['current']['asOfUtc'])
    age = (ledger.now() - stamp).total_seconds()
    tmp.require(age >= 0, 'shared snapshot is in the future')
    due = age >= hours * 3600
    return dict(due=due, reason='expired' if due else 'fresh', maxAgeHours=hours,
                asOfUtc=stamp.isoformat(), ageSeconds=int(age), baseline=saved['previous'] is None,
                observedIntervals=saved.get('intervals', 0),
                repeatedGrowth=sum(count >= 2 for _, count, _ in saved.get('streaks', {}).values()))


@contextmanager
def scan_lock(root, agent):
    """Serialize measurements per agent without holding a ledger lock during the walk."""
    ledger.agent(agent)
    with ledger.locked(True, False, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        lock = os.open(f'{agent}-shared.lock', os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_RDWR,
                       0o600, dir_fd=fd)
    try:
        info = os.fstat(lock)
        tmp.require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1
                    and not info.st_mode & 0o077, 'unsafe measurement lock')
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield
    finally:
        os.close(lock)


def check_shared(root, agent, path, hours, top, threshold):
    def status():
        saved = local_shared(root, agent)
        tmp.require(not saved or saved['path'] == str(path.absolute()),
                    'different shared path, verify mount before resetting baseline')
        return freshness(saved, hours)

    result = status()
    if not result['due']:
        return dict(**result, refreshed=False)
    with scan_lock(root, agent):
        result = status()
        if not result['due']:
            return dict(**result, refreshed=False)
        report = refresh_shared(root, agent, path, top, threshold)
        return dict(**status(), refreshed=True, trigger=result['reason'], measurement=report)


def growth_notices(root, agent):
    with ledger.locked(False, False, root=root, namespace=ledger.GROWTH, nonblocking=True) as fd:
        return read_notices(fd, agent)


def read_notices(fd, agent):
    ledger.agent(agent)
    rows = []
    for zone in ZONES:
        row = read_notice(fd, f'{agent}-{zone}.json')
        if row:
            age = (ledger.now() - datetime.fromisoformat(row['asOfUtc'])).total_seconds()
            row['stale'] = not 0 <= age < 7 * 86400
            rows.append(row)
    return rows
