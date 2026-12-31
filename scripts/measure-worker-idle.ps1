<# Run from the external test launcher, NOT as a long-running worker task.
   Read-only process CPU and optional I/O samples. No services, debugger or runtime writes. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][int]$WorkerProcessId,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$RuntimeDirectory='K:\_proj-26\winbridge\runtime',
    [ValidateRange(5,60)][int]$IntervalSeconds=15,
    [ValidateRange(2,5)][int]$Samples=3,
    [switch]$IncludeThreadNames,
    [switch]$IncludeIo
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing report preserved; observe same operation'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$image=Join-Path $RuntimeDirectory 'winbridge-worker.exe'
$config=Join-Path $RuntimeDirectory 'winbridge-worker.local.json'
if($IncludeThreadNames -and -not ('WinBridgeIdleThreadNames' -as [type])){
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class WinBridgeIdleThreadNames {
 [DllImport("kernel32.dll",SetLastError=true)]static extern IntPtr OpenThread(uint access,bool inherit,uint id);
 [DllImport("kernel32.dll")]static extern int GetThreadDescription(IntPtr thread,out IntPtr description);
 [DllImport("kernel32.dll")]static extern IntPtr LocalFree(IntPtr memory);
 [DllImport("kernel32.dll")]static extern bool CloseHandle(IntPtr handle);
 public static string Read(uint id){
  var h=OpenThread(0x0800,false,id);if(h==IntPtr.Zero)return null;
  var text=IntPtr.Zero;
  try{if(GetThreadDescription(h,out text)<0 || text==IntPtr.Zero)return null;return Marshal.PtrToStringUni(text);}
  catch(EntryPointNotFoundException){return null;}
  finally{if(text!=IntPtr.Zero)LocalFree(text);CloseHandle(h);}
 }
}
'@
}
if($IncludeIo -and -not ('WinBridgeIdleIo' -as [type])){
Add-Type @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class WinBridgeIdleIo {
    [StructLayout(LayoutKind.Sequential)]
    public struct Counters {
        public ulong ReadOperations, WriteOperations, OtherOperations;
        public ulong ReadBytes, WriteBytes, OtherBytes;
    }
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetProcessIoCounters(IntPtr process, out Counters counters);
    public static Counters Read(IntPtr process) {
        Counters counters;
        if (!GetProcessIoCounters(process, out counters))
            throw new Win32Exception(Marshal.GetLastWin32Error());
        return counters;
    }
}
'@
}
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
        try { @{id=$t.Id;birth=$t.StartTime.ToUniversalTime().ToString('o');cpuMs=$t.TotalProcessorTime.TotalMilliseconds;name=$(if($IncludeThreadNames){[WinBridgeIdleThreadNames]::Read($t.Id)}else{$null})} }catch{}
    })
    $sample=@{pid=$p.Id;birth=$p.StartTime.ToUniversalTime().ToString('o');path=$p.Path;
        cpuMs=$p.TotalProcessorTime.TotalMilliseconds;kernelMs=$p.PrivilegedProcessorTime.TotalMilliseconds;
        userMs=$p.UserProcessorTime.TotalMilliseconds;threads=$threads}
    if($IncludeIo){
        $sample.io=[WinBridgeIdleIo]::Read($p.Handle)
        $sample.ticks=[Diagnostics.Stopwatch]::GetTimestamp()
    }
    return $sample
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
        if($old.Count -eq 1){@{id=$t.id;birth=$t.birth;cpuMs=$t.cpuMs-$old[0].cpuMs;name=$t.name}}
    })
    $interval=@{startedAtMs=$start;wallMs=$wallMs;percentOfOneCore=100*$delta/$wallMs;
        first=$first;last=$last;before=$before;after=$after;hottestThreads=@($hot|Sort-Object cpuMs -Descending|Select-Object -First 5)}
    if($IncludeIo){
        $seconds=($last.ticks-$first.ticks)/[Diagnostics.Stopwatch]::Frequency
        if($seconds -le 0){throw 'Invalid I/O sample duration'}
        $rates=@{}
        foreach($name in 'ReadOperations','WriteOperations','OtherOperations','ReadBytes','WriteBytes','OtherBytes'){
            $change=[decimal]$last.io.$name - [decimal]$first.io.$name
            if($change -lt 0){throw "Invalid process I/O counter $name"}
            $rates[$name]=[math]::Round([double]$change/$seconds,2)
        }
        $interval.ioSeconds=$seconds
        $interval.ioPerSecond=$rates
    }
    $intervals+=$interval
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
