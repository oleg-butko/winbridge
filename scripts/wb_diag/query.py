"""Filters, pagination and a bounded view. Source order is never a global clock."""
from collections import Counter
from pathlib import Path
import re
import time

from . import local
from .checkpoint import bootstrap, checkpoint
from .common import digest, encode, identifier, local_path, require, utc_ms
from .native import native, project, verified
from .observations import observations, timeline, transition, wait_for_change


def load(source, *, result_files=None):
    path = local_path(Path(source))
    if path.is_dir() and path.name == 'result':
        if result_files is not None:
            files, sha = verified(path)
            result_files.update(files)
            return project(path, files, sha)
        return native(path)
    if path.name == 'report.json':
        return local.report(path)
    if local.local_run(path):
        return local.observe(path)
    if path.suffix == '.log':
        return local.log_snapshot(path)
    if path.name == 'observations.jsonl':
        return observations(path)
    if path.name == 'state.json':
        return checkpoint(path)
    if path.name in ('bootstrap-failure.json', 'bootstrap-handoff.json'):
        return bootstrap(path)
    require(False, 'unsupported-source')


def observer_state(source):
    path = Path(source)
    require(path.name == 'observations.jsonl', 'observation-log-required')
    return observations(local_path(path), include_state=True)


def test_events(source, prefix, read_index):
    require(re.fullmatch('[a-zA-Z0-9_:]{1,320}', prefix), 'invalid-test-prefix')
    if source.startswith('@'):
        view, _ = read_index(source, with_tests=True)
        require(view.arrival_phases is not None, 'test-details-not-indexed')
        view.summary['coverage'] = 'matching-verified-arrivals'
    else:
        path = local_path(Path(source))
        if path.is_dir() and path.name == 'result':
            view = native(path, prefix)
            view.summary['coverage'] = 'matching-verified-arrivals'
        elif path.suffix == '.log':
            view = local.log_snapshot(path, prefix)
            view.summary['coverage'] = 'matching-complete-log-lines'
        else:
            require(False, 'test-source-required')
    # Include the filter in the header used for pagination, even for no matches.
    view.scope['testPrefix'] = prefix
    view.events = [e for e in view.events if e.get('test', '').startswith(prefix)]
    return view


def summary(snapshot):
    counts = Counter(row['level'] for row in snapshot.events)
    result = dict(**snapshot.header(), **snapshot.summary, levels=dict(counts))
    require(len(encode(result)) + 1 <= 2048, 'summary-too-large')
    return result


def grouped(rows, count_by=None):
    """Keep causes separate unless a single counting dimension was requested."""
    groups = {}
    for row in rows:
        if count_by:
            fields = {count_by: row.get(count_by)}
        else:
            fields = {name: row[name] for name in ('actor', 'phase', 'level', 'status', 'reason', 'exitCode', 'test', 'code')
                      if name in row}
            if 'flags' in row:
                fields['flags'] = tuple(row['flags'])
        key = tuple(fields.items())
        if key not in groups:
            groups[key] = dict(**fields, count=0, earliestMs=None, latestMs=None, unknownTime=0)
        group = groups[key]
        if count_by:
            levels = group.setdefault('levels', {})
            levels[row['level']] = levels.get(row['level'], 0) + 1
        group['count'] += 1
        record_time(group, row)
    return list(groups.values())


def record_time(group, row):
    at = row['atMs']
    if at is None:
        group['unknownTime'] += 1
    else:
        for field, choose in (('earliestMs', min), ('latestMs', max)):
            group[field] = at if group[field] is None else choose(at, group[field])


def totals(snapshot, conditions, start, end, lines, flags, budget):
    result = dict(**snapshot.header(), coverage=snapshot.summary['coverage'], matched=0,
                  levels=Counter(), earliestMs=None, latestMs=None, unknownTime=0)

    def count(row):
        result['matched'] += 1
        result['levels'][row['level']] += 1
        record_time(result, row)

    result['excludedUnknownTime'], result['unknownLevelInScope'] = scan_events(
        snapshot.events, conditions, start, end, count, lines=lines, flags=flags)
    require(len(encode(result)) + 1 <= budget, 'totals-too-large')
    return result


def event_filters(args):
    start, end = utc_ms(args.since), utc_ms(args.until)
    require(start is None or end is None or start < end, 'invalid-interval')
    fields = dict(actor=args.actor, phase=args.phase, status=args.status,
                  level=args.level, taskId=identifier(getattr(args, 'task_id', None)))
    conditions = {key: sorted(set(value)) if isinstance(value, list) else [value]
                  for key, value in fields.items() if value}
    return conditions, start, end


def select_events(events, conditions, start, end, **options):
    matches = []
    unknown_time, unknown_level = scan_events(events, conditions, start, end, matches.append, **options)
    return matches, unknown_time, unknown_level


