#!/usr/bin/env python3
"""Offline whole-set repair transaction; never initializes/restores either journal.

The external launcher wrapper must stop the exact worker, exclude all runtime
processes and hold worker/updater/archive locks. Native candidate/source/runtime
verification belongs to that wrapper. This helper retains rollback bytes and
publishes an explicit repair receipt, never an ordinary update success.
"""
from contextlib import closing
from datetime import datetime, timezone
import argparse
import importlib.util
import json
import os
from pathlib import Path
import sqlite3
import uuid

_spec = importlib.util.spec_from_file_location('repair_retention', Path(__file__).with_name('updater_archive_retention.py'))
retained = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(retained)

MANIFEST = 'winbridge-installed-set.json'
SOURCE_MANIFEST = 'winbridge-source-manifest.json'


def load(path):
    retained.safe(path)
    return json.loads(path.read_text(encoding='utf-8-sig'))


def check_files(directory, files):
    names = set()
    for item in files:
        name = str(retained.relative(item['path']))
        if name in names:
            raise ValueError('Duplicate source member')
        names.add(name)
        path = directory/name
        retained.safe(path)
        if path.stat().st_size != item['bytes'] or retained.sha(path) != item['sha256']:
            raise ValueError('Source bytes changed: '+name)


def separate(a, b):
    if a == b or a in b.parents or b in a.parents:
        raise ValueError('Repair inputs overlap')


def prepare(runtime, source, candidate, inspection, staging):
    for path in (runtime, source, candidate, staging):
        if not path.is_absolute():
            raise ValueError('Absolute local paths required')
        retained.safe(path)
    for a, b in ((runtime, candidate), (runtime, source), (source, candidate),
                 (runtime, staging), (source, staging), (candidate, staging)):
        separate(a, b)
    root = runtime.parent
    if runtime.name not in ('runtime', 'runtime-test', 'runtime-test-204', 'runtime-test-205'):
        raise ValueError('Not an installation runtime')
    if root/'.winbridge/updater/staging' not in staging.parents:
        raise ValueError('Repair requires an installation staging directory')
    old = load(runtime/MANIFEST)
    worker = load(runtime/retained.CONFIGS[0])
    policy = load(runtime/retained.CONFIGS[1])
    current_source = Path(policy['sourceDirectory'])
    retained.safe(current_source)
    separate(current_source, runtime)
    separate(current_source, source)
    separate(current_source, candidate)
    separate(current_source, staging)
    if Path(worker['stateDirectory']) != runtime/'state':
        raise ValueError('Repair supports the local runtime state directory only')
    if (not current_source.is_absolute() or root not in current_source.parents or
            root not in source.parents or root not in candidate.parents):
        raise ValueError('Repair inputs must stay in the installation project')
    if (old.get('schemaVersion') != 1 or old.get('kind') != 'winbridge_installed_set'
            or [a['name'] for a in old['artifacts']] != list(retained.IMAGES)):
        raise ValueError('Known installed set required')
    current_manifest = load(current_source/SOURCE_MANIFEST)
    if retained.sha(current_source/SOURCE_MANIFEST) != old['artifacts'][0]['descriptor']['build']['sourceManifestSha256']:
        raise ValueError('Installed source differs')
    check_files(current_source, current_manifest['files'])
    artifacts = inspection.get('artifacts', [])
    if (inspection.get('schemaVersion') != 1 or inspection.get('kind') != 'candidate_file_inspection'
            or inspection.get('readOnly') is not True or inspection.get('runtimeApplied') is not False
            or inspection.get('candidateVerified') is not False or inspection.get('journalBound') is not False
            or [a['name'] for a in artifacts] != list(retained.IMAGES)):
        raise ValueError('Standalone candidate file inspection required')
    target_manifest = load(source/SOURCE_MANIFEST)
    target_sha = retained.sha(source/SOURCE_MANIFEST)
    if target_manifest.get('dirty') is not False or target_manifest.get('includesBuiltUi') is not True:
        raise ValueError('Clean complete source with built UI required')
    check_files(source, target_manifest['files'])
    new_artifacts = []
    roles = ('worker', 'fixture', 'desktop', 'updater')
    for item, role in zip(artifacts, roles):
        build = item['descriptor']['build']
        if (item['descriptor']['role'] != role or build.get('sourceDirty') is not False
                or build.get('sourceManifestSha256') != target_sha
                or build.get('sourceCommit') != target_manifest['sourceCommit']
                or item['image'].get('querySupported') is not True):
            raise ValueError('Candidate source/role/query differs')
        image = candidate/'payload'/item['name']
        retained.safe(image)
        if retained.sha(image) != item['image']['sha256'] or image.stat().st_size != item['image']['bytes']:
            raise ValueError('Candidate image changed')
        new_artifacts.append(dict(name=item['name'], bytes=item['image']['bytes'],
            sha256=item['image']['sha256'], descriptor=item['descriptor']))
    hashes = {}
    for name in (*retained.IMAGES, MANIFEST, *retained.CONFIGS):
        path = runtime/name
        retained.safe(path)
        if name in retained.CONFIGS:
            retained.no_credentials(load(path), name)
        hashes[name] = retained.sha(path)
    for item in old['artifacts']:
        if hashes[item['name']] != item['sha256'] or (runtime/item['name']).stat().st_size != item['bytes']:
            raise ValueError('Installed image changed')
    plan = dict(schemaVersion=1, kind='winbridge_offline_repair_plan', operationId=str(uuid.uuid4()),
        runtime=str(runtime), source=str(source), currentSource=str(current_source), candidate=str(candidate),
        staging=str(staging), oldHashes=hashes, targetSourceSha256=target_sha,
        oldSourceSha256=retained.sha(current_source/SOURCE_MANIFEST),
        newSet=dict(schemaVersion=1, kind='winbridge_installed_set', setId=str(uuid.uuid4()),
            installationId=old['installationId'], scopeSha256=old['scopeSha256'], artifacts=new_artifacts))
    return plan


