"""Bounded projections of observe-updater-run-native.py's append-only log."""
from hashlib import sha256
import re
import time

from .common import MIB, Snapshot, identifier, number, parse, read_file, require


FLAGS = ('context-mismatch', 'generation-mismatch', 'generation-changed', 'output-loss', 'not-drained')
STATE_FIELDS = ('status', 'workerGeneration', 'exitCode', 'drained', 'flags')


def changed_fields(previous, row):
    fields = [key for key in STATE_FIELDS if row[key] != previous[key]]
    if row.get('clockRegressed'):
        fields.append('clockRegressed')
    return fields


def transition(previous, row, selected):
    fields = changed_fields(previous, row)
    if fields and ('any' in selected or not selected.isdisjoint(fields)):
        old = {key: previous[key] for key in fields if key in STATE_FIELDS}
        return dict(**row, changedFields=fields, previous=dict(atMs=previous['atMs'], **old))


def observations(path, *, include_state=False, binding=None):
    return _read_observations(path, include_state, binding=binding)[0]


def _read_observations(path, include_state, prior=None, *, binding=None):
    """Reuse only projections of verified complete lines within one watch call."""
    context = path.with_name('observation-context.json')
    header = read_file(context, MIB)
    origin = parse(header)
    task = identifier(origin['taskId'])
    require(task and origin['readOnly'] is True and origin['originalRunUnchanged'] is True
            and re.fullmatch('[a-f0-9]{64}', origin['requestSha256']), 'unbound-observation')
    if binding is not None:
        require(all(origin.get(key) == value for key, value in binding.items()), 'observation-binding-mismatch')
    # Neither open paths in the header nor read output.jsonl or last-task.json.
    raw = read_file(path, 16 * MIB)
    require(header == read_file(context, MIB), 'source-changed')
    require(0 < raw.count(b'\n') <= 20000, 'no-complete-records-or-over-limit')
    end = raw.rfind(b'\n') + 1
    chain = sha256(header + b'\0')
    if prior is None:
        offset = 0
        prefixes = [chain.hexdigest()]
        rows, previous, original = [], None, None
        seen_flags = set()
    else:
        snapshot, offset = prior
        chain.update(memoryview(raw)[:offset])
        require(end >= offset and chain.hexdigest() == snapshot.prefixes[-1],
                'observation-prefix-changed')
        rows, prefixes = snapshot.events.copy(), snapshot.prefixes.copy()
        seen_flags = set(snapshot.summary['flags'])
        original = snapshot.summary['originalWorkerGeneration']
        previous = dict(rows[-1], workerGeneration=snapshot.summary['workerGeneration'],
                        terminal=snapshot.summary['terminal'],
                        outputDrainedAtObservation=snapshot.summary['outputDrainedAtObservation'])
    # An earlier partial line is untrusted. Parse it from its beginning once complete.
    for i, line in enumerate(raw[offset:end].split(b'\n')[:-1], len(rows) + 1):
        r = parse(line)
        status = r['status']
        require(status in ('queued', 'running', 'succeeded', 'failed', 'cancelled',
                           'interrupted', 'indeterminate') and r['taskId'] == task,
                'different-task-or-status')
        require(r['validationPassed'] is None and r['liveAuthorityGranted'] is False
                and r['processOwnershipConfirmed'] is False, 'unexpected-authority')
        require(r['terminal'] is (status not in ('queued', 'running'))
                and (r['exitCode'] is None or type(r['exitCode']) is int)
                and type(r['outputDrainedAtObservation']) is bool
                and type(r['originalContextMatches']) is bool)
        generation = identifier(r['workerGeneration'])
        if i == 1:
            original = identifier(r['originalWorkerGeneration'])
        expected = None if original is None else generation == original
        require(generation and r['originalWorkerGeneration'] == original
                and r['originalWorkerGenerationMatches'] is expected, 'generation-binding-changed')
        seq = number(r['outputSequence'])
        if previous:
            require(not previous['terminal'] and seq >= previous['outputSequence'], 'inconsistent-log')
        flags = []
        if not r['originalContextMatches']:
            flags.append('context-mismatch')
        if expected is False:
            flags.append('generation-mismatch')
        if previous and generation != previous['workerGeneration']:
            flags.append('generation-changed')
        if r['outputTruncated'] is True or r['outputRemovedAtMs'] is not None:
            flags.append('output-loss')
        if r['terminal'] and not r['outputDrainedAtObservation']:
            flags.append('not-drained')
        seen_flags.update(flags)
        severity = ('error' if status in ('failed', 'interrupted') else
                    'warning' if flags or status in ('cancelled', 'indeterminate') else 'info')
        rows.append(dict(actor='observer', phase='task', level=severity, taskId=task, line=i,
                         atMs=number(r['atMs']), status=status, exitCode=r['exitCode'],
                         outputSequence=seq, flags=flags))
        if include_state:
            rows[-1].update(workerGeneration=generation, drained=r['outputDrainedAtObservation'])
            if previous and r['atMs'] < previous['atMs']:
                rows[-1]['clockRegressed'] = True
        previous = r
        chain.update(line + b'\n')
        prefixes.append(chain.hexdigest())
    chain.update(memoryview(raw)[end:])
    scope = dict(evidence='recorded-observations', taskId=task, incompleteTail=end < len(raw),
                 validationPassed=None, liveAuthorityGranted=False, processOwnershipConfirmed=False)
    detail = dict(records=len(rows), changeToken=f'obs1.{len(rows)}.{prefixes[-1]}',
                  currentFlags=rows[-1]['flags'], outputSequence=previous['outputSequence'],
                  observedStatus=previous['status'], observedAtMs=previous['atMs'],
                  exitCode=previous['exitCode'], terminal=previous['terminal'],
                  workerGeneration=previous['workerGeneration'], originalWorkerGeneration=original,
                  outputDrainedAtObservation=previous['outputDrainedAtObservation'],
                  flags=sorted(seen_flags),
                  coverage='complete-lines-only')
    return Snapshot('observations', chain.hexdigest(), scope, detail, rows, prefixes), end


