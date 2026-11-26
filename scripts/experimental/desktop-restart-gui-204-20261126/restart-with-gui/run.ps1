$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$runtime=Join-Path $root 'runtime';$stage=$PSScriptRoot
. (Join-Path $stage 'session-runtime.ps1')
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class WBGuiRestart {
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool TerminateProcess(IntPtr process,uint code);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern uint WaitForSingleObject(IntPtr h,uint timeout);
}
'@
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Native restart proof refused; no automatic replay'};($raw -join "`n")|ConvertFrom-Json}
function Outside($h){$inside=$true;if(-not [WBGuiRestart]::IsProcessInJob($h,[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'Expected process outside Job'}}
function Events($desktopPid){
 $p=Join-Path $runtime 'logs/desktop.jsonl';if(-not (Test-Path -LiteralPath $p)){return @()}
 $f=[IO.File]::Open($p,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete));$r=[IO.StreamReader]::new($f,[Text.Encoding]::UTF8)
 try{foreach($line in ($r.ReadToEnd() -split "`n")){try{$v=$line|ConvertFrom-Json;if($v.pid -eq $desktopPid){$v}}catch{}}}finally{$r.Dispose();$f.Dispose()}
}
Outside ([WBGuiRestart]::GetCurrentProcess())
if(Test-Path -LiteralPath (Join-Path $stage 'desktop-start-intent.json')){throw 'Original GUI restart already attempted; observe only'}
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json';$desktopImage=Join-Path $runtime 'winbridge-desktop.exe'
$i=(Json $worker @('--config',$config,'info')).info;$mg=Json $worker @('--config',$config,'update-info')
if($i.build.sourceCommit -cne 'fc96275954c09d82d284c2aaddfc4b201a5ad349' -or $i.generation -cne 'd1d69382-4b32-416f-99fe-a71e6c15cda2' -or $i.activeTaskCount -ne 0 -or $mg.worker.process.processId -ne 17624 -or $mg.worker.process.birth -cne '134401901797844719' -or $i.maintenanceError -or $i.journalRecoveryRequired -or $i.updateCoordination.lease -or $i.contractCatalog.queueControl.mode -cne 'running'){throw 'Original fixed worker changed/busy'}
if(@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {$_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','') -ieq $desktopImage}).Count){throw 'Existing production GUI; do not forward to it'}
$old=Get-Process -Id 17624;$desktop=$null
try{
 $wh=$old.Handle;Outside $wh
 if($old.HasExited -or $old.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne '134401901797844719' -or $old.MainModule.FileName -ine $worker){throw 'Retained original worker differs'}
 Write-NewJson (Join-Path $stage 'desktop-start-intent.json') @{sourceCommit=$i.build.sourceCommit;background=$true;automaticReplay=$false}
 $start=[Diagnostics.ProcessStartInfo]::new($desktopImage);$start.UseShellExecute=$false;$start.ArgumentList.Add('--background');$start.WorkingDirectory=$runtime
 $desktop=[Diagnostics.Process]::Start($start);$birth=$desktop.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();Outside $desktop.Handle
 Write-NewJson (Join-Path $stage 'desktop-created.json') @{processId=$desktop.Id;birth=$birth;background=$true}
 $deadline=[DateTime]::UtcNow.AddSeconds(120)
 do{
  if($desktop.HasExited){throw 'Same desktop exited; no relaunch'}
  $events=@(Events $desktop.Id);$background=@($events|Where-Object {$_.event -ceq 'native.background.tray' -and $_.details.mainVisible -eq $false});$ready=@($events|Where-Object {$_.event -ceq 'desktop.prepare.ready'})
  if($background.Count -and $ready.Count){break}
  if([DateTime]::UtcNow -ge $deadline){throw 'Same GUI not ready; no worker termination'}
  Start-Sleep -Milliseconds 500
 }while($true)
 Write-NewJson (Join-Path $stage 'desktop-ready-before-restart.json') @{processId=$desktop.Id;birth=$birth;preparationReady=$true;hiddenInTray=$true;background=$true}
 & 'C:/Python311/python.exe' -I -S -X utf8 (Join-Path $stage 'data.py') backup
 if($LASTEXITCODE -ne 0){throw 'Pre-stop data check refused; worker not terminated'}
 $i=(Json $worker @('--config',$config,'info')).info
 if($i.generation -cne 'd1d69382-4b32-416f-99fe-a71e6c15cda2' -or $i.activeTaskCount -ne 0 -or $i.maintenanceError -or $i.updateCoordination.lease -or $old.HasExited){throw 'Worker no longer idle/current'}
 Write-NewJson (Join-Path $stage 'stop-intent.json') @{workerProcessId=17624;birth='134401901797844719';automaticReplay=$false;desktopPreserved=$true}
 if(-not [WBGuiRestart]::TerminateProcess($wh,0) -or [WBGuiRestart]::WaitForSingleObject($wh,30000) -ne 0){throw 'Same worker exit unconfirmed; no spawn'}
 Write-NewJson (Join-Path $stage 'worker-stopped.json') @{sameHandleExited=$true}
 $start=[Diagnostics.ProcessStartInfo]::new($worker);$start.UseShellExecute=$false;$start.CreateNoWindow=$true;foreach($arg in @('--config',$config,'serve')){$start.ArgumentList.Add($arg)}
 Write-NewJson (Join-Path $stage 'cold-start-intent.json') @{automaticReplay=$false;runtimeFilesChanged=$false}
 $child=[Diagnostics.Process]::Start($start);$born=$child.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()
 Write-NewJson (Join-Path $stage 'worker-created.json') @{processId=$child.Id;birth=$born}
 try{
  Outside $child.Handle;$deadline=[DateTime]::UtcNow.AddMinutes(15)
  do{
   if($child.HasExited -or $desktop.HasExited){throw 'Original cold child/GUI exited; no replay'}
   try{$i=(Json $worker @('--config',$config,'info')).info}catch{$i=$null}
   if($i -and $i.controllerConnection.state -ceq 'connected' -and $i.controllerConnection.url -ceq 'ws://192.168.44.204:1143'){break}
   if([DateTime]::UtcNow -ge $deadline){throw 'Same cold child connection unconfirmed; observe only'}
   Start-Sleep -Seconds 2
  }while($true)
  $mg=Json $worker @('--config',$config,'update-info')
  if($i.build.sourceCommit -cne 'fc96275954c09d82d284c2aaddfc4b201a5ad349' -or $i.generation -ceq 'd1d69382-4b32-416f-99fe-a71e6c15cda2' -or $mg.worker.process.processId -ne $child.Id -or $mg.worker.process.birth -cne $born -or $i.maintenanceError -or $i.journalRecoveryRequired -or $i.contractCatalog.queueControl.mode -cne 'running' -or $desktop.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $birth){throw 'Cold worker/retained GUI readiness differs'}
  $forms=Json 'C:/Python311/python.exe' @('-I','-S','-X','utf8',(Join-Path $stage 'data.py'),'verify')
  $before=Get-Content -LiteralPath (Join-Path $stage 'before.json') -Raw|ConvertFrom-Json
  $history=Json 'C:/Python311/python.exe' @('-I','-S','-X','utf8',(Join-Path $stage 'check-history.py'),$before.archive)
  $v=@{passed=$true;worker=$mg.worker;generation=$i.generation;desktop=@{processId=$desktop.Id;birth=$birth;readyBeforeRestart=$true;background=$true;sameProcessRetained=$true};forms=$forms;history=$history;sourceCommit=$i.build.sourceCommit;actualConnected=$true;runtimeFilesChanged=$false;databaseRestored=$false;saveExitNotYetTested=$true}
  Write-NewJson (Join-Path $stage 'completed.json') $v;Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/restart-with-gui-completed.json' $v;$v|ConvertTo-Json -Depth 12
 }finally{$child.Dispose()}
}finally{$old.Dispose();if($desktop){$desktop.Dispose()}}
