#!/usr/bin/env python3
"""Measure Windows worker, updater and Desktop CPU through the existing controller.

Requests are saved before submission; an uncertain submission is never replayed.
No worker is started, stopped or reconfigured. Each snapshot is itself a worker
task and can affect CPU during the interval; use measure-worker-idle.ps1 through
the external launcher for idle CPU outside the task queue. Requires the native controller.
"""
import argparse
from datetime import datetime
import importlib.util
import json
from pathlib import Path
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
NATIVE_WINDOWS = ROOT / 'scripts/lib/native-desktop-windows.ps1'
spec = importlib.util.spec_from_file_location('native', ROOT / 'scripts/validate-workflow-native.py')
native = importlib.util.module_from_spec(spec)
spec.loader.exec_module(native)
spec = importlib.util.spec_from_file_location('fenced_submit', ROOT / 'scripts/run-update-service-main-native.py')
fenced = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fenced)

SCRIPT = r"""$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class WinBridgeIdleThreadDescription {
 [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr OpenThread(uint access,bool inherit,uint id);
 [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread,out IntPtr description);
 [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
 public static string Read(uint id) {
  var handle=OpenThread(0x0800,false,id); // THREAD_QUERY_LIMITED_INFORMATION, read only
  if(handle==IntPtr.Zero) return null;
  var text=IntPtr.Zero;
  try {
   if(GetThreadDescription(handle,out text)<0 || text==IntPtr.Zero) return null;
   return Marshal.PtrToStringUni(text);
  } catch(EntryPointNotFoundException) { return null; }
  finally { if(text!=IntPtr.Zero) LocalFree(text); CloseHandle(handle); }
 }
}
'@
$roles=@{'winbridge-worker.exe'='worker';'winbridge-update.exe'='updater';'winbridge-desktop.exe'='desktop'}
$compilerNames=@('cargo.exe','rustc.exe','link.exe','lld-link.exe')
$filter=(@($roles.Keys) + @('msedgewebview2.exe') + $compilerNames | ForEach-Object { "Name='$_'" }) -join ' OR '
$census=@{}
foreach ($item in Get-CimInstance Win32_Process -Filter $filter -Property Name,ProcessId,ParentProcessId,SessionId,CreationDate) {
  $census[[int]$item.ProcessId]=$item
}
$probe=Get-CimInstance Win32_Process -Filter "ProcessId=$PID" -Property ParentProcessId
$workerId=[int]$probe.ParentProcessId
$probeSession=(Get-Process -Id $PID).SessionId
$activeCompilers=@($census.Values | Where-Object { $_.SessionId -eq $probeSession -and $_.Name -in $compilerNames }).Count
function Find-Desktop($item) {
  while ($item.Name -ieq 'msedgewebview2.exe') {
    $parent=$census[[int]$item.ParentProcessId]
    # A reused parent PID could point to an unrelated, more recent process.
    if (!$parent -or $parent.SessionId -ne $item.SessionId -or $parent.CreationDate -ge $item.CreationDate) { return }
    $item=$parent
  }
  if ($item.Name -ieq 'winbridge-desktop.exe') { return [int]$item.ProcessId }
}
$skipped=@()
$samples=@(foreach ($item in $census.Values) {
  $role=$roles[$item.Name]
  $desktopId=$null
  if (!$role) {
    $desktopId=Find-Desktop $item
    if (!$desktopId) { continue }
    $role='desktop-webview'
  }
  try {
    $p=Get-Process -Id $item.ProcessId
    $started=$p.StartTime.ToUniversalTime()
    if (!$p.Path -or !$item.CreationDate -or [Math]::Abs(($started - $item.CreationDate.ToUniversalTime()).TotalMilliseconds) -gt 1) {
      throw 'Process changed since the census'
    }
    $threads=@(if ($role -eq 'worker') {
      foreach ($thread in $p.Threads) {
        try { [ordered]@{id=$thread.Id;startedUtc=$thread.StartTime.ToUniversalTime().ToString('o');
          name=[WinBridgeIdleThreadDescription]::Read($thread.Id);cpuMs=$thread.TotalProcessorTime.TotalMilliseconds} }
        catch { continue } # A thread can leave while the process remains alive.
      }
    })
    $windows=@()
    if ($role -eq 'desktop' -and $item.SessionId -eq $probeSession) {
      try { $windows=@(Get-NativeDesktopWindows $p.Id) }
      catch {} # Keep process counters even if window state cannot be read.
    }
    [ordered]@{pid=$p.Id; parentPid=[int]$item.ParentProcessId; desktopPid=$desktopId; role=$role;
      path=$p.Path; startedUtc=$started.ToString('o'); utc=[DateTime]::UtcNow.ToString('o');
      cpuMs=$p.TotalProcessorTime.TotalMilliseconds; userMs=$p.UserProcessorTime.TotalMilliseconds;
      kernelMs=$p.PrivilegedProcessorTime.TotalMilliseconds; workingSetBytes=$p.WorkingSet64; threads=$threads;
      mainWindowVisible=$null;nativeWindows=$windows}
  } catch {
    $skipped+=@([ordered]@{pid=$item.ProcessId;role=$role;reason=$_.Exception.Message})
  }
})
[ordered]@{workerPid=$workerId; processes=$samples; skipped=$skipped; activeCompilerCount=$activeCompilers} | ConvertTo-Json -Depth 6 -Compress
"""


