# Data-only archive policy for Main33. This creates no process/Job/lease and
# supplies no activation grant. The caller must still query every actual Job.
function Assert-TwoGenerationRetirementProfile {
 param($Proof,[ValidateSet('native-main-two-generations','native-original-session-parent5')][string]$ExpectedScenario='native-main-two-generations')
 if($Proof.scenario -cne $ExpectedScenario -or
  $Proof.executionBodyCompleted -isnot [bool] -or
  $Proof.archivalOnly -isnot [bool] -or -not $Proof.archivalOnly -or
  $Proof.newActivationPermit -isnot [bool] -or $Proof.newActivationPermit){throw 'Two-generation retirement is archive-only'}
 $jobs=@($Proof.jobNames);$activations=@($Proof.activationJobs);$sentinel=$Proof.sentinelRetirement
 if($activations.Count -gt 2 -or $jobs.Count -ne $activations.Count+2 -or
  ($Proof.executionBodyCompleted -and $activations.Count -ne 2)){throw 'Incomplete two-generation Job coverage'}
 if($jobs[0] -isnot [string] -or $jobs[0] -cnotmatch '^WinBridge-shutdown-main-validation-[0-9a-f-]{36}$' -or
  $jobs[-1] -isnot [string] -or $jobs[-1] -cnotmatch '^WinBridge-shutdown-sentinel-validation-[0-9a-f-]{36}$'){throw 'Guardian/sentinel roles differ'}
 foreach($entry in @(@($jobs[0],'WinBridge-shutdown-main-validation-'),@($jobs[-1],'WinBridge-shutdown-sentinel-validation-'))){
  $suffix=$entry[0].Substring($entry[1].Length);$uuid=[guid]::Empty
  if(-not [guid]::TryParseExact($suffix,'D',[ref]$uuid) -or $uuid -eq [guid]::Empty -or $uuid.ToString('D') -cne $suffix){throw 'Canonical original Job UUID required'}
 }
 $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 foreach($name in $jobs){if($name -isnot [string] -or -not $seen.Add($name)){throw 'Duplicate/non-string Job identity'}}
 function Require-True($Value){if($Value -isnot [bool] -or -not $Value){throw 'Missing typed terminal cleanup confirmation'}}
 foreach($key in @('processExited','jobEmpty','readersFinished','originalOwnerCleanupOnly')){Require-True $sentinel.$key}
 $survived=$sentinel.survived
 Require-True $survived.alive;Require-True $survived.ownJobMembership
 if($survived.stage -cne 'after-main-guardian-cleanup' -or
  @($survived.outsideJobs).Count -ne 1 -or $survived.outsideJobs[0] -cne $jobs[0]){throw 'Sentinel did not survive this guardian cleanup'}
 function Require-Integer($Value,[long]$Min,[long]$Max){
  if(($Value -isnot [int] -and $Value -isnot [long]) -or $Value -lt $Min -or $Value -gt $Max){throw 'Invalid typed process identity counter'}
 }
 function Require-Identity($Identity,[string]$Job){
  if($Identity.jobName -cne $Job -or $Identity.hostId -isnot [string] -or
   [string]::IsNullOrWhiteSpace($Identity.hostId) -or $Identity.hostId.Length -gt 128){throw 'Process identity scope differs'}
  Require-Integer $Identity.processId 1 4294967295
  Require-Integer $Identity.sessionId 0 4294967295
  Require-Integer $Identity.creationTime 1 ([long]::MaxValue)
 }
 $identity=$sentinel.identity
 Require-Identity $identity $jobs[-1]
 Require-Identity $survived.identity $jobs[-1]
 foreach($block in @($sentinel,$survived)){
  Require-Integer $block.schemaVersion 1 1
 }
 Require-Integer $survived.process.sessionId 0 4294967295
 Require-Integer $survived.process.processId 1 4294967295
 foreach($key in @('jobName','hostId','sessionId','processId','creationTime')){
  if($survived.identity.$key -cne $identity.$key){throw 'Sentinel original identity changed'}
 }
 if($survived.process.hostId -cne $identity.hostId -or $survived.process.sessionId -ne $identity.sessionId -or
  $survived.process.processId -ne $identity.processId -or $survived.process.birth -isnot [string] -or
  $survived.process.birth -cne $identity.creationTime.ToString([Globalization.CultureInfo]::InvariantCulture)){throw 'Sentinel original process pin differs'}
 $updates=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 $processes=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
 [void]$processes.Add("$($identity.processId):$($identity.creationTime)")
 for($index=0;$index -lt $activations.Count;$index++){
  $entry=$activations[$index];$id=$entry.identity;$name=$jobs[$index+1];$parsed=[guid]::Empty
  if($entry.updateId -isnot [string] -or -not [guid]::TryParseExact($entry.updateId,'D',[ref]$parsed) -or
   $parsed.ToString('D') -cne $entry.updateId -or -not $updates.Add($entry.updateId) -or
   $name -cnotmatch '^Global\\WinBridge-Activation-[0-9a-f]{64}$'){throw 'Activation update/Job role differs'}
  Require-Identity $id $name
  if($id.hostId -cne $identity.hostId -or $id.sessionId -ne $identity.sessionId -or
   -not $processes.Add("$($id.processId):$($id.creationTime)")){throw 'Activation physical identity reused or foreign'}
 }
 # Names authorize only readonly OS-empty queries in the caller; JSON is not custody.
 return $jobs
}
