#!/usr/bin/env python3
"""Compare two already verified Desktop binaries in an isolated Windows runtime."""
import argparse
import json
from pathlib import Path, PureWindowsPath
import runpy
import shutil
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
gui = runpy.run_path(str(ROOT/'scripts/validate-desktop-prepare-native.py'))
check, rpc, reader, common = (gui[key] for key in ('check', 'rpc', 'reader', 'common'))
save, endpoint = gui['save'], gui['endpoint']


def reference(meta_path, ep):
    meta = json.loads(meta_path.read_text())
    report = check.read_verified_report(Path(meta['reportDirectory']))
    check.verify_report(report, meta)
    task = rpc.call(ep, dict(method='get_task', taskId=meta['taskId']))['task']
    if (meta['mode'] != 'full' or task['status'] != 'succeeded' or task['exitCode'] != 0
            or report['artifactQueryCopies'] != dict(status='retained', reason='requested')):
        raise ValueError('Each reference requires a successful full gate and retained query copies')
    return meta['source']['sourceCommit'], {
        artifact['descriptor']['role']: dict(path=artifact['query']['image']['path'], sha256=artifact['sha256'])
        for artifact in report['artifacts']}


def verify(files, meta):
    def read(name):
        return json.loads(files[name].decode('utf-8-sig'))

    runner = read('report.json')
    proof = read('desktop-idle.json')
    if (runner['kind'] != 'desktop_idle_native_run' or runner['passed'] is not True
            or runner['installedRuntimeChanged'] is not False or runner['exitCode'] != 0
            or proof['kind'] != 'desktop_idle_cpu_pair' or proof['passed'] is not True
            or proof['workerSha256'] != meta['images']['worker']['sha256']
            or proof['workerJobEmpty'] is not True):
        raise ValueError('Incomplete or unbound CPU benchmark')
    if [trial['variant'] for trial in proof['trials']] != ['baseline', 'candidate']:
        raise ValueError('Wrong paired order')

    def owned(prefix):
        process = read(prefix+'-process.json')
        cleanup = read(prefix+'-cleanup.json')
        if (cleanup['confirmed'] is not True or cleanup['job'] != process['job']
                or process['identity']['processId'] != process['pid']
                or process['identity']['jobName'] != process['job']):
            raise ValueError('Original process and Job cleanup proof differ')
        return process

    jobs = {owned('worker')['job']}
    result = []
    for trial in proof['trials']:
        variant = trial['variant']
        process = owned(variant+'-desktop')
        if (trial['sha256'] != meta['images'][variant]['sha256'] or trial['ownedJobEmpty'] is not True
                or process['job'] in jobs or [sample['mode'] for sample in trial['samples']] != ['hidden', 'visible']):
            raise ValueError('Unexpected Desktop image, window sequence or Job')
        jobs.add(process['job'])
        for sample in trial['samples']:
            visible = sample['mode'] == 'visible'
            before, after = sample['beforeWindow'], sample['afterWindow']
            if (before != after or before['pid'] != process['pid'] or before['visible'] is not visible
                    or (visible and before['title'] != 'WinBridge - TEST: idle CPU')):
                raise ValueError('Owned Tauri window changed during the sample')
            counts = [sample[name] for name in ('wallMs', 'desktopProcesses', 'desktopKernelTicks',
                                              'desktopUserTicks', 'workerKernelTicks', 'workerUserTicks')]
            if (sample.get('workerExit') is not None or type(sample.get('workerProcesses')) is not int
                    or sample['workerProcesses'] < 1
                    or type(sample.get('workerTotalProcesses')) is not int
                    or sample['workerTotalProcesses'] < sample['workerProcesses']):
                raise ValueError('Invalid live worker Job membership')
            if any(type(n) is not int or n < 0 for n in counts) or counts[0] < 12000 or counts[1] <= 1:
                raise ValueError('Invalid interval or Job CPU totals')
            wall_ms, children, kernel, user, worker_kernel, worker_user = counts
            observations = []
            log = files.get(variant+'-logs-desktop.jsonl', b'')
            for line in log.decode('utf-8-sig').splitlines():
                row = json.loads(line)
                if (row['event'] == 'ui.heartbeat' and row['pid'] == process['pid']
                        and type(sample.get('startedAtMs')) is int
                        and type(sample.get('finishedAtMs')) is int
                        and sample['startedAtMs'] <= row['timestampMs'] <= sample['finishedAtMs']):
                    observations.append(dict(timestampMs=row['timestampMs'],
                        **{key: row['details'].get(key) for key in
                           ('documentHidden', 'nativeVisible', 'nativeMinimized', 'displayPollCount')}))
            result.append(dict(variant=variant, mode=sample['mode'], wallMs=wall_ms, desktopProcesses=children,
                               desktopPercentOfOneCore=(kernel+user)/(wall_ms*100),
                               workerPercentOfOneCore=(worker_kernel+worker_user)/(wall_ms*100),
                               visibilityObservations=observations))
    return dict(passed=True, filesVerifiedTwice=len(files), trials=result)


