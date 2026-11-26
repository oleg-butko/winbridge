$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$runtime=Join-Path $root 'runtime';$stage=$PSScriptRoot;$shared='K:/VMs/shared/WinBridge/startup-budget-204-20261126'
. (Join-Path $stage 'session-runtime.ps1')
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class WBRoll2eba {
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool TerminateProcess(IntPtr process,uint code);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern uint WaitForSingleObject(IntPtr h,uint timeout);
}
'@
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Native verification failed; inspect same rollback'};($raw -join "`n")|ConvertFrom-Json}
$inside=$true;if(-not [WBRoll2eba]::IsProcessInJob([WBRoll2eba]::GetCurrentProcess(),[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'Rollback must run outside Job'}
if(Test-Path -LiteralPath (Join-Path $stage 'stop-intent.json')){throw 'Already attempted; inspect same operation'}
$plan=Get-Content -LiteralPath (Join-Path $stage 'plan.json') -Raw|ConvertFrom-Json
$pre=Get-Content -LiteralPath (Join-Path $stage 'rehearsal.json') -Raw|ConvertFrom-Json
if($pre.testsPassed -ne 3 -or -not $pre.closedBackupReopened){throw 'Native rollback rehearsal missing'}
$expected=$plan.supervisor.process
$processes=@(Get-CimInstance Win32_Process)
$production=@($processes|Where-Object {$_.ExecutablePath -and $_.ExecutablePath.StartsWith([IO.Path]::GetFullPath($runtime)+'\',[StringComparison]::OrdinalIgnoreCase)})
if($production.Count -ne 1 -or $production[0].ProcessId -ne $expected.processId -or @($processes|Where-Object {$_.ParentProcessId -eq $expected.processId -and $_.Name -ine 'conhost.exe'}).Count){throw 'Unexpected production process/child; no stop'}
$old=[Diagnostics.Process]::GetProcessById($expected.processId)
try{
 $handle=$old.Handle
 if($old.HasExited -or $old.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $expected.birth -or $old.MainModule.FileName -ine (Join-Path $runtime 'update/2eba67a5-57aa-47bb-86f2-abb06a27d502/supervisor/winbridge-update.exe')){throw 'Same supervisor identity differs'}
 Write-NewJson (Join-Path $stage 'stop-intent.json') @{process=$expected;automaticReplay=$false}
 if(-not [WBRoll2eba]::TerminateProcess($handle,0) -or [WBRoll2eba]::WaitForSingleObject($handle,30000) -ne 0){throw 'Supervisor stop unconfirmed; files unchanged'}
 Write-NewJson (Join-Path $stage 'supervisor-stopped.json') @{sameHandleExited=$true;process=$expected;noChildren=$true}
}finally{$old.Dispose()}
$locks=@()
try{
 foreach($name in @('state/worker.lock','update-state/owner.lock')){
  $h=[IO.File]::Open((Join-Path $runtime $name),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite);try{$h.Lock(0,1)}catch{$h.Dispose();throw};$locks+=@($h)
 }
 & 'C:/Python311/python.exe' -I -S -X utf8 (Join-Path $stage 'rollback.py')
 if($LASTEXITCODE -ne 0){throw 'Rollback stopped; inspect same archive, no replay'}
 $verified=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'verify-runtime')
 $source=Json (Join-Path $runtime 'winbridge-update.exe') @('verify-source',(Join-Path $root 'src'),'59e60ad5dd41916038628ff47eeb07cf1ac26fe45957d841e446263d4306c86d')
 Write-NewJson (Join-Path $stage 'native-verified.json') @{runtime=$verified;source=$source}
}finally{foreach($h in $locks){$h.Unlock(0,1);$h.Dispose()}}
$result=Get-Content -LiteralPath (Join-Path $stage 'applied.json') -Raw|ConvertFrom-Json
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
Write-NewJson (Join-Path $stage 'cold-start-intent.json') @{automaticReplay=$false;sourceCommit='9f8d10e6bf3990a4b99098512b46afdb60ba728d'}
$start=[Diagnostics.ProcessStartInfo]::new($worker);$start.UseShellExecute=$false;$start.CreateNoWindow=$true
foreach($arg in @('--config',$config,'serve')){$start.ArgumentList.Add($arg)}
$child=[Diagnostics.Process]::Start($start);$born=$child.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()
Write-NewJson (Join-Path $stage 'cold-created.json') @{processId=$child.Id;birth=$born}
try{
 $deadline=[DateTime]::UtcNow.AddMinutes(15)
 do{
  if($child.HasExited){throw 'Same restored child exited; no respawn'}
  try{$info=(Json $worker @('--config',$config,'info')).info}catch{$info=$null}
  if($info -and $info.controllerConnection.state -ceq 'connected' -and $info.controllerConnection.url -ceq 'ws://192.168.44.204:1143'){break}
  if([DateTime]::UtcNow -ge $deadline){throw 'Same child not connected; observe it'}
  Start-Sleep -Seconds 2
 }while($true)
 $management=Json $worker @('--config',$config,'update-info');$inJob=$true
 if($info.build.sourceCommit -cne '9f8d10e6bf3990a4b99098512b46afdb60ba728d' -or $info.fencedRequests.context.journalIncarnation -cne '48f843d5-a748-457f-bd7b-a4cb9da56a94' -or $info.maintenanceError -or $info.journalRecoveryRequired -or $info.contractCatalog.queueControl.mode -cne 'running' -or $management.worker.process.processId -ne $child.Id -or $management.worker.process.birth -cne $born -or -not [WBRoll2eba]::IsProcessInJob($child.Handle,[IntPtr]::Zero,[ref]$inJob) -or $inJob){throw 'Restored identity/readiness/outside Job differs'}
 $history=Json 'C:/Python311/python.exe' @('-I','-S','-X','utf8',(Join-Path $stage 'check-history.py'),$result.archive)
 $journal=Json (Join-Path $runtime 'winbridge-update.exe') @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')
 if($journal.info.activeUpdateId -or $journal.info.ownerEpoch -ne 4){throw 'Restored settled control differs'}
 $complete=@{passed=$true;worker=$management.worker;generation=$info.generation;connected=$true;queue='running';history=$history;archive=$result.archive;workerDatabaseRestored=$false;updaterControlSnapshotRestored=$true;failedAttemptNotCommitted=$true}
 Write-NewJson (Join-Path $stage 'completed.json') $complete;Write-NewJson (Join-Path $shared 'rollback-2eba-completed.json') $complete
 $complete|ConvertTo-Json -Depth 15
}finally{$child.Dispose()}
