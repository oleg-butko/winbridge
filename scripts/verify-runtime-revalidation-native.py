#!/usr/bin/env python3
"""Readonly archived-runtime timing audit. Never submit a Windows command."""
import argparse
import copy
import hashlib
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import re
import statistics

ROOT = Path(__file__).resolve().parents[1]
TEST = 'installed_set::native_revalidation::archived_runtime_serial_and_parallel_keep_identical_full_content_checks'
NAMES = ('winbridge-worker.exe', 'winbridge-fixture.exe', 'winbridge-desktop.exe', 'winbridge-update.exe')
ROLES = ('worker', 'fixture', 'desktop', 'updater')
FILES = {'report.json', 'reference.json', 'archive-plan.json', 'runtime-manifest.json', 'runtime-revalidation-proof.json', 'runtime-revalidation.log'}
ARGS = ['test', '-p', 'winbridge-update', '--features', 'bundled-sqlite', '--lib', '--locked', '--offline', '--', '--exact', TEST, '--ignored', '--test-threads=1', '--nocapture']

def load(name, file):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / file)
    module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
    return module

c = load('runtime_revalidation_common', 'update-lifetime-spike-proof.py')
need, integer, decode = c.need, c.integer, c.decode

def sha(raw): return hashlib.sha256(raw).hexdigest()

def normalized(path):
    prefix = chr(92)*2 + '?' + chr(92)
    if path.startswith(prefix): path = path[len(prefix):]
    return str(PureWindowsPath(path)).casefold()

def validate(files, source, reference, target):
    need(set(files) == FILES, 'Unknown/missing runtime timing files')
    need(decode(files['reference.json']) == reference, 'Reference changed')
    need(sha(files['archive-plan.json']) == reference['archivePlanSha256'] and sha(files['runtime-manifest.json']) == reference['manifestSha256'], 'Archive metadata changed')
    report = decode(files['report.json']); p = decode(files['runtime-revalidation-proof.json'])
    integer(report['schemaVersion'], 1, 1)
    need(report['schemaVersion'] == 1 and report['kind'] == 'runtime_revalidation_native_gate' and report['platform'] == 'windows' and report['passed'] is True and report['error'] is None, 'Native runtime experiment failed')
    need(report['sourceCommit'] == source['sourceCommit'] and report['sourceArchiveSha256'] == source['archiveSha256'] and report['sourceManifestSha256'] == source['manifestSha256'] and report['referenceSha256'] == sha(files['reference.json']), 'Producer/reference pins differ')
    for field in ('runtimeApplied', 'installedRuntimeApplied', 'windowsOpened', 'networkStarted'):
        need(report[field] is False and p[field] is False, 'Timing cannot claim effects')
    need(len(report['commands']) == 1, 'Exactly one command required')
    command = report['commands'][0]
    need(command['executable'] == 'cargo' and command['arguments'] == ARGS and type(command['exitCode']) is int and command['exitCode'] == 0 and command['log'] == 'runtime-revalidation.log', 'Wrong native selection')
    log = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', files['runtime-revalidation.log'].decode('utf-8-sig'))
    need(len(re.findall(r'^test '+re.escape(TEST)+r' \.\.\.', log, re.M)) == 1 and len(re.findall(r'^running 1 test\s*$', log, re.M)) == 1 and len(re.findall(r'^test result:', log, re.M)) == 1 and 'test result: ok. 1 passed; 0 failed; 0 ignored;' in log, 'Test missing/skipped/repeated')
    return validate_proof(files, source, reference, target)

