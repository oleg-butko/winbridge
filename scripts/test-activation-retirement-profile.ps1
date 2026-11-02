<# Data-only contract tests. No process/Job creation, filesystem mutation or network. #>
param([string]$ProfileLibrary=(Join-Path $PSScriptRoot 'lib/test-activation-retirement-profile.ps1'))
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. $ProfileLibrary
function New-Proof([bool]$Completed=$true,[int]$Count=2){
 $guardian='WinBridge-shutdown-main-validation-aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'
 $sentinelName='WinBridge-shutdown-sentinel-validation-bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb'
 $identity=[pscustomobject]@{jobName=$sentinelName;hostId='fixture-host';sessionId=1;processId=101;creationTime=[long]134380000000000001}
 $stamp=[pscustomobject]@{hostId='fixture-host';sessionId=1;processId=101;birth='134380000000000001'}
 $survived=[pscustomobject]@{schemaVersion=1;stage='after-main-guardian-cleanup';identity=$identity;process=$stamp;alive=$true;ownJobMembership=$true;outsideJobs=@($guardian)}
 $jobs=[Collections.Generic.List[string]]::new();$jobs.Add($guardian)
 $activations=[Collections.Generic.List[object]]::new()
 for($index=0;$index -lt $Count;$index++){
  $digit=if($index -eq 0){'c'}else{'d'}
  $name='Global\WinBridge-Activation-'+($digit*64);$jobs.Add($name)
  $id=if($index -eq 0){'cccccccc-cccc-4ccc-8ccc-cccccccccccc'}else{'dddddddd-dddd-4ddd-8ddd-dddddddddddd'}
  $activations.Add([pscustomobject]@{updateId=$id;identity=[pscustomobject]@{jobName=$name;hostId='fixture-host';sessionId=1;processId=(202+$index);creationTime=([long]134380000000000002+$index)}})
 }
 $jobs.Add($sentinelName)
 return [pscustomobject]@{
  scenario='native-main-two-generations';executionBodyCompleted=$Completed;archivalOnly=$true;newActivationPermit=$false
  jobNames=@($jobs.ToArray());activationJobs=@($activations.ToArray())
  sentinelRetirement=[pscustomobject]@{schemaVersion=1;survived=$survived;identity=$identity;processExited=$true;jobEmpty=$true;readersFinished=$true;originalOwnerCleanupOnly=$true}
 }
}
function Clone-Proof($Proof){return ($Proof|ConvertTo-Json -Depth 40|ConvertFrom-Json)}
$positive=0
foreach($count in @(0,1,2)){
 $p=Clone-Proof (New-Proof $false $count)
 $jobs=@(Assert-TwoGenerationRetirementProfile $p)
 if(($jobs -join '|') -cne ($p.jobNames -join '|')){throw 'Observed failed-case Jobs changed'}
 $positive++
}
$baseline=Clone-Proof (New-Proof)
if(@(Assert-TwoGenerationRetirementProfile $baseline).Count -ne 4){throw 'Successful body requires all four Jobs'}
$positive++
$faults=[ordered]@{
 'incomplete-success'={param($p) $p.activationJobs=@($p.activationJobs[0])}
 'string-completed'={param($p) $p.executionBodyCompleted='true'}
 'not-archive-only'={param($p) $p.archivalOnly=$false}
 'numeric-archive-only'={param($p) $p.archivalOnly=1}
 'activation-permit'={param($p) $p.newActivationPermit=$true}
 'numeric-no-permit'={param($p) $p.newActivationPermit=0}
 'unknown-scenario'={param($p) $p.scenario='native-main'}
 'wrong-guardian'={param($p) $p.jobNames[0]='foreign'}
 'wrong-sentinel'={param($p) $p.jobNames[-1]='foreign'}
 'invalid-guardian-uuid'={param($p) $p.jobNames[0]='WinBridge-shutdown-main-validation-'+('-'*36)}
 'empty-sentinel-uuid'={param($p) $p.jobNames[-1]='WinBridge-shutdown-sentinel-validation-00000000-0000-0000-0000-000000000000'}
 'duplicate-job'={param($p) $p.jobNames[2]=$p.jobNames[1]}
 'activation-job-scope'={param($p) $p.activationJobs[0].identity.jobName=$p.jobNames[2]}
 'activation-role'={param($p) $p.jobNames[1]='WinBridge-shutdown-main-validation-cccccccc-cccc-4ccc-8ccc-cccccccccccc';$p.activationJobs[0].identity.jobName=$p.jobNames[1]}
 'duplicate-update'={param($p) $p.activationJobs[1].updateId=$p.activationJobs[0].updateId}
 'noncanonical-update'={param($p) $p.activationJobs[0].updateId=$p.activationJobs[0].updateId.ToUpperInvariant()}
 'invalid-update'={param($p) $p.activationJobs[0].updateId='not-an-update'}
 'foreign-host'={param($p) $p.activationJobs[0].identity.hostId='other-host'}
 'foreign-session'={param($p) $p.activationJobs[0].identity.sessionId=2}
 'reused-process'={param($p) $p.activationJobs[1].identity.processId=$p.activationJobs[0].identity.processId;$p.activationJobs[1].identity.creationTime=$p.activationJobs[0].identity.creationTime}
 'sentinel-exit-missing'={param($p) $p.sentinelRetirement.processExited=$false}
 'numeric-job-empty'={param($p) $p.sentinelRetirement.jobEmpty=1}
 'readers-unfinished'={param($p) $p.sentinelRetirement.readersFinished=$false}
 'lost-original-owner'={param($p) $p.sentinelRetirement.originalOwnerCleanupOnly=$false}
 'sentinel-did-not-survive'={param($p) $p.sentinelRetirement.survived.alive=$false}
 'sentinel-outside-own-job'={param($p) $p.sentinelRetirement.survived.ownJobMembership=$false}
 'wrong-stage'={param($p) $p.sentinelRetirement.survived.stage='before-cleanup'}
 'wrong-exclusion'={param($p) $p.sentinelRetirement.survived.outsideJobs=@('foreign')}
 'extra-exclusion'={param($p) $p.sentinelRetirement.survived.outsideJobs+=@('foreign')}
 'changed-sentinel'={param($p) $p.sentinelRetirement.survived.identity.processId++}
 'changed-birth'={param($p) $p.sentinelRetirement.survived.process.birth='134380000000000099'}
 'numeric-birth'={param($p) $p.sentinelRetirement.survived.process.birth=[long]134380000000000001}
 'string-pid'={param($p) $p.activationJobs[0].identity.processId='202'}
 'boolean-pid'={param($p) $p.activationJobs[0].identity.processId=$true}
 'negative-birth'={param($p) $p.activationJobs[0].identity.creationTime=-1}
 'boolean-inner-schema'={param($p) $p.sentinelRetirement.survived.schemaVersion=$true}
 'boolean-inner-pid'={param($p) $p.sentinelRetirement.survived.identity.processId=$true}
 'missing-cleanup-key'={param($p) $p.sentinelRetirement.PSObject.Properties.Remove('jobEmpty')}
}
$negative=0
foreach($entry in $faults.GetEnumerator()){
 $p=Clone-Proof $baseline
 & $entry.Value $p
 $refused=$false
 try{Assert-TwoGenerationRetirementProfile $p|Out-Null}catch{$refused=$true}
 if(-not $refused){throw "Retirement profile accepted $($entry.Key)"}
 $negative++
}
Write-Output ('ACTIVATION_RETIREMENT_PROFILE '+(@{schemaVersion=1;passed=$true;positiveChecks=$positive;negativeChecks=$negative;actualOsJobCleanupProved=$false;newActivationPermit=$false;windowsOpened=$false}|ConvertTo-Json -Compress))