def desktop_main_visibility(windows):
    """Diagnostic classification only; captions never authorize process actions.

    Main and attention popup share Tauri's class. Prefer the fixed main caption;
    retain the old single-window fallback for explicitly labelled test windows.
    """
    tauri = [w for w in windows if w.get('windowClass') == 'Tauri Window']
    main = [w for w in tauri if w.get('title') in
            ('WinBridge — журнал задач', 'WinBridge - журнал задач')]
    if not main and len(tauri) == 1 and tauri[0].get('title') not in (
            'WinBridge — требуется внимание', 'WinBridge - требуется внимание'):
        main = tauri
    if len(main) == 1 and type(main[0].get('visible')) is bool:
        return main[0]['visible']
    return None


def identity(row):
    return row['pid'], row['startedUtc'], row['path']


def compare(first, last):
    previous = {identity(row): row for row in first['processes']}
    current = {identity(row): row for row in last['processes']}
    worker = next((key for key, row in previous.items()
                   if row['role'] == 'worker' and row['pid'] == first['workerPid']), None)
    if first['workerPid'] != last['workerPid'] or worker not in current:
        raise ValueError('Worker running the diagnostic changed between snapshots')
    measurements = []
    desktops = []
    for key, row in current.items():
        if key not in previous:
            continue
        old = previous[key]
        wall = (datetime.fromisoformat(row['utc']) - datetime.fromisoformat(old['utc'])).total_seconds()
        cpu = row['cpuMs'] - old['cpuMs']
        if wall <= 0 or cpu < 0 or row['role'] != old['role'] or row['desktopPid'] != old['desktopPid']:
            raise ValueError(f'Process sample changed or has invalid counters: {key}')
        if row['role'] == 'desktop':
            desktops.append(dict(pid=row['pid'], before=old.get('mainWindowVisible'),
                                 after=row.get('mainWindowVisible')))
        # A TID may be reused while its process survives. Bind its counters to
        # creation time; legacy saved samples without that field remain readable.
        thread_key = lambda t: (t['id'], t.get('startedUtc'))
        threads = {thread_key(t): t for t in old['threads']}
        hot = [dict(id=t['id'], startedUtc=t.get('startedUtc'), name=t.get('name'),
                    cpuMs=t['cpuMs'] - threads[thread_key(t)]['cpuMs']) for t in row['threads']
               if thread_key(t) in threads and t['cpuMs'] >= threads[thread_key(t)]['cpuMs']]
        measurements.append(dict(pid=row['pid'], role=row['role'], path=row['path'], desktopPid=row['desktopPid'],
                                 elapsedSeconds=wall, cpuMs=cpu, percentOfOneCore=cpu / (wall * 10),
                                 userMs=row['userMs'] - old['userMs'], kernelMs=row['kernelMs'] - old['kernelMs'],
                                 hottestThreads=sorted(hot, key=lambda t: -t['cpuMs'])[:5]))
    return dict(workerPid=last['workerPid'],
                processes=sorted(measurements, key=lambda row: -row['percentOfOneCore']),
                desktopMainWindows=sorted(desktops, key=lambda row: row['pid']),
                entered=[current[key] for key in current if key not in previous],
                left=[previous[key] for key in previous if key not in current],
                skipped=first['skipped'] + last['skipped'])


