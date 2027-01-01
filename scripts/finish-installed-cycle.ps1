# Called only through the hash-checked staging package on the independent runner.
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('TrackSuccessor','RotateArchives')][string]$Action,
 [Parameter(Mandatory)][guid]$UpdateId,
 [Parameter(Mandatory)][guid]$Generation
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\session-runtime.ps1"
$p=Get-Content -Raw "$PSScriptRoot\parameters.json" | ConvertFrom-Json
$data=Get-Content -Raw "$PSScriptRoot\prepared.json" | ConvertFrom-Json
$r=$p.runtimeDirectory
if($r -ceq 'K:\_proj-26\winbridge\runtime'){
 if($Action -ne 'RotateArchives' -or $p.workingCycle -ne $true){throw 'Invalid working cycle action'}
}elseif($r -cne 'K:\_proj-26\winbridge\runtime-test-205' -or $p.creationRun -ne $data.creationRun){
 throw 'Expected prepared TEST-205 launcher run'
}
Assert-SessionDirectory $r
$worker="$r\winbridge-worker.exe"
Assert-SessionFile $worker
$info=(& $worker --config "$r\winbridge-worker.local.json" info | ConvertFrom-Json).info
if($LASTEXITCODE -or $info.generation -cne "$Generation" -or $info.controllerConnection.state -cne 'connected'){
 throw 'Target generation or connection changed'
}
if($Action -eq 'TrackSuccessor'){
 $lp=$p.creationLauncherPid
 $run=$p.creationRun
 $image=(Get-Process -Id $lp).Path
 Assert-SessionFile $image
 if([IO.Path]::GetFileName($image) -ine 'winbridge-test-launcher.exe' -or
    (Get-FileHash $image).Hash -cne $data.creationLauncherSha256){throw 'Launcher changed'}
 $status=& $image --slot 205 status $lp $run | ConvertFrom-Json
 if($LASTEXITCODE -or $status.error -or $status.successorTrackingVersion -ne 1 -or
    $status.run.id -ne $run -or $status.run.pid -ne $data.creationRunPid -or
    ($status.trackedUpdates -join ',') -cne ($data.creationTracked -join ',')){throw 'Unexpected launcher chain'}
 $reply=& $image --slot 205 track-successor $lp $run "$UpdateId" | ConvertFrom-Json
 if($LASTEXITCODE -or $reply.error -or $reply.run.id -ne $run -or $reply.run.pid -ne $data.creationRunPid -or
    ($reply.trackedUpdates -join ',') -cne ((@($data.creationTracked)+@("$UpdateId")) -join ',')){
  throw 'Successor tracking not confirmed'
 }
 $result=@{kind='tracked';run=$run;updateId="$UpdateId";generation="$Generation"}
}else{
 Add-Type -LiteralPath "$PSScriptRoot\test-activation-archive-native.cs"
 $result=& "$PSScriptRoot\maintain-updater-archives.ps1" -Apply | ConvertFrom-Json
 if($result.kind -cne 'updater_archive_retention' -or !$result.applied -or !$result.completed){
  throw 'Archive maintenance not confirmed'
 }
 $slot=Split-Path -Leaf $r
 $attempts=& "$PSScriptRoot\maintain-update-attempts.ps1" -Slot $slot -PreserveUpdateId $UpdateId -Apply | ConvertFrom-Json
 if($attempts.kind -cne 'update_attempt_retention' -or $attempts.runtime -cne $slot -or
    !$attempts.applied -or !$attempts.completed){
  throw 'Update attempt rotation not confirmed'
 }
 $result | Add-Member -NotePropertyName attempts -NotePropertyValue $attempts
}
Write-Output ('WINBRIDGE_OPERATOR_RESULT='+($result|ConvertTo-Json -Depth 20 -Compress))