def scan_events(events, conditions, start, end, accept, *, first=0, lines=None, flags=None, changes=None):
    unknown_time, unknown_level = 0, 0
    for index in range(first, len(events)):
        row = events[index]
        if lines and not lines[0] <= row['line'] <= lines[1]:
            continue
        if not all(row.get(k) in choices for k, choices in conditions.items() if k != 'level'):
            continue
        if flags and flags.isdisjoint(row['flags']):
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
        if changes:
            # A filter or watermark must not replace the real predecessor.
            if index == 0:
                continue
            row = transition(events[index - 1], row, changes)
            if row is None:
                continue
        accept(row)
    return unknown_time, unknown_level


def page(snapshot, args):
    if args.totals:
        require(args.limit is None and args.tail is None and args.cursor is None
                and args.after_observation is None and not args.compact, 'totals-cannot-page')
    limit = 20 if args.limit is None else args.limit
    require(1 <= limit <= 100 and 1024 <= args.max_bytes <= 65536, 'invalid-budget')
    conditions, start, end = event_filters(args)
    # Preserve existing continuation tokens for raw and grouped events.
    filters = [conditions, start, end, 'timeline' if args.timeline else args.group]
    if args.lines:
        require(snapshot.kind in ('observations', 'local-log'), 'single-log-required')
        require(1 <= args.lines[0] <= args.lines[1] <= 2**31 - 1, 'invalid-line-range')
        filters.append(args.lines)
    flags, changes = set(args.flag or ()), set(args.changed or ())
    if flags or changes:
        require(snapshot.kind == 'observations', 'observation-log-required')
        filters.append(dict(flags=sorted(flags), changed=sorted(changes)))
    if args.totals:
        return totals(snapshot, conditions, start, end, args.lines, flags, args.max_bytes)
    if args.count_by:
        filters.append(dict(countBy=args.count_by))
    if args.tail is not None:
        require(1 <= args.tail <= 100, 'invalid-tail')
        require(not (args.group or args.count_by), 'tail-requires-source-order')
        require(args.after_observation is None, 'tail-cannot-advance-observation')
        filters.append(dict(tail=args.tail))
    if args.compact:
        filters.append('compact-v1')
    first = 0

    def watermark(n):
        token = digest(encode([1, snapshot.prefixes[n], filters]).encode())
        return f'{n}.{token}'

    if args.after_observation is not None:
        require(snapshot.prefixes is not None, 'observation-log-required')
        count, _, _ = args.after_observation.partition('.')
        require(count.isdecimal() and len(count) <= 5, 'bad-observation-token')
        first = int(count)
        require(first < len(snapshot.prefixes) and args.after_observation == watermark(first),
                'observation-prefix-or-filter-changed')
    # New Probe verdicts and slow-test markers shift offsets in existing files.
    version = 4 if snapshot.kind in ('operator', 'local-result') else 3
    key = digest(encode([version, snapshot.header(), filters, first]).encode())
    offset = 0
    if args.cursor:
        tag, sep, index = args.cursor.partition('.')
        require(tag == key and sep and index.isdecimal() and len(index) <= 6,
                'cursor-source-or-filter-changed')
        offset = int(index)
    matches, unknown_time, unknown_level = select_events(
        snapshot.events, conditions, start, end, first=first, lines=args.lines, flags=flags, changes=changes)
    count = len(matches)
    if args.group or args.count_by:
        matches = grouped(matches, args.count_by)
    elif args.timeline:
        matches = timeline(matches)
    result = dict(**snapshot.header(), coverage=snapshot.summary['coverage'], order='source',
                  matched=count, excludedUnknownTime=unknown_time,
                  unknownLevelInScope=unknown_level, events=[], nextCursor=None)
    if changes:
        result.update(records=len(snapshot.events), order='source-transitions')
    if args.count_by:
        result['countBy'] = args.count_by
    if args.group or args.count_by:
        result.update(groups=len(matches), order='first-occurrence')
    elif args.timeline:
        result.update(intervals=len(matches), order='consecutive-lines')
    if args.tail is not None:
        # This is a window, not a complete read. Never issue an append watermark.
        result.update(tail=args.tail, omittedBefore=max(0, len(matches) - args.tail))
        matches = matches[-args.tail:]
    require(not args.cursor or offset < len(matches), 'invalid-offset')
    if snapshot.prefixes is not None and args.tail is None:
        # Reserve the continuation space while packing the page. A caller must
        # reach the final page before advancing past this snapshot.
        result['afterObservation'] = watermark(len(snapshot.events))
    return pack_events(result, matches, offset, key, limit, args.max_bytes, compact=args.compact)


