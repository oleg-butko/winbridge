$ErrorActionPreference='Stop'
$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-post-chain-cold18-204-20261126'
. (Join-Path $stage 'session-runtime.ps1')
$r=Get-Content -LiteralPath (Join-Path $stage 'case/report.json') -Raw|ConvertFrom-Json
$c=Get-Content -LiteralPath (Join-Path $stage 'case/connected-info.json') -Raw|ConvertFrom-Json
if(-not $r.passed -or $r.runNumber -ne 18 -or $r.phase -cne 'stopped' -or $r.workerPid -ne 28604 -or $c.build.sourceCommit -cne 'de57aa4ec490290a5d0cd3864e4e4140200e0e06'){throw 'Original cold18 proof differs'}
$raw=& $r.launcherExecutable --slot 204 status 19772 18;if($LASTEXITCODE -ne 0){throw 'Original run unavailable'};$s=($raw -join "`n")|ConvertFrom-Json;if($s.run.phase -cne 'stopped' -or @($s.trackedUpdates).Count){throw 'Cold18 stop unconfirmed'}
Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/cold18-completed.json' $r
Write-Output 'Original cold18 proof exported; no worker or fixture replayed'
