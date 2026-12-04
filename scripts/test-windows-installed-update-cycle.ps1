<# Full ordinary update of one already launcher-owned test worker, with optional real GUI forms.
   The original launcher must remain alive. Never retries Start/submit/stop after unknown replies. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('full')][string]$Mode,
 [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
 [Parameter(Mandatory)][uint32]$LauncherPid,
 [Parameter(Mandatory)][ValidateRange(1,[long]::MaxValue)][long]$RunNumber,
 [Parameter(Mandatory)][guid]$BeforeFixtureTaskId,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedBaselineSourceCommit,
 [Parameter(Mandatory)][string]$ArchiveName,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ArchiveSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$SourceCommit,
 [Parameter(Mandatory)][string]$ReportDirectory,
 [guid]$PreviousUpdateId=[guid]::Empty,
 [switch]$KeepRunningForNextUpdate,
 [switch]$Headless,
 [string]$LauncherExecutable
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
Set-StrictMode -Off
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$root='K:\_proj-26\winbridge'
$runtime=Join-Path $root $(if($Slot -eq '203'){'runtime-test'}else{"runtime-test-$Slot"})
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$desktopImage=Join-Path $runtime 'winbridge-desktop.exe'
$launcher=if($LauncherExecutable){[IO.Path]::GetFullPath($LauncherExecutable)}else{Join-Path $root ".winbridge/updater/test-launcher-$Slot/winbridge-test-launcher.exe"}
foreach($file in @($worker,$config,$desktopImage,$launcher)){Assert-SessionFile $file}
$reportRoot=[IO.Path]::GetFullPath($ReportDirectory).TrimEnd('\')
Assert-SessionDirectory $reportRoot
if(-not $reportRoot.StartsWith((Join-Path $root '.winbridge/updater/staging')+'\',[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $reportRoot)){throw 'Use a new owned staging report directory'}
[void][IO.Directory]::CreateDirectory($reportRoot)
$summary=@{passed=$false;mode=$Mode;slot=$Slot;runNumber=$RunNumber;launcherPid=$LauncherPid;phase='preflight';automaticReplay=$false;timings=@();error=$null}
$index=0;$desktop=$null;$restored=$null
$encoding=[Console]::OutputEncoding
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
function Read-Json([string]$Image,[string[]]$Arguments){
 $script:index++;$stem=Join-Path $reportRoot ('command-{0:D3}' -f $script:index)
 $output=& $Image @Arguments 2> ($stem+'.stderr.log');$code=$LASTEXITCODE
 [IO.File]::WriteAllText(($stem+'.json'),($output -join "`n"),[Text.UTF8Encoding]::new($false))
 Write-NewJson ($stem+'.command.json') @{image=$Image;arguments=$Arguments;exitCode=$code}
 if($code -ne 0){throw "Command refused/unconfirmed: $stem. Preserve this same run/key."}
 return (($output -join "`n")|ConvertFrom-Json)
}
function Start-OwnedDesktop([string]$Argument,[string]$Report){
 $start=[Diagnostics.ProcessStartInfo]::new($desktopImage);$start.UseShellExecute=$false
 $start.WorkingDirectory=$runtime;$start.ArgumentList.Add($Argument);$start.ArgumentList.Add($Report)
 return [Diagnostics.Process]::Start($start)
}
function Wait-Forms([Diagnostics.Process]$Process,[string]$Path,[string]$Kind){
 $timer=[Diagnostics.Stopwatch]::StartNew()
 while(-not (Test-Path -LiteralPath $Path)){
  $errorPath=[IO.Path]::ChangeExtension($Path,'error.json')
  if(Test-Path -LiteralPath $errorPath){throw (Get-Content -LiteralPath $errorPath -Raw)}
  if($Process.HasExited -or $timer.Elapsed.TotalSeconds -gt 90){throw 'Same owned Desktop exited or did not produce its forms report'}
  Start-Sleep -Milliseconds 250
 }
 $data=Get-Content -LiteralPath $Path -Raw|ConvertFrom-Json
 if(-not $data.passed -or $data.kind -cne $Kind -or $data.process.processId -ne $Process.Id -or $data.process.birth -cne $Process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -or -not $data.actualDom -or -not $data.minimizedAtStart -or $data.soundEnabled -ne $false){throw 'Forms proof differs from the exact owned GUI/quiet policy'}
 Write-Output "WinBridge TEST forms: $Kind; PID $($Process.Id); minimized; sound off; elapsed $($timer.ElapsedMilliseconds)ms" | Out-Host
 return $data
}
try {
 $run=Read-Json $launcher @('--slot',$Slot,'status',"$LauncherPid","$RunNumber")
 if($run.error -or $run.run.id -ne $RunNumber){throw 'Original launcher run is not ready'}
 $managed=$PreviousUpdateId -ne [guid]::Empty
 if($managed -or $KeepRunningForNextUpdate){
  if($run.successorTrackingVersion -ne 1){throw 'Update launcher before running a successor chain; no update issued'}
 }
 if($managed){
  if($run.run.phase -notin @('started','indeterminate') -or @($run.trackedUpdates).Count -eq 0 -or $run.trackedUpdates[-1] -cne $PreviousUpdateId.ToString()){throw 'Managed baseline is not the newest retained launcher successor'}
  # Revalidate the retained live process handles and exact committed graph.
  $null=Read-Json $launcher @('--slot',$Slot,'track-successor',"$LauncherPid","$RunNumber",$PreviousUpdateId.ToString())
 }elseif($run.run.phase -cne 'started' -or @($run.trackedUpdates).Count -gt 0){throw 'Cold baseline must be the original launcher child'}
 $summary.originalWorkerPid=$run.run.pid
 $before=(Read-Json $worker @('--config',$config,'info')).info
 if($before.build.sourceCommit -cne $ExpectedBaselineSourceCommit -or $before.instanceId -cne "installed-update-test-$Slot" -or $before.nodeId -cne "win$Slot-updater-test" -or $before.activeTaskCount -ne 0 -or $before.controllerConnection.state -cne 'connected' -or $before.controllerConnection.url -cne "ws://192.168.44.${Slot}:1144"){throw 'Expected connected idle test worker'}
 if(-not $Headless -and $before.workflowAvailable -ne $true){throw 'Installed GUI forms require workflowAvailable; configure delivery for this TEST worker before opening Desktop'}
 $policy=Get-Content -LiteralPath (Join-Path $runtime 'winbridge-update.local.json') -Raw|ConvertFrom-Json
 if($policy.installation.notifyDesktopInTray){throw 'This form restoration case requires an explicit non-auto-launch test installation; policy preserved'}
 $management=Read-Json $worker @('--config',$config,'update-info')
 if($management.error -or (-not $managed -and $management.worker.process.processId -ne $run.run.pid) -or $management.worker.generation -cne $before.generation){throw 'Management peer differs from the verified launcher baseline'}
 $summary.baselineWorker=$management.worker.process;$summary.previousUpdateId=if($managed){$PreviousUpdateId.ToString()}else{$null}
 foreach($process in @(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'")){
  if(-not $process.ExecutablePath){throw 'Unidentified Desktop process; preserve existing GUI'}
  if($process.ExecutablePath.Replace('\\?\','') -ieq $desktopImage){throw 'Existing test Desktop; do not forward/reopen it'}
 }
 $statePath=Join-Path $runtime 'winbridge-desktop-state.local.json';Assert-SessionFile $statePath
 if(Test-Path -LiteralPath $statePath){
  $state=Get-Content -LiteralPath $statePath -Raw|ConvertFrom-Json
  if($state.notificationPreferences.soundEnabled){throw 'Saved test sound is enabled; preserve preferences and do not launch audible GUI'}
 }
 $baseline=Read-Json $worker @('--config',$config,'verify-runtime')
 $oldTask=(Read-Json $worker @('--config',$config,'get',"$BeforeFixtureTaskId")).task
 if($oldTask.taskId -cne [string]$BeforeFixtureTaskId -or $oldTask.status -cne 'succeeded' -or $oldTask.exitCode -ne 0){throw 'Before-update fixture proof missing'}
 # Independent bytes outside runtime survive cutover. No manifest/config neighbours.
 $observer=Join-Path $reportRoot 'observer-worker.exe'
 [IO.File]::Copy($worker,$observer,$false)
 if((Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash -cne (Get-FileHash -LiteralPath $worker -Algorithm SHA256).Hash){throw 'Observer copy differs'}
 $request=Join-Path $reportRoot 'update-request.json'
 & (Join-Path $PSScriptRoot 'prepare-windows-installed-update.ps1') -RuntimeDirectory $runtime -ArchiveName $ArchiveName -ArchiveSha256 $ArchiveSha256 -ManifestSha256 $ManifestSha256 -SourceCommit $SourceCommit -Desktop $(if($Headless){'headless'}else{'save_and_exit'}) -Reason $(if($Headless){'Owned installed headless update'}else{'Owned installed GUI form preservation and exact Save/Exit'}) -RequestPath $request
 if($LASTEXITCODE -ne 0){throw 'Update preparation failed; no Start issued'}
 $prepared=Get-Content -LiteralPath $request -Raw|ConvertFrom-Json;$summary.key=$prepared.request.idempotencyKey
 $summary.requestPath=$request
 $observe=@{RuntimeDirectory=$runtime;ObserverWorkerExecutable=$observer;RequestPath=$request;ReportDirectory=(Join-Path $reportRoot 'ordinary-update');ExpectedSetId=$baseline.identity.setId;ExpectedGeneration=$before.generation;ExpectedSourceCommit=$before.build.sourceCommit}
 if($Headless){$observe.ExpectNoDesktop=$true}else{
  $seedPath=Join-Path $reportRoot 'installed-forms.json';$summary.phase='seeding-original-desktop';$timer=[Diagnostics.Stopwatch]::StartNew()
  $desktop=Start-OwnedDesktop '--validate-desktop-prepare' $seedPath
  Write-NewJson (Join-Path $reportRoot 'desktop-start.json') @{processId=$desktop.Id;startedAtMs=([DateTimeOffset]$desktop.StartTime).ToUnixTimeMilliseconds();report=$seedPath;automaticReplay=$false}
  $seed=Wait-Forms $desktop $seedPath 'installed_forms_seeded'
  $summary.timings+=@{stage='seed-real-form';elapsedMs=$timer.ElapsedMilliseconds}
  $observe.ExistingDesktopPid=$desktop.Id;$observe.ExistingDesktopStartedAtMs=([DateTimeOffset]$desktop.StartTime).ToUnixTimeMilliseconds();$observe.ExpectPreparationNotice=$true
 }
 $summary.phase='ordinary-update-starting';$timer=[Diagnostics.Stopwatch]::StartNew()
 & (Join-Path $PSScriptRoot 'test-windows-installed-update-desktop.ps1') @observe
 $result=Get-Content -LiteralPath (Join-Path $reportRoot 'ordinary-update/result.json') -Raw|ConvertFrom-Json
 if(-not $result.passed -or -not $result.keeperReadiness.confirmed -or (-not $Headless -and (-not $desktop.WaitForExit(5000) -or $desktop.ExitCode -ne 0))){throw 'Original update/keeper/GUI exit not confirmed'}
 $summary.updateId=$result.status.operation.update.updateId;$summary.timings+=@{stage='ordinary-update-and-keeper';elapsedMs=$timer.ElapsedMilliseconds}
 $after=(Read-Json $observer @('--config',$config,'info')).info
 if($after.build.sourceCommit -cne $SourceCommit -or $after.generation -ceq $before.generation -or $after.fencedRequests.context.journalIncarnation -cne $before.fencedRequests.context.journalIncarnation -or $after.controllerConnection.state -cne 'connected'){throw 'New worker identity/session/journal incomplete'}
 $history=(Read-Json $observer @('--config',$config,'get',"$BeforeFixtureTaskId")).task
 foreach($field in @('taskId','status','exitCode','outputBytes','acceptedAtMs','finishedAtMs')){if($history.$field -cne $oldTask.$field){throw "History differs: $field"}}
 $fixture=@{requestContractVersion=2;context=$after.fencedRequests.context;request=@{method='submit';request=@{protocolVersion=1;requestId=[guid]::NewGuid().ToString();projectId='fixture';idempotencyKey="launcher-$Slot-run-$RunNumber-update-$($summary.updateId)-after";timeoutMs=10000;command=@{kind='recipe';recipeId='fixture-success';arguments=@()}}}}
 $fixtureFile=Join-Path $reportRoot 'after-fixture-request.json';Write-NewJson $fixtureFile $fixture
 $accepted=Read-Json $observer @('--config',$config,'invoke-v2',$fixtureFile)
 if($accepted.outcome -cne 'responded' -or -not $accepted.response.task.taskId){throw 'After-update fixture acceptance unconfirmed; inspect same request'}
 $task=$accepted.response.task;$summary.afterFixtureTaskId=$task.taskId;$fixtureTimer=[Diagnostics.Stopwatch]::StartNew()
 while($task.status -in @('accepted','queued','running','cancel_requested')){
  if($fixtureTimer.Elapsed.TotalSeconds -gt 60){throw 'Observe the same after-update fixture; do not replay'}
  Start-Sleep -Milliseconds 200;$task=(Read-Json $observer @('--config',$config,'get',$summary.afterFixtureTaskId)).task
 }
 if($task.status -cne 'succeeded' -or $task.exitCode -ne 0){throw 'After-update fixture failed'}
 if(-not $Headless){
  $summary.phase='restoring-real-form';$timer.Restart()
  $restorePath=Join-Path $reportRoot 'installed-forms-restored.json'
  $restored=Start-OwnedDesktop '--validate-desktop-restore' $restorePath
  $restore=Wait-Forms $restored $restorePath 'installed_forms_restored'
  if(($seed.state|ConvertTo-Json -Depth 32 -Compress) -cne ($restore.state|ConvertTo-Json -Depth 32 -Compress)){throw 'The complete persisted Desktop state differs after update'}
  if(-not $restore.hiddenInTray -or -not $restored.WaitForExit(15000) -or $restored.ExitCode -ne 0){throw 'Restored Desktop/tray/normal quit incomplete'}
  $summary.timings+=@{stage='restore-tray-and-quit';elapsedMs=$timer.ElapsedMilliseconds}
 }
 $timer.Restart()
 if($KeepRunningForNextUpdate){
  $summary.phase='track-successor-issued'
  $tracked=Read-Json $launcher @('--slot',$Slot,'track-successor',"$LauncherPid","$RunNumber",$summary.updateId)
  if($tracked.error -or $tracked.run.id -ne $RunNumber -or $tracked.trackedUpdates[-1] -cne $summary.updateId){throw 'Live successor tracking unconfirmed; preserve same run'}
  $summary.tracking=$tracked;$summary.phase='running-successor-tracked'
 }else{
  $summary.phase='stop-successor-issued'
  $stop=Read-Json $launcher @('--slot',$Slot,'stop',"$LauncherPid","$RunNumber",$summary.updateId)
  if($stop.error -or $stop.run.id -ne $RunNumber -or $stop.run.phase -cne 'stopped'){throw 'Original launcher successor stop unconfirmed'}
  $summary.stop=$stop;$summary.phase='stopped'
 }
 $summary.timings+=@{stage=if($KeepRunningForNextUpdate){'track-successor'}else{'stop-successor'};elapsedMs=$timer.ElapsedMilliseconds}
 $summary.historyPreserved=$true;$summary.actualFormsPreserved=-not $Headless;$summary.entireDesktopStatePreserved=-not $Headless;$summary.soundEnabled=$false;$summary.restoredInTray=-not $Headless;$summary.desktopMode=if($Headless){'headless'}else{'save_and_exit'};$summary.passed=$true
} catch {$summary.error=$_.Exception.Message;Write-Output $summary.error}
finally {
 foreach($entry in @(@{name='originalDesktop';process=$desktop},@{name='restoredDesktop';process=$restored})){
  if($entry.process){
   try{$summary[$entry.name]=@{processId=$entry.process.Id;exitObserved=$entry.process.HasExited;exitCode=if($entry.process.HasExited){$entry.process.ExitCode}else{$null}}}
   catch{$summary[$entry.name]=@{observationError=$_.Exception.Message}}
  }
 }
 if($desktop){$desktop.Dispose()};if($restored){$restored.Dispose()}
 Write-NewJson (Join-Path $reportRoot 'cycle-result.json') $summary
 [Console]::OutputEncoding=$encoding
}
Write-Output ($summary|ConvertTo-Json -Depth 20 -Compress)
if(-not $summary.passed){exit 1}
