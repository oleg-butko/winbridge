# Portable metadata checks only. No process, Job, SQL owner or lease is created.
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'lib/test-activation-retirement-profile.ps1')
function New-Profile {
 $guardian='WinBridge-shutdown-main-validation-11111111-1111-4111-8111-111111111111'
 $sentinel='WinBridge-shutdown-sentinel-validation-22222222-2222-4222-8222-222222222222'
 $one='Global\WinBridge-Activation-'+('a'*64);$two='Global\WinBridge-Activation-'+('b'*64)
 function Identity([string]$Job,[long]$PidValue,[long]$BirthValue){return @{jobName=$Job;hostId='synthetic-policy';sessionId=1;processId=$PidValue;creationTime=$BirthValue}}
 $id=Identity $sentinel 500 1000
 return @{scenario='native-original-session-parent5';executionBodyCompleted=$true;archivalOnly=$true;newActivationPermit=$false;
  jobNames=@($guardian,$one,$two,$sentinel);
  activationJobs=@(@{updateId='33333333-3333-4333-8333-333333333333';identity=(Identity $one 501 1001)},@{updateId='44444444-4444-4444-8444-444444444444';identity=(Identity $two 502 1002)});
  sentinelRetirement=@{schemaVersion=1;processExited=$true;jobEmpty=$true;readersFinished=$true;originalOwnerCleanupOnly=$true;identity=$id;
   survived=@{schemaVersion=1;stage='after-main-guardian-cleanup';alive=$true;ownJobMembership=$true;outsideJobs=@($guardian);identity=$id;process=@{processId=500;birth='1000';hostId='synthetic-policy';sessionId=1}}}}
}
function Refuses([scriptblock]$Action){$failed=$false;try{& $Action|Out-Null}catch{$failed=$true};if(-not $failed){throw 'Retirement metadata accepted an invalid profile'}}
$proof=New-Profile
$jobs=@(Assert-TwoGenerationRetirementProfile -Proof $proof -ExpectedScenario 'native-original-session-parent5')
if($jobs.Count -ne 4){throw 'Parent5 must retain all four Job roles'}
Refuses {Assert-TwoGenerationRetirementProfile -Proof $proof}
$proof.scenario='native-main-two-generations'
if(@(Assert-TwoGenerationRetirementProfile -Proof $proof).Count -ne 4){throw 'Legacy profile changed'}
Refuses {Assert-TwoGenerationRetirementProfile -Proof $proof -ExpectedScenario 'native-original-session-parent5'}
$checks=3
foreach($fault in 0..10){
 $bad=New-Profile
 switch($fault){
  0 {$bad.executionBodyCompleted='true'}
  1 {$bad.newActivationPermit=$true}
  2 {$bad.jobNames=$bad.jobNames[0..2]}
  3 {$bad.jobNames[2]=$bad.jobNames[1]}
  4 {$bad.activationJobs[1].updateId=$bad.activationJobs[0].updateId}
  5 {$bad.activationJobs[1].identity.hostId='foreign'}
  6 {$bad.sentinelRetirement.readersFinished=$false}
  7 {$bad.sentinelRetirement.survived.outsideJobs=@('foreign')}
  8 {$bad.activationJobs[0].identity.creationTime=0}
  9 {$bad.sentinelRetirement.survived.process.birth='999'}
  10 {$bad.archivalOnly=$false}
 }
 Refuses {Assert-TwoGenerationRetirementProfile -Proof $bad -ExpectedScenario 'native-original-session-parent5'}
 $checks++
}
@{schemaVersion=1;kind='parent5_retirement_metadata_policy';passed=$true;checks=$checks;nativePermissionCreated=$false;synthetic=$true}|ConvertTo-Json -Compress
