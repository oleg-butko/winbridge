"""Filters, pagination and a bounded view. Source order is never a global clock."""
from collections import Counter
from pathlib import Path
import re
import time

from .checkpoint import bootstrap, checkpoint
from .common import digest, encode, identifier, local_path, require, utc_ms
from .native import native


def load(source):
    path = local_path(Path(source))
    if path.is_dir() and path.name == 'result':
        return native(path)
    if path.name == 'state.json':
        return checkpoint(path)
    if path.name in ('bootstrap-failure.json', 'bootstrap-handoff.json'):
        return bootstrap(path)
    require(False, 'unsupported-source')


def summary(snapshot):
    counts = Counter(row['level'] for row in snapshot.events)
    result = dict(**snapshot.header(), **snapshot.summary, levels=dict(counts))
    require(len(encode(result)) + 1 <= 2048, 'summary-too-large')
    return result


def page(snapshot, args):
    require(1 <= args.limit <= 100 and 1024 <= args.max_bytes <= 65536, 'invalid-budget')
    start, end = utc_ms(args.since), utc_ms(args.until)
    require(start is None or end is None or start < end, 'invalid-interval')
    fields = dict(actor=args.actor, phase=args.phase, status=args.status,
                  level=args.level, taskId=identifier(args.task_id))
    conditions = {key: sorted(set(value)) if isinstance(value, list) else [value]
                  for key, value in fields.items() if value}
    key = digest(encode([1, snapshot.header(), conditions, start, end]).encode())
    offset = 0
    if args.cursor:
        tag, sep, index = args.cursor.partition('.')
        require(tag == key and sep and index.isdecimal() and len(index) <= 6,
                'cursor-source-or-filter-changed')
        offset = int(index)
    matches, unknown_time, unknown_level = [], 0, 0
    for row in snapshot.events:
        if not all(row.get(k) in choices for k, choices in conditions.items() if k != 'level'):
            continue
        if row['level'] == 'unknown':
            unknown_level += 1
        if 'level' in conditions and row['level'] not in conditions['level']:
            continue
        at = row['atMs']
        if at is None and (start is not None or end is not None):
            unknown_time += 1
            continue
        if (start is not None and at < start) or (end is not None and at >= end):
            continue
        matches.append(row)
    require(not args.cursor or offset < len(matches), 'invalid-offset')
    result = dict(**snapshot.header(), coverage=snapshot.summary['coverage'], order='source',
                  matched=len(matches), excludedUnknownTime=unknown_time,
                  unknownLevelInScope=unknown_level, events=[], nextCursor=None)
    for row in matches[offset:offset + args.limit]:
        result['events'].append(row)
        pos = offset + len(result['events'])
        result['nextCursor'] = f'{key}.{pos}' if pos < len(matches) else None
        if len(encode(result)) + 1 > args.max_bytes:
            result['events'].pop()
            require(result['events'], 'increase-byte-budget')
            result['nextCursor'] = f'{key}.{pos - 1}'
            break
    require(len(encode(result)) + 1 <= args.max_bytes, 'increase-byte-budget')
    return result


def watch(source, after, seconds):
    """Wait on one local operator file. This never calls status or renews a lease."""
    require(0 <= seconds <= 900, 'invalid-timeout')
    path = local_path(Path(source))
    require(path.name == 'state.json', 'checkpoint-required')
    deadline = time.monotonic() + seconds
    previous = None
    while True:
        file = path.lstat()
        version = file.st_dev, file.st_ino, file.st_mtime_ns, file.st_size
        if previous != version:
            snap = checkpoint(path)
            token = snap.summary['changeToken']
            if after is None:
                after = token
            expected, bound_id, change = after.split('.')
            require(re.fullmatch('[0-9a-f]{64}', change) and expected == snap.scope['attempt']
                    and (bound_id == '-' or bound_id == snap.scope['updateId']), 'different-attempt')
            if token != after:
                return dict(observation='changed', **summary(snap))
            previous = version
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            return dict(observation='unchanged', **summary(snap))
        time.sleep(min(1.0, remaining))
