<# Two deliberately failing fresh-helper builds, each followed by explicit abort.
   Runs on an already activated, launcher-pinned test worker. No cold restart.
   The fault archive must contain the intentional compile_error fixture. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('full')][string]$Mode,
 [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
 [Parameter(Mandatory)][uint32]$LauncherPid,
 [Parameter(Mandatory)][ValidateRange(1,[long]::MaxValue)][long]$RunNumber,
 [Parameter(Mandatory)][guid]$ActivationUpdateId,
 [Parameter(Mandatory)][guid]$BeforeFixtureTaskId,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedSourceCommit,
 [Parameter(Mandatory)][string]$ArchiveName,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ArchiveSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$FaultSourceCommit,
 [Parameter(Mandatory)][string]$ReportDirectory,
 [switch]$KeepRunningForNextUpdate,
 [ValidateRange(1,8)][int]$Attempts=2
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
Set-StrictMode -Off
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$root='K:\_proj-26\winbridge'
$runtime=Join-Path $root $(if($Slot -eq '203'){'runtime-test'}else{"runtime-test-$Slot"})
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$launcher=Join-Path $root ".winbridge/updater/test-launcher-$Slot/winbridge-test-launcher.exe"
foreach($file in @($worker,$config,$launcher)){Assert-SessionFile $file}
$reportRoot=[IO.Path]::GetFullPath($ReportDirectory).TrimEnd('\');Assert-SessionDirectory $reportRoot
if(-not $reportRoot.StartsWith((Join-Path $root '.winbridge/updater/staging')+'\',[StringComparison]::OrdinalIgnoreCase) -or (Test-Path $reportRoot)){throw 'Use a new owned staging report directory'}
[void][IO.Directory]::CreateDirectory($reportRoot)
$summary=@{passed=$false;mode=$Mode;slot=$Slot;launcherPid=$LauncherPid;runNumber=$RunNumber;
 phase='preflight';automaticReplay=$false;attempts=@();error=$null}
$index=0
function Read-Json([string]$Image,[string[]]$Arguments){
 $script:index++;$stem=Join-Path $reportRoot ('command-{0:D3}' -f $script:index)
 $raw=& $Image @Arguments 2>($stem+'.stderr.log');$code=$LASTEXITCODE
 [IO.File]::WriteAllText(($stem+'.json'),($raw -join "`n"),[Text.UTF8Encoding]::new($false))
 Write-NewJson ($stem+'.command.json') @{image=$Image;arguments=$Arguments;exitCode=$code}
 if($code -ne 0){throw "Command refused/unconfirmed: $stem. Preserve the same request/key."}
 return (($raw -join "`n")|ConvertFrom-Json)
}
function Hash([string]$Path){
 Assert-SessionFile $Path
 # The original owner holds DELETE access so it can archive its own barrier.
 # A diagnostic reader must share that access while requesting read only.
 $file=[IO.File]::Open($Path,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
 $hash=[Security.Cryptography.SHA256]::Create()
 try{[Convert]::ToHexString($hash.ComputeHash($file)).ToLowerInvariant()}finally{$hash.Dispose();$file.Dispose()}
}
function Key-Hash([string]$Key){[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Key))).ToLowerInvariant()}
function Wait-Phase([string]$Key,[string]$Expected,[int]$Seconds){
 $watch=[Diagnostics.Stopwatch]::StartNew()
 do{
  $view=Read-Json $worker @('--config',$config,'update-status',$Key)
  if($view.error -or -not $view.operation -or $view.operation.key -cne $Key -or $view.operation.update){throw 'Expected the same helper-only attempt without an updater root'}
  if($view.operation.phase -ceq $Expected){return $view}
  if($view.operation.phase -ceq 'historical' -or $view.operation.error -like 'Отмена ещё не отправлена.*'){throw 'Original abort/session unavailable; preserve attempt'}
  if($watch.Elapsed.TotalSeconds -ge $Seconds){throw 'Observation expired; preserve the same request/key'}
  Start-Sleep -Seconds 1
 }while($true)
}
try{
 $tracking=Read-Json $launcher @('--slot',$Slot,'track-successor',"$LauncherPid","$RunNumber",$ActivationUpdateId.ToString())
 if($tracking.error -or $tracking.trackedUpdates[-1] -cne $ActivationUpdateId.ToString()){throw 'Activated worker is not the newest pinned launcher successor'}
 $before=Read-Json $worker @('--config',$config,'update-info')
 $info=(Read-Json $worker @('--config',$config,'info')).info
 if($before.error -or $before.worker.build.sourceCommit -cne $ExpectedSourceCommit -or $info.instanceId -cne "installed-update-test-$Slot" -or $info.activeTaskCount -ne 0 -or $info.controllerConnection.state -cne 'connected' -or $info.controllerConnection.url -cne "ws://192.168.44.${Slot}:1144"){throw 'Expected the idle connected feature worker'}
 $configHash=Hash $config
 $anchor=(Read-Json $worker @('--config',$config,'get',$BeforeFixtureTaskId.ToString())).task
 if($anchor.status -cne 'succeeded' -or $anchor.exitCode -ne 0){throw 'Anchor fixture missing'}
 $anchorOutput=(Read-Json $worker @('--config',$config,'output',$BeforeFixtureTaskId.ToString(),'0')).chunks
 $outputBytes=0;foreach($chunk in $anchorOutput){$outputBytes+=$chunk.bytes.Count}
 if($outputBytes -ne $anchor.outputBytes){throw 'Anchor output proof incomplete'}
 $anchorOutputJson=$anchorOutput|ConvertTo-Json -Depth 32 -Compress
 $keys=@()
 foreach($number in 1..$Attempts){
  $attemptRoot=Join-Path $reportRoot "attempt-$number";[void][IO.Directory]::CreateDirectory($attemptRoot)
  $request=Join-Path $attemptRoot 'request.json'
  & (Join-Path $PSScriptRoot 'prepare-windows-installed-update.ps1') -RuntimeDirectory $runtime -ArchiveName $ArchiveName -ArchiveSha256 $ArchiveSha256 -ManifestSha256 $ManifestSha256 -SourceCommit $FaultSourceCommit -Desktop headless -Reason 'TEST intentional fresh helper failure; verify original abort and retry' -RequestPath $request
  if($LASTEXITCODE -ne 0){throw 'Fault request preparation failed; no Start issued'}
  $inputData=Get-Content $request -Raw|ConvertFrom-Json;$key=$inputData.request.idempotencyKey
  if($key -in $keys){throw 'Retry requires a new explicit key'};$keys+=$key
  $summary.phase="attempt-$number-issued"
  $null=Read-Json $worker @('--config',$config,'update',$request)
  $failed=Wait-Phase $key 'indeterminate' 1200
  if($failed.operation.error -notlike '*Fresh helper build failed*'){throw 'Unexpected failure; preserve same attempt'}
  $directory=Join-Path $runtime ('update-state/management/'+(Key-Hash $key))
  $cleanup=Get-Content (Join-Path $directory 'helper-cleanup.json') -Raw|ConvertFrom-Json
  $stderr=Get-Content (Join-Path $directory 'helper-stderr.log') -Raw
  if(-not $cleanup.processExited -or -not $cleanup.jobEmpty -or -not $cleanup.readersJoined -or $cleanup.exitCode -eq 0 -or -not $stderr.Contains('WinBridge intentional helper build failure fixture 204')){throw 'Intentional compiler failure/whole Job cleanup not confirmed'}
  Write-NewJson (Join-Path $attemptRoot 'cleanup-proof.json') $cleanup
  $markerHash=Hash (Join-Path $directory 'helper-start.json')
  Write-NewJson (Join-Path $attemptRoot 'abort-intent.json') @{key=$key;automaticReplay=$false}
  $summary.phase="attempt-$number-abort-issued"
  $null=Read-Json $worker @('--config',$config,'update-abort',$key)
  $aborted=Wait-Phase $key 'aborted' 120
  if($aborted.operation.error){throw 'Abort did not complete cleanly'}
  if((Test-Path (Join-Path $directory 'helper-start.json')) -or (Hash (Join-Path $directory 'helper-start.aborted.json')) -cne $markerHash){throw 'Original start barrier was not archived intact'}
  $after=Read-Json $worker @('--config',$config,'update-info')
  if($after.error -or ($after.worker.process|ConvertTo-Json -Compress) -cne ($before.worker.process|ConvertTo-Json -Compress) -or $after.worker.generation -cne $before.worker.generation -or $after.worker.configSha256 -cne $before.worker.configSha256 -or (Hash $config) -cne $configHash){throw 'Worker restarted or config changed during helper recovery'}
  $history=(Read-Json $worker @('--config',$config,'get',$BeforeFixtureTaskId.ToString())).task
  foreach($field in @('taskId','status','exitCode','outputBytes','acceptedAtMs','finishedAtMs')){if($history.$field -cne $anchor.$field){throw "Anchor history changed: $field"}}
  $historyOutput=(Read-Json $worker @('--config',$config,'output',$BeforeFixtureTaskId.ToString(),'0')).chunks
  if(($historyOutput|ConvertTo-Json -Depth 32 -Compress) -cne $anchorOutputJson){throw 'Anchor output bytes/records changed'}
  if(-not (Test-Path (Join-Path $directory 'request.json')) -or -not (Test-Path (Join-Path $directory 'attempt-result.json')) -or -not (Test-Path (Join-Path $directory 'abort-result.json'))){throw 'Original failure/abort history not preserved'}
  $fixture=@{requestContractVersion=2;context=$after.worker.context;request=@{method='submit';request=@{protocolVersion=1;requestId=[guid]::NewGuid().ToString();projectId='fixture';idempotencyKey="helper-recovery-$Slot-run-$RunNumber-attempt-$number";timeoutMs=10000;command=@{kind='recipe';recipeId='fixture-success';arguments=@()}}}}
  $fixtureFile=Join-Path $attemptRoot 'fixture-request.json';Write-NewJson $fixtureFile $fixture
  $accepted=Read-Json $worker @('--config',$config,'invoke-v2',$fixtureFile)
  if($accepted.outcome -cne 'responded' -or -not $accepted.response.task.taskId){throw 'New fixture acceptance unconfirmed; preserve original request'}
  $task=$accepted.response.task;$fixtureWatch=[Diagnostics.Stopwatch]::StartNew()
  while($task.status -in @('accepted','queued','running','cancel_requested')){
   if($fixtureWatch.Elapsed.TotalSeconds -gt 60){throw 'Observe the same post-recovery fixture; do not replay'}
   Start-Sleep -Milliseconds 200;$task=(Read-Json $worker @('--config',$config,'get',$task.taskId)).task
  }
  if($task.status -cne 'succeeded' -or $task.exitCode -ne 0){throw 'New fixture after recovery failed'}
  $summary.attempts+=@{key=$key;phase='aborted';helperCleanup=$cleanup;worker=$after.worker.process;generation=$after.worker.generation;historyPreserved=$true;outputPreserved=$true;configPreserved=$true;fixtureTaskId=$task.taskId}
 }
 if($KeepRunningForNextUpdate){
  $tracking=Read-Json $launcher @('--slot',$Slot,'track-successor',"$LauncherPid","$RunNumber",$ActivationUpdateId.ToString())
  if($tracking.error -or $tracking.trackedUpdates[-1] -cne $ActivationUpdateId.ToString()){throw 'Recovered worker custody unconfirmed'}
  $summary.tracking=$tracking;$summary.phase='ready-for-valid-update'
 }else{
  $summary.phase='stop-successor-issued'
  $stop=Read-Json $launcher @('--slot',$Slot,'stop',"$LauncherPid","$RunNumber",$ActivationUpdateId.ToString())
  if($stop.error -or $stop.run.phase -cne 'stopped'){throw 'Final worker/keeper/Job exit unconfirmed'}
  $summary.stop=$stop;$summary.phase='stopped'
 }
 $summary.passed=$true
}catch{$summary.error=$_.Exception.Message;Write-Output $summary.error}
finally{Write-NewJson (Join-Path $reportRoot 'helper-recovery-result.json') $summary}
Write-Output ($summary|ConvertTo-Json -Depth 20 -Compress)
if(-not $summary.passed){exit 1}