def validate_proof(files, source, reference, target):
    """Component evidence only. The caller must verify the actual invocation,
    source/frozen executable and surrounding report; this grants no permission.
    """
    need(decode(files['reference.json']) == reference, 'Reference changed')
    need(sha(files['archive-plan.json']) == reference['archivePlanSha256'] and sha(files['runtime-manifest.json']) == reference['manifestSha256'], 'Archive metadata changed')
    p = decode(files['runtime-revalidation-proof.json'])
    for field in ('runtimeApplied', 'installedRuntimeApplied', 'windowsOpened', 'networkStarted'):
        need(p[field] is False, 'Timing cannot claim effects')
    need(set(p) == {'schemaVersion','kind','platform','benchmarkBuild','reference','runtimeManifest','images','manifestBytes','samples','allChecksPassed','processWideHashDurations','archiveUnchanged','runtimeApplied','installedRuntimeApplied','windowsOpened','networkStarted','liveAdmissionProved','bootstrapCreationProved'}, 'Unknown/missing proof fields')
    integer(p['schemaVersion'], 1, 1)
    need(p['kind'] == 'runtime_revalidation_native_proof' and p['platform'] == 'windows' and p['reference'] == reference, 'Wrong proof scope')
    need(all(p[k] is True for k in ('allChecksPassed','processWideHashDurations','archiveUnchanged')) and all(p[k] is False for k in ('liveAdmissionProved','bootstrapCreationProved')), 'Incomplete checks or overbroad runtime claims')
    b = p['benchmarkBuild']
    need(set(b) == {'version','buildId','sourceCommit','sourceManifestSha256','sourceDirty'} and b['sourceCommit'] == source['sourceCommit'] and b['sourceManifestSha256'] == source['manifestSha256'] and b['sourceDirty'] is False, 'Benchmark built from another/dirty source')
    need(all(type(b[k]) is str and 0 < len(b[k]) <= 128 for k in ('version','buildId')), 'Invalid benchmark build')
    manifest = decode(files['runtime-manifest.json']); plan = decode(files['archive-plan.json'])
    integer(p['manifestBytes'], 65536, 1)
    need(p['runtimeManifest'] == manifest and p['manifestBytes'] == len(files['runtime-manifest.json']), 'Runtime manifest projection differs')
    need(plan['schemaVersion'] == 1 and plan['kind'] == 'winbridge_test_runtime_archive' and plan['archiveDirectory'] == reference['archiveDirectory'] and len(plan['entries']) == 10, 'Wrong completed archive')
    need(len(manifest['artifacts']) == len(p['images']) == 4 and len({i['fileIdentity'] for i in p['images']}) == 4, 'Missing/aliased image checks')
    for name, role, artifact, image in zip(NAMES, ROLES, manifest['artifacts'], p['images']):
        integer(image['bytes'], 256*1024*1024, 1)
        entries = [entry for entry in plan['entries'] if entry['name'] == name]
        need(len(entries) == 1 and len(entries[0]['snapshot']) == 1, 'Archive image not unique')
        original = entries[0]['snapshot'][0]
        need(original['path'] == '' and original['directory'] is False and artifact['name'] == name, 'Wrong archive image')
        need(image['bytes'] == artifact['bytes'] == original['bytes'] and image['sha256'] == artifact['sha256'] == original['sha256'] and image['fileIdentity'] == original['identity'] and image['querySupported'] is True, 'Image identity/content differs')
        need(normalized(image['path']) == normalized(str(PureWindowsPath(reference['archiveDirectory']) / name)), 'Image escaped archived runtime')
        d = artifact['descriptor']; build = d['build']
        need(d['role'] == role and d['kind'] == 'winbridge_artifact' and d['schemaVersion'] == 1 and d['queryContract'] == 1 and d['targetOs'] == 'windows' and d['targetArch'] == 'x86_64' and build['sourceCommit'] == reference['targetSourceCommit'] == target['sourceCommit'] and build['sourceManifestSha256'] == target['manifestSha256'] and build['sourceDirty'] is False, 'Wrong archived target build')
    samples = p['samples']; need(type(samples) is list and len(samples) == 6, 'Three pairs required')
    expected_bytes = sum(i['bytes'] for i in p['images']) + 2*p['manifestBytes']
    for sample, (round_, mode) in zip(samples, ((0,'serial'),(0,'parallel'),(1,'parallel'),(1,'serial'),(2,'serial'),(2,'parallel'))):
        need(set(sample) == {'round','mode','elapsedNs','processHashCallsDelta','processHashBytesDelta','processHashNsDelta'} and sample['mode'] == mode, 'Sample order/shape differs')
        integer(sample['round'], 2); need(sample['round'] == round_, 'Wrong round')
        for key in ('elapsedNs','processHashCallsDelta','processHashBytesDelta','processHashNsDelta'): integer(sample[key])
        need(sample['elapsedNs'] > 0 and sample['processHashCallsDelta'] == 6 and sample['processHashBytesDelta'] == expected_bytes, 'Full content checks were skipped')
    serial = statistics.median(s['elapsedNs'] for s in samples if s['mode'] == 'serial')
    parallel = statistics.median(s['elapsedNs'] for s in samples if s['mode'] == 'parallel')
    return dict(passed=True, scope='readonly archived runtime hashing; no live admission or coordinator', serialMedianMs=serial/1e6, parallelMedianMs=parallel/1e6, observedRatio=serial/parallel, images=4, pairs=3, hashesPerSample=6, bytesPerSample=expected_bytes, liveAdmissionProved=False, bootstrapCreationProved=False)

