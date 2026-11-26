<# One-off recovery9038. Run outside Jobs after package/native gates pass. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$HelperExecutable,
 [Parameter(Mandatory)][string]$HelperSha256,
 [Parameter(Mandatory)][string]$StateHelper,
 [Parameter(Mandatory)][string]$StateHelperSha256,
 [switch]$InspectOnly
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:\_proj-26\winbridge';$runtime=Join-Path $root 'runtime'
$id='9038f0f0-4134-4e7d-8592-ae0c4e7dccbd';$previous='2295a578-7f86-4ca5-9645-8d78bf23dcb0'
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$updater=Join-Path $runtime 'winbridge-update.exe';$updateConfig=Join-Path $runtime 'winbridge-update.local.json';$archive=$null
function Write-NewJson($Path,$Value){
 $f=[IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$b=[Text.UTF8Encoding]::new($false).GetBytes(($Value|ConvertTo-Json -Depth 30));$f.Write($b,0,$b.Length);$f.Flush($true)}finally{$f.Dispose()}
}
function Read-ColdStartReceipt($Archive){
 # The helper writes these create-only receipts before reporting success. The
 # caller still pins/checks this actual child and verifies history before resume.
 $intent=Get-Content -LiteralPath (Join-Path $Archive 'cold-start-intent.json') -Raw|ConvertFrom-Json
 $process=Get-Content -LiteralPath (Join-Path $Archive 'cold-created-process.json') -Raw|ConvertFrom-Json
 if($intent.updateId -cne $id -or $intent.sourceCommit -cne 'b48f16e11cd2f1f05131c39d6927477790525bca' -or
    $intent.automaticReplay -ne $false -or -not $process.processId -or $process.birth -notmatch '^[0-9]+$' -or
    $process.hostId -notmatch '^[0-9a-f]{64}$') {throw 'Cold-start durable receipt differs; no replay'}
 [pscustomobject]@{kind='cold_start_accepted';process=$process;updateId=$intent.updateId;sourceCommit=$intent.sourceCommit;connectedConfirmed=$false}
}
function Json($Image,$Argv){
 $start=[Diagnostics.ProcessStartInfo]::new($Image);$start.UseShellExecute=$false;$start.CreateNoWindow=$true
 $start.RedirectStandardOutput=$true;$start.RedirectStandardError=$true
 $start.StandardOutputEncoding=[Text.UTF8Encoding]::new($false);$start.StandardErrorEncoding=[Text.UTF8Encoding]::new($false)
 foreach($arg in $Argv){$start.ArgumentList.Add([string]$arg)}
 $native=[Diagnostics.Process]::Start($start)
 $output=$native.StandardOutput.ReadToEndAsync();$errors=$native.StandardError.ReadToEndAsync();$notice=[Diagnostics.Stopwatch]::StartNew()
 while(-not $native.WaitForExit(1000)){
  if($notice.Elapsed.TotalSeconds -ge 30){Write-Host ('Ожидаю тот же native process '+$native.Id+'; '+[IO.Path]::GetFileName($Image));$notice.Restart()}
 }
 $nativePid=$native.Id;$nativeCode=$native.ExitCode
 if($nativeCode -eq 0 -and $Image -ceq $HelperExecutable -and $Argv.Count -eq 2 -and $Argv[0] -ceq '--start' -and $Argv[1] -ceq $script:archive){
  # A long-lived descendant can retain the helper's pipe writer. Native exit0
  # plus its durable receipt is the acceptance boundary; EOF is not that boundary.
  try{return Read-ColdStartReceipt $script:archive}finally{$native.Dispose()}
 }
 $drained=[Threading.Tasks.Task]::WhenAll([Threading.Tasks.Task[]]@($output,$errors))
 if(-not $drained.Wait(2000)){
  $native.Dispose()
  throw ('Native process '+$nativePid+' exited '+$nativeCode+' but output remains open; preserve archive/child, no replay')
 }
 $text=$output.GetAwaiter().GetResult();$detail=$errors.GetAwaiter().GetResult();$native.Dispose()
 if($nativeCode -ne 0){
  if($script:archive -and [IO.Directory]::Exists($script:archive)){
   try{Write-NewJson (Join-Path $script:archive ('native-failure-'+[guid]::NewGuid().ToString('N')+'.json')) @{image=$Image;arguments=$Argv;nativeCommandProcessId=$nativePid;exitCode=$nativeCode;stderr=$detail}}catch{}
  }
  throw ('Native command failed; no replay: '+$Image+'; '+$detail)
 }
 $text|ConvertFrom-Json -Depth 70
}
function Read-Exact($Stream,[int]$Count){
 $data=[byte[]]::new($Count);$offset=0
 while($offset -lt $Count){$read=$Stream.ReadAsync($data,$offset,$Count-$offset);if(-not $read.Wait(10000) -or $read.Result -le 0){throw 'Local IPC reply unconfirmed; observe same command'};$offset+=$read.Result}
 return ,$data
}
function Queue-Rpc($Request){
 $sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
 $pipe=[IO.Pipes.NamedPipeClientStream]::new('.',('WinBridge-'+$sid+'-local-development'),[IO.Pipes.PipeDirection]::InOut,[IO.Pipes.PipeOptions]::Asynchronous)
 try{
  $pipe.Connect(10000);$body=[Text.Encoding]::UTF8.GetBytes(($Request|ConvertTo-Json -Depth 20 -Compress))
  $pipe.Write([BitConverter]::GetBytes([uint32]$body.Length),0,4);$pipe.Write($body,0,$body.Length);$pipe.Flush()
  $length=[BitConverter]::ToUInt32((Read-Exact $pipe 4),0)
  if($length -lt 1 -or $length -gt 1048576){throw 'Local IPC frame rejected'}
  ([Text.Encoding]::UTF8.GetString((Read-Exact $pipe $length)))|ConvertFrom-Json -Depth 30
 }finally{$pipe.Dispose()}
}
function Set-Queue($Context,$CommandId,$Revision,$Mode,$Archive){
 $request=@{queueControlVersion=1;context=$Context;command=@{kind='set';commandId=$CommandId;expectedRevision=$Revision;mode=$Mode}}
 Write-NewJson (Join-Path $Archive ($CommandId+'.intent.json')) $request
 try{$reply=Queue-Rpc $request}catch{
  # Resolve an unknown ACK by readonly observation, never a repeated Set.
  $reply=Queue-Rpc @{queueControlVersion=1;context=$Context;command=@{kind='observe';commandId=$CommandId}}
 }
 if($reply.result.kind -ceq 'unconfirmed'){$reply=Queue-Rpc @{queueControlVersion=1;context=$Context;command=@{kind='observe';commandId=$CommandId}}}
 $receipt=$reply.result.receipt
 if($reply.queueControlVersion -ne 1 -or $reply.result.kind -notin @('applied','observed') -or
    $reply.context.instanceId -cne $Context.instanceId -or $reply.context.journalIncarnation -cne $Context.journalIncarnation -or
    $receipt.commandId -cne $CommandId -or $receipt.fromRevision -cne $Revision -or $receipt.mode -cne $Mode -or
    $receipt.context.instanceId -cne $Context.instanceId -or $receipt.context.journalIncarnation -cne $Context.journalIncarnation){throw 'Queue outcome unconfirmed; no process stop/repeated Set'}
 Write-NewJson (Join-Path $Archive ($CommandId+'.receipt.json')) $reply
 return $receipt
}
Add-Type @'
using System;using System.IO;using System.Text;using System.Runtime.InteropServices;
public sealed class Recovery9038Pin:IDisposable {
 [DllImport("kernel32.dll",SetLastError=true)] static extern IntPtr OpenProcess(uint access,bool inherit,uint pid);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool GetProcessTimes(IntPtr h,out long created,out long exited,out long kernel,out long user);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)] static extern bool QueryFullProcessImageName(IntPtr h,uint flags,StringBuilder text,ref uint size);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool TerminateProcess(IntPtr h,uint code);
 [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h,uint ms);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
 IntPtr handle;
 static string Normal(string p){return Path.GetFullPath(p.Replace(@"\\?\", ""));}
 public static bool Outside(){bool inside;if(!IsProcessInJob(GetCurrentProcess(),IntPtr.Zero,out inside))throw new IOException("Own Job unknown");return !inside;}
 public Recovery9038Pin(uint pid,string birth,string image){
  handle=OpenProcess(0x101001,false,pid);if(handle==IntPtr.Zero)throw new IOException("Original process handle unavailable");
  try{long created,exited,kernel,user;if(!GetProcessTimes(handle,out created,out exited,out kernel,out user)||created.ToString()!=birth||WaitForSingleObject(handle,0)!=258)throw new IOException("Original process identity changed");
   var text=new StringBuilder(32768);uint size=32768;if(!QueryFullProcessImageName(handle,0,text,ref size)||!String.Equals(Normal(text.ToString()),Normal(image),StringComparison.OrdinalIgnoreCase))throw new IOException("Original image path differs");
  }catch{Dispose();throw;}
 }
 public void Stop(){if(WaitForSingleObject(handle,0)==0)return;if(!TerminateProcess(handle,125)&&WaitForSingleObject(handle,0)!=0)throw new IOException("Original stop unconfirmed");if(WaitForSingleObject(handle,30000)!=0)throw new IOException("Original exit unconfirmed");}
 public bool Exited(){uint v=WaitForSingleObject(handle,0);if(v==0)return true;if(v==258)return false;throw new IOException("Original wait failed");}
 public void Dispose(){if(handle!=IntPtr.Zero){CloseHandle(handle);handle=IntPtr.Zero;}}
}
'@
$pins=@();$gate=$null;$workerPin=$null;$keeperPin=$null;$newPin=$null
try{
 foreach($entry in @(@($HelperExecutable,$HelperSha256),@($StateHelper,$StateHelperSha256))){
  if((Get-FileHash -LiteralPath $entry[0] -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry[1]){throw 'Reviewed recovery file changed'}
  $pins+=,[IO.File]::Open($entry[0],[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
 }
 $view=Json $HelperExecutable @('--inspect')
 if($view.phase -cne 'requested' -or $view.revision -ne 0 -or $view.currentEpoch -ne 10 -or $view.parentEpoch -ne 10 -or $view.supervisorPhase -cne 'intent'){throw 'Recovery target changed; nothing stopped'}
 if($InspectOnly){$view|ConvertTo-Json -Compress;return}
 if(-not [Recovery9038Pin]::Outside()){throw 'Open the prepared recovery launcher from Explorer; no Job breakaway attempted'}
 $host.UI.RawUI.WindowTitle='WINBRIDGE RECOVERY .204 — рабочая установка'
 $deadline=[DateTime]::UtcNow.AddMinutes(15)
 do{
  $desktop=@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {
   if(-not $_.ExecutablePath){throw 'Desktop identity unavailable; no stop'}
   $_.ExecutablePath.Replace('\\?\','') -ieq (Join-Path $runtime 'winbridge-desktop.exe')
  })
  if(-not $desktop.Count){break}
  Write-Host 'Ожидаю «Завершить интерфейс…» в трее WinBridge. Worker не остановлен.'
  if([DateTime]::UtcNow -ge $deadline){throw 'Desktop still running; production unchanged'}
  Start-Sleep -Seconds 5
 }while($true)
 $gate=[IO.File]::Open((Join-Path $runtime 'update-state/desktop-launch.lock'),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite)
 $gate.Lock(0,1)
 # Confirm compatibility with the native whole-file launch exclusion.
 if((Json $HelperExecutable @('--inspect')).desktopAbsent -ne $false){throw 'Desktop launch exclusion not confirmed; no stop'}
 $before=(Json $worker @('--config',$config,'info')).info
 $scope=$before.fencedRequests.context;$queue=$before.contractCatalog.queueControl
 if($before.controllerConnection.state -cne 'connected' -or $before.controllerConnection.url -cne 'ws://192.168.44.204:1143' -or $before.activeTaskCount -ne 0 -or $before.maintenanceError -or $before.journalRecoveryRequired -or $queue.mode -cne 'running' -or $queue.readOnly){throw 'Production is busy/unhealthy or user queue already paused; nothing stopped'}
 $management=Json $worker @('--config',$config,'update-info')
 $target=Json $updater @('--config',$updateConfig,'journal','supervisor-status',$id)
 $keeper=Json $updater @('--config',$updateConfig,'journal','supervisor-status',$previous)
 $original=$target.record.spec.worker
 if($management.worker.generation -cne $before.generation -or $original.generation -cne $before.generation -or
    $management.worker.process.processId -ne $original.process.processId -or $management.worker.process.birth -cne $original.process.birth -or
    $keeper.record.phase -cne 'keeper' -or $keeper.record.spec.updateId -cne $previous){throw 'Original process bindings changed'}
 $workerPin=[Recovery9038Pin]::new($original.process.processId,$original.process.birth,$worker)
 $keeperPin=[Recovery9038Pin]::new($keeper.record.process.processId,$keeper.record.process.birth,$keeper.record.spec.imagePath)
 $archive=Join-Path $root ('.winbridge/updater/archives/recover-bootstrap-9038-'+[DateTime]::UtcNow.ToString('yyyyMMddTHHmmssffffZ')+'-'+[guid]::NewGuid().ToString('N').Substring(0,8))
 [void][IO.Directory]::CreateDirectory((Split-Path $archive -Parent))
 $null=Json 'C:\Python311\python.exe' @('-I','-S','-X','utf8',$StateHelper,'archive',$archive)
 Write-NewJson (Join-Path $archive 'original-processes.json') @{worker=$management.worker;keeper=$keeper.record.process;generation=$before.generation;queue=$queue}
 $suffix=[guid]::NewGuid().ToString('N');$pause=Set-Queue $scope ('recovery-pause-'+$suffix) $queue.revision 'paused' $archive
 $null=Json 'C:\Python311\python.exe' @('-I','-S','-X','utf8',$StateHelper,'idle',$archive)
 if(((Json $worker @('--config',$config,'info')).info).activeTaskCount -ne 0){throw 'A process still owns work; no stop sent'}
 if((Json $HelperExecutable @('--inspect')).executionDomainEmpty -ne $true){throw 'Original execution domain is occupied/unknown; no stop sent'}
 Write-NewJson (Join-Path $archive 'stop-intent.json') @{updateId=$id;originalWorker=$original.process;originalKeeper=$keeper.record.process;automaticReplay=$false}
 $workerPin.Stop();$keeperPin.Stop()
 Write-NewJson (Join-Path $archive 'original-processes-exited.json') @{sameHandlesExited=$true;updateId=$id}
 $gate.Unlock(0,1);$gate.Dispose();$gate=$null
 $retired=Json $HelperExecutable @('--retire',$archive)
 if($retired.kind -cne 'offline_bootstrap_retired' -or $retired.update.updateId -cne $id -or $retired.update.phase -cne 'failed_before_cutover' -or $retired.supervisor.phase -cne 'stopped'){throw 'Recovery terminal result not confirmed; no cold start'}
 Write-NewJson (Join-Path $archive 'retired.json') $retired
 $started=Json $HelperExecutable @('--start',$archive)
 if($started.kind -cne 'cold_start_accepted' -or $started.updateId -cne $id){throw 'Cold start unconfirmed; inspect original child'}
 $newborn=$started.process
 $newPin=[Recovery9038Pin]::new($newborn.processId,$newborn.birth,$worker)
 $deadline=[DateTime]::UtcNow.AddMinutes(15);$after=$null
 do{
  if($newPin.Exited()){throw 'Original cold child exited; preserve logs, no restart'}
  try{$after=(Json $worker @('--config',$config,'info')).info}catch{$after=$null}
  if($after -and $after.controllerConnection.state -ceq 'connected' -and $after.controllerConnection.url -ceq 'ws://192.168.44.204:1143'){break}
  if([DateTime]::UtcNow -ge $deadline){throw 'Same cold child not connected yet; no automatic restart'}
  Write-Host ('Ожидаю тот же worker PID '+$newborn.processId+'; ws://192.168.44.204:1143');Start-Sleep -Seconds 2
 }while($true)
 $current=Json $worker @('--config',$config,'update-info')
 if($current.worker.process.processId -ne $newborn.processId -or $current.worker.process.birth -cne $newborn.birth -or $current.worker.configSha256 -cne $management.worker.configSha256 -or
    $current.worker.generation -cne $after.generation -or $after.generation -ceq $before.generation -or $after.nodeId -cne $before.nodeId -or
    $after.fencedRequests.context.instanceId -cne $scope.instanceId -or $after.fencedRequests.context.journalIncarnation -cne $scope.journalIncarnation -or
    $after.build.buildId -cne $before.build.buildId -or $after.maintenanceAvailable -ne $true -or $after.maintenanceError -or $after.journalRecoveryRequired){throw 'Cold child identity/readiness changed; queue remains paused'}
 $null=Json 'C:\Python311\python.exe' @('-I','-S','-X','utf8',$StateHelper,'verify',$archive)
 $resume=Set-Queue $scope ('recovery-resume-'+$suffix) $pause.toRevision 'running' $archive
 Write-NewJson (Join-Path $archive 'recovery-completed.json') @{updateId=$id;worker=$current.worker;generation=$after.generation;connected=$true;queueReceipt=$resume;runtimeFilesChanged=$false;workerDataRestored=$false}
 Write-Host ('Recovery complete. Worker PID '+$newborn.processId+' connected. Archive: '+$archive)
 $newPin.Dispose()
 Write-Host 'Worker работает в фоне; его логи лежат в архиве. Окно восстановления можно закрыть.'
}finally{
 if($gate){try{$gate.Unlock(0,1)}catch{};$gate.Dispose()}
 if($workerPin){$workerPin.Dispose()};if($keeperPin){$keeperPin.Dispose()};if($newPin){$newPin.Dispose()}
 foreach($pin in $pins){$pin.Dispose()}
}
