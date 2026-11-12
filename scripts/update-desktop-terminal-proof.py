"""Bind an archived publication to the final actual Main33 operation."""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path

spec = importlib.util.spec_from_file_location('desktop_traces', Path(__file__).with_name('update-native-trace-proof.py'))
traces = importlib.util.module_from_spec(spec)
spec.loader.exec_module(traces)


def need(condition, message):
    if not condition:
        raise ValueError(message)


def verify(proof, files):
    raw = files['main33-desktop-status.json']
    need(0 < len(raw) <= 4096, 'Terminal desktop status must be bounded')
    status = traces.read_json(files, 'main33-desktop-status.json')
    second = proof['cases'][0]['secondWorkflow']
    finalization = second['activationFinalization']
    root = finalization['updaterAfter'][1]
    fact = finalization['record']
    need(fact['state']['phase'] == 'confirmed' and root['phase'] == 'committed',
         'Publication needs the verified final Active fact')
    expected = dict(
        schemaVersion=1, updateId=root['updateId'], rootRevision=root['revision'],
        finalizationRevision=fact['revision'], phase='committed',
        state='worker_confirmed', targetSourceCommit=root['request']['source']['sourceCommit'],
        updatedAtMs=fact['updatedAtMs'])
    need(status == expected and all(type(status[key]) is int for key in (
        'schemaVersion', 'rootRevision', 'finalizationRevision', 'updatedAtMs')),
        'Published result differs from the final committed root/finalization')
    plan = traces.read_json(files, 'main33-runtime-archive-plan.json')
    entries = [entry for entry in plan['entries'] if entry['name'] == 'update-state']
    need(len(entries) == 1, 'Publication state directory missing/repeated in archive')
    rows = [row for row in entries[0]['snapshot'] if row['path'] == 'desktop-status.json']
    need(len(rows) == 1, 'Published file missing/repeated in archive snapshot')
    row = rows[0]
    digest = hashlib.sha256(raw).hexdigest()
    need(row['directory'] is False and type(row['bytes']) is int and row['bytes'] == len(raw)
         and row['sha256'] == digest, 'Copied desktop status differs from the actual archived file')
    return dict(updateId=status['updateId'], finalizationRevision=status['finalizationRevision'],
                targetSourceCommit=status['targetSourceCommit'], sha256=digest,
                historicalWorkerConfirmed=True)


def audit(proof, files):
    result = verify(proof, files)
    # Match a forged file's archive hash as well: the semantic root binding must
    # still reject it. This is a reader audit, never Windows execution.
    for field, value in (
        ('state', 'awaiting_worker_confirmation'), ('phase', 'replacing'),
        ('updateId', '00000000-0000-4000-8000-000000000001'),
        ('rootRevision', True), ('finalizationRevision', -1),
        ('targetSourceCommit', '0' * 40), ('updatedAtMs', 0)):
        status = traces.read_json(files, 'main33-desktop-status.json')
        need(status[field] != value or type(status[field]) is not type(value), 'No-op desktop mutation')
        status[field] = value
        changed = copy.deepcopy(files)
        changed['main33-desktop-status.json'] = json.dumps(status).encode()
        plan = traces.read_json(changed, 'main33-runtime-archive-plan.json')
        row, = [row for entry in plan['entries'] if entry['name'] == 'update-state'
                for row in entry['snapshot'] if row['path'] == 'desktop-status.json']
        row['bytes'] = len(changed['main33-desktop-status.json'])
        row['sha256'] = hashlib.sha256(changed['main33-desktop-status.json']).hexdigest()
        changed['main33-runtime-archive-plan.json'] = json.dumps(plan).encode()
        try:
            verify(proof, changed)
        except (ValueError, KeyError, TypeError):
            continue
        raise ValueError('Terminal desktop reader accepted changed ' + field)
    result['negativeAudits'] = 7
    return result
