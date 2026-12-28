# Dot-sourced only for explicitly prepared TEST-205 launcher recovery.
function Write-RecoveryStage([string]$Name){
 Write-Host "WINBRIDGE_RECOVERY_STAGE=$Name"
}
function Find-TestDesktop {
 $image=Join-Path $runtime 'winbridge-desktop.exe'
 Assert-SessionFile $image
 Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'" | Where-Object {
  if(!$_.ExecutablePath){throw 'Unidentified Desktop process'}
  $_.ExecutablePath.Replace('\\?\','') -ieq $image
 }
}
function Read-TestDesktop($Process){
 $birth=$Process.StartTime.ToFileTimeUtc()
 & "$PSScriptRoot\observe-installed-desktop.ps1" -RuntimeDirectory $runtime -DesktopId $Process.Id -Birth $birth |
  ConvertFrom-Json -AsHashtable
}
function Test-CreationBaseline($Data){
 $lp=$p.creationLauncherPid
 $image=(Get-Process -Id $lp).Path
 Assert-SessionDirectory (Split-Path $image)
 Assert-SessionFile $image
 if([IO.Path]::GetFileName($image) -ine 'winbridge-test-launcher.exe'){throw 'Wrong launcher'}
 $run=$p.creationRun
 $status=Read-Native $image @('--slot','205','status',"$lp","$run")
 if($status.error -or $status.creationFailureRecoveryVersion -ne 1 -or $status.run.id -ne $run -or
    $status.run.pid -le 0 -or $status.trackedUpdates.Count -ge 64){
  throw 'Expected launcher-owned TEST-205 worker before Start'
 }
 if($partial){
  $help=& $observer --help
  if($status.partialReplacementRecoveryVersion -ne 1 -or $LASTEXITCODE -or
     !(($help -join ' ').Contains('inspect-partial-replacement'))){throw 'Partial recovery unavailable'}
 }
 if($v6){
  $workerHelp=& $observer --help
  if($LASTEXITCODE -or !(($workerHelp -join ' ').Contains('rollback-unfinalized-standard'))){
   throw 'Missing original V6 rollback support'
  }
  $updaterHelp=& $observerUpdater --help
  if($LASTEXITCODE -or !(($updaterHelp -join ' ').Contains('inspect-unfinalized-recovery')) -or
     $status.recoveryVersion -ne 2 -or 'awaiting_controller' -cnotin $status.recoveryRootPhases){
   throw 'Missing original V6 inspection or launcher support'
  }
 }
 $desktops=@(Find-TestDesktop)
 if($desktops.Count -ne 1){throw 'Expected a single running TEST Desktop'}
 $view=Read-TestDesktop (Get-Process -Id $desktops[0].ProcessId)
 if(!$view.ready -or !$view.loaded -or !$view.forms.formsSha256){throw 'Original TEST Desktop unavailable'}
 # run.pid stays bound to the original child after a committed transition.
 # The launcher retains and checks the exact successor handles at recovery.
 if($status.trackedUpdates.Count){
  if($status.run.phase -cne 'indeterminate' -or $status.successorTrackingVersion -ne 1 -or
     $view.trayUpdateId -cne $status.trackedUpdates[-1]){throw 'TEST keeper chain differs from current Desktop'}
 }elseif($status.run.phase -cne 'started' -or $status.run.pid -ne $Data.originalWorker.processId){
  throw 'Original TEST worker differs from launcher child'
 }
 if($Data.ContainsKey('creationDesktop')){
  if($Data.creationRunPid -ne $status.run.pid -or
     ($Data.creationTracked -join ',') -cne ($status.trackedUpdates -join ',') -or
     $Data.creationDesktop.birth -cne $view.birth -or $Data.creationDesktop.processId -ne $view.processId -or
     $Data.creationDesktop.forms.formsSha256 -cne $view.forms.formsSha256){throw 'Desktop changed before Start'}
 }else{
  $Data.creationDesktop=$view
  $Data.creationRun=$run
  $Data.creationRunPid=$status.run.pid
  $Data.creationTracked=$status.trackedUpdates
  $Data.creationLauncherSha256=(Get-FileHash -LiteralPath $image).Hash
 }
 if((Get-FileHash -LiteralPath $image).Hash -cne $Data.creationLauncherSha256){throw 'Launcher changed'}
}
function Read-PartialInspection {
 $view=Read-Native $observer @('--config',$config,'inspect-partial-replacement',$runtime,$id,
    (Join-Path $checkpoint 'updates.sqlite'),$checkpointPin.databaseSha256)
 if($view.kind -cne 'partial_replacement_inspection' -or $view.schemaVersion -ne 1 -or
    $view.readOnly -ne $true -or $view.grantsAuthority -ne $false -or
    $view.updateId -cne $id -or $view.key -cne $expected.idempotencyKey -or
    $view.rootPhase -cne 'replacing' -or $view.rootRevision -ne $journal.update.revision -or
    $view.journal.activeUpdateId -cne $id -or $view.journal.lastSequence -ne $journal.info.lastSequence -or
    $view.journal.ownerEpoch -ne $journal.info.ownerEpoch -or $view.journal.scopeSha256 -cne $journal.info.scopeSha256 -or
    $view.journal.installationId -cne $journal.info.installationId -or
    $view.originalWorker.processId -ne $data.originalWorker.processId -or $view.originalWorker.birth -cne $data.originalWorker.birth){
  throw 'Partial inspection differs from the original TEST update'
 }
 return $view
}
function Invoke-PartialRelease {
 if($status.partialReplacementRecoveryVersion -ne 1 -or $journal.update.phase -cne 'replacing'){
  throw 'Expected partial replacement and a compatible launcher'
 }
 $view=Read-PartialInspection
 Write-NewJson "$PSScriptRoot\partial-inspection.json" $view
 Write-RecoveryStage 'archiving'
 $archive=Read-Native 'C:\Python311\python.exe' @('-I','-B',"$PSScriptRoot\archive-test-creation.py",$id,'--partial')
 if($archive.updateId -cne $id -or $archive.path -cne "K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-partial-$id" -or
    (Get-FileHash -LiteralPath "$($archive.path)\snapshot.json").Hash -ine $archive.sha256){throw 'Partial archive not confirmed'}
 $again=Read-PartialInspection
 if(($again|ConvertTo-Json -Depth 64 -Compress) -cne ($view|ConvertTo-Json -Depth 64 -Compress)){
  throw 'Partial inspection changed during snapshot'
 }
 Write-NewJson "$PSScriptRoot\partial-release-intent.json" @{archive=$archive;run=$RecoveredRun;launcherPid=$launcherPid}
 Write-RecoveryStage 'releasing'
 $reply=Read-Native $launcher @('--slot','205','recover-partial',"$launcherPid","$RecoveredRun",$id)
 if($reply.error -or $reply.run.id -ne $RecoveredRun -or $reply.run.phase -cne 'recovered' -or
    $reply.run.recoveredUpdateId -cne $id -or $reply.trackedUpdates.Count){throw 'Partial TEST release unconfirmed'}
 Write-NewJson "$PSScriptRoot\partial-released.json" $reply
 return $archive
}
function Test-RecoveryProcess($Left,$Right){
 return ($Left.processId -gt 0 -and $Left.processId -eq $Right.processId -and
   $Left.birth -and $Left.birth -ceq $Right.birth -and $Left.hostId -ceq $Right.hostId -and
   $Left.sessionId -eq $Right.sessionId)
}
function Read-V6Inspection {
 $inspection=Read-Native $observerUpdater @('--config',$updaterConfig,'journal','inspect-unfinalized-recovery',$id)
 $view=Read-Native $launcher @('--slot','205','inspect-recovery',$id)
 if($inspection.kind -cne 'unfinalized_standard_recovery_inspection' -or $inspection.schemaVersion -ne 1 -or
    !$inspection.readOnly -or $inspection.recoveryExecuted -or $inspection.executionAuthorityCreated -or
    !$inspection.noFinalizationDecision -or !$inspection.userDataMatchesFinalBackup -or
    !$inspection.workerCurrentlyGone -or !$inspection.originalWorkerCurrentlyGone -or
    $inspection.updateId -cne $id -or $inspection.rootPhase -cne 'awaiting_controller' -or
    $inspection.updaterEpoch -ne $journal.info.ownerEpoch -or
    $inspection.installationId -cne $journal.info.installationId -or $inspection.scopeSha256 -cne $journal.info.scopeSha256 -or
    $view.kind -cne 'test_recovery_inspection' -or !$view.readOnly -or $view.grantsAuthority -or !$view.quiescent -or
    $view.updateId -cne $id -or $view.key -cne $expected.idempotencyKey -or $view.rootPhase -cne $inspection.rootPhase -or
    $view.journal.activeUpdateId -cne $id -or $view.journal.lastSequence -ne $journal.info.lastSequence -or
    $view.journal.ownerEpoch -ne $inspection.updaterEpoch -or $view.journal.scopeSha256 -cne $inspection.scopeSha256 -or
    $view.journal.installationId -cne $inspection.installationId -or $view.supervisorPhase -cne 'active' -or
    $view.stateDirectory.Replace('\\?\','') -ine "$runtime\state" -or
    $view.jobState -cne 'empty' -or $view.successorState -cne 'missing' -or
    !(Test-RecoveryProcess $view.originalWorker $data.originalWorker) -or
    !(Test-RecoveryProcess $view.supervisorProcess $inspection.supervisor) -or
    !(Test-RecoveryProcess $view.successor $inspection.worker)){
  throw 'Unconfirmed TEST V6 ownership, receiver exit, empty Job or data'
 }
 $view.inspection=$inspection
 return $view
}
function Invoke-V6Release {
 if($status.recoveryVersion -ne 2 -or 'awaiting_controller' -cnotin $status.recoveryRootPhases -or
    $journal.update.phase -cne 'awaiting_controller' -or @(Find-TestDesktop).Count){
  throw 'Expected interrupted TEST V6 and completed Desktop exit'
 }
 $view=Read-V6Inspection
 $previous=Read-Native $observerUpdater @('--config',$updaterConfig,'journal','verify-previous-runtime',$id)
 if($previous.kind -cne 'verified_previous_runtime'){throw 'Original runtime recovery files unverified'}
 Write-NewJson "$PSScriptRoot\v6-inspection.json" $view
 Write-RecoveryStage 'archiving'
 $archive=Read-Native 'C:\Python311\python.exe' @('-I','-B',"$PSScriptRoot\archive-test-creation.py",$id,'--expired-v6')
 if($archive.updateId -cne $id -or $archive.path -cne "K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-unfinalized-$id" -or
    (Get-FileHash -LiteralPath "$($archive.path)\snapshot.json").Hash -ine $archive.sha256 -or
    !(Test-RecoveryProcess $archive.expiredV6.receiver $view.successor) -or
    $archive.expiredV6.updatedAtMs -lt $archive.expiredV6.deadlineAtMs){throw 'V6 archive not confirmed'}
 $again=Read-V6Inspection
 if(($again|ConvertTo-Json -Depth 64 -Compress) -cne ($view|ConvertTo-Json -Depth 64 -Compress)){
  throw 'V6 inspection changed during snapshot'
 }
 Write-NewJson "$PSScriptRoot\v6-release-intent.json" @{archive=$archive;run=$RecoveredRun;launcherPid=$launcherPid}
 Write-RecoveryStage 'releasing'
 $reply=Read-Native $launcher @('--slot','205','recover',"$launcherPid","$RecoveredRun",$id)
 if($reply.error -or $reply.run.id -ne $RecoveredRun -or $reply.run.phase -cne 'recovered' -or
    $reply.run.recoveredUpdateId -cne $id -or $reply.trackedUpdates.Count){throw 'V6 TEST release unconfirmed'}
 Write-NewJson "$PSScriptRoot\v6-released.json" $reply
 return $archive
}
function Invoke-TestRelease {
 if($RecoveredRun -ne $p.creationRun -or $launcherPid -ne $p.creationLauncherPid -or
    $data.creationRun -ne $RecoveredRun -or (Get-FileHash -LiteralPath $launcher).Hash -cne $data.creationLauncherSha256 -or
    $status.error -or $status.creationFailureRecoveryVersion -ne 1 -or
    ($status.trackedUpdates -join ',') -cne ($data.creationTracked -join ',') -or
    $status.run.phase -cnotin @('started','indeterminate') -or $status.run.id -ne $RecoveredRun -or
    $status.run.pid -ne $data.creationRunPid){
  throw 'Original TEST run or launcher changed before recovery'
 }
 Write-RecoveryStage 'inspecting'
 if($v6){return Invoke-V6Release}
 if($partial){return Invoke-PartialRelease}
 if($journal.update.phase -cne 'verifying_local'){throw 'Expected worker creation failure'}
 $view=Read-Native $launcher @('--slot','205','inspect-recovery',$id)
 if($view.kind -cne 'test_recovery_inspection' -or !$view.readOnly -or $view.grantsAuthority -or
    $view.updateId -cne $id -or $view.key -cne $expected.idempotencyKey -or !$view.quiescent -or
    $view.rootPhase -cne 'verifying_local' -or $view.journal.activeUpdateId -cne $id -or
    $view.journal.ownerEpoch -ne $journal.info.ownerEpoch -or $view.journal.scopeSha256 -cne $journal.info.scopeSha256 -or
    $view.journal.installationId -cne $journal.info.installationId -or $view.supervisorPhase -cne 'active' -or
    $view.originalWorker.processId -ne $data.originalWorker.processId -or $view.originalWorker.birth -cne $data.originalWorker.birth -or
    $view.stateDirectory.Replace('\\?\','') -ine "$runtime\state" -or
    $view.successor -or $view.successorState -cne 'not_created' -or $view.jobState -cne 'empty'){
  throw 'No verified TEST creation failure with the original worker and empty Job'
 }
 if(@(Find-TestDesktop).Count){throw 'TEST Desktop still running'}
 $previous=Read-Native $observerUpdater @('--config',$updaterConfig,'journal','verify-previous-runtime',$id)
 if($previous.kind -cne 'verified_previous_runtime'){throw 'Original runtime recovery files unverified'}
 Write-NewJson "$PSScriptRoot\creation-inspection.json" $view
 Write-RecoveryStage 'archiving'
 $archive=Read-Native 'C:\Python311\python.exe' @('-I','-B',"$PSScriptRoot\archive-test-creation.py",$id)
 if($archive.updateId -cne $id -or $archive.path -cne "K:\_proj-26\winbridge\.winbridge\updater\archives\test-205-creation-failed-$id" -or
    (Get-FileHash -LiteralPath "$($archive.path)\snapshot.json").Hash -ine $archive.sha256){throw 'Archive not confirmed'}
 $supervisorId=[int]$view.supervisorProcess.processId
 if($supervisorId -le 0 -or @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$supervisorId" |
    Where-Object {$_.Name -ine 'conhost.exe'}).Count){throw 'Original TEST supervisor has child processes'}
 Write-NewJson "$PSScriptRoot\creation-release-intent.json" @{archive=$archive;run=$RecoveredRun;launcherPid=$launcherPid}
 Write-RecoveryStage 'releasing'
 $reply=Read-Native $launcher @('--slot','205','recover-creation-failed',"$launcherPid","$RecoveredRun",$id)
 if($reply.error -or $reply.run.id -ne $RecoveredRun -or $reply.run.phase -cne 'recovered' -or
    $reply.run.recoveredUpdateId -cne $id -or $reply.trackedUpdates.Count){throw 'TEST release unconfirmed'}
 Write-NewJson "$PSScriptRoot\creation-released.json" $reply
 return $archive
}
function Restore-TestDesktop {
 if(@(Find-TestDesktop).Count){throw 'Desktop already present, no second launch'}
 Write-NewJson "$PSScriptRoot\rollback-desktop-intent.json" @{updateId=$id;workerPid=$process.Id}
 Write-RecoveryStage 'returning-desktop'
 $desktop=Start-Process -FilePath "$runtime\winbridge-desktop.exe" -WorkingDirectory $runtime -ArgumentList '--background' -PassThru
 Write-NewJson "$PSScriptRoot\rollback-desktop-started.json" @{processId=$desktop.Id;birth=$desktop.StartTime.ToFileTimeUtc().ToString()}
 $timer=[Diagnostics.Stopwatch]::StartNew()
 do{
  Start-Sleep -Seconds 2
  if($desktop.HasExited -or $process.HasExited){throw 'Restored Desktop or worker exited'}
  try{$view=Read-TestDesktop $desktop}catch{continue}
  if($view.loaded -and $view.ready){
   if($view.forms.formsSha256 -cne $data.creationDesktop.forms.formsSha256){throw 'Restored Desktop forms differ'}
   return $view
  }
 }while($timer.Elapsed.TotalSeconds -lt 600)
 throw 'Desktop started but original forms and readiness remain unconfirmed'
}
