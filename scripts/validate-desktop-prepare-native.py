#!/usr/bin/env python3
"""Actual owned Windows GUI gate, after the same source's full component gate."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path, PureWindowsPath
import shutil
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


check = load('desktop_gate_check', 'check-updater.py')
reader = load('desktop_gate_reader', 'summarize-update-timings.py')
rpc = load('desktop_gate_rpc', 'validate-workflow-native.py')
common = load('desktop_gate_common', 'run-update-service-main-native.py')
archive_reader = load('desktop_gate_archive', 'validate-update-health-actor-native.py')


def save(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)


def endpoint(config):
    cfg = json.loads(config.read_text())
    return Path(cfg['stateDirectory']) / ('controller-' + cfg['instanceId'] + '.sock')


def verify(files, source):
    def data(name):
        return json.loads(files[name].decode('utf-8-sig'))
    report, proof = data('report.json'), data('desktop-validation.json')
    if report.get('passed') is not True or report.get('exitCode') != 0:
        raise ValueError('Actual GUI test did not pass')
    for document in (report, proof):
        for field, expected in dict(runtimeApplied=False, networkStarted=False,
                                    windowsOpened=True, endToEndUpdateValidated=False).items():
            if document.get(field) is not expected:
                raise ValueError('GUI gate scope differs: ' + field)
    build = proof['sourceBuild']
    if (build['sourceCommit'] != source['sourceCommit'] or build['sourceDirty'] is not False
            or build['sourceManifestSha256'] != source['manifestSha256']):
        raise ValueError('Actual worker provenance differs')
    for field in ('blockedForegroundAndBackground', 'restoredAfterGateRelease',
                  'ownedGuiJobsEmpty', 'originalSupervisorExited', 'workerSurvivedGuiQuit'):
        if proof.get(field) is not True:
            raise ValueError('Missing actual native evidence: ' + field)
    if proof.get('genuineSdkCompatibilityValidated') is not False:
        raise ValueError('GUI fixture cannot claim SDK compatibility')
    saved, exited = proof['saved'], proof['exited']
    if (saved['phase'] != 'saved' or saved['driverActive'] is not False
            or exited['phase'] != 'exited' or exited['driverActive'] is not False
            or exited['exitCustodyHeld'] is not True
            or saved['requestId'] != proof['requestId'] or exited['requestId'] != proof['requestId']
            or saved['launchId'] != exited['launchId']):
        raise ValueError('Original Save/Exit scope or physical custody differs')
    armed, waiting, gui_saved, restored = map(data, (
        'gui-prepare.json', 'gui-prepare.waiting.json', 'gui-prepare.saved.json', 'gui-restored.json'))
    if (armed.get('passed') is not True or armed.get('wrongParentRefusedBeforeSql') is not True
            or armed.get('ackHeld') is not True or waiting.get('frontendAdmissionClosed') is not True
            or waiting.get('backendNotSaved') is not True or gui_saved.get('passed') is not True
            or gui_saved.get('actualUiBlocked') is not True or restored.get('passed') is not True
            or restored.get('actualDomCommand') is not True or restored.get('actualDomWorkflow') is not True
            or restored.get('actualDomDelivery') is not True or restored.get('actualDomPreferences') is not True):
        raise ValueError('Actual DOM/queue/wrong-parent evidence incomplete')
    if gui_saved['state'] != restored['state']:
        raise ValueError('Reopened scoped state differs from actual Saved state')
    if data('worker-cleanup.json').get('confirmed') is not True:
        raise ValueError('Original worker and whole Job cleanup not confirmed')
    if any('.private.' in name for name in files):
        raise ValueError('Private fixture capability leaked into reports')
    return dict(passed=True, filesVerifiedTwice=len(files),
                reportSha256=hashlib.sha256(files['report.json']).hexdigest(), requestId=proof['requestId'])


def observe(meta_path):
    meta = json.loads(meta_path.read_text())
    if not meta.get('taskId'):
        raise ValueError('Acceptance unknown; reconcile original saved request, never resubmit')
    ep = endpoint(Path(meta['controllerConfig']))
    cursor = 0
    while True:
        task = rpc.call(ep, dict(method='get_task', taskId=meta['taskId']))['task']
        chunks = rpc.call(ep, dict(method='read_output', taskId=meta['taskId'], afterSequence=cursor))['chunks']
        for chunk in chunks:
            cursor = chunk['sequence']
            print(bytes(chunk['bytes']).decode('utf-8', errors='replace'), end='', flush=True)
        if task['status'] not in ('queued', 'running'):
            break
        time.sleep(2)
    terminal = meta_path.with_name('terminal.json')
    if not terminal.exists():
        save(terminal, task)
    if task['status'] != 'succeeded' or task['exitCode'] != 0:
        raise ValueError('Original GUI task ' + task['status'] + '; preserve context and inspect ' + str(meta_path))
    directory = Path(meta['reportDirectory'])
    first, second = reader.verified_files(directory), reader.verified_files(directory)
    if first != second:
        raise ValueError('Published GUI report changed between verification reads')
    print(json.dumps(verify(first, meta['source']), ensure_ascii=False), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-archive', type=Path)
    parser.add_argument('--component-metadata', type=Path)
    parser.add_argument('--controller-config', type=Path, default=ROOT / '.winbridge/controller-snapshot.local.json')
    parser.add_argument('--observe', type=Path)
    args = parser.parse_args()
    if args.observe:
        observe(args.observe)
        return
    if not args.source_archive or not args.component_metadata:
        parser.error('--source-archive and --component-metadata required')
    source = archive_reader.archive_pin(args.source_archive, require_built_ui=True)
    component_meta = json.loads(args.component_metadata.read_text())
    files = reader.verified_files(Path(component_meta['reportDirectory']))
    component = json.loads(files['report.json'].decode('utf-8-sig'))
    check.verify_report(component, component_meta, args.source_archive)
    if component_meta['mode'] != 'full' or component_meta['source'] != source:
        raise ValueError('Same exact source full gate required')
    cfg_path = args.controller_config.resolve()
    ep = endpoint(cfg_path)
    component_task = rpc.call(ep, dict(method='get_task', taskId=component_meta['taskId']))['task']
    if component_task['status'] != 'succeeded' or component_task['exitCode'] != 0:
        raise ValueError('Full component task not confirmed successful')
    info = rpc.call(ep, dict(method='info'))['info']
    if (info['platform'] != 'windows' or info['activeTaskCount'] != 0
            or info.get('maintenanceError') or info.get('journalRecoveryRequired')
            or info['controllerConnection']['state'] != 'connected'):
        raise ValueError('Healthy idle ordinary worker required')
    free = shutil.disk_usage(ROOT).free
    if free < 6 * 1024**3:
        raise ValueError('Less than 6 GiB Debian free')
    project = next(p for p in info['projects'] if p['id'] == 'snapshot-fixture' and p['allowDirectCommands'])
    run = time.strftime('%Y%m%d-%H%M%S', time.gmtime()) + '-' + uuid.uuid4().hex[:8]
    local = ROOT / '.winbridge/desktop-native' / run
    local.mkdir(parents=True)
    report = Path('/mnt/hgfs/shared/WinBridge/desktop-native') / run / 'result'
    peer = PureWindowsPath('K:/VMs/shared/WinBridge/desktop-native') / run / 'result'
    work = PureWindowsPath(project['workspaceRoot']) / 'workflow-validation' / ('retained-desktop-' + run)
    archive = PureWindowsPath('K:/VMs/shared') / args.source_archive.resolve().relative_to('/mnt/hgfs/shared')
    component_path = PureWindowsPath('K:/VMs/shared') / Path(component_meta['reportDirectory']).relative_to('/mnt/hgfs/shared') / 'report.json'
    ps = rpc.ps_string
    script = f'''$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$work={ps(str(work))};$archive={ps(str(archive))};$peer={ps(str(peer))}
foreach($path in @($work,$archive,$peer)){{
 $ancestor=[IO.Path]::GetFullPath($path)
 while($ancestor){{
  try{{if([IO.File]::GetAttributes($ancestor) -band [IO.FileAttributes]::ReparsePoint){{throw 'Linked GUI fixture path'}}}}catch [IO.FileNotFoundException]{{}}catch [IO.DirectoryNotFoundException]{{}}
  $ancestor=[IO.Path]::GetDirectoryName($ancestor)
 }}
}}
if(Test-Path -LiteralPath $work){{throw 'Existing GUI context preserved; no replay'}}
if([IO.DriveInfo]::new('K:\\').AvailableFreeSpace -lt 6GB){{throw 'Less than 6 GiB Windows free'}}
[void][IO.Directory]::CreateDirectory($work)
$copy=Join-Path $work ([IO.Path]::GetFileName($archive));[IO.File]::Copy($archive,$copy,$false)
if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(source['archiveSha256'])}){{throw 'Copied source changed'}}
Expand-Archive -LiteralPath $copy -DestinationPath $work
& pwsh.exe -NoProfile -NonInteractive -File (Join-Path $work 'winbridge/scripts/test-desktop-prepare-native.ps1') -SourceDirectory (Join-Path $work 'winbridge') -SourceArchive $copy -SourceArchiveSha256 {ps(source['archiveSha256'])} -ComponentReport {ps(str(component_path))} -ComponentReportSha256 {ps(hashlib.sha256(files['report.json']).hexdigest())} -ReportDirectory (Join-Path $work 'reports')
$code=$LASTEXITCODE
if(Test-Path -LiteralPath (Join-Path $work 'reports')){{
 [void][IO.Directory]::CreateDirectory($peer)
 foreach($f in Get-ChildItem -LiteralPath (Join-Path $work 'reports') -File){{[IO.File]::Copy($f.FullName,(Join-Path $peer $f.Name),$false)}}
}}
exit $code
'''
    request = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId=project['id'],
                   idempotencyKey='desktop-native-' + run, timeoutMs=1800000,
                   command=dict(kind='direct', executable='pwsh.exe',
                                arguments=['-NoProfile', '-NonInteractive', '-Command', script], workingDirectory='.'))
    envelope = dict(requestContractVersion=2, context=info['fencedRequests']['context'], request=dict(method='submit', request=request))
    save(local / 'request.json', envelope)
    meta = dict(schemaVersion=1, taskId=None, source=source, controllerConfig=str(cfg_path),
                reportDirectory=str(report), windowsWorkDirectory=str(work), availableBytesBefore=free)
    save(local / 'run-info.json', meta)
    print('GUI gate: ordinary worker/controller stay running; separate automatic windows, do not touch. ' + str(local / 'run-info.json'), flush=True)
    reply = common.submit_fenced(rpc, ep, envelope)
    save(local / 'acceptance.json', reply)
    if (reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']
            or reply.get('response', {}).get('kind') != 'task'):
        raise ValueError('Acceptance unconfirmed; reconcile original saved request, never resubmit')
    meta['taskId'] = reply['response']['task']['taskId']
    save(local / 'accepted-run-info.json', meta)
    observe(local / 'accepted-run-info.json')


if __name__ == '__main__':
    main()