def pack_events(result, matches, offset, key, limit, max_bytes, *, compact=False):
    candidates = matches[offset:offset + limit]
    if compact:
        # Compute on at most one candidate page. Trimming for bytes can only
        # remove rows, so the retained fields still apply to every emitted row.
        common = {}
        if len(candidates) > 1:
            for name, value in candidates[0].items():
                encoded = encode(value)
                if all(name in row and encode(row[name]) == encoded for row in candidates[1:]):
                    common[name] = value
        result['common'] = common
        if common:
            candidates = [{k: v for k, v in row.items() if k not in common} for row in candidates]

    # encode uses ASCII, compact separators and a literal null for the initial
    # cursor. Count each row once, including the final output newline.
    size = len(encode(result)) + 1 - len('null')
    for pos, row in enumerate(candidates, offset + 1):
        cursor = f'{key}.{pos}' if pos < len(matches) else None
        size += len(encode(row)) + int(bool(result['events']))
        if size + len(encode(cursor)) > max_bytes:
            require(result['events'], 'increase-byte-budget')
            break
        result['events'].append(row)
        result['nextCursor'] = cursor
    if result['nextCursor']:
        result.pop('afterObservation', None)
    require(len(encode(result)) + 1 <= max_bytes, 'increase-byte-budget')
    return result


def observation(snap, previous, changed):
    result = dict(observation='changed' if changed else 'unchanged', **summary(snap))
    if previous is not None:
        fields = ('updateId', 'phase', 'managementPhase', 'stage', 'rootPhase', 'revision',
                  'cycleStage', 'cycleCompleted', 'startIntents', 'unconfirmedStart', 'lastFailedTask',
                  'errorCode', 'firstInspectionCode', 'originalCommit', 'targetCommit',
                  'observedCommit', 'restoredCommit', 'lastProbeVerdict', 'verifiedHistory')
        result['changedFields'] = [k for k in fields if previous.get(k) != result.get(k)]
        old, new = previous.get('revision'), result.get('revision')
        if type(old) is int and type(new) is int and new < old:
            result['revisionRegressed'] = True
    return result


def watch_delta(result, before):
    """Only compact quiet polls. Never echo keys or values from stdin."""
    action = result['observation']
    if action == 'timeout' and result['changeToken'] != before['changeToken']:
        return result  # --until-report saw new log names during this window.
    if action not in ('unchanged', 'timeout') or result.get('changedFields'):
        return result
    metadata = {'observation', 'changedFields', 'firstChange', 'revisionRegressed'}
    if result.keys() - metadata != before.keys() - metadata:
        return result
    # Compare JSON types too (False and 0 are equal in Python).
    delta = {key: value for key, value in result.items()
             if key not in metadata and encode(value) != encode(before[key])}
    compact = dict(observation=action, source=result['source'], live=False, delta=delta)
    return compact if len(encode(compact)) < len(encode(result)) else result


def watch(source, after, seconds, before=None, *, until_report=False):
    """Wait on a local run or operator file. This never calls status or renews a lease."""
    require(0 <= seconds <= 900, 'invalid-timeout')
    path = local_path(Path(source))
    if local.local_run(path):
        if before is not None:
            require(after is None and before['source'] == 'local-partial'
                    and before['live'] is False and isinstance(before['changeToken'], str),
                    'invalid-baseline')
            after = before['changeToken']
        action, snap = local.wait(path, seconds, after, until_report=until_report)
        return dict(observation=action, **summary(snap))
    require(not until_report, 'local-directory-required')
    if path.name == 'observations.jsonl':
        if before is not None:
            require(after is None and before['source'] == 'observations' and before['live'] is False
                    and isinstance(before['changeToken'], str), 'invalid-baseline')
            after = before['changeToken']
        snap, details = wait_for_change(path, seconds, after, before)
        return dict(**details, **summary(snap))
    require(path.name == 'state.json', 'checkpoint-required')
    if before is not None:
        require(after is None and before['source'] == 'operator' and before['live'] is False
                and before['evidence'] == 'cached-operator', 'invalid-baseline')
        after = before['changeToken']
        require(after.startswith(before['attempt'] + '.' + (before['updateId'] or '-') + '.'),
                'invalid-baseline')
    deadline = time.monotonic() + seconds
    previous = None
    while True:
        file = path.lstat()
        version = file.st_dev, file.st_ino, file.st_mtime_ns, file.st_size
        if previous != version:
            snap = checkpoint(path)
            token = snap.summary['changeToken']
            if after is None:
                before = summary(snap)
                after = token
            expected, bound_id, change = after.split('.')
            require(re.fullmatch('[0-9a-f]{64}', change) and expected == snap.scope['attempt']
                    and (bound_id == '-' or bound_id == snap.scope['updateId']), 'different-attempt')
            if token != after:
                return observation(snap, before, True)
            previous = version
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            return observation(snap, before, False)
        time.sleep(min(1.0, remaining))
