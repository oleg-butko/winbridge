<# Manual restart of the original idle TEST-205 launcher child only.
   Run with pwsh. Never retry Start after an unknown result. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$LauncherPid,
    [switch]$StatusOnly
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$root='K:\_proj-26\winbridge'
$runtime="$root\runtime-test-205"
$worker="$runtime\winbridge-worker.exe"
$receipt="$root\.winbridge\updater\test-launcher-205\run.json"
$owner=Get-Process -Id $LauncherPid
$launcher=$owner.Path
if($owner.ProcessName -ne 'winbridge-test-launcher' -or
   !$launcher.StartsWith("$root\.winbridge\updater\",[StringComparison]::OrdinalIgnoreCase)){
    throw 'Expected the installed TEST launcher PID'
}
function Invoke-IdleLauncher([string]$Action,[long]$Number){
    if($owner.HasExited){throw 'Launcher changed'}
    $raw=& $launcher --slot 205 $Action $LauncherPid $Number
    if($LASTEXITCODE){throw "$Action failed or unconfirmed for run $Number. Inspect status before any further command."}
    $reply=$raw|ConvertFrom-Json
    if($reply.error -or $reply.run.id -ne $Number -or $reply.trackedUpdates.Count){
        throw "Unexpected receipt or managed successor for run $Number. Inspect the original run."
    }
    return $reply.run
}
$old=Get-Content -LiteralPath $receipt -Raw|ConvertFrom-Json
$run=Invoke-IdleLauncher status $old.id
if($StatusOnly){$run;return}
if($run.phase -ne 'started' -or $run.pid -ne $old.pid){throw 'Expected original running TEST-205 child'}
$child=Get-Process -Id $run.pid
if($child.Path -ine $worker){throw 'TEST worker path changed'}
Write-Host "TEST-205 stopping idle run $($run.id), PID $($run.pid)"
$stopped=Invoke-IdleLauncher stop $run.id
if($stopped.phase -ne 'stopped' -or !$child.WaitForExit(5000)){throw 'Previous worker exit unconfirmed'}
$next=[long]$run.id+1
Write-Host "TEST-205 starting run $next"
$new=Invoke-IdleLauncher start $next
if($new.phase -ne 'started'){throw 'Launch unconfirmed. Inspect the same run.'}
$process=Get-Process -Id $new.pid
if($process.Path -ine $worker){throw 'Unexpected child path'}
Write-Host "TEST-205 PID $($new.pid), waiting for controller"
$clock=[Diagnostics.Stopwatch]::StartNew()
while($clock.Elapsed.TotalSeconds -lt 120){
    Start-Sleep -Seconds 2
    if($process.HasExited){throw 'Worker exited during startup'}
    $text=& $worker --config "$runtime\winbridge-worker.local.json" info 2>$null
    if($LASTEXITCODE){continue}
    $info=($text|ConvertFrom-Json).info
    if($info.controllerConnection.state -ne 'connected'){continue}
    if($info.maintenanceError -or $info.journalRecoveryRequired -or !$info.maintenanceAvailable){
        throw 'Worker requires inspection'
    }
    $checked=Invoke-IdleLauncher status $next
    if($checked.phase -ne 'started' -or $checked.pid -ne $new.pid -or $process.HasExited){throw 'Worker changed'}
    [pscustomobject]@{run=$next;workerPid=$new.pid;generation=$info.generation;connected=$true}
    return
}
throw "Connection unconfirmed for run $next. Inspect status, do not repeat Start."