def check_quiescent(runtime):
    for marker in ('worker-update-guard.json', 'journal-recovery.required', 'journal-source-retired.required'):
        if (runtime/'state'/marker).exists():
            raise ValueError('Unresolved worker state guard')
    with closing(sqlite3.connect((runtime/'state/journal.sqlite').as_uri()+'?mode=ro', uri=True)) as db:
        busy, = db.execute("""
            SELECT EXISTS(
                SELECT 1 FROM tasks
                WHERE json_extract(record,'$.status') IN ('accepted','queued','running','cancel_requested')
            ) OR EXISTS(
                SELECT 1 FROM applications WHERE status IN ('starting','ready','stopping')
            )
        """).fetchone()
        if busy:
            raise ValueError('Runtime is not quiescent')
        version, = db.execute('PRAGMA user_version').fetchone()
        if version >= 15:
            active, = db.execute('SELECT EXISTS(SELECT 1 FROM worker_update_leases WHERE active=1)').fetchone()
            if active:
                raise ValueError('Active worker update lease blocks offline repair')
    with closing(sqlite3.connect((runtime/'update-state/updates.sqlite').as_uri()+'?mode=ro', uri=True)) as db:
        if db.execute('SELECT EXISTS(SELECT 1 FROM updates WHERE active=1)').fetchone()[0]:
            raise ValueError('Runtime is not quiescent')


def apply(plan):
    if os.environ.get('WINBRIDGE_RUNTIME_REPAIR_GUARDED') != '1':
        raise ValueError('Use the outside-Job native wrapper with all store/archive locks')
    runtime, source, candidate, staging, old_source = (Path(plan[k]) for k in
        ('runtime', 'source', 'candidate', 'staging', 'currentSource'))
    if plan.get('schemaVersion') != 1 or plan.get('kind') != 'winbridge_offline_repair_plan':
        raise ValueError('Unknown repair plan')
    if (staging/'repair-intent.json').exists():
        raise ValueError('Repair already issued; inspect same receipt, never replay')
    for name, digest in plan['oldHashes'].items():
        if retained.sha(runtime/name) != digest:
            raise ValueError('Installation changed after preparation')
    if retained.sha(old_source/SOURCE_MANIFEST) != plan['oldSourceSha256']:
        raise ValueError('Installed source changed after preparation')
    check_files(old_source, load(old_source/SOURCE_MANIFEST)['files'])
    if retained.sha(source/SOURCE_MANIFEST) != plan['targetSourceSha256']:
        raise ValueError('Target source changed after preparation')
    check_files(source, load(source/SOURCE_MANIFEST)['files'])
    check_quiescent(runtime)
    archives = runtime.parent/'.winbridge/updater/archives'
    retained.safe(archives)
    archives.mkdir(parents=True, exist_ok=True)
    stamp = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ')
    recovery = retained.make_recovery(runtime.parent, archives, stamp, runtime,
                                     load(runtime/retained.CONFIGS[1]))
    history = retained.make_history(archives, stamp, runtime, load(runtime/retained.CONFIGS[0]))
    created_keep_markers = []
    for directory in (recovery, history):
        marker = directory/'.keep'
        try:
            with marker.open('x', encoding='utf-8') as stream:
                stream.write('Pending offline repair '+plan['operationId']+'\n')
            created_keep_markers.append(str(marker))
        except FileExistsError:
            pass  # Preserve a pre-existing retention pin and its owner.
    retained.save(staging/'repair-intent.json', dict(plan=plan, recovery=str(recovery), history=str(history),
        automaticReplay=False, taskDatabaseRestored=False, updaterJournalRestored=False,
        createdKeepMarkers=created_keep_markers))
    new_source = staging/'source-new'
    saved_source = staging/'source-before'
    new_source.mkdir()
    for item in load(source/SOURCE_MANIFEST)['files']:
        retained.copy(source/item['path'], new_source/item['path'])
    retained.copy(source/SOURCE_MANIFEST, new_source/SOURCE_MANIFEST)
    if retained.sha(new_source/SOURCE_MANIFEST) != plan['targetSourceSha256']:
        raise ValueError('Staged source manifest differs')
    check_files(new_source, load(new_source/SOURCE_MANIFEST)['files'])
    # Stage every image before the first replacement. Retained copies remain
    # available even if an exception/crash occurs between individual renames.
    payload = staging/'payload-new'
    payload.mkdir()
    for item in plan['newSet']['artifacts']:
        origin = candidate/'payload'/item['name']
        if retained.sha(origin) != item['sha256']:
            raise ValueError('Candidate image changed after preparation')
        retained.copy(origin, payload/item['name'])
        if retained.sha(payload/item['name']) != item['sha256']:
            raise ValueError('Staged candidate image differs')
    retained.save(staging/'manifest-new.json', plan['newSet'])
    try:
        old_source.rename(saved_source)
        new_source.rename(old_source)
        # Publish worker last, after the other images and complete manifest.
        for name in (*retained.IMAGES[1:], MANIFEST, retained.IMAGES[0]):
            origin = staging/'manifest-new.json' if name == MANIFEST else payload/name
            os.replace(origin, runtime/name)
        retained.save(staging/'repair-applied.json', dict(kind='winbridge_offline_repair_applied',
            operationId=plan['operationId'], ordinaryUpdateConfirmed=False,
            recovery=str(recovery), history=str(history), createdKeepMarkers=created_keep_markers, journalsReinitialized=False,
            nativeVerificationRequired=True))
    except BaseException:
        restore(plan)
        raise
    return load(staging/'repair-applied.json')


