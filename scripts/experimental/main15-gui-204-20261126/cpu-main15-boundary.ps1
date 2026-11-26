$ErrorActionPreference='Stop'
. 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge/scripts/session-runtime.ps1'
$rows=@(foreach($id in @(8300,18572,17736)){$p=Get-Process -Id $id;try{@{pid=$id;birth=$p.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();kernelMs=$p.PrivilegedProcessorTime.TotalMilliseconds;userMs=$p.UserProcessorTime.TotalMilliseconds;cpuMs=$p.TotalProcessorTime.TotalMilliseconds;observedAtMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()}}finally{$p.Dispose()}})
Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/main15-cpu-boundary-BEFORE.json' @{processes=$rows;testUpdating=$true}