def observe(meta_path):
    meta = json.loads(meta_path.read_text())
    if not meta.get('taskId'):
        raise ValueError('Acceptance unknown. Reconcile the original request before proceeding')
    ep = endpoint(Path(meta['controllerConfig']))
    cursor = 0
    while True:
        task = rpc.call(ep, dict(method='get_task', taskId=meta['taskId']))['task']
        while chunks := rpc.call(ep, dict(method='read_output', taskId=meta['taskId'], afterSequence=cursor))['chunks']:
            for chunk in chunks:
                cursor = chunk['sequence']
                print(bytes(chunk['bytes']).decode('utf-8', errors='replace'), end='', flush=True)
        if task['status'] not in ('queued', 'running'):
            break
        time.sleep(3)
    terminal = meta_path.with_name('terminal.json')
    if not terminal.exists():
        save(terminal, task)
    directory = Path(meta['reportDirectory'])
    if task['status'] != 'succeeded' or task['exitCode'] != 0:
        raise ValueError(f"Original CPU fixture {task['status']}. Preserve {meta_path}. "
                         + gui['describe_failure'](directory))
    print(json.dumps(verify(reader.verified_files(directory), meta), indent=2), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-archive', type=Path)
    parser.add_argument('--baseline', type=Path)
    parser.add_argument('--candidate', type=Path)
    parser.add_argument('--controller-config', type=Path, default=ROOT/'.winbridge/controller-snapshot.local.json')
    parser.add_argument('--observe', type=Path)
    args = parser.parse_args()
    if args.observe:
        return observe(args.observe)
    if not all((args.source_archive, args.baseline, args.candidate)):
        parser.error('--source-archive, --baseline and --candidate are required')
    free = shutil.disk_usage(ROOT).free
    if free < 6 * 1024**3:
        raise ValueError('Less than 6 GiB Debian free')
    source = gui['archive_reader'].archive_pin(args.source_archive, require_built_ui=False)
    cfg = args.controller_config.resolve()
    ep = endpoint(cfg)
    old, baseline = reference(args.baseline, ep)
    new, candidate = reference(args.candidate, ep)
    if old == new or baseline['desktop']['sha256'] == candidate['desktop']['sha256']:
        raise ValueError('Two distinct Desktop builds are required')
    images = dict(worker=baseline['worker'], baseline=baseline['desktop'], candidate=candidate['desktop'])
    info = rpc.call(ep, dict(method='info'))['info']
    project = check.validation_project(info, 'snapshot-fixture')
    run = time.strftime('%Y%m%d-%H%M%S', time.gmtime())+'-'+uuid.uuid4().hex[:8]
    local = ROOT/'.winbridge/desktop-idle'/run
    local.mkdir(parents=True)
    shared = Path('/mnt/hgfs/shared')
    report = shared/'WinBridge/desktop-idle'/run/'result'
    windows_shared = PureWindowsPath('K:/VMs/shared')
    peer = windows_shared/report.relative_to(shared)
    archive = windows_shared/args.source_archive.resolve().relative_to(shared)
    work = PureWindowsPath(project['workspaceRoot'])/'workflow-validation'/('retained-desktop-idle-'+run)
    ps = rpc.ps_string
    script = f"""$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$work={ps(str(work))};$archive={ps(str(archive))};$peer={ps(str(peer))}
foreach($path in @($work,$archive,$peer)){{
 $ancestor=[IO.Path]::GetFullPath($path)
 while($ancestor){{
  try{{if([IO.File]::GetAttributes($ancestor) -band [IO.FileAttributes]::ReparsePoint){{throw 'Linked CPU fixture path'}}}}catch [IO.FileNotFoundException]{{}}catch [IO.DirectoryNotFoundException]{{}}
  $ancestor=[IO.Path]::GetDirectoryName($ancestor)
 }}
}}
if(Test-Path -LiteralPath $work){{throw 'Existing CPU fixture preserved'}}
if([IO.DriveInfo]::new('K:\\').AvailableFreeSpace -lt 6GB){{throw 'Less than 6 GiB Windows free'}}
[void][IO.Directory]::CreateDirectory($work)
$copy=Join-Path $work 'source.zip'
[IO.File]::Copy($archive,$copy,$false)
if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne {ps(source['archiveSha256'])}){{throw 'Archive copy changed'}}
Expand-Archive -LiteralPath $copy -DestinationPath $work
$source=Join-Path $work 'winbridge';$reports=Join-Path $work 'reports'
& pwsh.exe -NoProfile -NonInteractive -File (Join-Path $source 'scripts/test-desktop-idle-cpu-native.ps1') -SourceDirectory $source -ReportDirectory $reports -ImagesJson {ps(json.dumps(images))}
$code=$LASTEXITCODE
if(Test-Path -LiteralPath $reports){{
 [void][IO.Directory]::CreateDirectory($peer)
 foreach($f in Get-ChildItem -LiteralPath $reports -File){{[IO.File]::Copy($f.FullName,(Join-Path $peer $f.Name),$false)}}
}}
exit $code
"""
    request = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId=project['id'],
                   idempotencyKey='desktop-idle-'+run, timeoutMs=600000,
                   command=dict(kind='direct', executable='pwsh.exe',
                                arguments=['-NoProfile', '-NonInteractive', '-Command', script], workingDirectory='.'))
    envelope = dict(requestContractVersion=2, context=info['fencedRequests']['context'],
                    request=dict(method='submit', request=request))
    meta = dict(taskId=None, controllerConfig=str(cfg), reportDirectory=str(report),
                source=source, windowsWorkDirectory=str(work), availableBytesBefore=free,
                baselineCommit=old, candidateCommit=new, images=images)
    save(local/'request.json', envelope)
    save(local/'run-info.json', meta)
    reply = common.submit_fenced(rpc, ep, envelope)
    save(local/'acceptance.json', reply)
    if (reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']
            or reply.get('response', {}).get('kind') != 'task'):
        raise ValueError(f'Acceptance unconfirmed. Reconcile {local}')
    meta['taskId'] = reply['response']['task']['taskId']
    save(local/'accepted-run-info.json', meta)
    print(f'Accepted CPU fixture {meta["taskId"]}. Observe {local}', flush=True)
    observe(local/'accepted-run-info.json')


if __name__ == '__main__':
    main()
