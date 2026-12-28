"""Snapshot the exact interrupted TEST-205 update before launcher recovery."""
import json
import runpy
import sqlite3
import sys
import uuid
from contextlib import closing
from pathlib import Path

HERE = Path(__file__).parent
RUNTIME = Path(r'K:\_proj-26\winbridge\runtime-test-205')
ret = runpy.run_path(str(HERE / 'updater_archive_retention.py'))
observe = runpy.run_path(str(HERE / 'observe-installed-history.py'))['observe']


def preserve_json(source, destination):
    ret['safe'](source)
    raw = source.read_bytes()
    ret['no_credentials'](json.loads(raw), str(source))
    destination.parent.mkdir(exist_ok=True, parents=True)
    with destination.open('xb') as stream:
        stream.write(raw)
    if destination.read_bytes() != raw or source.read_bytes() != raw:
        raise ValueError('Control file changed while archiving: ' + str(source))


FILES = dict(worker='winbridge-worker.exe', fixture='winbridge-fixture.exe',
             desktop='winbridge-desktop.exe', updater='winbridge-update.exe',
             manifest='winbridge-installed-set.json')


def archive_partial(db, runtime, destination, request, intent):
    uid = intent['updateId']
    row = db.execute('SELECT u.record,r.record FROM updates u JOIN runtime_replacement_records r ON r.id=u.id '
                     'WHERE u.id=? AND u.active=1 AND NOT EXISTS '
                     '(SELECT 1 FROM activation_intents a WHERE a.id=u.id)', (uid,)).fetchone()
    if not row:
        raise ValueError('Expected active replacement without activation')
    root, replacement = map(json.loads, row)
    if (root['phase'] != 'replacing' or root['request'] != request or
            root['revision'] != intent['rootRevision'] or replacement['revision'] != intent['replacementRevision'] or
            replacement['intent']['attemptId'] != intent['replacementAttemptId']):
        raise ValueError('Replacement changed before archive')
    records = replacement['batch']['files']
    views = {view['file']: view for view in intent['files']}
    if (len(intent['files']) != len(FILES) or views.keys() != FILES.keys() or len(records) != len(FILES)
            or {r['spec']['file'] for r in records} != FILES.keys()):
        raise ValueError('Incomplete runtime replacement')
    for record in records:
        spec = record['spec']
        view = views[spec['file']]
        name = FILES[spec['file']]
        if (spec['updateId'] != uid or view['state'] != record['state'] or
                view['originalRetained'] is not (view['live'] != 'original') or
                view['candidatePrepared'] is not (view['live'] != 'candidate') or
                view['live'] not in ('missing', 'original', 'candidate')):
            raise ValueError('Unexpected replacement layout')
        run = Path('update') / uid
        locations = [(Path(name), {'original': 'old', 'candidate': 'prepared'}.get(view['live'])),
                     (run / 'prepared-runtime' / name, 'prepared' if view['candidatePrepared'] else None),
                     (run / 'displaced-runtime' / name, 'old' if view['originalRetained'] else None)]
        for relative, version in locations:
            source = runtime / relative
            ret['safe'](source)
            if version is None:
                if source.exists():
                    raise ValueError('Unexpected file after inspection')
                continue
            target = destination / relative
            if relative.parent != Path('.'):
                if name.endswith('.json'):
                    preserve_json(source, target)
                else:
                    ret['copy'](source, target)
            if ret['sha'](target) != spec[version]['sha256'] or ret['sha'](source) != spec[version]['sha256']:
                raise ValueError('Runtime image differs from replacement evidence')


