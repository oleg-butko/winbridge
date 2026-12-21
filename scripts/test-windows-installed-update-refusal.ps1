<# Full negative installed update: dirty Settings must refuse Save/Exit before cutover.
Records unknown attempts and the original GUI identity. No automatic replay or force kill.
After success the source tree still contains target; reconcile it with verified publish.
#>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('full')][string]$Mode,
 [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
 [Parameter(Mandatory)][uint32]$LauncherPid,
 [Parameter(Mandatory)][ValidateRange(1,[long]::MaxValue)][long]$RunNumber,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedBaselineSourceCommit,
 [Parameter(Mandatory)][string]$ArchiveName,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ArchiveSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$SourceCommit,
 [Parameter(Mandatory)][string]$ReportDirectory,
 [ValidatePattern('^[0-9a-fA-F]{64}$')][string]$LauncherSha256,
 [switch]$KeepWorker,
 [ValidateRange(60,86400)][int]$TimeoutSeconds=7200
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false;Set-StrictMode -Off
$root='K:\_proj-26\winbridge'
$runtime=Join-Path $root $(if($Slot -eq '203'){'runtime-test'}else{"runtime-test-$Slot"})

. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$case=[IO.Path]::GetFullPath($ReportDirectory).TrimEnd('\')
Assert-SessionDirectory $runtime;Assert-SessionDirectory $case
if(-not $case.StartsWith((Join-Path $root '.winbridge/updater/staging')+'\',[StringComparison]::OrdinalIgnoreCase) -or (Test-Path $case)){throw 'Use a new test staging report; preserve existing attempt'}
if([IO.DriveInfo]::new('K:\').AvailableFreeSpace -lt 6GB){throw 'Below6GiB'}
[void][IO.Directory]::CreateDirectory($case)
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$updater=Join-Path $runtime 'winbridge-update.exe';$policy=Join-Path $runtime 'winbridge-update.local.json'
$launcher=Join-Path $root ".winbridge/updater/test-launcher-$Slot/winbridge-test-launcher.exe"
if($LauncherSha256){
 $launcher=(Get-Process -Id $LauncherPid -ErrorAction Stop).Path
 if(!$launcher -or !$launcher.StartsWith("$root\.winbridge\updater\staging\",[StringComparison]::OrdinalIgnoreCase) -or
    [IO.Path]::GetFileName($launcher) -ine 'winbridge-test-launcher.exe'){throw 'Unexpected staged launcher path'}
 Assert-SessionFile $launcher
 if((Get-FileHash -LiteralPath $launcher).Hash -ine $LauncherSha256){throw 'Launcher changed'}
}
$summary=@{passed=$false;mode=$Mode;slot=$Slot;runNumber=$RunNumber;launcherPid=$LauncherPid;phase='preflight';automaticReplay=$false};$index=0;$desktop=$null;$restored=$null
$encoding=[Console]::OutputEncoding
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
function Query([string]$image,[string[]]$arguments){
 $script:index++;$path=Join-Path $case ('command-{0:D3}' -f $script:index)
 $raw=& $image @arguments 2>($path+'.stderr.log');$code=$LASTEXITCODE
 [IO.File]::WriteAllText(($path+'.json'),($raw -join "`n"),[Text.UTF8Encoding]::new($false))
 Write-NewJson ($path+'.command.json') @{image=$image;arguments=$arguments;exitCode=$code}
 if($code -ne 0){throw "Command outcome unavailable: $path. Preserve original run/key"}
 return (($raw -join "`n")|ConvertFrom-Json)
}
function Read-Status {
 $readTimer=[Diagnostics.Stopwatch]::StartNew()
 while($true){
  try{return Query $worker @('--config',$config,'update-status',$key)}
  catch{
   if($readTimer.Elapsed.TotalSeconds -ge 90){throw}
   Start-Sleep -Seconds 3
  }
 }
}
function Issue([string]$Command,[string]$Argument){
 Write-NewJson (Join-Path $case "$Command-intent.json") @{command=$Command;argument=$Argument;automaticReplay=$false}
 $raw=& $worker --config $config $Command $Argument
 $code=$LASTEXITCODE
 Write-NewJson (Join-Path $case "$Command-response.json") @{exitCode=$code;output=@($raw)}
 if($code -ne 0){throw "$Command refused/unconfirmed; observe this same run/key"}
}
function Wait-Forms([Diagnostics.Process]$Process,[string]$Path){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 while(-not(Test-Path $Path)){
  $errorPath=[IO.Path]::ChangeExtension($Path,'error.json')
  if(Test-Path $errorPath){throw (Get-Content $errorPath -Raw)}
  if($Process.HasExited -or $timer.Elapsed.TotalSeconds -gt 90){throw 'Same original GUI not ready; preserve run'}
  Start-Sleep -Milliseconds 250
 }
 $proof=Get-Content $Path -Raw|ConvertFrom-Json
 if(-not $proof.passed -or -not $proof.actualDom -or -not $proof.minimizedAtStart -or $proof.soundEnabled -ne $false -or $proof.process.processId -ne $Process.Id -or $proof.process.birth -cne $Process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()){throw 'Exact quiet forms/OS identity proof differs'}
 return $proof
}
try{
 $run=Query $launcher @('--slot',$Slot,'status',"$LauncherPid","$RunNumber")
 $before=(Query $worker @('--config',$config,'info')).info
 if($run.error -or $run.run.phase -cne 'started' -or $before.build.sourceCommit -cne $ExpectedBaselineSourceCommit -or $before.activeTaskCount -ne 0 -or $before.controllerConnection.state -cne 'connected'){throw 'Unexpected baseline/run'}
 if($run.run.id -ne $RunNumber -or $before.instanceId -cne "installed-update-test-$Slot" -or $before.nodeId -cne "win$Slot-updater-test" -or $before.controllerConnection.url -cne "ws://192.168.44.${Slot}:1144"){throw 'Wrong fixed test scope'}
 if($before.workflowAvailable -ne $true){throw "TEST forms require workflowAvailable. Check TEST delivery before opening Desktop"}
 $management=Query $worker @('--config',$config,'update-info')
 if($management.error -or $management.worker.process.processId -ne $run.run.pid -or $management.worker.generation -cne $before.generation){throw 'Management server differs from the original launcher child'}
 $baseline=Query $worker @('--config',$config,'verify-runtime')
 $configSha=(Get-FileHash -LiteralPath $config -Algorithm SHA256).Hash
 $runtimeHashes=@{}
 foreach($name in @('winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe','winbridge-update.local.json','winbridge-installed-set.json')){
  $path=Join-Path $runtime $name;Assert-SessionFile $path
  $runtimeHashes[$name]=(Get-FileHash $path -Algorithm SHA256).Hash
 }
 Write-NewJson (Join-Path $case 'runtime-hashes-before.json') $runtimeHashes
 $summary.originalWorkerPid=$run.run.pid;$summary.generation=$before.generation
 $gui=Join-Path $runtime 'winbridge-desktop.exe'
 if(@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {-not $_.ExecutablePath -or $_.ExecutablePath -ieq $gui}).Count){throw 'Existing Desktop preserved'}
 $statePath=Join-Path $runtime 'winbridge-desktop-state.local.json'
 if((Test-Path $statePath) -and (Get-Content $statePath -Raw|ConvertFrom-Json).notificationPreferences.soundEnabled){throw 'Existing audible preferences preserved'}
 $request=Join-Path $case 'update-request.json'
 & (Join-Path $PSScriptRoot 'prepare-windows-installed-update.ps1') -RuntimeDirectory $runtime -ArchiveName $ArchiveName -ArchiveSha256 $ArchiveSha256 -ManifestSha256 $ManifestSha256 -SourceCommit $SourceCommit -Desktop save_and_exit -Reason 'TEST: dirty settings must refuse Save/Exit before cutover' -RequestPath $request
 if($LASTEXITCODE -ne 0){throw 'Preparation failed'}
 $key=(Get-Content $request -Raw|ConvertFrom-Json).request.idempotencyKey;$summary.key=$key
 $seed=Join-Path $case 'installed-forms-blocked.json'
 $start=[Diagnostics.ProcessStartInfo]::new($gui);$start.UseShellExecute=$false;$start.WorkingDirectory=$runtime;$start.ArgumentList.Add('--validate-desktop-prepare');$start.ArgumentList.Add($seed)
 $desktop=[Diagnostics.Process]::Start($start)
 Write-NewJson (Join-Path $case 'desktop-start.json') @{processId=$desktop.Id;startedAtMs=([DateTimeOffset]$desktop.StartTime).ToUnixTimeMilliseconds()}
 $proof=Wait-Forms $desktop $seed
 if(-not $proof.settingsBlocked){throw 'Settings form is not dirty; update not issued'}
 $summary.desktopPid=$desktop.Id;$summary.desktopBirth=$proof.process.birth
 $timer=[Diagnostics.Stopwatch]::StartNew()
 $summary.phase='update-issued';$timer.Restart()
 Issue 'update' $request
 $idle=[Diagnostics.Stopwatch]::StartNew();$progress=$null
 while($true){
  $status=Read-Status;$op=$status.operation
  if($op.update){
   if($op.key -cne $key -or $op.update.request.idempotencyKey -cne $key){throw 'Returned a different request key'}
   if($summary.updateId -and $op.update.updateId -cne $summary.updateId){throw 'Returned a different update'}
   $summary.updateId=$op.update.updateId
  }
  if($op.phase -ceq 'indeterminate'){$refusalObservedAtMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds();break}
  $current="$($op.phase)/$($op.update.phase)/$($op.update.revision)"
  if($op.phase -and $current -cne $progress){$idle.Restart();$progress=$current}
  if($idle.Elapsed.TotalSeconds -ge 600){throw 'No update progress for ten minutes. Preserve original run'}
  if($op.phase -in @('aborted','historical') -or $op.update.phase -in @('committed','replacing','starting','failed_before_cutover','manual_intervention') -or $desktop.HasExited -or $timer.Elapsed.TotalSeconds -gt $TimeoutSeconds){throw 'Unexpected failure/cutover/timeout; retain same key and GUI'}
  Write-Output "Blocked GUI update $key : $($op.phase)/$($op.update.phase); elapsed $([int]$timer.Elapsed.TotalSeconds)s"
  if($op.phase -ceq 'preparing_desktop'){Start-Sleep -Seconds 1}else{Start-Sleep -Seconds 10}
 }
 Write-NewJson (Join-Path $case 'refused-status.json') $status
 if($op.update.phase -cne 'candidate_verified' -or -not $op.error -or $desktop.HasExited){throw 'Refusal was not proven before cutover with original GUI alive'}
 if(-not $op.error.Contains('Формы или настройки не подтвердили сохранение')){throw 'Failure was not an explicit unsaved-form rejection'}
 $timing=Query $updater @('--config',$policy,'journal','desktop-timing',$op.update.updateId)
 if($timing.updateId -cne $op.update.updateId -or $timing.rootPhase -cne 'candidate_verified' -or $timing.desktop.pid -ne $desktop.Id -or $timing.desktop.birth -cne $desktop.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -or -not $timing.desktop){throw 'Timely GUI refusal not proven; do not count a deadline as expected rejection'}
 # A received failure precedes this recorded observation time. Compare it
 # with the original GUI deadline, never the later journal query completion.
 if($refusalObservedAtMs -ge $timing.desktop.deadlineAtMs -or @($timing.desktop.events|Where-Object {$_.state -ceq 'save_issued' -and $_.remainingMs -gt 0}).Count -ne 1 -or @($timing.desktop.events|Where-Object {$_.state -in @('saved','exit_issued','exited')}).Count){throw 'On-time original Save refusal not proven, or Exit was issued'}
 Write-NewJson (Join-Path $case 'refusal-observation.json') @{source='original_worker_status';grantsAuthority=$false;observedAtMs=$refusalObservedAtMs;deadlineAtMs=$timing.desktop.deadlineAtMs;error=$op.error}
 Write-NewJson (Join-Path $case 'refusal-timing.json') $timing
 $summary.updateId=$op.update.updateId;$summary.refusal=$op.error;$summary.refusalRemainingMs=$timing.desktop.deadlineAtMs-$refusalObservedAtMs;$summary.elapsedToRefusalMs=$timer.ElapsedMilliseconds
 $same=(Query $worker @('--config',$config,'info')).info
 $set=Query $worker @('--config',$config,'verify-runtime')
 if($same.generation -cne $before.generation -or $set.identity.setId -cne $baseline.identity.setId -or (Get-FileHash $config -Algorithm SHA256).Hash -cne $configSha){throw 'Runtime/config/generation changed before refusal'}
 $summary.phase='abort-issued';Issue 'update-abort' $key;$timer.Restart()
 while($true){
  $aborted=Read-Status
  if($aborted.operation.phase -ceq 'aborted'){break}
  if($timer.Elapsed.TotalSeconds -gt 600){throw 'Observe SAME abort; no release or reuse'}
  Start-Sleep -Seconds 2
 }
 Write-NewJson (Join-Path $case 'aborted-status.json') $aborted
 $journal=Query $updater @('--config',$policy,'journal','status')
 if($journal.info.activeUpdateId -or $aborted.operation.update.updateId -cne $summary.updateId){throw 'Abort has not released this exact update'}
 foreach($name in $runtimeHashes.Keys){if((Get-FileHash (Join-Path $runtime $name) -Algorithm SHA256).Hash -cne $runtimeHashes[$name]){throw "Runtime file changed: $name"}}
 if((Get-FileHash $config -Algorithm SHA256).Hash -cne $configSha){throw 'Worker configuration changed after abort'}
 $afterAbort=(Query $worker @('--config',$config,'info')).info
 if($afterAbort.generation -cne $before.generation){throw 'Worker generation changed after abort'}
 [IO.File]::WriteAllText([IO.Path]::ChangeExtension($seed,'release'),'original abort confirmed')
 $summary.phase='release-original-gui';$quitTimer=[Diagnostics.Stopwatch]::StartNew()
 while(-not $desktop.WaitForExit(250)){
  $errorPath=[IO.Path]::ChangeExtension($seed,'error.json')
  if(Test-Path $errorPath){throw (Get-Content $errorPath -Raw)}
  # The Rust fixture can spend 30s on a DOM probe and then close with a 10s
  # application budget. This outer observer must outlive those bounded steps.
  if($quitTimer.Elapsed.TotalSeconds -gt 90){throw 'Original GUI quit observation expired; preserve exact process/run'}
 }
 if($desktop.ExitCode -ne 0){
  $errorPath=[IO.Path]::ChangeExtension($seed,'error.json')
  if(Test-Path $errorPath){throw (Get-Content $errorPath -Raw)}
  throw "Original GUI exited with $($desktop.ExitCode)"
 }
 $summary.originalGuiQuitMs=$quitTimer.ElapsedMilliseconds
 $restorePath=Join-Path $case 'installed-forms-restored.json'
 $restoreStart=[Diagnostics.ProcessStartInfo]::new($gui);$restoreStart.UseShellExecute=$false;$restoreStart.WorkingDirectory=$runtime
 $restoreStart.ArgumentList.Add('--validate-desktop-restore');$restoreStart.ArgumentList.Add($restorePath)
 $restored=[Diagnostics.Process]::Start($restoreStart)
 $restore=Wait-Forms $restored $restorePath
 if(($proof.state|ConvertTo-Json -Depth 32 -Compress) -cne ($restore.state|ConvertTo-Json -Depth 32 -Compress) -or -not $restore.hiddenInTray -or -not $restored.WaitForExit(90000) -or $restored.ExitCode -ne 0){throw 'Full restored form/tray/normal quit proof failed'}
 if((Get-FileHash $config -Algorithm SHA256).Hash -cne $configSha){throw 'GUI release changed the worker config'}
 $summary.entireDesktopStatePreserved=$true
 if($KeepWorker){
  $stop=Query $launcher @('--slot',$Slot,'status',"$LauncherPid","$RunNumber")
  if($stop.error -or $stop.run.id -ne $RunNumber -or $stop.run.phase -cne 'started' -or $stop.run.pid -ne $run.run.pid){throw 'Original worker lost'}
  $summary.phase='running-source-reconciliation-required'
 }else{
 $stop=Query $launcher @('--slot',$Slot,'stop',"$LauncherPid","$RunNumber")
 if($stop.error -or $stop.run.id -ne $RunNumber -or $stop.run.phase -cne 'stopped'){throw 'Original launcher stop not confirmed'}
 $summary.phase='stopped-source-reconciliation-required'
 }
 $summary.launcherResult=$stop;if(!$KeepWorker){$summary.stop=$stop}
 $summary.runtimePreserved=$true;$summary.configPreserved=$true;$summary.desktopExitCode=$desktop.ExitCode;$summary.passed=$true
}catch{$summary.error=$_.Exception.Message;Write-Output $summary.error}
finally{
 if($desktop){$desktop.Dispose()};if($restored){$restored.Dispose()}
 Write-NewJson (Join-Path $case 'result.json') $summary
 [Console]::OutputEncoding=$encoding

}
Write-Output ($summary|ConvertTo-Json -Depth 20 -Compress)
if(-not $summary.passed){exit 1}
