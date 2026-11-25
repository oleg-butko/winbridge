<# Read-only diagnostics when the updated worker cannot be reached over the network.
   Use independent CLI images, not images currently being replaced in the target runtime. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$RuntimeDirectory,
 [Parameter(Mandatory)][guid]$UpdateId,
 [Parameter(Mandatory)][string]$ObserverWorkerExecutable,
 [Parameter(Mandatory)][string]$ObserverUpdaterExecutable,
 [Parameter(Mandatory)][string]$ReportDirectory,
 [ValidateRange(5,120)][int]$QueryTimeoutSeconds=20
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$runtime=[IO.Path]::GetFullPath($RuntimeDirectory).TrimEnd('\')
$report=[IO.Path]::GetFullPath($ReportDirectory).TrimEnd('\')
Assert-SessionDirectory $runtime
Assert-SessionDirectory $report
if(Test-Path -LiteralPath $report){throw 'Existing diagnostic preserved; choose a new report directory'}
if(-not $report.StartsWith((Join-Path (Split-Path $runtime -Parent) '.winbridge/updater/staging')+'\',[StringComparison]::OrdinalIgnoreCase)){
 throw 'Diagnostics must use a new installation staging directory'
}
foreach($image in @($ObserverWorkerExecutable,$ObserverUpdaterExecutable)){
 Assert-SessionFile $image
 if([IO.Path]::GetFullPath($image).StartsWith($runtime+'\',[StringComparison]::OrdinalIgnoreCase)){
  throw 'Use independent observer images; do not pin an EXE being replaced'
 }
}
[void][IO.Directory]::CreateDirectory($report)
$worker=Join-Path $report 'observer-worker.exe';$updater=Join-Path $report 'observer-updater.exe'
[IO.File]::Copy($ObserverWorkerExecutable,$worker,$false)
[IO.File]::Copy($ObserverUpdaterExecutable,$updater,$false)
function Query([string]$Image,[string[]]$Arguments){
 $start=[Diagnostics.ProcessStartInfo]::new($Image)
 $start.UseShellExecute=$false;$start.CreateNoWindow=$true
 $start.RedirectStandardOutput=$true;$start.RedirectStandardError=$true
 $start.StandardOutputEncoding=[Text.UTF8Encoding]::new($false)
 $start.StandardErrorEncoding=[Text.UTF8Encoding]::new($false)
 foreach($argument in $Arguments){$start.ArgumentList.Add($argument)}
 $process=[Diagnostics.Process]::new();$process.StartInfo=$start
 $timer=[Diagnostics.Stopwatch]::StartNew()
 try{
  if(-not $process.Start()){throw 'Diagnostic CLI did not start'}
  $stdout=$process.StandardOutput.ReadToEndAsync();$stderr=$process.StandardError.ReadToEndAsync()
  if(-not $process.WaitForExit($QueryTimeoutSeconds*1000)){
   # Only this exact readonly CLI child is ours. Never terminate a worker/keeper.
   $process.Kill();$process.WaitForExit()
   return @{available=$false;timedOut=$true;elapsedMs=$timer.ElapsedMilliseconds;error='Readonly CLI query timed out'}
  }
  $text=$stdout.GetAwaiter().GetResult();$errorText=$stderr.GetAwaiter().GetResult()
  if($process.ExitCode -ne 0){return @{available=$false;exitCode=$process.ExitCode;elapsedMs=$timer.ElapsedMilliseconds;error=$errorText.Substring(0,[Math]::Min(2000,$errorText.Length))}}
  return @{available=$true;elapsedMs=$timer.ElapsedMilliseconds;data=($text|ConvertFrom-Json -AsHashtable)}
 }catch{return @{available=$false;elapsedMs=$timer.ElapsedMilliseconds;error=$_.Exception.Message}}
 finally{$process.Dispose()}
}
$result=@{schemaVersion=1;kind='installed_update_diagnostic';readOnly=$true;updateId=$UpdateId.ToString()
 observedAt=[DateTimeOffset]::UtcNow.ToString('o');runtimeDirectory=$runtime;queries=@{};processes=@();timings=@()}
$journal=Query $updater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status',$UpdateId.ToString())
if($journal.available){
 $data=$journal.data
 $journal.data=@{readOnly=$data.readOnly;info=$data.info;phase=$data.update.phase;reason=$data.update.reason;revision=$data.update.revision}
}
$result.queries.journal=$journal
$supervisor=Query $updater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','supervisor-status',$UpdateId.ToString())
if($supervisor.available){
 $data=$supervisor.data
 $supervisor.data=@{phase=$data.record.phase;process=$data.record.process;originalWorker=$data.record.spec.worker.process;updatePhase=$data.update.phase}
}
$result.queries.supervisor=$supervisor
$info=Query $worker @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'info')
if($info.available){
 $data=$info.data.info
 $info.data=@{generation=$data.generation;build=$data.build;controllerConnection=$data.controllerConnection
  maintenanceError=$data.maintenanceError;journalRecoveryRequired=$data.journalRecoveryRequired;activeTaskCount=$data.activeTaskCount}
}
$result.queries.worker=$info
try{
 $root=(Split-Path $runtime -Parent)+'\'
 $result.processes=@(Get-CimInstance Win32_Process|Where-Object {
  ($_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','').StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) -or $_.Name -like 'winbridge*'
 }|Select-Object ProcessId,ParentProcessId,Name,ExecutablePath,CreationDate)
}catch{$result.processQueryError=$_.Exception.Message}
# Curated timing fields only: never copy command lines, config, tokens or databases.
$log=Join-Path $runtime ('update/'+$UpdateId.ToString()+'/supervisor/stderr.log')
try{
 Assert-SessionFile $log
 $file=[IO.File]::Open($log,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
 try{
  [void]$file.Seek([Math]::Max(0,$file.Length-1MB),[IO.SeekOrigin]::Begin)
  $reader=[IO.StreamReader]::new($file,[Text.Encoding]::UTF8,$true,4096,$true)
  try{
   while($null -ne ($line=$reader.ReadLine())){
    if($line -notmatch '^WinBridge .*?(\{.*\})$'){continue}
    try{$event=$Matches[1]|ConvertFrom-Json -AsHashtable}catch{continue}
    $safe=@{}
    foreach($key in @('event','stage','phase','operation','checkpoint','elapsedMs','stepMs','remainingMs','outcome','processId','processHashCallsDelta','processHashBytesDelta','processHashNsDelta','processArtifactHashMsDelta')){
     if($event.ContainsKey($key)){$safe[$key]=$event[$key]}
    }
    if($safe.Count){$result.timings+=@($safe)}
   }
  }finally{$reader.Dispose()}
 }finally{$file.Dispose()}
 $result.timings=@($result.timings|Select-Object -Last 100)
}catch{$result.timingLogError=$_.Exception.Message}
$path=Join-Path $report 'report.json';Write-NewJson $path $result
Write-Output ($result|ConvertTo-Json -Depth 15)
Write-Output "Read-only diagnostic saved: $path"