def expired_lifetime(db, request, intent):
    """The native graph check also accepts Confirmed. This route only handles expired V6."""
    uid = intent['updateId']
    row = db.execute('SELECT u.record,l.record FROM updates u JOIN activation_lifetime_records l ON l.id=u.id '
                     'WHERE u.id=? AND u.active=1 AND NOT EXISTS '
                     '(SELECT 1 FROM activation_finalization_intents f WHERE f.id=u.id)', (uid,)).fetchone()
    if not row:
        raise ValueError('Expected original V6 without finalization')
    root, lifetime = map(json.loads, row)
    command = lifetime['command']
    binding = command['binding']
    view = intent['inspection']
    if (root['request'] != request or root['phase'] != 'awaiting_controller'
            or lifetime['state']['phase'] != 'indeterminate'
            or not 0 < command['issuedAtMs'] < command['deadlineAtMs'] <= lifetime['updatedAtMs']
            or binding['updateId'] != uid or binding['launchId'] != intent['launchId']
            or binding['keeper'] != intent['supervisorProcess'] or binding['jobName'] != intent['jobName']
            or binding['updaterEpoch'] != intent['journal']['ownerEpoch']
            or binding['compatibility']['identity']['process'] != intent['successor']
            or binding['authority'] != view['currentAuthority'] or view['worker'] != intent['successor']
            or not view['workerCurrentlyGone'] or not view['noFinalizationDecision']
            or intent['successorState'] != 'missing' or intent['jobState'] != 'empty'):
        raise ValueError('Snapshot differs from the expired V6 inspection')
    return dict(receiver=intent['successor'], commandId=command['commandId'],
                updatedAtMs=lifetime['updatedAtMs'], deadlineAtMs=command['deadlineAtMs'])


def archive_v6_files(db, runtime, destination, uid):
    row = db.execute('SELECT record FROM runtime_replacement_records WHERE id=?', (uid,)).fetchone()
    files = json.loads(row[0])['batch']['files'] if row else []
    if len(files) != len(FILES) or {r['spec']['file'] for r in files} != FILES.keys():
        raise ValueError('Expected a complete replacement before V6')
    for record in files:
        spec = record['spec']
        name = FILES[spec['file']]
        # Displaced images may still be locked. Use the verified rollback set.
        retained = Path('update') / uid / 'previous-runtime' / name
        if (spec['updateId'] != uid or ret['sha'](destination / name) != spec['prepared']['sha256']
                or ret['sha'](runtime / name) != spec['prepared']['sha256']):
            raise ValueError('Installed V6 candidate differs from replacement record')
        if name.endswith('.json'):
            preserve_json(runtime / retained, destination / retained)
        else:
            ret['copy'](runtime / retained, destination / retained)
        if ret['sha'](destination / retained) != spec['old']['sha256']:
            raise ValueError('Retained predecessor differs from replacement record')