def restore(plan):
    """Explicit repair rollback; native wrapper still holds the same store locks."""
    if os.environ.get('WINBRIDGE_RUNTIME_REPAIR_GUARDED') != '1':
        raise ValueError('Native repair locks required')
    staging, runtime, source = (Path(plan[k]) for k in ('staging', 'runtime', 'currentSource'))
    intent = load(staging/'repair-intent.json')
    recovery = Path(intent['recovery'])
    retained.verify(recovery)
    if (staging/'repair-restored.json').exists():
        for name, digest in plan['oldHashes'].items():
            if retained.sha(runtime/name) != digest:
                raise ValueError('Prior restoration no longer matches; inspect, no replay')
        check_files(source, load(source/SOURCE_MANIFEST)['files'])
        return load(staging/'repair-restored.json')
    check_quiescent(runtime)
    # Never restore either SQLite database: current data is authoritative.
    for name in (*retained.IMAGES[1:], MANIFEST, retained.IMAGES[0]):
        temp = staging/('restore-'+name)
        retained.copy(recovery/'runtime'/name, temp)
        os.replace(temp, runtime/name)
    previous = staging/'source-before'
    if previous.exists():
        if source.exists():
            source.rename(staging/'source-failed')
        previous.rename(source)
    for name, digest in plan['oldHashes'].items():
        if retained.sha(runtime/name) != digest:
            raise ValueError('Restored installation differs')
    check_files(source, load(source/SOURCE_MANIFEST)['files'])
    receipt = dict(operationId=plan['operationId'], journalsRestored=False,
                   taskDatabaseRestored=False, nativeVerificationRequired=True)
    retained.save(staging/'repair-restored.json', receipt)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    prepare_cmd = sub.add_parser('prepare')
    for name in ('runtime', 'source', 'candidate', 'inspection', 'staging'):
        prepare_cmd.add_argument(name, type=Path)
    for name in ('apply', 'restore'):
        command = sub.add_parser(name)
        command.add_argument('plan', type=Path)
        command.add_argument('sha256')
    args = parser.parse_args()
    if args.command == 'prepare':
        plan = prepare(args.runtime, args.source, args.candidate, load(args.inspection), args.staging)
        retained.save(args.staging/'repair-plan.json', plan)
        result = dict(planPath=str(args.staging/'repair-plan.json'),
                      sha256=retained.sha(args.staging/'repair-plan.json'), operationId=plan['operationId'])
    else:
        if retained.sha(args.plan) != args.sha256:
            raise ValueError('Frozen repair plan changed')
        plan = load(args.plan)
        result = apply(plan) if args.command == 'apply' else restore(plan)
    print(json.dumps(result, ensure_ascii=False))


if __name__ == '__main__':
    main()
