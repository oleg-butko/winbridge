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


def snapshot(runtime, stage, uid):
    if str(uuid.UUID(uid)) != uid or runtime != RUNTIME:
        raise ValueError('Expected TEST-205 and a canonical update ID')
    updater = runtime.parent / '.winbridge' / 'updater'
    receipt = updater / 'test-launcher-205' / 'run.json'
    archive = updater / 'archives' / ('test-205-creation-failed-' + uid)
    checkpoint = stage / 'rollback-checkpoint'
    for path in (stage, archive, receipt, checkpoint):
        ret['safe'](path)
    prepared = json.loads((stage / 'prepared.json').read_bytes())
    intent = json.loads((stage / 'creation-inspection.json').read_bytes())
    run = json.loads(receipt.read_bytes())
    request = prepared['request']['request']
    if (intent['updateId'] != uid or intent['successorState'] != 'not_created' or
            intent['key'] != request['idempotencyKey'] or intent['originalWorker'] != prepared['originalWorker'] or
            run['id'] != prepared['creationRun'] or run['pid'] != prepared['creationRunPid'] or
            run['phase'] not in ('started', 'indeterminate')):
        raise ValueError('Inspection changed before snapshot')
    archive.mkdir()
    (archive / '.keep').write_text(uid, encoding='ascii')
    for src, name in [('state/journal.sqlite', 'worker.sqlite'), ('update-state/updates.sqlite', 'updater.sqlite')]:
        ret['backup'](runtime / src, archive / name)
    history = observe(archive / 'worker.sqlite')
    if history != prepared['history'] or history != observe(runtime / 'state/journal.sqlite'):
        raise ValueError('Tasks or output changed during recovery')
    with closing(sqlite3.connect((archive / 'updater.sqlite').as_uri() + '?mode=ro', uri=True)) as db:
        row = db.execute('SELECT u.record,a.record FROM updates u JOIN activation_records a ON a.id=u.id '
                         'WHERE u.id=? AND u.active=1', (uid,)).fetchone()
        if not row:
            raise ValueError('No active activation in updater snapshot')
        root, activation = map(json.loads, row)
        if (root['request'] != request or root['phase'] != 'verifying_local' or
                activation['state']['phase'] != 'creation_failed' or activation.get('created') is not None or
                activation['intent']['context']['supervisor'] != intent['supervisorProcess']):
            raise ValueError('Snapshot differs from the inspected creation failure')
    preserve_json(receipt, archive / 'run.json')
    preserve_json(stage / 'creation-inspection.json', archive / 'inspection.json')
    for src in [*runtime.glob('*.exe'), *(runtime / 'update' / uid / 'supervisor').glob('*.exe')]:
        ret['copy'](src, archive / 'runtime' / src.relative_to(runtime))
    for src in [*runtime.glob('*.json'), *(runtime / 'state').glob('*.json'),
                *(runtime / 'update-state').rglob('*.json')]:
        preserve_json(src, archive / 'runtime' / src.relative_to(runtime))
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
    ret['save'](manifest, dict(updateId=uid, history=history, files=files))
    for name, digest in json.loads(manifest.read_bytes())['files'].items():
        if ret['sha'](archive / name) != digest:
            raise ValueError('Archive verification failed')
    return dict(updateId=uid, path=str(archive), sha256=ret['sha'](manifest), files=len(files))


if __name__ == '__main__':
    print(json.dumps(snapshot(RUNTIME, HERE, sys.argv[1])))
