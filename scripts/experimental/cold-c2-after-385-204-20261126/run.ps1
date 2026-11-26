$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$runtime=Join-Path $root 'runtime';$stage=$PSScriptRoot;$shared='K:/VMs/shared/WinBridge/startup-budget-204-20261126'
. (Join-Path $stage 'session-runtime.ps1')
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class WBCold385 {
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool TerminateProcess(IntPtr process,uint code);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern uint WaitForSingleObject(IntPtr h,uint timeout);
 [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] public static extern IntPtr OpenJobObject(uint access,bool inherit,string name);
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool QueryInformationJobObject(IntPtr job,int kind,byte[] data,uint size,IntPtr length);
 [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
}
'@
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Native cold restart verification refused'};($raw -join "`n")|ConvertFrom-Json}
function Empty-Job($name){$h=[WBCold385]::OpenJobObject(4,$false,$name);if($h -eq [IntPtr]::Zero){if([Runtime.InteropServices.Marshal]::GetLastWin32Error() -eq 2){return $true};throw 'Job observation unavailable'};try{$b=[byte[]]::new(48);if(-not [WBCold385]::QueryInformationJobObject($h,1,$b,48,[IntPtr]::Zero)){throw 'Job query failed'};return ([BitConverter]::ToUInt32($b,40) -eq 0)}finally{[void][WBCold385]::CloseHandle($h)}}
$inside=$true;if(-not [WBCold385]::IsProcessInJob([WBCold385]::GetCurrentProcess(),[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'Cold restart needs outside-Job launcher'}
if(Test-Path -LiteralPath (Join-Path $stage 'stop-intent.json')){throw 'Cold restart already attempted; observe same handles/receipt'}
$p=Get-Content -LiteralPath (Join-Path $stage 'plan.json') -Raw|ConvertFrom-Json
$worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
$i=(Json $worker @('--config',$config,'info')).info;$management=Json $worker @('--config',$config,'update-info')
if($i.build.sourceCommit -cne $p.sourceCommit -or $i.activeTaskCount -ne 0 -or $i.maintenanceError -or $i.journalRecoveryRequired -or $i.contractCatalog.queueControl.mode -cne 'running' -or $management.worker.process.processId -ne $p.worker.processId -or $management.worker.process.birth -cne $p.worker.birth){throw 'Current worker changed/busy'}
$w=[Diagnostics.Process]::GetProcessById($p.worker.processId);$k=[Diagnostics.Process]::GetProcessById($p.keeper.processId);$desktopPins=@()
try{
 $wh=$w.Handle;$kh=$k.Handle
 if($w.HasExited -or $k.HasExited -or $w.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $p.worker.birth -or $k.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $p.keeper.birth){throw 'Pinned worker/keeper birth changed'}
 $job=[WBCold385]::OpenJobObject(4,$false,$p.jobName);if($job -eq [IntPtr]::Zero){throw 'Original Job missing'}
 try{
  $member=$false;if(-not [WBCold385]::IsProcessInJob($wh,$job,[ref]$member) -or -not $member){throw 'Worker not in original Job'}
  $member=$true;if(-not [WBCold385]::IsProcessInJob($kh,$job,[ref]$member) -or $member){throw 'Keeper not outside original Job'}
  foreach($d in @(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {$_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','') -ieq (Join-Path $runtime 'winbridge-desktop.exe')})){
   $dp=Get-Process -Id $d.ProcessId;$member=$true
   if(-not [WBCold385]::IsProcessInJob($dp.Handle,$job,[ref]$member) -or $member){$dp.Dispose();throw 'Desktop belongs to worker Job; no termination sent'}
   $desktopPins+=@{process=$dp;birth=$dp.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()}
  }
 }finally{[void][WBCold385]::CloseHandle($job)}
 & 'C:/Python311/python.exe' -I -S -X utf8 (Join-Path $stage 'data.py') backup
 if($LASTEXITCODE -ne 0){throw 'Consistent pre-stop backups refused'}
 Write-NewJson (Join-Path $stage 'stop-intent.json') @{worker=$p.worker;keeper=$p.keeper;jobName=$p.jobName;automaticReplay=$false;runtimeFilesChanged=$false}
 if(-not [WBCold385]::TerminateProcess($kh,125)){throw 'Exact keeper termination unconfirmed'}
 $deadline=[DateTime]::UtcNow.AddSeconds(30)
 do{
  if([WBCold385]::WaitForSingleObject($kh,0) -eq 0 -and [WBCold385]::WaitForSingleObject($wh,0) -eq 0 -and (Empty-Job $p.jobName)){break}
  if([DateTime]::UtcNow -ge $deadline){throw 'Same keeper/worker/Job exit unconfirmed; no cold spawn'}
  Start-Sleep -Milliseconds 50
 }while($true)
 Write-NewJson (Join-Path $stage 'stopped.json') @{sameKeeperExited=$true;sameWorkerExited=$true;originalJobEmpty=$true}
 $locks=@()
 try{foreach($name in @('state/worker.lock','update-state/owner.lock')){$h=[IO.File]::Open((Join-Path $runtime $name),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite);try{$h.Lock(0,1)}catch{$h.Dispose();throw};$locks+=@($h)}}finally{foreach($h in $locks){$h.Unlock(0,1);$h.Dispose()}}
 Write-NewJson (Join-Path $stage 'cold-start-intent.json') @{sourceCommit=$p.sourceCommit;automaticReplay=$false;ordinaryServe=$true;guardWillUseNativeReconciliation=$true}
 $start=[Diagnostics.ProcessStartInfo]::new($worker);$start.UseShellExecute=$false;$start.CreateNoWindow=$true
 foreach($arg in @('--config',$config,'serve')){$start.ArgumentList.Add($arg)}
 $child=[Diagnostics.Process]::Start($start);$born=$child.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()
 Write-NewJson (Join-Path $stage 'cold-created.json') @{processId=$child.Id;birth=$born}
 try{
  $deadline=[DateTime]::UtcNow.AddMinutes(15)
  do{if($child.HasExited){throw 'Same cold child exited; preserve diagnostics, no respawn'};try{$i=(Json $worker @('--config',$config,'info')).info}catch{$i=$null};if($i -and $i.controllerConnection.state -ceq 'connected' -and $i.controllerConnection.url -ceq 'ws://192.168.44.204:1143'){break};if([DateTime]::UtcNow -ge $deadline){throw 'Same child not connected; continue observation'};Start-Sleep -Seconds 2}while($true)
  $management=Json $worker @('--config',$config,'update-info');$member=$true
  if($i.build.sourceCommit -cne $p.sourceCommit -or $i.generation -ceq '53dee136-d55d-4a42-adb4-4edcdbbd4a59' -or $i.maintenanceError -or $i.journalRecoveryRequired -or $i.contractCatalog.queueControl.mode -cne 'running' -or $management.worker.process.processId -ne $child.Id -or $management.worker.process.birth -cne $born -or -not [WBCold385]::IsProcessInJob($child.Handle,[IntPtr]::Zero,[ref]$member) -or $member){throw 'New cold worker identity/readiness differs'}
  & 'C:/Python311/python.exe' -I -S -X utf8 (Join-Path $stage 'data.py') verify
  if($LASTEXITCODE -ne 0){throw 'Cold data preservation proof refused'}
  foreach($d in $desktopPins){if($d.process.HasExited -or $d.process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $d.birth){throw 'Original Desktop was not preserved'}}
  $data=Get-Content -LiteralPath (Join-Path $stage 'verified-data.json') -Raw|ConvertFrom-Json
  $r=@{passed=$true;worker=$management.worker;generation=$i.generation;connected=$true;outsideJob=$true;sourceCommit=$i.build.sourceCommit;runtimeFilesChanged=$false;taskDatabaseRestored=$false;updaterDatabaseRestored=$false;history=$data;originalDesktopRetained=$true;desktopCount=$desktopPins.Count;nativeCompletedGuardReconciliation=$true}
  Write-NewJson (Join-Path $stage 'completed.json') $r;Write-NewJson (Join-Path $shared 'cold-c2-completed.json') $r;$r|ConvertTo-Json -Depth 12
 }finally{$child.Dispose()}
}finally{$w.Dispose();$k.Dispose();foreach($d in $desktopPins){$d.process.Dispose()}}
