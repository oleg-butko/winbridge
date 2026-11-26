$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$PSNativeCommandUseErrorActionPreference=$false
$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-post-chain-cold18-204-20261126'
$image='K:/_proj-26/winbridge/.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe'
$raw=& $image --slot 204 package-status 19772 35bed536-4fb7-4e1c-81b7-649cd6566807;if($LASTEXITCODE -ne 0){throw 'Original chain status unavailable'};$r=($raw -join "`n")|ConvertFrom-Json
if($r.operation.phase -cne 'exited' -or $r.operation.exitCode -ne 0 -or $r.run.id -ne 17 -or $r.run.phase -cne 'stopped' -or @($r.trackedUpdates).Count){throw 'Original chain not settled'}
if(-not (Test-Path -LiteralPath 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/gui17-completed/report.ready.json')){throw 'Export completed chain before changing run receipt'}
$hashes=ConvertFrom-Json -AsHashtable -InputObject @'
{"session-runtime.ps1": "bfe2d75eab019ebfb1c35b6d9343ab2830068b965581b31c99b45f80aa2fd7dd", "test-windows-test-launcher.ps1": "d31ab50ada1ce0c8e0fd5322b5c31c923095487c5b0cfc63129eb0d1224c9548"}
'@
$pins=@()
try{foreach($name in $hashes.Keys){$file=Join-Path $stage $name;$pin=[IO.File]::Open($file,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read);$pins+=$pin;if([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($pin)).ToLowerInvariant() -cne $hashes[$name]){throw 'Prepared harness changed'}}
& (Join-Path $stage 'test-windows-test-launcher.ps1') -Slot 204 -LauncherPid 19772 -RunNumber 18 -LauncherExecutable $image -ReportDirectory (Join-Path $stage 'case')
$code=$LASTEXITCODE;if($code -ne 0){throw 'Same cold run requires inspection; no replay'}
$result=Get-Content -LiteralPath (Join-Path $stage 'case/report.json') -Raw|ConvertFrom-Json
$connected=Get-Content -LiteralPath (Join-Path $stage 'case/connected-info.json') -Raw|ConvertFrom-Json
if(-not $result.passed -or $result.phase -cne 'stopped' -or $connected.build.sourceCommit -cne 'de57aa4ec490290a5d0cd3864e4e4140200e0e06'){throw 'Cold restart proof incomplete'}
Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/cold18-completed.json' $result
}finally{foreach($pin in $pins){$pin.Dispose()}}
