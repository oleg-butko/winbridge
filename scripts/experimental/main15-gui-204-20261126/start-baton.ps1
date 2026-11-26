$ErrorActionPreference='Stop';$stage=$PSScriptRoot;. (Join-Path $stage 'session-runtime.ps1')
if(Test-Path -LiteralPath (Join-Path $stage 'baton-start-intent.json')){throw 'Replacement baton already attempted; observe only'}
Write-NewJson (Join-Path $stage 'baton-start-intent.json') @{automaticReplay=$false;waitsForCompletedParentAndGo=$true}
$s=[Diagnostics.ProcessStartInfo]::new((Join-Path $PSHOME 'pwsh.exe'));$s.UseShellExecute=$false;$s.CreateNoWindow=$true
foreach($a in @('-NoLogo','-NoProfile','-NonInteractive','-File',(Join-Path $stage 'baton.ps1'))){$s.ArgumentList.Add($a)}
$c=[Diagnostics.Process]::Start($s);Write-NewJson (Join-Path $stage 'baton-created.json') @{processId=$c.Id;birth=$c.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();automaticReplay=$false}
$deadline=[DateTime]::UtcNow.AddSeconds(30)
while(-not (Test-Path -LiteralPath (Join-Path $stage 'baton-ready.json'))){if($c.HasExited -or [DateTime]::UtcNow -ge $deadline){throw 'Same baton not ready; no replacement permitted'};Start-Sleep -Milliseconds 100}
Write-Output ('Replacement baton ready; PID '+$c.Id+'; waiting for parent exited/0 and explicit GO');$c.Dispose()
