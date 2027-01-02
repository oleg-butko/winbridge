<# Short actions used by update-installed.py. Installation remains owned by the native updater. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Prepare','ReadPrepared','Start','Probe','Rollback','RecoverTestBuild')][string]$Action,
 [Parameter(Mandatory)][string]$ParametersPath,
 [guid]$ExpectedUpdateId=[guid]::Empty,
 [string]$ExpectedRequestSha256,
 [ValidateRange(1,2147483646)][int]$RecoveredRun,
 [switch]$RecoverCreation,
 [switch]$RecoverPartial,
 [switch]$RecoverV6
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$p=Get-Content -LiteralPath $ParametersPath -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
$runtime=$p.runtimeDirectory
$config=Join-Path $runtime 'winbridge-worker.local.json'
$worker=Join-Path $runtime 'winbridge-worker.exe'
$request=Join-Path $PSScriptRoot 'request.json'
$prepared=Join-Path $PSScriptRoot 'prepared.json'
$observer=Join-Path $PSScriptRoot 'observer-worker.exe'
$observerUpdater=Join-Path $PSScriptRoot 'observer-updater.exe'
$checkpoint=Join-Path $PSScriptRoot 'rollback-checkpoint'
$recoverTest=$RecoverCreation -or $RecoverPartial -or $RecoverV6
$v6=$p['expiredV6'] -eq $true
$partial=$p['partialReplacement'] -eq $true
if(($partial -and $v6) -or ($recoverTest -and (
   $RecoverCreation.IsPresent -ne (!$partial -and !$v6) -or $partial -ne $RecoverPartial.IsPresent -or
   $v6 -ne $RecoverV6.IsPresent))){
 throw 'Recovery mode differs from TEST preparation'
}
if($p.ContainsKey('creationRun')){
 if($runtime -cne 'K:\_proj-26\winbridge\runtime-test-205' -or !$p['verifyHistory'] -or
    !$p.ContainsKey('rollback') -or $p.desktop -cne 'save_and_exit'){throw 'Invalid TEST recovery preparation'}
 . "$PSScriptRoot\test-creation-recovery.ps1"
}elseif($recoverTest -or $partial -or $v6){throw 'Missing prepared TEST recovery'}
if($recoverTest -and ($Action -cne 'Rollback' -or !$RecoveredRun)){throw 'Missing TEST recovery run'}
function Read-Native([string]$Image,[string[]]$Arguments){
 $text=& $Image @Arguments
 if($LASTEXITCODE -ne 0){throw "Native command failed: $Image $($Arguments -join ' ') (exit $LASTEXITCODE)"}
 return ($text -join "`n")|ConvertFrom-Json -AsHashtable
}
$taskCheckpoint=Join-Path $PSScriptRoot 'task-checkpoint'
function Read-TaskHistory($Through,[switch]$Snapshot) {
 $state=(Get-Content -LiteralPath $config -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable).stateDirectory
 if(-not [IO.Path]::IsPathFullyQualified($state) -or $state -match '(^|[\\/])\.\.([\\/]|$)'){throw 'Expected an absolute local worker state directory'}
 Assert-SessionDirectory $state
 $database=Join-Path $state 'journal.sqlite'
 foreach($suffix in @('','-wal','-shm','-journal')){Assert-SessionFile ($database+$suffix)}
 $arguments=@('-I','-B',(Join-Path $PSScriptRoot 'observe-installed-history.py'),$database)
 if($null -ne $Through){$arguments+=@('--through',[string]$Through)}
 if($Snapshot){$arguments+=@('--snapshot',$taskCheckpoint)}
 return Read-Native 'C:\Python311\python.exe' $arguments
}
function Read-Prepared {
 $data=Get-Content -LiteralPath $prepared -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 $actual=Get-Content -LiteralPath $request -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 if($actual.request.idempotencyKey -cne $data.request.request.idempotencyKey -or
    (Get-FileHash -LiteralPath $request -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.requestSha256 -or
    (Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerSha256){
  throw 'Prepared request/observer changed; original files preserved'
 }
 return $data
}
function Read-Checkpoint($Data) {
 $requestPin=$Data.request.request
 $receiptPath=Join-Path $checkpoint 'snapshot.json'
 $archive=Join-Path $checkpoint 'source.zip'
 $database=Join-Path $checkpoint 'updates.sqlite'
 foreach($file in @($receiptPath,$archive,$database)){Assert-SessionFile $file}
 $receipt=Get-Content -LiteralPath $receiptPath -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 if($receipt.kind -cne 'standard_rollback_checkpoint' -or $receipt.schemaVersion -ne 1 -or
    $receipt.idempotencyKey -cne $requestPin.idempotencyKey -or
    $receipt.baselineManifestSha256 -cne $requestPin.expected.baselineManifestSha256 -or
    $receipt.journal.installationId -cne $requestPin.expected.installationId -or
    $receipt.journal.scopeSha256 -cne $requestPin.expected.scopeSha256 -or $receipt.journal.activeUpdateId -or
    $receipt.archiveSha256 -cne $p.rollback.archiveSha256 -or
    (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -cne $receipt.archiveSha256 -or
    (Get-FileHash -LiteralPath $database -Algorithm SHA256).Hash.ToLowerInvariant() -cne $receipt.databaseSha256){
  throw 'Rollback checkpoint differs from the prepared request'
 }
 return @{path=$checkpoint;receiptSha256=(Get-FileHash -LiteralPath $receiptPath -Algorithm SHA256).Hash.ToLowerInvariant()
          databaseSha256=$receipt.databaseSha256;archiveSha256=$receipt.archiveSha256;journal=$receipt.journal}
}
function Read-PreparedCheckpoint($Data) {
 if(-not $p.ContainsKey('rollback') -or -not $Data.ContainsKey('rollbackCheckpoint')){
  throw 'The original update has no prepared rollback checkpoint'
 }
 $pin=Read-Checkpoint $Data
 if($Data.rollbackCheckpoint.path -cne $pin.path -or $Data.rollbackCheckpoint.receiptSha256 -cne $pin.receiptSha256){
  throw 'Rollback checkpoint receipt changed'
 }
 if((Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $Data.observerUpdaterSha256){
  throw 'Prepared updater observer changed'
 }
 return $pin
}
function Read-WorkingDesktop {
 if($runtime -cne 'K:\_proj-26\winbridge\runtime' -or $p.ContainsKey('creationRun') -or
    !$p.ContainsKey('rollback') -or !$p.verifyHistory -or $p.desktop -cne 'save_and_exit'){
  throw 'Expected working Standard with rollback checkpoint and Save/Exit'
 }
 $items=@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'" | Where-Object {
  if(!$_.ExecutablePath){throw 'Unknown Desktop path'}
  $_.ExecutablePath.Replace('\\?\','') -ieq "$runtime\winbridge-desktop.exe"
 })
 if($items.Count -ne 1){throw 'Expected one running working Desktop'}
 $desktopProcess=Get-Process -Id $items[0].ProcessId
 & "$PSScriptRoot\observe-installed-desktop.ps1" -RuntimeDirectory $runtime -DesktopId $desktopProcess.Id -Birth $desktopProcess.StartTime.ToFileTimeUtc() |
   ConvertFrom-Json -AsHashtable
}
switch($Action){
 'Prepare' {
  Assert-SessionDirectory $runtime
  foreach($file in @($worker,$config,(Join-Path $runtime 'winbridge-update.local.json'))){Assert-SessionFile $file}
  $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime)).AvailableFreeSpace
  if($free -lt 6GB){throw "Less than 6 GiB Windows free: $free"}
  $before=(Read-Native $worker @('--config',$config,'info')).info
  if($before.controllerConnection.state -cne 'connected' -or $before.journalRecoveryRequired -or $before.maintenanceError){throw 'Target worker is not healthy and connected'}
  $policy=Get-Content -LiteralPath (Join-Path $runtime 'winbridge-update.local.json') -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
  Assert-SessionDirectory $policy.sourcePackagesDirectory
  $destination=Join-Path $policy.sourcePackagesDirectory $p.source.archiveName
  Assert-SessionFile $destination
  if(-not (Test-Path -LiteralPath $destination)){
   [IO.File]::Copy($p.archivePath,$destination,$false)
  }
  if((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant() -cne $p.source.archiveSha256){throw 'Source archive differs; existing bytes preserved'}
  $mode=$p.desktop
  if($mode -ceq 'auto'){
   $desktop=Join-Path $runtime 'winbridge-desktop.exe'
   $found=@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {
    if(-not $_.ExecutablePath){throw 'Cannot identify an existing Desktop; no update requested'}
    $_.ExecutablePath.Replace('\\?\','') -ieq $desktop
   })
   $mode=if($found.Count){'save_and_exit'}else{'headless'}
  }
  [IO.File]::Copy($worker,$observer,$false)
  [IO.File]::Copy((Join-Path $runtime 'winbridge-update.exe'),$observerUpdater,$false)
  $args=@{RuntimeDirectory=$runtime;ArchiveName=$p.source.archiveName;ArchiveSha256=$p.source.archiveSha256
   ManifestSha256=$p.source.manifestSha256;SourceCommit=$p.source.sourceCommit;Desktop=$mode;Reason=$p.reason;RequestPath=$request}
  & (Join-Path $PSScriptRoot 'prepare-windows-installed-update.ps1') @args|Out-Host
  $preparedRequest=Get-Content -LiteralPath $request -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
  $management=Read-Native $worker @('--config',$config,'update-info')
  if($management.worker.generation -cne $before.generation){throw 'Target changed during preparation; no Start issued'}
  $data=@{request=$preparedRequest;before=$before;originalWorker=$management.worker.process;availableWindowsBytesBefore=$free
   requestSha256=(Get-FileHash -LiteralPath $request -Algorithm SHA256).Hash.ToLowerInvariant()
   observerSha256=(Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash.ToLowerInvariant()
   observerUpdaterSha256=(Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant()}
  if($mode -ceq 'save_and_exit'){
   $data.expectTray=$policy['installation']['notifyDesktopInTray'] -eq $true
  }
  if($p.ContainsKey('rollback')){
   if($p.rollback.manifestSha256 -cne $preparedRequest.request.expected.baselineManifestSha256){throw 'Rollback archive differs from the installed source'}
   $checkpointUpdater=$observerUpdater
   if($p.rollback.ContainsKey('checkpointUpdater')){
    $pin=$p.rollback.checkpointUpdater
    $sourcePath=$pin.path
    if($sourcePath -cnotmatch '^[A-Za-z]:[\\/]' -or $sourcePath -match '(^|[\\/])\.\.?([\\/]|$)' -or
       $pin.sha256 -cnotmatch '^[0-9a-f]{64}$' -or [IO.Path]::GetExtension($sourcePath) -ine '.exe' -or
       [IO.DriveInfo]::new([IO.Path]::GetPathRoot($sourcePath)).DriveType -ne [IO.DriveType]::Fixed){
     throw 'Checkpoint updater requires a pinned EXE on a fixed local drive'
    }
    Assert-SessionDirectory (Split-Path -Parent $sourcePath)
    Assert-SessionFile $sourcePath
    $checkpointUpdater=Join-Path $PSScriptRoot 'checkpoint-updater.exe'
    [IO.File]::Copy($sourcePath,$checkpointUpdater,$false)
    if((Get-FileHash -LiteralPath $checkpointUpdater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $pin.sha256){throw 'Checkpoint updater hash differs'}
    $data.checkpointUpdaterSha256=$pin.sha256
   }
   $null=Read-Native $checkpointUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','prepare-rollback-checkpoint',
       $preparedRequest.request.idempotencyKey,$p.rollback.archivePath,$p.rollback.archiveSha256,$checkpoint)
   $data.rollbackCheckpoint=Read-Checkpoint $data
  }
  if($p['verifyHistory'] -eq $true){
   if($p.ContainsKey('rollback')){
    $snapshot=Read-TaskHistory $null -Snapshot
    $data.history=$snapshot.history
    $data.taskCheckpoint=@{path=$taskCheckpoint;sha256=$snapshot.sha256}
   }else{$data.history=Read-TaskHistory $null}
  }
  if($p.ContainsKey('creationRun')){Test-CreationBaseline $data}
  if($p['workingCycle']){
   if(!$data.expectTray){throw 'Working cycle needs tray confirmation'}
   $data.workingDesktop=Read-WorkingDesktop
  }
  Write-NewJson $prepared $data
  $result=Read-Prepared
 }
 'ReadPrepared' {$result=Read-Prepared}
 'Start' {
  $data=Read-Prepared
  $receipt=Join-Path $PSScriptRoot 'start-result.json'
  if((Test-Path -LiteralPath $receipt) -or (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'start-intent.json'))){
   throw 'Existing Start attempt preserved'
  }
  try{
   if($p.ContainsKey('creationRun')){Test-CreationBaseline $data}
   if($p['workingCycle']){
    $view=Read-WorkingDesktop
    if($view.processId -ne $data.workingDesktop.processId -or $view.birth -cne $data.workingDesktop.birth -or
       $view.forms.formsSha256 -cne $data.workingDesktop.forms.formsSha256){throw 'Working Desktop changed before Start'}
   }
   if($p.ContainsKey('rollback')){
    if($p['verifyHistory'] -eq $true){
     $taskDb=Join-Path $taskCheckpoint 'worker.sqlite'
     Assert-SessionDirectory $taskCheckpoint
     Assert-SessionFile $taskDb
     if($data.taskCheckpoint.path -cne $taskCheckpoint -or
        (Get-FileHash -LiteralPath $taskDb -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.taskCheckpoint.sha256){
      throw 'Task checkpoint changed; no Start issued'
     }
     $current=Read-TaskHistory $null
     if($current.sha256 -cne $data.history.sha256 -or $current.through -ne $data.history.through){
      throw 'Task history changed after preparation; no Start issued'
     }
    }
    $checkpointPin=Read-PreparedCheckpoint $data
    $live=(Read-Native $observerUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')).info
    if(($live|ConvertTo-Json -Compress) -cne ($checkpointPin.journal|ConvertTo-Json -Compress)){
     throw 'Updater journal advanced after rollback preparation; no Start issued'
    }
   }
  }catch{
   # Probe can surface a preflight refusal immediately, even without a native update ID.
   Write-NewJson $receipt @{exitCode=1;output='';stderr=$_.Exception.Message;issued=$false}
   throw
  }
  # Create-only receipt prevents replay even if the caller loses its task ACK.
  Write-NewJson (Join-Path $PSScriptRoot 'start-intent.json') @{key=$data.request.request.idempotencyKey;issuedAtMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()}
  $start=Invoke-WinBridgeManagedStart $observer $config $request
  Write-NewJson (Join-Path $PSScriptRoot 'start-result.json') @{exitCode=$start.exitCode;output=($start.stdout -join "`n");stderr=$start.stderr}
  $result=@{startExitCode=$start.exitCode;key=$data.request.request.idempotencyKey}
 }
 'Rollback' {
  $data=Read-Prepared
  if($ExpectedUpdateId -eq [guid]::Empty -or $ExpectedRequestSha256 -cne $data.requestSha256){
   throw 'Rollback requires the original update ID and prepared request hash'
  }
  $checkpointPin=Read-PreparedCheckpoint $data
  $id=$ExpectedUpdateId.ToString()
  $expected=$data.request.request
  $updaterConfig=Join-Path $runtime 'winbridge-update.local.json'
  $journal=Read-Native $observerUpdater @('--config',$updaterConfig,'journal','status',$id)
  $rollbackCommand='rollback-interrupted-standard'
  $rollbackKind='standard_rollback_finished'
  $allowedPhases=@('replacing','verifying_local')
  if($RecoverV6){
   $rollbackCommand='rollback-unfinalized-standard'
   $rollbackKind='unfinalized_standard_rollback_finished'
   $allowedPhases=@('awaiting_controller')
  }
  if($journal.kind -cne 'update_journal' -or -not $journal.readOnly -or $journal.update.updateId -cne $id -or
     $journal.info.activeUpdateId -cne $id -or $journal.update.request.idempotencyKey -cne $expected.idempotencyKey -or
     $journal.update.request.source.archiveSha256 -cne $expected.source.archiveSha256 -or
     $journal.info.installationId -cne $expected.expected.installationId -or $journal.info.scopeSha256 -cne $expected.expected.scopeSha256 -or
     $journal.update.phase -cnotin $allowedPhases){
   throw 'Rollback target differs from the original interrupted replacement'
  }
  $handoff=$null
  if($RecoveredRun){
   if($runtime -cne 'K:\_proj-26\winbridge\runtime-test-205' -or $p['verifyHistory'] -ne $true -or
      -not $data.taskCheckpoint.sha256 -or -not $data.history.sha256){
    throw 'Launcher handoff requires TEST-205 with an original task checkpoint'
   }
   $launcherPid=[int]$env:WINBRIDGE_TEST_LAUNCHER_PID
   $parent=(Get-CimInstance Win32_Process -Filter "ProcessId=$PID").ParentProcessId
   if($launcherPid -le 0 -or $launcherPid -ne $parent){throw 'Expected the original launcher package parent'}
   $launcher=(Get-Process -Id $launcherPid).Path
   Assert-SessionFile $launcher
   if([IO.Path]::GetFileName($launcher) -ine 'winbridge-test-launcher.exe'){throw 'Unexpected launcher path'}
   $taskDb=Join-Path $taskCheckpoint 'worker.sqlite'
   Assert-SessionDirectory $taskCheckpoint
   Assert-SessionFile $taskDb
   if($data.taskCheckpoint.path -cne $taskCheckpoint -or
      (Get-FileHash -LiteralPath $taskDb -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.taskCheckpoint.sha256){
    throw 'Original task checkpoint changed before rollback'
   }
   $status=Read-Native $launcher @('--slot','205','status',"$launcherPid","$RecoveredRun")
   if($recoverTest){
    $recoveryArchive=Invoke-TestRelease
    $status=Read-Native $launcher @('--slot','205','status',"$launcherPid","$RecoveredRun")
   }
   if($status.error -or $status.creationFailureRecoveryVersion -ne 1 -or $status.trackedUpdates.Count -or
      $status.run.phase -cne 'recovered' -or $status.run.id -ne $RecoveredRun -or $status.run.recoveredUpdateId -cne $id){
    throw 'Launcher has not released the original TEST run for this update'
   }
   $handoff=@{launcherPid=$launcherPid;slot='205';recoveredRun=$RecoveredRun;nextRun=($RecoveredRun+1);updateId=$id}
  }
  Write-NewJson (Join-Path $PSScriptRoot 'rollback-intent.json') @{updateId=$id;receiptSha256=$checkpointPin.receiptSha256;handoff=$handoff}
  if($recoverTest){Write-RecoveryStage 'rolling-back'}
  $restored=Read-Native $observer @('--config',$config,$rollbackCommand,$runtime,$id,
      (Join-Path $checkpoint 'updates.sqlite'),$checkpointPin.databaseSha256)
  if($restored.kind -cne $rollbackKind -or $restored.updateId -cne $id -or -not $restored.workerLeaseReleased){
   throw 'Native rollback result differs from the prepared operation'
  }
  Write-NewJson (Join-Path $PSScriptRoot 'rollback-result.json') $restored
  if($RecoverV6){
   $writer=$restored.retainedWriter
   if($writer.state.phase -cne 'confirmed' -or $writer.command.binding.updateId -cne $id -or
      !(Test-RecoveryProcess $writer.command.binding.physical.process $recoveryArchive.expiredV6.receiver)){
    throw 'Retained writer differs from the inspected V6 receiver'
   }
  }
  Assert-SessionFile $worker
  if((Get-FileHash -LiteralPath $worker -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerSha256){
   throw 'Restored worker differs from the original installed image'
  }
  if($handoff){
   $next=$handoff.nextRun
   $idle=(Read-Native $observerUpdater @('--config',$updaterConfig,'journal','status')).info
   $helperArchive=& "$PSScriptRoot\complete-test-rollback.ps1" -Runtime $runtime -UpdateId $id -Rollback $restored -Prepared $data -Journal $idle -ExpiredV6:$RecoverV6
   if($helperArchive){Write-NewJson (Join-Path $PSScriptRoot 'rollback-helper.json') $helperArchive}
   $status=Read-Native $launcher @('--slot','205','status',"$launcherPid","$RecoveredRun")
   if($status.error -or $status.run.phase -cne 'recovered' -or $status.run.id -ne $RecoveredRun -or
      $status.run.recoveredUpdateId -cne $id -or $status.trackedUpdates.Count){
    throw 'Launcher receipt changed during rollback'
   }
   if($recoverTest){Write-RecoveryStage 'starting-worker'}
   $started=Read-Native $launcher @('--slot','205','start',"$launcherPid","$next")
   if($started.error -or $started.run.phase -cne 'started' -or $started.run.id -ne $next -or
      $started.run.pid -le 0 -or $started.trackedUpdates.Count){throw 'Launcher did not confirm the next TEST run'}
   $process=Get-Process -Id $started.run.pid
   if($process.Path -ine $worker){throw 'Launched worker path differs'}
   $handoff.workerPid=$process.Id
  }else{
   $process=Start-Process -FilePath $worker -ArgumentList @('--config',('"'+$config+'"'),'serve') -WorkingDirectory $runtime `
      -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $PSScriptRoot 'rollback-worker.stdout.log') `
      -RedirectStandardError (Join-Path $PSScriptRoot 'rollback-worker.stderr.log')
  }
  $birth=$process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()
  Write-NewJson (Join-Path $PSScriptRoot 'rollback-started.json') @{updateId=$id;processId=$process.Id;birth=$birth}
  $timer=[Diagnostics.Stopwatch]::StartNew()
  $result=$null
  do {
   if($process.HasExited){throw "Restored worker exited (code $($process.ExitCode))"}
   try{$management=Read-Native $worker @('--config',$config,'update-info')}catch{$management=$null}
   if($management -and $management.worker -and $management.worker.process.processId -eq $process.Id -and
      $management.worker.process.birth -ceq $birth){
    if($management.installation.baselineManifestSha256 -cne $expected.expected.baselineManifestSha256 -or
       $management.installation.workerBuildId -cne $expected.expected.workerBuildId -or
       $management.installation.installationId -cne $expected.expected.installationId -or
       $management.installation.scopeSha256 -cne $expected.expected.scopeSha256){throw 'Restored worker presents a different installation or baseline'}
    # Startup can expose management before worker IPC. Retry only observations.
    try{$info=(Read-Native $worker @('--config',$config,'info')).info}catch{$info=$null}
    if($info -and $info.generation -ceq $management.worker.generation -and $info.controllerConnection.state -ceq 'connected'){
     $context=$info.fencedRequests.context
     $originalContext=$data.before.fencedRequests.context
     if($context.instanceId -cne $originalContext.instanceId -or $context.journalIncarnation -cne $originalContext.journalIncarnation){
      throw 'Restored worker presents a different task journal'
     }
     $result=@{kind='installed_rollback_verified';updateId=$id;process=$management.worker.process;generation=$info.generation;context=$context;rollback=$restored}
     if($handoff){
      if($recoverTest){Write-RecoveryStage 'checking-history'}
      $status=Read-Native $launcher @('--slot','205','status',"$launcherPid","$next")
      if($status.error -or $status.run.phase -cne 'started' -or $status.run.id -ne $next -or
         $status.run.pid -ne $process.Id -or $status.trackedUpdates.Count -or $process.HasExited){
       throw 'Launcher lost the restored TEST worker'
      }
      $result.history=Read-TaskHistory $data.history.through
      if($result.history.sha256 -cne $data.history.sha256 -or $result.history.through -ne $data.history.through){
       throw 'Restored task history differs from the original checkpoint'
      }
      $result.handoff=$handoff
      $result.helperArchive=$helperArchive
      if($recoverTest){
       if($RecoverV6){$result.v6Archive=$recoveryArchive}
       elseif($partial){$result.partialArchive=$recoveryArchive}
       else{$result.creationArchive=$recoveryArchive}
       $result.desktop=Restore-TestDesktop
      }
     }
     Write-NewJson (Join-Path $PSScriptRoot 'rollback-verified.json') $result
     break
    }
   }
   Start-Sleep -Milliseconds 500
  }while($timer.Elapsed.TotalSeconds -lt 600)
  if(-not $result){
   throw 'Restored worker was launched; controller reconnection remains unconfirmed'
  }
 }
 'RecoverTestBuild' {
  $result=& (Join-Path $PSScriptRoot 'recover-test-build.ps1')
 }
 'Probe' {
  $data=Read-Prepared
  $key=$data.request.request.idempotencyKey
  try{$status=Read-Native $observer @('--config',$config,'update-status',$key)}catch{
   if($ExpectedUpdateId -eq [guid]::Empty -or -not $data.ContainsKey('observerUpdaterSha256')){throw}
   $managementError=$_.Exception.Message
   if((Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerUpdaterSha256){throw 'Journal observer image changed'}
   $journal=Read-Native $observerUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status',$ExpectedUpdateId.ToString())
   # Debian validates the complete frozen request/root/scope before displaying this.
   # This is observation only; commit alone never confirms installation.
   $result=@{status=@{error=$managementError;operation=$null};info=$null;projection=$null;runtime=$null;supervisor=$null;startResult=$null;journalObservation=$journal}
   # The root phase alone can stay verifying_local after a failed continuation.
   # Read only the redacted, root-bound final coordinator error; never infer success.
   $log=Join-Path $runtime ('update/'+$ExpectedUpdateId.ToString()+'/supervisor/stderr.log')
   try{
    Assert-SessionFile $log
    $f=[IO.File]::Open($log,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try{
     [void]$f.Seek([Math]::Max(0,$f.Length-1MB),[IO.SeekOrigin]::Begin)
     $reader=[IO.StreamReader]::new($f,[Text.Encoding]::UTF8,$true,4096,$true)
     try{
      while($null -ne ($line=$reader.ReadLine())){
       $prefix='WinBridge updater coordinator '
       if(-not $line.StartsWith($prefix)){continue}
       try{$event=$line.Substring($prefix.Length)|ConvertFrom-Json -AsHashtable}catch{continue}
       $outcome=$event['status']
       if($event['updateId'] -ceq $ExpectedUpdateId.ToString() -and $outcome -is [Collections.IDictionary] -and $outcome['phase'] -ceq 'indeterminate'){
        $reason=[string]$outcome['error']
        $result.coordinatorObservation=@{updateId=$event['updateId'];phase='indeterminate';stage=$outcome['stage'];error=$reason.Substring(0,[Math]::Min(2000,$reason.Length))}
       }
      }
     }finally{$reader.Dispose()}
    }finally{$f.Dispose()}
   }catch{$result.coordinatorLogError=$_.Exception.Message}
   # A crashed supervisor cannot publish its final coordinator diagnostic.
   # The process list only avoids probing a busy installation. Only the native
   # inspection can prove both exits and a reversible file layout.
   if($partial -and $journal.info.activeUpdateId -ceq $ExpectedUpdateId.ToString() -and
      $journal.update.phase -ceq 'replacing' -and $journal.update.request.idempotencyKey -ceq $key){
    try{
     $id=$ExpectedUpdateId.ToString()
     $image="$runtime\update\$id\supervisor\winbridge-update.exe"
     $busy=Get-CimInstance Win32_Process -Filter "Name='winbridge-update.exe'" |
       Where-Object {$_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','') -ieq $image}
     if(!$busy){
      $expected=$data.request.request
      $checkpointPin=Read-PreparedCheckpoint $data
      $result.partialInspection=Read-PartialInspection
     }
    }catch{$result.partialInspectionError=$_.Exception.Message}
   }
   break
  }
  # Report the original commit before slow runtime, history and tray checks.
  # This is progress only. The terminal receipt still carries all evidence.
  if($ExpectedUpdateId -ne [guid]::Empty -and !$status.error -and $status.operation -and
     $status.operation.key -ceq $key -and $status.operation.update -and
     $status.operation.update.updateId -ceq $ExpectedUpdateId.ToString() -and
     $status.operation.update.phase -ceq 'committed'){
   $root=$status.operation.update
   $progress=@{updateId=$root.updateId;revision=$root.revision;phase=$root.phase;request=$root.request}
   [Console]::Out.WriteLine('WINBRIDGE_OPERATOR_PROGRESS='+($progress|ConvertTo-Json -Depth 50 -Compress))
   [Console]::Out.Flush()
  }
  $info=(Read-Native $observer @('--config',$config,'info')).info
  $result=@{status=$status;info=$info;projection=$null;runtime=$null;supervisor=$null;startResult=$null}
  $startResult=Join-Path $PSScriptRoot 'start-result.json'
  if(Test-Path -LiteralPath $startResult){$result.startResult=Get-Content -LiteralPath $startResult -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable}
  if($status.operation -and $status.operation.update -and $status.operation.update.phase -ceq 'committed'){
   $projection=Join-Path $runtime 'update-state/desktop-status.json'
   if(Test-Path -LiteralPath $projection){$result.projection=Get-Content -LiteralPath $projection -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable}
   $result.runtime=Read-Native $worker @('--config',$config,'verify-runtime')
   $result.supervisor=Read-Native (Join-Path $runtime 'winbridge-update.exe') @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','supervisor-status',$status.operation.update.updateId)
   if($p['verifyHistory'] -eq $true -and $result.supervisor.record.phase -ceq 'keeper'){
    $result.history=Read-TaskHistory $data.history.through
   }
   if($data['expectTray'] -eq $true -and $result.supervisor.record.phase -ceq 'keeper'){
    try{
     $result.tray=& "$PSScriptRoot/observe-installed-tray.ps1" -RuntimeDirectory $runtime -UpdateId $status.operation.update.updateId
    }catch{$result.tray=@{pending=$_.Exception.Message}}
   }
   # Metadata is diagnostic only. Failure must not change the update verdict.
   if($result.supervisor.record.phase -ceq 'keeper' -and $status.operation.key -ceq $key -and
      ($ExpectedUpdateId -eq [guid]::Empty -or $status.operation.update.updateId -ceq $ExpectedUpdateId.ToString())){
    try{
     $result.supervisorImage=& "$PSScriptRoot/observe-installed-supervisor.ps1" -RuntimeDirectory $runtime `
       -UpdateId $status.operation.update.updateId -Supervisor $result.supervisor -Prepared $data
    }catch{$result.supervisorImage=$null}
   }
  }
 }
}
Write-Output ('WINBRIDGE_OPERATOR_RESULT='+($result|ConvertTo-Json -Depth 50 -Compress))
