param([Parameter(Mandatory)][string]$WorkDirectory,[Parameter(Mandatory)][string]$Fixture,[switch]$Parent5)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/test-activation-archive.ps1')
Assert-SessionDirectory $WorkDirectory;Assert-SessionFile $Fixture
if(Test-Path -LiteralPath $WorkDirectory){throw 'Fresh policy test directory required'}
$run=Join-Path $WorkDirectory 'run';$runtime=Join-Path $WorkDirectory 'runtime'
[IO.Directory]::CreateDirectory($run)|Out-Null
$reservation=$null;$guardian=$null;$activation=$null;$secondActivation=$null;$sentinelJob=$null;$process=$null
function Refuses([scriptblock]$Action){$failed=$false;try{& $Action|Out-Null}catch{$failed=$true};if(-not $failed){throw 'Archive policy accepted an unsafe case'}}
try{
 $sha=(Get-FileHash -LiteralPath $Fixture -Algorithm SHA256).Hash.ToLowerInvariant()
 $reservation=Open-TestWorkerActivationRuntime -Directory $runtime -InstalledWorker (Join-Path $WorkDirectory 'production/winbridge-worker.exe') -Image $Fixture -Sha256 $sha -RunDirectory $run -SourceCommit ('a'*40) -SourceManifestSha256 ('b'*64)
 Release-TestWorkerActivationImagePin $reservation
 $guardianName='WinBridge-shutdown-main-validation-'+[guid]::NewGuid().ToString('D')
 $activationName='Global\WinBridge-Activation-'+([guid]::NewGuid().ToString('N')*2)
 $guardian=[WinBridgeTestArchiveV1+FixtureJob]::new($guardianName)
 $activation=[WinBridgeTestArchiveV1+FixtureJob]::new($activationName)
 $proof=[ordered]@{schemaVersion=1;kind='winbridge_activation_runtime_retirement';scenario='native-main-original-session';reservationId=$reservation.binding.reservationId;markerSha256=$reservation.markerSha256;sourceCommit=$reservation.binding.sourceCommit;runtimeDirectory=$runtime;runDirectory=$run;nativeExitConfirmed=$true;executionBodyCompleted=$true;jobNames=@($guardianName,$activationName)}
 $allJobs=@($guardian,$activation);$allNames=@($guardianName,$activationName)
 if($Parent5){
  $secondName='Global\WinBridge-Activation-'+([guid]::NewGuid().ToString('N')*2)
  $sentinelName='WinBridge-shutdown-sentinel-validation-'+[guid]::NewGuid().ToString('D')
  $secondActivation=[WinBridgeTestArchiveV1+FixtureJob]::new($secondName);$sentinelJob=[WinBridgeTestArchiveV1+FixtureJob]::new($sentinelName)
  $allJobs+=@($secondActivation,$sentinelJob);$allNames+=@($secondName,$sentinelName)
  function Identity([string]$Job,[long]$PidValue,[long]$BirthValue){return @{jobName=$Job;hostId='synthetic-policy-fixture';sessionId=1;processId=$PidValue;creationTime=$BirthValue}}
  $identity=Identity $sentinelName 500 1000
  $proof.scenario='native-original-session-parent5';$proof.jobNames=$allNames
  $proof.archivalOnly=$true;$proof.newActivationPermit=$false
  $proof.activationJobs=@(@{updateId=[guid]::NewGuid().ToString('D');identity=(Identity $activationName 501 1001)},@{updateId=[guid]::NewGuid().ToString('D');identity=(Identity $secondName 502 1002)})
  $proof.sentinelRetirement=@{schemaVersion=1;processExited=$true;jobEmpty=$true;readersFinished=$true;originalOwnerCleanupOnly=$true;identity=$identity;survived=@{schemaVersion=1;stage='after-main-guardian-cleanup';alive=$true;ownJobMembership=$true;outsideJobs=@($guardianName);identity=$identity;process=@{processId=500;birth='1000';hostId='synthetic-policy-fixture';sessionId=1}}}
 }
 Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)
 $proof.executionBodyCompleted='true';Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)};$proof.executionBodyCompleted=$true
 $proof.jobNames=@($guardianName);Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)};$proof.jobNames=$allNames
 # These are synthetic role labels, not a claim of executing an updater. Real
 # occupied Jobs must still override every optimistic serialized cleanup flag.
 foreach($job in $allJobs){
  $si=[Diagnostics.ProcessStartInfo]::new($Fixture);$si.UseShellExecute=$false;$si.CreateNoWindow=$true;$si.ArgumentList.Add('long')
  $process=[Diagnostics.Process]::Start($si);$job.Assign($process.Handle)
  Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)}
  $process.Kill();if(-not $process.WaitForExit(15000)){throw 'Owned fixture exit unknown'};$process.Dispose();$process=$null
 }
 $bridge=Join-Path $runtime 'update-bridge/session';[IO.Directory]::CreateDirectory($bridge)|Out-Null
 [IO.File]::WriteAllText((Join-Path $bridge 'fixture-private.txt'),'Generated inert policy fixture, not an activation token')
 $path=Join-Path $run 'runtime-retirement.json'
 $proof.scenario=$(if($Parent5){'native-main-two-generations'}else{'native-main'});Write-NewJson $path $proof
 $proofSha=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
 Refuses {Archive-TestWorkerActivationRuntime $reservation $path $proofSha}
 if(-not (Test-Path -LiteralPath $bridge)){throw 'Legacy refusal changed bridge files'}
 # Replace only this synthetic generated proof; there was no native execution.
 $proof.scenario=$(if($Parent5){'native-original-session-parent5'}else{'native-main-original-session'})
 [IO.File]::WriteAllText($path,($proof|ConvertTo-Json -Depth 8))
 $proofSha=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
 $archive=Archive-TestWorkerActivationRuntime $reservation $path $proofSha
 if(-not (Test-Path -LiteralPath (Join-Path $archive.directory 'update-bridge/session/fixture-private.txt'))){throw 'New profile failed to preserve bridge files'}
 @{schemaVersion=1;kind=$(if($Parent5){'original_session_parent5_archive_policy'}else{'original_session_archive_policy'});passed=$true;checks=$(if($Parent5){9}else{7});syntheticRoleMetadata=$true;actualJobsChecked=$true;fullWorkflowProved=$false}|ConvertTo-Json -Compress
}finally{
 if($process){$process.Kill();$process.WaitForExit(15000)|Out-Null;$process.Dispose()}
 if($sentinelJob){$sentinelJob.Dispose()};if($secondActivation){$secondActivation.Dispose()}
 if($activation){$activation.Dispose()};if($guardian){$guardian.Dispose()}
 Close-TestWorkerActivationRuntime $reservation
}