def snapshot(runtime, stage, uid, *, partial=False, v6=False):
    if str(uuid.UUID(uid)) != uid or runtime != RUNTIME:
        raise ValueError('Expected TEST-205 and a canonical update ID')
    updater = runtime.parent / '.winbridge' / 'updater'
    receipt = updater / 'test-launcher-205' / 'run.json'
    prefix = 'test-205-partial-' if partial else 'test-205-creation-failed-'
    inspection = stage / ('partial-inspection.json' if partial else 'creation-inspection.json')
    if v6:
        if partial:
            raise ValueError('Conflicting recovery modes')
        prefix, inspection = 'test-205-unfinalized-', stage / 'v6-inspection.json'
    archive = updater / 'archives' / (prefix + uid)
    checkpoint = stage / 'rollback-checkpoint'
    for path in (stage, archive, receipt, checkpoint):
        ret['safe'](path)
    prepared = json.loads((stage / 'prepared.json').read_bytes())
    intent = json.loads(inspection.read_bytes())
    run = json.loads(receipt.read_bytes())
    request = prepared['request']['request']
    if (intent['updateId'] != uid or (not partial and not v6 and intent['successorState'] != 'not_created') or
            intent['key'] != request['idempotencyKey'] or intent['originalWorker'] != prepared['originalWorker'] or
            run['id'] != prepared['creationRun'] or run['pid'] != prepared['creationRunPid'] or
            run['phase'] not in ('started', 'indeterminate')):
        raise ValueError('Inspection changed before snapshot')
    if partial and (intent['kind'] != 'partial_replacement_inspection' or intent['readOnly'] is not True or
                    intent['grantsAuthority'] is not False or intent['rootPhase'] != 'replacing' or
                    intent['journal']['activeUpdateId'] != uid):
        raise ValueError('Invalid partial replacement inspection')
    archive.mkdir()
    (archive / '.keep').write_text(uid, encoding='ascii')
    for src, name in [('state/journal.sqlite', 'worker.sqlite'), ('update-state/updates.sqlite', 'updater.sqlite')]:
        ret['backup'](runtime / src, archive / name)
    history = observe(archive / 'worker.sqlite')
    if history != prepared['history'] or history != observe(runtime / 'state/journal.sqlite'):
        raise ValueError('Tasks or output changed during recovery')
    preserve_json(receipt, archive / 'run.json')
    preserve_json(inspection, archive / 'inspection.json')
    for src in [*runtime.glob('*.exe'), *(runtime / 'update' / uid / 'supervisor').glob('*.exe')]:
        ret['copy'](src, archive / 'runtime' / src.relative_to(runtime))
    for src in [*runtime.glob('*.json'), *(runtime / 'state').glob('*.json'),
                *(runtime / 'update-state').rglob('*.json')]:
        preserve_json(src, archive / 'runtime' / src.relative_to(runtime))
    with closing(sqlite3.connect((archive / 'updater.sqlite').as_uri() + '?mode=ro', uri=True)) as db:
        if v6:
            evidence = expired_lifetime(db, request, intent)
            archive_v6_files(db, runtime, archive / 'runtime', uid)
        elif partial:
            archive_partial(db, runtime, archive / "runtime", request, intent)
        else:
            row = db.execute('SELECT u.record,a.record FROM updates u JOIN activation_records a ON a.id=u.id '
                             'WHERE u.id=? AND u.active=1', (uid,)).fetchone()
            if not row:
                raise ValueError('No active activation in updater snapshot')
            root, activation = map(json.loads, row)
            if (root['request'] != request or root['phase'] != 'verifying_local' or
                    activation['state']['phase'] != 'creation_failed' or activation.get('created') is not None or
                    activation['intent']['context']['supervisor'] != intent['supervisorProcess']):
                raise ValueError('Snapshot differs from the inspected creation failure')
    pin = prepared['rollbackCheckpoint']
    for name, field in [('source.zip', 'archiveSha256'), ('snapshot.json', 'receiptSha256'),
                        ('updates.sqlite', 'databaseSha256')]:
        src = checkpoint / name
        ret['safe'](src)
        if ret['sha'](src) != pin[field]:
            raise ValueError('Predecessor checkpoint changed')
        dst = archive / 'checkpoint' / name
        if name == 'updates.sqlite':
            ret['backup'](src, dst)
        else:
            ret['copy'](src, dst)
    files = {str(f.relative_to(archive)): ret['sha'](f) for f in archive.rglob('*') if f.is_file()}
    manifest = archive / 'snapshot.json'
    details = {'expiredV6': evidence} if v6 else {}
    ret['save'](manifest, dict(updateId=uid, history=history, files=files, **details))
    for name, digest in json.loads(manifest.read_bytes())['files'].items():
        if ret['sha'](archive / name) != digest:
            raise ValueError('Archive verification failed')
    return dict(updateId=uid, path=str(archive), sha256=ret['sha'](manifest), files=len(files), **details)


if __name__ == '__main__':
    if sys.argv[2:] not in ([], ['--partial'], ['--expired-v6']):
        raise ValueError('Unknown archive mode')
    print(json.dumps(snapshot(RUNTIME, HERE, sys.argv[1], partial=sys.argv[2:] == ['--partial'],
                              v6=sys.argv[2:] == ['--expired-v6'])))
