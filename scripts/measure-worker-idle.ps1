<# Run from the external test launcher, NOT as a long-running worker task.
   Read-only process CPU samples. No services, debugger or runtime writes. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][int]$WorkerProcessId,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$RuntimeDirectory='K:\_proj-26\winbridge\runtime',
    [ValidateRange(5,60)][int]$IntervalSeconds=15,
    [ValidateRange(2,5)][int]$Samples=3
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing report preserved; observe same operation'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$image=Join-Path $RuntimeDirectory 'winbridge-worker.exe'
$config=Join-Path $RuntimeDirectory 'winbridge-worker.local.json'
function Boundary {
    $raw=& $image --config $config info
    if($LASTEXITCODE -ne 0){throw 'Live worker info unavailable'}
    $info=(($raw -join "`n")|ConvertFrom-Json).info
    if($null -eq $info.activeTaskCount -or $info.activeTaskCount -ne 0 -or $info.maintenanceError -or $info.journalRecoveryRequired){throw 'Worker is not idle/healthy'}
    if(@(Get-CimInstance Win32_Process -Filter "Name='cargo.exe' OR Name='rustc.exe' OR Name='link.exe' OR Name='lld-link.exe'").Count){throw 'Compiler active; idle observation refused'}
    return @{generation=$info.generation;activeTaskCount=$info.activeTaskCount;buildId=$info.build.buildId;
        controllerConnection=$info.controllerConnection;journalIncarnation=$info.fencedRequests.context.journalIncarnation}
}
function Snapshot {
    $p=Get-Process -Id $WorkerProcessId
    if($p.Path -ine $image){throw 'Unexpected worker image path'}
    $threads=@(foreach($t in $p.Threads){
        try { @{id=$t.Id;birth=$t.StartTime.ToUniversalTime().ToString('o');cpuMs=$t.TotalProcessorTime.TotalMilliseconds} }catch{}
    })
    return @{pid=$p.Id;birth=$p.StartTime.ToUniversalTime().ToString('o');path=$p.Path;
        cpuMs=$p.TotalProcessorTime.TotalMilliseconds;kernelMs=$p.PrivilegedProcessorTime.TotalMilliseconds;
        userMs=$p.UserProcessorTime.TotalMilliseconds;threads=$threads}
}
# The submitting worker task must finish before the first boundary. The launcher
# owns this process independently. CPU below excludes these readonly Info calls.
Start-Sleep -Seconds 10
$before=Boundary
$intervals=@()
for($i=0;$i -lt $Samples-1;$i++){
    $first=Snapshot;$start=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    $clock=[Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $IntervalSeconds
    $last=Snapshot;$wallMs=$clock.Elapsed.TotalMilliseconds
    $after=Boundary
    if($first.pid -ne $last.pid -or $first.birth -cne $last.birth -or $first.path -cne $last.path -or
       $before.generation -cne $after.generation -or $before.buildId -cne $after.buildId -or
       $before.journalIncarnation -cne $after.journalIncarnation){throw 'Worker changed; no CPU attribution'}
    $delta=$last.cpuMs-$first.cpuMs
    if($delta -lt 0 -or $wallMs -lt $IntervalSeconds*1000){throw 'Invalid process CPU counters'}
    $hot=@(foreach($t in $last.threads){
        $old=@($first.threads|Where-Object {$_.id -eq $t.id -and $_.birth -ceq $t.birth})
        if($old.Count -eq 1){@{id=$t.id;birth=$t.birth;cpuMs=$t.cpuMs-$old[0].cpuMs}}
    })
    $intervals+=@{startedAtMs=$start;wallMs=$wallMs;percentOfOneCore=100*$delta/$wallMs;
        first=$first;last=$last;before=$before;after=$after;hottestThreads=@($hot|Sort-Object cpuMs -Descending|Select-Object -First 5)}
    $before=$after
}
$report=@{schemaVersion=1;kind='external_worker_idle_cpu';workerUnchanged=$true;
    sampledOutsideWorkerQueue=$true;runtimeChanged=$false;intervals=$intervals}
$target=Join-Path $ReportDirectory 'report.json'
[IO.File]::WriteAllText($target,($report|ConvertTo-Json -Depth 12))
[IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.ready.json'),(@{schemaVersion=1;files=@(
    @{path='report.json';bytes=([IO.FileInfo]::new($target)).Length;sha256=(Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()}
)}|ConvertTo-Json -Depth 5))
$report|ConvertTo-Json -Depth 12
