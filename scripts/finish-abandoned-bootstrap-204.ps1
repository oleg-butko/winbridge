<# Finish only the archived cold-started recovery9038. Never retire/restart/replay. #>
[CmdletBinding()]
param()
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:\_proj-26\winbridge';$runtime=Join-Path $root 'runtime'
$archive=Join-Path $root '.winbridge/updater/archives/recover-bootstrap-9038-20261126T1001582790Z-e9f32abb'
$id='9038f0f0-4134-4e7d-8592-ae0c4e7dccbd'
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$updater=Join-Path $runtime 'winbridge-update.exe';$updateConfig=Join-Path $runtime 'winbridge-update.local.json'
function Write-NewJson($Path,$Value){
 $f=[IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$b=[Text.UTF8Encoding]::new($false).GetBytes(($Value|ConvertTo-Json -Depth 30));$f.Write($b,0,$b.Length);$f.Flush($true)}finally{$f.Dispose()}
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
 $text=$output.GetAwaiter().GetResult();$detail=$errors.GetAwaiter().GetResult();$nativePid=$native.Id;$nativeCode=$native.ExitCode;$native.Dispose()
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

$baseline=Get-Content -LiteralPath (Join-Path $archive 'archive-ready.json') -Raw|ConvertFrom-Json
$retired=Get-Content -LiteralPath (Join-Path $archive 'retired.json') -Raw|ConvertFrom-Json
$newborn=Get-Content -LiteralPath (Join-Path $archive 'cold-created-process.json') -Raw|ConvertFrom-Json
if($baseline.updateId -cne $id -or -not $baseline.consistentBackup -or $retired.update.phase -cne 'failed_before_cutover' -or $retired.supervisor.phase -cne 'stopped' -or $retired.supervisor.ownerEpoch -ne 11 -or $newborn.processId -ne 21444){throw 'Exact archived recovery differs; no completion attempted'}
if(Test-Path -LiteralPath (Join-Path $archive 'recovery-completed.json')){throw 'Completion already recorded; inspect it, do not replay'}
$pauseFiles=@(Get-ChildItem -LiteralPath $archive -Filter 'recovery-pause-*.receipt.json')
if($pauseFiles.Count -ne 1){throw 'Original pause receipt unconfirmed'}
$pause=(Get-Content -LiteralPath $pauseFiles[0].FullName -Raw|ConvertFrom-Json).result.receipt
$before=(Json $worker @('--config',$config,'info')).info
$current=Json $worker @('--config',$config,'update-info')
$journal=Json $updater @('--config',$updateConfig,'journal','status',$id)
$view=Json $updater @('--config',$updateConfig,'journal','supervisor-status',$id)
if($current.worker.process.processId -ne $newborn.processId -or $current.worker.process.birth -cne $newborn.birth -or
   $current.worker.configSha256 -cne 'df72ab306cecff04e4634a219b8f5ef76be82d53bab6177e860b676f413017b4' -or
   $before.controllerConnection.state -cne 'connected' -or $before.controllerConnection.url -cne 'ws://192.168.44.204:1143' -or
   $before.fencedRequests.context.journalIncarnation -cne '48f843d5-a748-457f-bd7b-a4cb9da56a94' -or
   $before.build.sourceCommit -cne 'b48f16e11cd2f1f05131c39d6927477790525bca' -or $before.maintenanceError -or $before.journalRecoveryRequired -or
   $before.contractCatalog.queueControl.mode -cne 'paused' -or $before.contractCatalog.queueControl.revision -cne $pause.toRevision -or
   $journal.info.activeUpdateId -or $journal.info.ownerEpoch -ne 11 -or $journal.info.installationId -cne $baseline.installationId -or $journal.info.scopeSha256 -cne $baseline.scopeSha256 -or
   $journal.update.phase -cne 'failed_before_cutover' -or $journal.update.revision -ne 1 -or $view.record.phase -cne 'stopped'){
 throw 'Cold worker/journal/queue identity changed; no stop or resume'
}
$launcher=Join-Path $root '.winbridge/updater/test-launcher-204-service-v1/winbridge-test-launcher.exe'
$operation='3139568c-b1ec-4d8b-ad06-36f887aa9c81'
$service=Json $launcher @('--slot','204','package-status','27368',$operation)
$creator=Get-Content -LiteralPath (Join-Path $service.operation.outputDirectory 'process.json') -Raw|ConvertFrom-Json
if($service.operation.phase -cne 'running' -or $service.operation.processId -ne 11280 -or $creator.processId -ne 11280){throw 'Original coordinator is not the expected live operation'}
$children=@(Get-CimInstance Win32_Process|Where-Object {$_.ParentProcessId -eq 11280 -and $_.Name -cne 'conhost.exe'})
if($children.Count){throw 'Original coordinator still has native child; preserve it'}
$originalPin=[Recovery9038Pin]::new($creator.processId,$creator.birth,'K:\_portable\_utils\ps765\pwsh.exe')
$newPin=[Recovery9038Pin]::new($newborn.processId,$newborn.birth,$worker)
try{
 Write-NewJson (Join-Path $archive 'finish-existing-cold-start-intent.json') @{operationId=$operation;coordinator=$creator;worker=$newborn;noRetire=$true;noSpawn=$true;reason='Original helper exited and cold child connected; finish verification after coordinator output wait'}
 $originalPin.Stop()
 if($newPin.Exited()){throw 'Original cold worker exited; no restart'}
 $afterStop=Json $launcher @('--slot','204','package-status','27368',$operation)
 if($afterStop.operation.phase -cne 'exited' -or $afterStop.operation.processId -ne 11280){throw 'Original coordinator exit not confirmed'}
 Write-NewJson (Join-Path $archive 'original-coordinator-exited.json') @{sameHandleExited=$true;operation=$afterStop.operation;workerStillLive=$true}
 $stateHelper=Join-Path $root '.winbridge/updater/staging/recover-bootstrap-9038-204-20261126/recover-bootstrap-204-state.py'
 if((Get-FileHash -LiteralPath $stateHelper -Algorithm SHA256).Hash.ToLowerInvariant() -cne '6b468128ca99883b4eff09fada332b152c96800d5b5682a335e55f670f0a7db7'){throw 'History helper changed; queue remains paused'}
 $history=Json 'C:\Python311\python.exe' @('-I','-S','-X','utf8',$stateHelper,'verify',$archive)
 if(-not $history.passed -or $history.originalTasksVerified -ne $baseline.originalTaskCount -or $history.originalOutputRowsVerified -ne $baseline.originalOutputRows){throw 'Historical data not confirmed; queue remains paused'}
 $resume=Set-Queue $before.fencedRequests.context ('recovery-finish-resume-'+[guid]::NewGuid().ToString('N')) $pause.toRevision 'running' $archive
 $latest=(Json $worker @('--config',$config,'info')).info
 if($newPin.Exited() -or $latest.generation -cne $before.generation -or $latest.controllerConnection.state -cne 'connected' -or $latest.contractCatalog.queueControl.mode -cne 'running'){throw 'Final live worker/running queue not confirmed'}
 $result=@{updateId=$id;worker=$current.worker;generation=$latest.generation;connected=$true;queueReceipt=$resume;runtimeFilesChanged=$false;workerDataRestored=$false;history=$history;originalCoordinatorStoppedAfterColdStart=$true;noRestartOrRetireReplayed=$true}
 Write-NewJson (Join-Path $archive 'recovery-completed.json') $result
 Write-NewJson 'K:\VMs\shared\WinBridge\launcher-service-packages-204-20261126\recovery-completed.json' $result
 $result|ConvertTo-Json -Depth 15
}finally{$originalPin.Dispose();$newPin.Dispose()}
