<# One reviewed production transition, started by Explorer outside a Job.
PlanOnly reads state; normal mode starts the unchanged worker, issues Standard once,
then observes the same key across cutover. Never stops processes or rewrites SQL. #>
param([switch]$PlanOnly)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
$root='K:\_proj-26\winbridge\runtime'
$worker=Join-Path $root 'winbridge-worker.exe';$config=Join-Path $root 'winbridge-worker.local.json'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type @'
using System;using System.Runtime.InteropServices;using System.ComponentModel;
public static class WinBridgeStandaloneGate {
 [DllImport("kernel32.dll")]static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)]static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool member);
 public static bool Member(IntPtr process){bool member;if(!IsProcessInJob(process,IntPtr.Zero,out member))throw new Win32Exception();return member;}
 public static bool InJob(){return Member(GetCurrentProcess());}
}
'@
if(-not $PlanOnly -and [WinBridgeStandaloneGate]::InJob()){throw 'Open the shortcut from Explorer, outside Windows Terminal/Far/worker Job; no Job escape is performed'}
$stage=$PSScriptRoot
$operation=Join-Path $stage 'operation'
$shared='K:\VMs\shared\WinBridge\production-ce59138-204-20261124'
if(Test-Path $operation){throw 'This operation already has an attempt. Observe its report; do not close its worker or restart this script'}
$ancestor=[IO.Path]::GetFullPath($stage)
while($ancestor){if((Get-Item -LiteralPath $ancestor -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked operator package path'};$ancestor=[IO.Path]::GetDirectoryName($ancestor)}
. (Join-Path $stage 'session-runtime.ps1')
Assert-SessionDirectory $stage
foreach($path in @($root,$worker,$config)){
 $current=[IO.Path]::GetFullPath($path)
 while($current){
  if((Get-Item -LiteralPath $current -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked production path; preserve installation'}
  $current=[IO.Path]::GetDirectoryName($current)
 }
}
foreach($pair in @(@{path=$worker;sha='6702c72680f5da03bdc6fb0a7011bfb06ba877899fca30e6201ac51d4e1b947e'},@{path=$config;sha='df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4'})){
 $item=Get-Item -LiteralPath $pair.path
 if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Get-FileHash -LiteralPath $pair.path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $pair.sha){throw 'Reviewed production image/config changed; preserve installation and prepare a new launch'}
}
foreach($row in Get-CimInstance Win32_Process -Filter "Name='winbridge-worker.exe'"){
 if(-not $row.ExecutablePath){throw 'Cannot identify another worker; preserve it'}
 if(-not $PlanOnly -and $row.ExecutablePath -ieq $worker){throw 'The original production worker is still running. Close ONLY its existing Terminal tab, then reopen this shortcut. Nothing has been stopped by this script'}
}
$raw=& $worker --config $config verify-runtime
if($LASTEXITCODE -ne 0){throw 'Existing runtime verification failed; worker was not started'}
$proof=($raw -join "`n")|ConvertFrom-Json
if($proof.identity.descriptor.build.sourceCommit -cne '52323c42718a32ff2ea0f9f8feac62bd3b41e15e' -or $proof.identity.setId -cne 'f39f7fbe-eb89-49df-85f4-3efed276e424' -or $proof.identity.manifestSha256 -cne 'b20d6ade4067647dd77f6388151e2d4b6b3c4fa1ab1b2b44a70116a1e7c64e5f'){throw 'Reviewed production baseline differs'}
$raw=& (Join-Path $root 'winbridge-update.exe') --config (Join-Path $root 'winbridge-update.local.json') journal status
if($LASTEXITCODE -ne 0){throw 'Updater journal inspection unavailable; preserve installation'}
$journal=($raw -join "`n")|ConvertFrom-Json
if($journal.info.installationId -cne 'ba610a3a-a384-42cb-913e-e5aac3a7f16c' -or $journal.info.activeUpdateId){throw 'Production update is active or installation differs; preserve it'}
$policy=Join-Path $root 'winbridge-update.local.json'
$archive='K:\VMs\shared\WinBridge\sources\winbridge-20261124T201942Z-ce59138-e2fd6a97.zip'
$target='ce59138b91e03c6fadb53dc141be1d682a5827f1'
$manifest='e8cdc93301166f0d06c9fa414396a6c9465d5dd88a76ffe208e7c56aced7f1ed'
$archiveSha='bcbbd76efa4962b5c484bba22958414d81a3a14b695e17aae89fa06221b7a613'
$updater=Join-Path $root 'winbridge-update.exe'
$free=[IO.DriveInfo]::new('K:\').AvailableFreeSpace
if($free -lt 6GB){throw 'Less than6GiB; preserve installation'}
Assert-SessionDirectory (Split-Path $archive -Parent);Assert-SessionFile $archive
$raw=& $updater verify-archive $archive $archiveSha $manifest
if($LASTEXITCODE -ne 0){throw 'Target archive verification failed'}
$package=($raw -join "`n")|ConvertFrom-Json
if($package.source.sourceCommit -cne $target -or -not $package.source.includesBuiltUi){throw 'Target source differs'}
foreach($row in Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"){
 if(-not $row.ExecutablePath -or $row.ExecutablePath -ieq (Join-Path $root 'winbridge-desktop.exe')){throw 'Production Desktop is open or cannot be identified; preserve it. This prepared transition is headless'}
}
$cfg=Get-Content $policy -Raw|ConvertFrom-Json
if($cfg.sourceDirectory -ine 'K:\_proj-26\winbridge\src' -or $cfg.runtimeDirectory -ine $root -or $cfg.workerConfigPath -ine $config -or $cfg.sourcePackagesDirectory -ine 'K:\VMs\shared\WinBridge\sources'){throw 'Reviewed production policy differs'}
$raw=& $updater verify-source $cfg.sourceDirectory '277fa690551eada3ab5b019564262825b7c2a0457daac2916a46ccf9939e01ef'
if($LASTEXITCODE -ne 0){throw 'Production source changed; preserve it'}
if($PlanOnly){@{planOnly=$true;startIssued=$false;updateIssued=$false;sourceCommit=$target;availableBytes=$free;baselineSet=$proof.identity.setId;archiveVerified=$true}|ConvertTo-Json -Compress;return}
[void][IO.Directory]::CreateDirectory($operation)
Assert-SessionDirectory $shared
if(Test-Path $shared){throw 'Existing shared attempt preserved; no start'}
[void][IO.Directory]::CreateDirectory($shared)
$Host.UI.RawUI.WindowTitle='WinBridge WORKER UPDATE .204 — keep open until result'
$report=@{passed=$false;phase='preflight';automaticReplay=$false;targetSourceCommit=$target;availableBytesBefore=$free;error=$null;updateId=$null;key=$null;updatedAtMs=0}
$index=0;$child=$null;$timer=[Diagnostics.Stopwatch]::StartNew();$lastProgress='';$lastPrintedAt=-15.0
function Save-Report {
 $report.updatedAtMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
 foreach($dir in @($operation,$shared)){
  $tmp=Join-Path $dir ('report-'+[guid]::NewGuid().ToString('N')+'.part')
  [IO.File]::WriteAllText($tmp,($report|ConvertTo-Json -Depth 12),[Text.UTF8Encoding]::new($false))
  [IO.File]::Move($tmp,(Join-Path $dir 'report.json'),$true)
 }
}
function Query($exe,$argv,[switch]$Optional){
 $script:index++;$stem=Join-Path $operation ('read-{0:D4}' -f $script:index)
 try{
  $raw=& $exe @argv 2>($stem+'.stderr.log');$code=$LASTEXITCODE
  [IO.File]::WriteAllText(($stem+'.json'),($raw -join "`n"),[Text.UTF8Encoding]::new($false))
  if($code -ne 0){throw "Readonly command unavailable: $stem"}
  (($raw -join "`n")|ConvertFrom-Json)
 }catch{if(-not $Optional){throw};return $null}
}
try{
 $observer=Join-Path $operation 'observer-worker.exe';[IO.File]::Copy($worker,$observer,$false)
 $observerUpdater=Join-Path $operation 'observer-updater.exe';[IO.File]::Copy($updater,$observerUpdater,$false)
 if((Get-FileHash $observer).Hash -cne (Get-FileHash $worker).Hash -or (Get-FileHash $observerUpdater).Hash -cne (Get-FileHash $updater).Hash){throw 'Observer copies differ'}
 $report.phase='start-issued';Save-Report
 Write-NewJson (Join-Path $operation 'start-intent.json') @{runtime=$root;automaticReplay=$false}
 $start=[Diagnostics.ProcessStartInfo]::new($worker);$start.UseShellExecute=$false;$start.WorkingDirectory=$root;$start.CreateNoWindow=$true
 $start.ArgumentList.Add('--config');$start.ArgumentList.Add($config);$start.ArgumentList.Add('serve')
 $child=[Diagnostics.Process]::Start($start)
 $report.originalWorkerPid=$child.Id
 if([WinBridgeStandaloneGate]::Member($child.Handle)){throw 'Child unexpectedly inherited a Job; update not issued; preserve that same worker'}
 $report.originalBirth=$child.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();$report.phase='waiting-original-connection';Save-Report
 do{
  if($child.HasExited){throw 'Original worker exited before connection; do not restart automatically'}
  $before=(Query $observer @('--config',$config,'info') -Optional).info
  if($before.controllerConnection.state -ceq 'connected'){break}
  if($timer.Elapsed.TotalSeconds -gt 900){throw 'Connection unconfirmed; preserve same live worker'}
  $report.originalConnection=$before.controllerConnection.state;Save-Report
  if($timer.Elapsed.TotalSeconds-$lastPrintedAt -ge 15){Write-Output "WinBridge .204: waiting for original connection; elapsed $([int]$timer.Elapsed.TotalSeconds)s";$lastPrintedAt=$timer.Elapsed.TotalSeconds}
  Start-Sleep -Seconds 2
 }while($true)
 $report.originalConnection=$before.controllerConnection.state
 if($before.build.sourceCommit -cne '52323c42718a32ff2ea0f9f8feac62bd3b41e15e' -or $before.instanceId -cne 'local-development' -or $before.controllerConnection.url -cne 'ws://192.168.44.204:1143' -or $before.activeTaskCount -ne 0 -or $before.maintenanceError -or $before.journalRecoveryRequired){throw 'Original worker is not ready in the reviewed scope'}
 $management=Query $observer @('--config',$config,'update-info')
 if($management.error -or $management.worker.process.processId -ne $child.Id -or $management.worker.process.birth -cne $report.originalBirth -or $management.worker.generation -cne $before.generation){throw 'Management is not the exact child started here'}
 $fixture=@($before.projects|Where-Object {$_.id -ceq 'fixture' -and @($_.recipes|Where-Object id -CEQ 'fixture-success').Count -eq 1})
 if($fixture.Count -ne 1){throw 'Verification fixture missing; update not issued'}
 $history=(Query $observer @('--config',$config,'get','9855b6ad-e0e6-4b13-aad8-8ff68328767b')).task
 if($history.status -cne 'succeeded' -or $history.exitCode -ne 0){throw 'Expected history proof missing; update not issued'}
 $request=Join-Path $operation 'update-request.json'
 & (Join-Path $stage 'prepare-windows-installed-update.ps1') -RuntimeDirectory $root -ArchiveName ([IO.Path]::GetFileName($archive)) -ArchiveSha256 $archiveSha -ManifestSha256 $manifest -SourceCommit $target -Desktop headless -Reason 'Verified production transition after full Windows and GUI acceptance' -RequestPath $request
 if(-not $?){throw 'Preparation failed; update not issued'}
 $preparedUpdate=Get-Content $request -Raw|ConvertFrom-Json;$report.key=$preparedUpdate.request.idempotencyKey
 Write-NewJson (Join-Path $operation 'update-intent.json') @{key=$report.key;originalProcessId=$child.Id;automaticReplay=$false}
 $report.phase='update-issued';$timer.Restart();Save-Report
 Write-Output "WinBridge .204: update $($report.key) issued once; leave this window open"
 $raw=& $observer --config $config update $request
 Write-NewJson (Join-Path $operation 'update-reply.json') @{exitCode=$LASTEXITCODE;output=@($raw)}
 # Even an unavailable reply can only be followed by observation of this key.
 do{
  $status=Query $observer @('--config',$config,'update-status',$report.key) -Optional
  $op=$status.operation
  if($op){
   if($op.key -cne $report.key -or ($op.update -and $op.update.request.idempotencyKey -cne $report.key)){throw 'Observation returned another request'}
   if($op.update){
    if($report.updateId -and $report.updateId -cne $op.update.updateId){throw 'Observation changed update ID'}
    $report.updateId=$op.update.updateId;$report.rootPhase=$op.update.phase
   }
   $report.phase=$op.phase
   $waitingCommittedConfirmation=$op.phase -ceq 'historical' -and $op.update.phase -ceq 'committed'
   if($op.phase -ceq 'indeterminate' -or ($op.error -and -not $waitingCommittedConfirmation)){throw "Update unconfirmed: $($op.error); preserve same key/runtime"}
  }
  if($report.updateId){
   $view=Query $observerUpdater @('--config',$policy,'journal','supervisor-status',$report.updateId) -Optional
   if($view){
    if($view.update.request.idempotencyKey -cne $report.key -or $view.record.spec.worker.process.processId -ne $child.Id -or $view.record.spec.worker.process.birth -cne $report.originalBirth){throw 'Journal belongs to a different original worker/request'}
    $report.rootPhase=$view.update.phase
    if($report.rootPhase -in @('aborted','failed_before_cutover','manual_intervention')){throw "Update requires inspection: $($report.rootPhase)"}
    $log=Join-Path $root "update/$($report.updateId)/supervisor/stderr.log"
    foreach($line in @(Get-Content $log -Tail 80 -ErrorAction SilentlyContinue)){
     if($line.StartsWith('WinBridge updater coordinator ')){
      try{$event=$line.Substring('WinBridge updater coordinator '.Length)|ConvertFrom-Json -ErrorAction Stop}catch{continue}
      if($event.updateId -ceq $report.updateId -and $event.status.phase -ceq 'indeterminate'){throw "Coordinator stopped at $($event.status.stage): $($event.status.error); no replay"}
     }
    }
   }
  }
  $progress="$($report.phase)/$($report.rootPhase)"
  if($progress -cne $lastProgress -or $timer.Elapsed.TotalSeconds-$lastPrintedAt -ge 15){Write-Output "WinBridge .204: $progress; elapsed $([int]$timer.Elapsed.TotalSeconds)s";$lastProgress=$progress;$lastPrintedAt=$timer.Elapsed.TotalSeconds}
  Save-Report
  if($report.rootPhase -ceq 'committed' -and $status.worker.build.sourceCommit -ceq $target){
   $projectionPath=Join-Path $root 'update-state/desktop-status.json'
   try{$projection=Get-Content $projectionPath -Raw -ErrorAction Stop|ConvertFrom-Json -ErrorAction Stop}catch{$projection=$null}
   if($projection.updateId -ceq $report.updateId -and $projection.phase -ceq 'committed' -and $projection.state -ceq 'worker_confirmed' -and $projection.targetSourceCommit -ceq $target -and $view.record.phase -ceq 'keeper'){$report.keeperConfirmed=$true;break}
  }
  if($timer.Elapsed.TotalSeconds -gt 3600){throw 'Observation budget expired; preserve the same update and processes; no automatic replay'}
  Start-Sleep -Seconds 3
 }while($true)
 $after=(Query $observer @('--config',$config,'info')).info
 if($after.build.sourceCommit -cne $target -or $after.controllerConnection.state -cne 'connected' -or $after.generation -ceq $before.generation -or $after.fencedRequests.context.journalIncarnation -cne $before.fencedRequests.context.journalIncarnation -or $after.maintenanceError -or $after.journalRecoveryRequired){throw 'New worker readiness/history scope incomplete'}
 $retained=(Query $observer @('--config',$config,'get',$history.taskId)).task
 foreach($field in @('taskId','status','exitCode','outputBytes','acceptedAtMs','finishedAtMs')){if($retained.$field -cne $history.$field){throw "History differs: $field"}}
 $installed=Query $observer @('--config',$config,'verify-runtime')
 if($installed.identity.descriptor.build.sourceCommit -cne $target){throw 'Loaded runtime verification differs'}
 $request=@{requestContractVersion=2;context=$after.fencedRequests.context;request=@{method='submit';request=@{protocolVersion=1;requestId=[guid]::NewGuid().ToString();projectId='fixture';idempotencyKey="production-$($report.updateId)-after-update";timeoutMs=10000;command=@{kind='recipe';recipeId='fixture-success';arguments=@()}}}}
 $fixtureFile=Join-Path $operation 'fixture-request.json';Write-NewJson $fixtureFile $request
 $report.phase='fixture-issued';Save-Report
 $accepted=Query $observer @('--config',$config,'invoke-v2',$fixtureFile)
 if($accepted.outcome -cne 'responded' -or -not $accepted.response.task.taskId){throw 'Fixture acceptance unconfirmed; never replay'}
 $task=$accepted.response.task;$report.fixtureTaskId=$task.taskId;$fixtureTimer=[Diagnostics.Stopwatch]::StartNew()
 while($task.status -in @('accepted','queued','running','cancel_requested')){
  if($fixtureTimer.Elapsed.TotalSeconds -gt 60){throw 'Observe the same verification task; do not resubmit'}
  Start-Sleep -Milliseconds 200;$task=(Query $observer @('--config',$config,'get',$report.fixtureTaskId)).task
 }
 if($task.status -cne 'succeeded' -or $task.exitCode -ne 0){throw 'Post-update fixture failed'}
 if(-not $child.WaitForExit(5000)){throw 'Original worker exit not confirmed'}
 $report.phase='ready';$report.historyPreserved=$true;$report.originalWorkerExited=$true;$report.elapsedMs=$timer.ElapsedMilliseconds;$report.newWorker=$status.worker.process;$report.passed=$true
 Write-Output 'WinBridge .204: UPDATE READY; new worker connected, history retained, verification task passed. New worker remains running. This window can now be closed.'
}catch{$report.error=$_.Exception.Message;Write-Output "WinBridge .204: NOT CONFIRMED — $($report.error). Keep reports and the same attempt; no restart was issued."}
finally{if($child){$child.Dispose()};Save-Report}
if(-not $report.passed){exit 1}