def worker_boundary(info, expected):
    context = (info.get('fencedRequests') or {}).get('context')
    if context is None:
        raise ValueError('Worker does not report a journal context')
    if (info['generation'] != expected['generation'] or info['build'] != expected['build']
            or context != (expected.get('fencedRequests') or {}).get('context')):
        raise ValueError('Connected worker or journal changed during the measurement')
    catalog = info.get('contractCatalog') or {}
    queue = catalog.get('queueControl') or {}
    scheduling = catalog.get('workScheduling') or {}
    return dict(activeTaskCount=info.get('activeTaskCount'), pendingRoots=queue.get('pendingRoots'),
                queuedOperations=scheduling.get('queuedOperations'), occupiedSlots=scheduling.get('occupiedSlots'),
                uncertainSlots=scheduling.get('uncertainSlots'), queueMode=queue.get('mode'),
                updatePhase=((info.get('updateCoordination') or {}).get('lease') or {}).get('phase'),
                recoveryRequired=bool(info.get('journalRecoveryRequired')))


def require_idle(boundary):
    if boundary['updatePhase'] not in (None, 'source_held'):
        raise ValueError(f'Update phase {boundary["updatePhase"]} is outside this idle measurement')
    # SourceHeld contributes one durable reservation even after the compiler
    # exits. Keep that phase in the evidence and check live compilers separately.
    counters = dict(activeTaskCount=0, pendingRoots=0, queuedOperations=0, uncertainSlots=0,
                    occupiedSlots=int(boundary['updatePhase'] == 'source_held'))
    for field, expected in counters.items():
        if type(boundary[field]) is not int or boundary[field] != expected:
            raise ValueError(f'Idle measurement requires {field}={expected}, observed {boundary[field]}')
    if boundary['recoveryRequired']:
        raise ValueError('Worker requires journal recovery; idle measurement stopped')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--controller-config', type=Path, required=True)
    parser.add_argument('--samples', type=int, default=3)
    parser.add_argument('--interval', type=float, default=15)
    args = parser.parse_args()
    if not 2 <= args.samples <= 10 or not 5 <= args.interval <= 60:
        parser.error('Use 2..10 samples and a 5..60 second idle interval')
    config = json.loads(args.controller_config.read_text())
    endpoint = Path(config['stateDirectory']) / ('controller-' + config['instanceId'] + '.sock')
    info = native.call(endpoint, {'method': 'info'})['info']
    if info['platform'] != 'windows':
        raise ValueError('A Windows worker is required')
    require_idle(worker_boundary(info, info))
    run = time.strftime('%Y%m%d-%H%M%S', time.gmtime()) + '-' + uuid.uuid4().hex[:8]
    directory = ROOT / '.winbridge/idle-diagnostics' / run
    directory.mkdir(parents=True)
    probe = NATIVE_WINDOWS.read_text() + '\n' + SCRIPT
    (directory / 'worker.json').write_text(json.dumps({k: info.get(k) for k in
        ('build', 'generation', 'activeTaskCount')}, indent=2))
    print('Diagnostics: ' + str(directory), flush=True)
    samples = []
    for index in range(args.samples):
        before = worker_boundary(native.call(endpoint, {'method': 'info'})['info'], info)
        (directory / f'{index}-before.json').write_text(json.dumps(before, indent=2))
        require_idle(before)
        request = dict(protocolVersion=1, requestId=str(uuid.uuid4()), projectId='snapshot-fixture',
            idempotencyKey='idle-diagnostic-' + run + '-' + str(index), timeoutMs=60000,
            command=dict(kind='direct', executable='pwsh.exe', workingDirectory='.',
                arguments=['-NoProfile', '-NonInteractive', '-Command', probe]))
        saved = directory / f'{index}-submission.json'
        envelope = dict(requestContractVersion=2, context=info['fencedRequests']['context'],
                        request=dict(method='submit', request=request))
        meta = dict(request=request, envelope=envelope, taskId=None)
        saved.write_text(json.dumps(meta, indent=2))
        reply = fenced.submit_fenced(native, endpoint, envelope)
        (directory / f'{index}-acceptance.json').write_text(json.dumps(reply, indent=2))
        if reply.get('outcome') != 'responded' or reply.get('context') != envelope['context']:
            raise RuntimeError('Snapshot acceptance unconfirmed; inspect saved request, do not resubmit: ' + str(saved))
        response = reply['response']
        if response.get('kind') != 'task':
            raise RuntimeError('Snapshot rejected; inspect saved acceptance: ' + str(saved))
        task = response['task']
        meta['taskId'] = task['taskId']
        saved.write_text(json.dumps(meta, indent=2))
        deadline = time.monotonic() + 90
        while task['status'] in {'queued', 'running'}:
            if time.monotonic() > deadline:
                raise TimeoutError('Observe saved task; do not resubmit: ' + str(saved))
            time.sleep(.25)
            task = native.call(endpoint, dict(method='get_task', taskId=task['taskId']))['task']
        (directory / f'{index}-terminal.json').write_text(json.dumps(task, indent=2))
        if task['submission'] != request or task['taskId'] != meta['taskId']:
            raise ValueError('Terminal task differs from the saved request')
        chunks, sequence = [], 0
        while True:
            page = native.call(endpoint, dict(method='read_output', taskId=task['taskId'],
                                             afterSequence=sequence))['chunks']
            if not page:
                break
            if page[-1]['sequence'] <= sequence:
                raise ValueError('Output cursor did not advance')
            chunks.extend(page)
            sequence = page[-1]['sequence']
        for stream in ('stdout', 'stderr'):
            raw = b''.join(bytes(c['bytes']) for c in chunks if c['stream'] == stream)
            (directory / f'{index}-{stream}.log').write_bytes(raw)
        if task['status'] != 'succeeded' or task['exitCode'] != 0 or task['outputTruncated']:
            raise RuntimeError('Snapshot failed; inspect saved output and task: ' + str(saved))
        snapshot = json.loads((directory / f'{index}-stdout.log').read_bytes())
        for process in snapshot['processes']:
            if process['role'] == 'desktop':
                process['mainWindowVisible'] = desktop_main_visibility(process.get('nativeWindows', []))
        if type(snapshot.get('activeCompilerCount')) is not int or snapshot['activeCompilerCount'] != 0:
            raise ValueError('An active compiler or missing compiler observation invalidates the idle sample')
        if not any(row['role'] == 'worker' and row['pid'] == snapshot['workerPid']
                   for row in snapshot['processes']):
            raise ValueError('Could not sample the worker that ran the diagnostic; inspect saved process identities')
        after = worker_boundary(native.call(endpoint, {'method': 'info'})['info'], info)
        (directory / f'{index}-after.json').write_text(json.dumps(after, indent=2))
        require_idle(after)
        snapshot['workerBefore'] = before
        snapshot['workerAfter'] = after
        samples.append(snapshot)
        print(f'Sample {index + 1}: {len(snapshot["processes"])} processes, '
              f'{len(snapshot["skipped"])} skipped', flush=True)
        if index + 1 < args.samples:
            time.sleep(args.interval)
    intervals = [compare(first, last) for first, last in zip(samples, samples[1:])]
    report = dict(schemaVersion=4, generation=info['generation'], build=info['build'], samples=samples, intervals=intervals,
        caveat='Each snapshot executes as a worker task and can increase CPU; use the external launcher observer for true idle. '
               'The worker queue, compiler census and Desktop Tauri-window visibility are sampled at interval boundaries. '
               'One occupied slot can represent the recorded SourceHeld reservation. '
               'Missing or ambiguous Tauri windows are reported as unknown. Work or window changes between samples can affect CPU.')
    report_path = directory / 'report.json'
    report_path.write_text(json.dumps(report, indent=2))
    print(f'Report: {report_path}')
    for index, interval in enumerate(intervals, 1):
        print(f'Interval {index} (% of one core):')
        for row in interval['processes']:
            print(f'  {row["role"]:16} PID {row["pid"]:6} {row["percentOfOneCore"]:6.2f}%')
        observed = {True: 'visible', False: 'hidden', None: 'unknown'}
        for window in interval['desktopMainWindows']:
            print(f'  Desktop window PID {window["pid"]}: {observed[window["before"]]} → {observed[window["after"]]}')
        print(f'  appeared {len(interval["entered"])}, left {len(interval["left"])}, '
              f'not sampled {len(interval["skipped"])}')


if __name__ == '__main__':
    main()
