$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false;[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$stage=$PSScriptRoot;. (Join-Path $stage 'session-runtime.ps1')
$p=Get-Content -LiteralPath (Join-Path $stage 'replacement-plan.json') -Raw|ConvertFrom-Json;$ctx=Get-Content -LiteralPath (Join-Path $stage 'upgrade-context.json') -Raw|ConvertFrom-Json
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class WBLauncherReplace {
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)] public struct SI {public int cb;public string reserved,desktop,title;public uint x,y,xs,ys,xc,yc,fill,flags;public short show,reserved2;public IntPtr data,input,output,error;}
 [StructLayout(LayoutKind.Sequential)] public struct PI {public IntPtr process,thread;public uint pid,tid;}
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]public static extern bool CreateProcess(string app,StringBuilder cmd,IntPtr pa,IntPtr ta,bool inherit,uint flags,IntPtr env,string cwd,ref SI si,out PI pi);
 [DllImport("kernel32.dll",SetLastError=true)]public static extern bool IsProcessInJob(IntPtr p,IntPtr j,out bool inside);
 [DllImport("kernel32.dll")]public static extern IntPtr GetCurrentProcess();
 [DllImport("kernel32.dll",SetLastError=true)]public static extern bool TerminateProcess(IntPtr p,uint code);
 [DllImport("kernel32.dll",SetLastError=true)]public static extern uint WaitForSingleObject(IntPtr h,uint timeout);
 [DllImport("kernel32.dll")]public static extern bool CloseHandle(IntPtr h);
}
'@
function Outside($h){$inside=$true;if(-not [WBLauncherReplace]::IsProcessInJob($h,[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'Replacement requires outside-Job ownership'}}
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Original launcher command unconfirmed; no retry of mutations'};($raw -join "`n")|ConvertFrom-Json}
Outside ([WBLauncherReplace]::GetCurrentProcess())
$old=Get-Process -Id $p.oldLauncherPid;$pin=$null;$created=$false;$newHandle=[IntPtr]::Zero
try{
 $h=$old.Handle;Outside $h
 if($old.HasExited -or $old.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $p.oldLauncherBirth -or $old.Path -ine $p.oldLauncherImage){throw 'Original launcher identity differs'}
 $pin=[IO.File]::Open($p.newLauncher,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
 if([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($pin)).ToLowerInvariant() -cne $p.newLauncherSha256){throw 'New launcher bytes differ'}
 Write-NewJson (Join-Path $stage 'baton-ready.json') @{processId=$PID;birth=(Get-Process -Id $PID).StartTime.ToUniversalTime().ToFileTimeUtc().ToString();oldLauncherPinned=$true;newImagePinned=$true;outsideJob=$true}
 $deadline=[DateTime]::UtcNow.AddMinutes(15);$go=Join-Path $stage 'replace-go.json'
 while(-not (Test-Path -LiteralPath $go)){if($old.HasExited -or [DateTime]::UtcNow -ge $deadline){throw 'Original launcher missing or GO not received; nothing replaced'};Start-Sleep -Milliseconds 250}
 $g=Get-Content -LiteralPath $go -Raw|ConvertFrom-Json;if($g.operationId -cne $ctx.operationId){throw 'GO belongs to another operation'}
 $receipt=Json $p.oldLauncherImage @('--slot','204','package-status',"$($p.oldLauncherPid)",$ctx.operationId)
 $run=Json $p.oldLauncherImage @('--slot','204','status',"$($p.oldLauncherPid)",'16')
 if($receipt.operation.phase -cne 'exited' -or $receipt.operation.exitCode -ne 0 -or $run.run.phase -cne 'stopped' -or @($run.trackedUpdates).Count){throw 'Original package/run not settled; no launcher termination'}
 Write-NewJson (Join-Path $stage 'launcher-stop-intent.json') @{processId=$p.oldLauncherPid;birth=$p.oldLauncherBirth;packageExited=$true;testRunStopped=$true;automaticReplay=$false}
 if(-not [WBLauncherReplace]::TerminateProcess($h,0) -or [WBLauncherReplace]::WaitForSingleObject($h,30000) -ne 0){throw 'Same old launcher exit unconfirmed; no spawn'}
 Write-NewJson (Join-Path $stage 'launcher-stopped.json') @{sameHandleExited=$true;oldLauncherPid=$p.oldLauncherPid}
 $si=[WBLauncherReplace+SI]::new();$si.cb=[Runtime.InteropServices.Marshal]::SizeOf($si);$si.title='WinBridge TEST launcher .204 main15';$si.flags=1;$si.show=7;$pi=[WBLauncherReplace+PI]::new()
 Write-NewJson (Join-Path $stage 'new-launcher-start-intent.json') @{image=$p.newLauncher;sha256=$p.newLauncherSha256;newConsole=$true;minimizedWithoutFocus=$true;automaticReplay=$false}
 if(-not [WBLauncherReplace]::CreateProcess($p.newLauncher,[Text.StringBuilder]::new(('"'+$p.newLauncher+'" --slot 204 serve')),[IntPtr]::Zero,[IntPtr]::Zero,$false,16,[IntPtr]::Zero,(Split-Path $p.newLauncher -Parent),[ref]$si,[ref]$pi)){throw ('New console launcher create failed: '+[Runtime.InteropServices.Marshal]::GetLastWin32Error())}
 $created=$true;$newHandle=$pi.process;[void][WBLauncherReplace]::CloseHandle($pi.thread)
 Write-NewJson (Join-Path $stage 'new-launcher-created.json') @{processId=$pi.pid;image=$p.newLauncher;automaticReplay=$false}
 Outside $newHandle;$deadline=[DateTime]::UtcNow.AddSeconds(60);$r=$null
 do{if([WBLauncherReplace]::WaitForSingleObject($newHandle,0) -eq 0){throw 'Same new launcher exited; no respawn'};try{$r=Json $p.newLauncher @('--slot','204','status',"$($pi.pid)",'16')}catch{$r=$null};if($r -and $r.run.phase -ceq 'stopped' -and $r.servicePackageVersion -eq 1 -and $r.successorTrackingVersion -eq 1){break};if([DateTime]::UtcNow -ge $deadline){throw 'Same new launcher readiness pending; observe it'};Start-Sleep -Milliseconds 250}while($true)
 $v=@{passed=$true;newLauncherPid=$pi.pid;newLauncherBirth=(Get-Process -Id $pi.pid).StartTime.ToUniversalTime().ToFileTimeUtc().ToString();newLauncher=$p.newLauncher;newLauncherSha256=$p.newLauncherSha256;sourceCommit=$p.sourceCommit;oldLauncherExited=$true;testRun=16;testRunStopped=$true;outsideJob=$true;minimized=$true;productionChanged=$false}
 Write-NewJson (Join-Path $stage 'replacement-completed.json') $v;Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/launcher-main15-completed.json' $v
}catch{Write-NewJson (Join-Path $stage 'replacement-error.json') @{error=$_.Exception.Message;newProcessCreated=$created;automaticReplay=$false};throw}finally{if($newHandle -ne [IntPtr]::Zero){[void][WBLauncherReplace]::CloseHandle($newHandle)};if($pin){$pin.Dispose()};$old.Dispose()}