def timeline(rows):
    """Compress adjacent observations only. No claims about time between samples."""
    intervals = []
    last = prior_state = None
    for row in rows:
        state = {k: row[k] for k in ('status', 'level', 'exitCode', 'flags', 'workerGeneration',
                                     'outputSequence', 'drained')}
        line, at = row['line'], row['atMs']
        adjacent = last is not None and line == last['line'] + 1
        regressed = row.get('clockRegressed', False)
        if adjacent and not regressed and state == prior_state:
            segment = intervals[-1]
            segment['count'] += 1
            segment['throughLine'] = line
            segment['lastMs'] = at
            segment['maxGapMs'] = max(segment['maxGapMs'], at - last['atMs'])
        else:
            segment = dict(**state, fromLine=line, throughLine=line, count=1,
                           firstMs=at, lastMs=at, maxGapMs=0)
            if regressed:
                segment['clockRegressed'] = True
            elif adjacent:
                segment['gapBeforeMs'] = at - last['atMs']
            intervals.append(segment)
        last, prior_state = row, state
    return intervals


def verify_position(snapshot, token):
    # Include only completed lines. A trailing fragment may still be in flight.
    match = re.fullmatch(r'obs1\.([1-9][0-9]{0,4})\.([a-f0-9]{64})', token)
    require(match, 'invalid-baseline')
    count = int(match[1])
    require(count < len(snapshot.prefixes) and snapshot.prefixes[count] == match[2],
            'observation-prefix-changed')
    return count


def wait_for_change(path, seconds, after, baseline=None):
    """Observe completed lines only, including transient changes between polls."""
    deadline = time.monotonic() + seconds
    previous_version = None
    prior = None
    context = path.with_name('observation-context.json')
    while True:
        version = []
        for source in (path, context):
            st = source.lstat()
            version.append((st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns))
        if version != previous_version:
            prior = _read_observations(path, include_state=True, prior=prior)
            snapshot, _ = prior
            if baseline is not None:
                require(baseline['taskId'] == snapshot.scope['taskId'], 'invalid-baseline')
            start = len(snapshot.events) if after is None else verify_position(snapshot, after)
            previous = snapshot.events[start - 1]
            for row in snapshot.events[start:]:
                fields = changed_fields(previous, row)
                if fields:
                    return snapshot, dict(observation='changed', changedFields=fields, firstChange=row)
                previous = row
            if snapshot.summary['terminal']:
                return snapshot, dict(observation='terminal')
            after = snapshot.summary['changeToken']
            previous_version = version
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            return snapshot, dict(observation='unchanged')
        time.sleep(min(1, remaining))
