param([Parameter(Mandatory)][string]$WorkDirectory,[Parameter(Mandatory)][string]$Fixture)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/test-activation-archive.ps1')
Assert-SessionDirectory $WorkDirectory;Assert-SessionFile $Fixture
if(Test-Path -LiteralPath $WorkDirectory){throw 'Fresh policy test directory required'}
$run=Join-Path $WorkDirectory 'run';$runtime=Join-Path $WorkDirectory 'runtime'
[IO.Directory]::CreateDirectory($run)|Out-Null
$reservation=$null;$guardian=$null;$activation=$null;$process=$null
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
 Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)
 $proof.executionBodyCompleted='true';Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)};$proof.executionBodyCompleted=$true
 $proof.jobNames=@($guardianName);Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)};$proof.jobNames=@($guardianName,$activationName)
 # These are synthetic role labels, not a claim of executing an updater. Real
 # occupied Jobs must still override every optimistic serialized cleanup flag.
 foreach($job in @($guardian,$activation)){
  $si=[Diagnostics.ProcessStartInfo]::new($Fixture);$si.UseShellExecute=$false;$si.CreateNoWindow=$true;$si.ArgumentList.Add('long')
  $process=[Diagnostics.Process]::Start($si);$job.Assign($process.Handle)
  Refuses {Assert-TestArchiveRetirement $reservation ([pscustomobject]$proof)}
  $process.Kill();if(-not $process.WaitForExit(15000)){throw 'Owned fixture exit unknown'};$process.Dispose();$process=$null
 }
 $bridge=Join-Path $runtime 'update-bridge/session';[IO.Directory]::CreateDirectory($bridge)|Out-Null
 [IO.File]::WriteAllText((Join-Path $bridge 'fixture-private.txt'),'Generated inert policy fixture, not an activation token')
 $path=Join-Path $run 'runtime-retirement.json'
 $proof.scenario='native-main';Write-NewJson $path $proof
 $proofSha=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
 Refuses {Archive-TestWorkerActivationRuntime $reservation $path $proofSha}
 if(-not (Test-Path -LiteralPath $bridge)){throw 'Legacy refusal changed bridge files'}
 # Replace only this synthetic generated proof; there was no native execution.
 $proof.scenario='native-main-original-session'
 [IO.File]::WriteAllText($path,($proof|ConvertTo-Json -Depth 8))
 $proofSha=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
 $archive=Archive-TestWorkerActivationRuntime $reservation $path $proofSha
 if(-not (Test-Path -LiteralPath (Join-Path $archive.directory 'update-bridge/session/fixture-private.txt'))){throw 'New profile failed to preserve bridge files'}
 @{schemaVersion=1;kind='original_session_archive_policy';passed=$true;checks=7;syntheticRoleMetadata=$true;actualJobsChecked=$true;fullWorkflowProved=$false}|ConvertTo-Json -Compress
}finally{
 if($process){$process.Kill();$process.WaitForExit(15000)|Out-Null;$process.Dispose()}
 if($activation){$activation.Dispose()};if($guardian){$guardian.Dispose()}
 Close-TestWorkerActivationRuntime $reservation
}
