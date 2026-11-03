"""Main33 fresh C helper preparation; evidence never grants process custody."""
import hashlib
import importlib.util
import json
from pathlib import Path

_spec = importlib.util.spec_from_file_location('helper_pipeline', Path(__file__).with_name('update-two-generations-pipeline-proof.py'))
p = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(p)
need, same = p.need, p.same
FILES = tuple('None-'+name for name in (
    'helper-preparation.json','helper-preparation-started.json',
    'helper-preparation-spawned.json','helper-preparation-exited.json',
    'helper-build-stdout.bin','helper-build-stderr.bin'))


def verify(second, target, reservation, files):
    report, started, spawned, exited = (p.read_json(files, name) for name in FILES[:4])
    need(same(report, second['helperPreparation']) and report['schemaVersion'] == 1
         and report['kind'] == 'main33_fresh_helper_preparation' and report['passed'] is True
         and report['source'] == target, 'Missing fresh requested-C helper preparation')
    for value in (report, started):
        need(value['runtimeApplied'] is False and value['coordinatorCreated'] is False,
             'Helper compilation claimed runtime/coordinator effects')
    command = report['command']
    need(same(command, started['command']) and started['source'] == target
         and started['schemaVersion'] == spawned['schemaVersion'] == exited['schemaVersion'] == 1
         and started['state'] == 'before_create', 'Missing original compiler intent')
    # Rust hashes serde's compact ResolvedCommand representation, in DTO order.
    ordered = {key:command[key] for key in ('executable','arguments','workingDirectory','timeoutMs')}
    need(set(command) == set(ordered), 'Unknown helper compiler command fields')
    digest = hashlib.sha256(json.dumps(ordered, ensure_ascii=False, separators=(',',':')).encode()).hexdigest()
    need(all(value['commandSha256'] == digest for value in (report, started, spawned, exited)),
         'Helper compiler command binding differs')
    args = command['arguments']
    work = p.f.windows_path(reservation['runDirectory'])/'None'/'bootstrap-fixture'/'tmp-fresh-helper'
    target_path=p.f.windows_path(args[-1])
    source_path=p.f.windows_path(command['workingDirectory'])
    mirror=report.get('compilerSourceMirror')
    if mirror is not None and source_path != work/'source':
        cache=p.f.windows_path(report['compilerCacheDirectory'])
        need(cache.is_relative_to(p.f.windows_path(r'K:\_proj-26\winbridge\cache'))
             and target_path == cache/'targets'/'runtime'
             and source_path == cache/'workspaces'/'runtime'/'source'
             and p.f.windows_path(mirror['source']) == source_path
             and mirror['sourceManifestSha256'] == target['manifestSha256']
             and mirror['sourceVerifiedBefore'] is True and mirror['sourceVerifiedAfter'] is True
             and type(mirror['copiedFiles']) is int and mirror['copiedFiles'] >= 0
             and type(mirror['reusedFiles']) is int and mirror['reusedFiles'] >= 0,
             'Compiler mirror escaped its source/lease/cache role')
    else:
        need(source_path == work/'source' and target_path.parts[-2:] == ('winbridge','target'),
             'Legacy helper escaped staged C')
    need(p.f.windows_path(command['executable']).name.lower() == 'cargo.exe'
         and type(command['timeoutMs']) is int and command['timeoutMs'] == 900000
         and args[:-1] == ['build','-p','winbridge-update','--bin','winbridge-update',
                           '--features','bundled-sqlite,update-validation','--locked','--offline','--target-dir'],
         'Fresh helper escaped bounded offline build')
    identity = spawned['identity']
    need(same(identity, exited['identity']) and identity['jobName'] == started['jobName']
         and identity['jobName'].startswith('WinBridge-main33-helper-build-')
         and p.f.uuid_string(identity['jobName'][len('WinBridge-main33-helper-build-'):])
         and type(identity['processId']) is int and identity['processId'] > 0
         and type(identity['creationTime']) is int and identity['creationTime'] > 0
         and identity['hostId'] == second['bootstrap']['report']['worker']['hostId']
         and identity['sessionId'] == second['bootstrap']['report']['worker']['sessionId']
         and same(report['cleanup'], exited)
         and all(exited[key] is True for key in ('processExited','jobEmpty','readersJoined'))
         and type(exited['exitCode']) is int and exited['exitCode'] == 0
         and exited['terminationAttempted'] is False and exited['error'] is None,
         'Original compiler cleanup/success not confirmed before bootstrap')
    boot = second['bootstrap']; image = report['image']; descriptor = report['descriptor']
    need(p.f.windows_path(image['path']) == work/'winbridge-update.exe'
         and image['sha256'] == boot['image']['sha256'] and image['bytes'] == boot['image']['bytes']
         and image['querySupported'] is True and bool(image['fileIdentity'])
         and descriptor['schemaVersion'] == 1 and descriptor['kind'] == 'winbridge_artifact'
         and descriptor['queryContract'] == 1 and descriptor['role'] == 'updater'
         and descriptor['targetOs'] == 'windows' and descriptor['targetArch'] == 'x86_64'
         and same(descriptor['build'], boot['reservation']['intent']['updaterBuild']),
         'Queried fresh helper differs from admitted image/build')
    need(report['archive']['archiveSha256'] == target['archiveSha256']
         and report['archive']['source']['sourceCommit'] == target['sourceCommit']
         and report['archive']['source']['manifestSha256'] == target['manifestSha256']
         and type(report['storage']['availableBytesBefore']) is int
         and report['storage']['availableBytesBefore'] >= 6*1024**3,
         'Helper archive/storage preflight differs')
    need(type(report['outputCaptureLimitBytes']) is int and report['outputCaptureLimitBytes'] == 2*1024**2
         and report['outputMayBeTruncated'] is any(len(files[name]) == 2*1024**2 for name in FILES[4:]),
         'Helper output capture limit/truncation missing')
    for stream, name in zip(('stdout','stderr'), FILES[4:]):
        need(len(files[name]) <= 2*1024**2
             and hashlib.sha256(files[name]).hexdigest() == report[stream+'Sha256'],
             'Bounded helper output differs: '+stream)
    return dict(sourceCommit=target['sourceCommit'], compilerCleanupVerified=True,
                freshUpdaterBuild=descriptor['build'], beforeBootstrap=True)