def audit(files, source, reference, target):
    result = validate(files, source, reference, target)
    p = decode(files['runtime-revalidation-proof.json'])
    changes = [('benchmarkBuild/sourceDirty',True),('benchmarkBuild/sourceCommit','0'*40),('runtimeApplied',True),('liveAdmissionProved',True),('archiveUnchanged',False),('samples/0/processHashCallsDelta',5),('samples/1/processHashBytesDelta',1),('samples/2/elapsedNs',True),('samples/3/mode','parallel'),('images/0/fileIdentity','different'),('images/1/path','K:/elsewhere/worker.exe')]
    for path, value in changes:
        bad = copy.deepcopy(p); node = bad; parts = path.split('/')
        for part in parts[:-1]: node = node[int(part)] if isinstance(node,list) else node[part]
        key = int(parts[-1]) if isinstance(node,list) else parts[-1]; node[key] = value
        damaged = dict(files, **{'runtime-revalidation-proof.json':json.dumps(bad).encode()})
        try: validate(damaged, source, reference, target)
        except (ValueError, KeyError, TypeError): continue
        raise ValueError('Runtime observer accepted mutation '+path)
    return dict(result, negativeAudits=len(changes))

def verify(run_info, archive):
    meta = decode(run_info.read_bytes()); local = Path(meta['taskDirectory'])
    source = load('runtime_source_pin','validate-update-health-actor-native.py').archive_pin(archive)
    need(source == meta['source'] and re.fullmatch(r'\d{8}-\d{6}-[0-9a-f]{8}',meta['run']), 'Source/run changed')
    reports = Path('/mnt/hgfs/shared/WinBridge/workflow-validation')
    need(Path(meta['reportDirectory']) == reports/meta['run']/'result', 'Wrong result namespace')
    reference = meta['reference']; need(re.fullmatch(r'\d{8}-\d{6}-[0-9a-f]{8}',reference['archivedRun']), 'Wrong archived run')
    old_raw = (reports/reference['archivedRun']/'report.json').read_bytes(); need(sha(old_raw) == reference['sourceReportSha256'], 'Old report changed')
    old = decode(old_raw)
    need(old['runtimeArchive']['directory'] == reference['archiveDirectory'] and old['runtimeArchive']['planSha256'] == reference['archivePlanSha256'] and old['runtimeArchive']['entries'] == 10, 'Archive differs from retained report')
    request = decode((local/'request.json').read_bytes()); accepted = decode((local/'accepted.json').read_bytes()); task = decode((local/'terminal.json').read_bytes())
    before = meta['infoBefore']; after = decode((local/'info-after.json').read_bytes()); context = before['fencedRequests']['context']
    submission = request['request']['request']; command = submission['command']
    need(request['requestContractVersion'] == 2 and request['context'] == context and request['request']['method'] == 'submit' and task['taskId'] == accepted['taskId'] and task['submission'] == accepted['submission'] == submission and task['status'] == 'succeeded' and type(task['exitCode']) is int and task['exitCode'] == 0, 'Wrong accepted/terminal task')
    need(submission['projectId'] == 'snapshot-fixture' and submission['idempotencyKey'] == local.name and command['kind'] == 'direct' and command['executable'] == 'pwsh.exe' and command['arguments'][:3] == ['-NoProfile','-NonInteractive','-Command'] and len(command['arguments']) == 4 and sha(command['arguments'][3].encode()) == meta['scriptSha256'], 'Wrong readable native command')
    need(before['build'] == after['build'] and before['generation'] == after['generation'] and after['fencedRequests']['context'] == context and before['activeTaskCount'] == after['activeTaskCount'] == 0 and all(not i.get(k) for i in (before,after) for k in ('maintenanceError','journalRecoveryRequired')), 'Installed worker changed/unhealthy')
    ready = load('runtime_ready','summarize-update-timings.py'); files = ready.verified_files(Path(meta['reportDirectory']))
    result = audit(files,source,reference,old['target'])
    need(ready.verified_files(Path(meta['reportDirectory'])) == files, 'Result changed on reread')
    return dict(result,run=meta['run'],taskId=task['taskId'],filesVerifiedTwice=len(files),installedUnchanged=True,reportSha256=sha(files['report.json']),proofSha256=sha(files['runtime-revalidation-proof.json']))

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run-info',required=True,type=Path); parser.add_argument('--source-archive',required=True,type=Path)
    args = parser.parse_args(); print(json.dumps(verify(args.run_info,args.source_archive),indent=2))
