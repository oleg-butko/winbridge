<# Exercise one cold test-launcher cycle. Leaves unknown runs owned; never retries a mutation.
Run with the installed working worker as runner. Launcher must already be open outside a Job.
-KeepRunningForUpdate proves start/connection/fixture only, leaving the same run for Standard.
-LauncherExecutable selects a versioned service image; slot receipts stay in their fixed directory.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
    [Parameter(Mandatory)][uint32]$LauncherPid,
    [Parameter(Mandatory)][ValidateRange(1,[long]::MaxValue)][long]$RunNumber,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$LauncherExecutable,
    [ValidateRange(30,1800)][int]$ConnectionWaitSeconds=900,
    [switch]$KeepRunningForUpdate
)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$root='K:\_proj-26\winbridge'
$runtime=Join-Path $root $(if($Slot -eq '203'){'runtime-test'}else{"runtime-test-$Slot"})
$launcherDirectory=Join-Path $root ".winbridge/updater/test-launcher-$Slot"
$launcher=if($LauncherExecutable){[IO.Path]::GetFullPath($LauncherExecutable)}else{Join-Path $launcherDirectory 'winbridge-test-launcher.exe'}
$worker=Join-Path $runtime 'winbridge-worker.exe'
$config=Join-Path $runtime 'winbridge-worker.local.json'
foreach($path in @($launcher,$worker,$config)){Assert-SessionFile $path}
Assert-SessionDirectory $ReportDirectory
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing attempt preserved. Observe its recorded run/task; do not repeat this script.'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$report=@{passed=$false;slot=$Slot;launcherPid=$LauncherPid;launcherExecutable=$launcher;launcherStateDirectory=$launcherDirectory;runNumber=$RunNumber;runtimeDirectory=$runtime;phase='preflight';error=$null;automaticReplay=$false;timings=@()}
$index=0;$child=$null;$launcherProcess=$null
function Invoke-Json([string]$Image,[string[]]$Arguments,[switch]$AllowUnavailable){
    $script:index++;$stem=Join-Path $ReportDirectory ("command-{0:D3}" -f $script:index)
    $watch=[Diagnostics.Stopwatch]::StartNew()
    $output=& $Image @Arguments 2> ($stem+'.stderr.log');$code=$LASTEXITCODE
    [IO.File]::WriteAllText(($stem+'.json'),($output -join "`n"),[Text.UTF8Encoding]::new($false))
    Write-NewJson ($stem+'.command.json') @{image=$Image;arguments=$Arguments;exitCode=$code;elapsedMs=$watch.ElapsedMilliseconds}
    if($code -ne 0){if($AllowUnavailable){return $null};throw "Command outcome refused/unconfirmed; inspect $stem"}
    return (($output -join "`n")|ConvertFrom-Json)
}
function Read-WorkerInfo {
    $reply=Invoke-Json $worker @('--config',$config,'info') -AllowUnavailable
    if($null -eq $reply){return $null}
    return $reply.info
}
if(-not ('WinBridgeLauncherCycleJob' -as [type])){
Add-Type -TypeDefinition @'
using System;using System.ComponentModel;using System.Runtime.InteropServices;
public static class WinBridgeLauncherCycleJob {
 [DllImport("kernel32.dll",SetLastError=true)]static extern bool IsProcessInJob(IntPtr h,IntPtr job,out bool member);
 public static bool InJob(IntPtr h){bool member;if(!IsProcessInJob(h,IntPtr.Zero,out member))throw new Win32Exception();return member;}
}
'@
}
try {
    $launcherProcess=Get-Process -Id $LauncherPid
    if($launcherProcess.Path -ine $launcher -or [WinBridgeLauncherCycleJob]::InJob($launcherProcess.Handle)){throw 'Launcher image or outside-Job precondition differs'}
    # The slot owns its receipt independently of the versioned service image.
    $oldReceipt=Join-Path $launcherDirectory 'run.json';Assert-SessionFile $oldReceipt
    if(Test-Path -LiteralPath $oldReceipt){
        $previous=Get-Content -LiteralPath $oldReceipt -Raw|ConvertFrom-Json
        if($previous.phase -notin @('stopped','recovered') -or $RunNumber -le $previous.id){throw 'Previous run not stopped or requested number not newer'}
    }
    Write-NewJson (Join-Path $ReportDirectory 'start-intent.json') @{launcherPid=$LauncherPid;runNumber=$RunNumber;slot=$Slot;automaticReplay=$false}
    $report.phase='start-issued';$watch=[Diagnostics.Stopwatch]::StartNew()
    $start=Invoke-Json $launcher @('--slot',$Slot,'start',"$LauncherPid","$RunNumber")
    if($start.error -or $start.run.id -ne $RunNumber -or $start.run.phase -cne 'started'){throw 'Start not confirmed; preserve run'}
    $report.workerPid=$start.run.pid
    $repeat=Invoke-Json $launcher @('--slot',$Slot,'start',"$LauncherPid","$RunNumber")
    if($repeat.error -or $repeat.run.phase -cne 'started' -or $repeat.run.pid -ne $start.run.pid -or $repeat.run.id -ne $RunNumber){throw 'Duplicate start did not preserve original process'}
    $child=Get-Process -Id $start.run.pid
    if($child.Path -ine $worker -or [WinBridgeLauncherCycleJob]::InJob($child.Handle)){throw 'Worker image or outside-Job proof differs'}
    $report.createdAt=$child.StartTime.ToUniversalTime().ToString('o');$report.outsideJob=$true;$report.duplicatePidPreserved=$true
    $report.timings+=@{stage='start-and-duplicate';elapsedMs=$watch.ElapsedMilliseconds}
    $report.phase='waiting-for-connection';$watch.Restart()
    Write-Output "WinBridge TEST slot $Slot run ${RunNumber}: waiting for actual connection; executable $worker; controller ws://192.168.44.${Slot}:1144"
    do {
        if($child.HasExited){throw 'Original child exited before connection'}
        $info=Read-WorkerInfo
        if($info -and $info.controllerConnection.state -ceq 'connected'){break}
        if($watch.Elapsed.TotalSeconds -ge $ConnectionWaitSeconds){throw 'Connection unconfirmed; preserve same live run; do not start another'}
        Start-Sleep -Seconds 2
    }while($true)
    if($info.instanceId -cne "installed-update-test-$Slot" -or $info.controllerConnection.url -cne "ws://192.168.44.${Slot}:1144" -or $info.activeTaskCount -ne 0 -or $info.maintenanceError -or $info.journalRecoveryRequired -or -not $info.fencedRequests.context){throw 'Connected worker not ready in expected scope'}
    Write-NewJson (Join-Path $ReportDirectory 'connected-info.json') $info
    $report.timings+=@{stage='connection';elapsedMs=$watch.ElapsedMilliseconds}
    $project=@($info.projects|Where-Object {$_.id -ceq 'fixture' -and @($_.recipes|Where-Object {$_.id -ceq 'fixture-success'}).Count -eq 1})
    if($project.Count -ne 1){throw 'Registered fixture-success recipe not found'}
    $request=@{requestContractVersion=2;context=$info.fencedRequests.context;request=@{method='submit';request=@{protocolVersion=1;requestId=[guid]::NewGuid().ToString();projectId='fixture';idempotencyKey="launcher-$Slot-run-$RunNumber";timeoutMs=10000;command=@{kind='recipe';recipeId='fixture-success';arguments=@()}}}}
    $requestFile=Join-Path $ReportDirectory 'fixture-request.json';Write-NewJson $requestFile $request
    $report.phase='fixture-issued';$watch.Restart()
    $accepted=Invoke-Json $worker @('--config',$config,'invoke-v2',$requestFile)
    if($accepted.outcome -cne 'responded' -or -not $accepted.response.task.taskId){throw 'Fixture acceptance unconfirmed; inspect original request; no replay'}
    $task=$accepted.response.task;$report.fixtureTaskId=$task.taskId
    while($task.status -in @('accepted','queued','running','cancel_requested')){
        if($watch.Elapsed.TotalSeconds -gt 60){throw 'Fixture observation deadline; observe same task'}
        Start-Sleep -Milliseconds 200
        $task=(Invoke-Json $worker @('--config',$config,'get',$report.fixtureTaskId)).task
    }
    if($task.status -cne 'succeeded' -or $task.exitCode -ne 0){throw 'Fixture did not succeed'}
    $report.fixtureExitCode=$task.exitCode;$report.timings+=@{stage='fixture';elapsedMs=$watch.ElapsedMilliseconds}
    if($KeepRunningForUpdate){
        $report.phase='ready-for-standard';Write-Output "WinBridge TEST run $RunNumber ready for Standard; original launcher/worker retained; this is a partial check."
    }else{
        $report.phase='stop-issued';$watch.Restart()
        $stop=Invoke-Json $launcher @('--slot',$Slot,'stop',"$LauncherPid","$RunNumber")
        if($stop.error -or $stop.run.id -ne $RunNumber -or $stop.run.pid -ne $report.workerPid -or $stop.run.phase -cne 'stopped' -or -not $child.WaitForExit(5000)){throw 'Stop not confirmed; preserve slot'}
        $report.stop=$stop;$report.timings+=@{stage='stop';elapsedMs=$watch.ElapsedMilliseconds}
        $report.phase='stopped';$report.passed=$true
    }
}catch{$report.error=$_.Exception.Message;Write-Output $report.error}
finally{
    if($child){$child.Dispose()};if($launcherProcess){$launcherProcess.Dispose()}
    Write-NewJson (Join-Path $ReportDirectory 'report.json') $report
}
Write-Output ($report|ConvertTo-Json -Depth 12 -Compress)
if($report.error -or (-not $report.passed -and $report.phase -cne 'ready-for-standard')){exit 1}
