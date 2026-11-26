$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$runtime=Join-Path $root 'runtime';$stage=$PSScriptRoot;$shared='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126'
. (Join-Path $stage 'session-runtime.ps1')
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class WBBudgetNative {
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool TerminateProcess(IntPtr process,uint code);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern uint WaitForSingleObject(IntPtr h,uint timeout);
}
'@
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Native verification failed; preserve same attempt'};($raw -join "`n")|ConvertFrom-Json}
function Hash($p){(Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant()}
$inside=$true
if(-not [WBBudgetNative]::IsProcessInJob([WBBudgetNative]::GetCurrentProcess(),[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'First delivery requires outside-Job launcher'}
if(Test-Path -LiteralPath (Join-Path $stage 'stop-worker-intent.json')){throw 'Already attempted; inspect same operation, no replay'}
$plan=Get-Content -LiteralPath (Join-Path $stage 'production-preflight.json') -Raw|ConvertFrom-Json
$planSha=Hash (Join-Path $stage 'production-preflight.json')
$rehearsal=Get-Content -LiteralPath (Join-Path $stage 'windows-rehearsal.json') -Raw|ConvertFrom-Json
if($rehearsal.testsPassed -ne 3 -or -not $rehearsal.closedBackupReopened -or $rehearsal.productionChanged){throw 'Windows preservation rehearsal missing'}
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$info=(Json $worker @('--config',$config,'info')).info
$management=Json $worker @('--config',$config,'update-info')
if($info.build.sourceCommit -cne 'c2a8348d34db2f0b069e80336ea6ad2cd1fedcbc' -or $info.generation -cne 'fa1c8b24-cbb4-4853-9b8c-fa687466223c' -or $info.activeTaskCount -ne 0 -or $info.maintenanceError -or $info.journalRecoveryRequired -or $info.contractCatalog.queueControl.mode -cne 'running'){throw 'Original production busy/changed'}
if($management.worker.process.processId -ne $plan.oldWorker.processId -or $management.worker.process.birth -cne $plan.oldWorker.birth){throw 'Original production process differs'}
foreach($name in $plan.previousFiles.PSObject.Properties.Name){if((Hash (Join-Path $runtime $name)) -cne $plan.previousFiles.$name){throw 'Production preimage changed'}}
$processes=@(Get-CimInstance Win32_Process -Filter "Name LIKE 'winbridge%'"|Where-Object {$_.ExecutablePath -and [IO.Path]::GetFullPath($_.ExecutablePath).StartsWith([IO.Path]::GetFullPath($runtime)+'\',[StringComparison]::OrdinalIgnoreCase)})
if($processes.Count -ne 1 -or $processes[0].ProcessId -ne $plan.oldWorker.processId){throw 'Unexpected production process remains'}
$old=[Diagnostics.Process]::GetProcessById($plan.oldWorker.processId)
try{
 $handle=$old.Handle
 if($old.HasExited -or $old.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $plan.oldWorker.birth -or $old.MainModule.FileName -ine $plan.oldWorker.image){throw 'Pinned original worker identity differs'}
 Write-NewJson (Join-Path $stage 'stop-worker-intent.json') @{process=$plan.oldWorker;automaticReplay=$false;reason='Idle first delivery of fixed supervisor and worker; current journals preserved'}
 if(-not [WBBudgetNative]::TerminateProcess($handle,0) -or [WBBudgetNative]::WaitForSingleObject($handle,30000) -ne 0){throw 'Pinned idle worker stop unconfirmed; no files changed'}
 Write-NewJson (Join-Path $stage 'worker-stopped.json') @{sameHandleExited=$true;process=$plan.oldWorker;idleStop=$true}
}finally{$old.Dispose()}
$locks=@()
try{
 foreach($name in @('state/worker.lock','update-state/owner.lock')){
  $h=[IO.File]::Open((Join-Path $runtime $name),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite)
  try{$h.Lock(0,1)}catch{$h.Dispose();throw};$locks+=@($h)
 }
 & 'C:/Python311/python.exe' -I -S -X utf8 (Join-Path $stage 'install-owned.py') $planSha
 if($LASTEXITCODE -ne 0){throw 'First delivery stopped; preserve archive and both journals'}
 $verified=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',$config,'verify-runtime')
 $sourceVerified=Json (Join-Path $runtime 'winbridge-update.exe') @('verify-source',(Join-Path $root 'src'),$plan.sourceManifestSha256)
 Write-NewJson (Join-Path $stage 'native-verified.json') @{runtime=$verified;source=$sourceVerified}
}finally{foreach($h in $locks){$h.Unlock(0,1);$h.Dispose()}}
$result=Get-Content -LiteralPath (Join-Path $stage 'files-installed.json') -Raw|ConvertFrom-Json
$marker=& $worker --activation-startup-support
if($LASTEXITCODE -ne 0 -or ($marker -join "`n").Trim() -cne 'winbridge.worker.activation-startup.1:max600000'){throw 'Installed startup marker differs'}
Write-NewJson (Join-Path $stage 'cold-start-intent.json') @{sourceCommit=$plan.sourceCommit;automaticReplay=$false}
$start=[Diagnostics.ProcessStartInfo]::new($worker);$start.UseShellExecute=$false;$start.CreateNoWindow=$true
foreach($argument in @('--config',$config,'serve')){$start.ArgumentList.Add($argument)}
$child=[Diagnostics.Process]::Start($start);$born=$child.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()
Write-NewJson (Join-Path $stage 'cold-created.json') @{processId=$child.Id;birth=$born;sourceCommit=$plan.sourceCommit}
try{
 $deadline=[DateTime]::UtcNow.AddMinutes(15)
 do{
  if($child.HasExited){throw 'Same installed worker exited; no automatic respawn'}
  try{$info=(Json $worker @('--config',$config,'info')).info}catch{$info=$null}
  if($info -and $info.controllerConnection.state -ceq 'connected' -and $info.controllerConnection.url -ceq 'ws://192.168.44.204:1143'){break}
  if([DateTime]::UtcNow -ge $deadline){throw 'Same installed child not connected yet; observe it'}
  Start-Sleep -Seconds 2
 }while($true)
 $management=Json $worker @('--config',$config,'update-info');$inJob=$true
 if($info.build.sourceCommit -cne $plan.sourceCommit -or $info.fencedRequests.context.journalIncarnation -cne '48f843d5-a748-457f-bd7b-a4cb9da56a94' -or $info.maintenanceError -or $info.journalRecoveryRequired -or $info.contractCatalog.queueControl.mode -cne 'running' -or $management.worker.process.processId -ne $child.Id -or $management.worker.process.birth -cne $born -or $management.worker.configSha256 -cne 'df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4' -or -not [WBBudgetNative]::IsProcessInJob($child.Handle,[IntPtr]::Zero,[ref]$inJob) -or $inJob){throw 'Same installed worker readiness/config/outside Job differs'}
 $history=Json 'C:/Python311/python.exe' @('-I','-S','-X','utf8',(Join-Path $stage 'check-history.py'),$result.archive)
 $journal=Json (Join-Path $runtime 'winbridge-update.exe') @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')
 if($journal.info.activeUpdateId -or $journal.info.installationId -cne $plan.installationId -or $journal.info.scopeSha256 -cne $plan.scopeSha256){throw 'Installed updater scope/active root differs'}
 $finished=@{passed=$true;firstDelivery=$true;ordinaryUpdateTested=$false;worker=$management.worker;generation=$info.generation;sourceCommit=$info.build.sourceCommit;connected=$true;queue='running';archive=$result.archive;history=$history;workerDatabaseRestored=$false;updaterDatabaseRestored=$false;startupMarkerVerified=$true;outsideJob=$true}
 Write-NewJson (Join-Path $stage 'delivery-completed.json') $finished;Write-NewJson (Join-Path $shared 'desktop-fixed-delivery-completed.json') $finished
 $finished|ConvertTo-Json -Depth 15
}finally{$child.Dispose()}
