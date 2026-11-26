$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
$from='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/gui15-chain-package-v2';$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-chain-package-v2-204-20261126'
if(Test-Path -LiteralPath $stage){throw 'Existing attempt; observe only'}
$manifest=Join-Path $from 'package.json';$sha='2d946caba9c96c3c1da3caa73fa4078ac6cdd50d380bcd68dc2f6d944769305b'
if((Get-FileHash -LiteralPath $manifest -Algorithm SHA256).Hash.ToLowerInvariant() -cne $sha){throw 'Reviewed manifest changed'}
$m=Get-Content -LiteralPath $manifest -Raw|ConvertFrom-Json
[void][IO.Directory]::CreateDirectory($stage)
foreach($f in $m.files){$source=Join-Path $from $f.path;if((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant() -cne $f.sha256){throw 'Reviewed payload changed'};$dest=Join-Path $stage $f.path;[void][IO.Directory]::CreateDirectory((Split-Path $dest -Parent));[IO.File]::Copy($source,$dest,$false);if($f.path.EndsWith('.ps1')){$tokens=$null;$errors=$null;[void][Management.Automation.Language.Parser]::ParseFile($dest,[ref]$tokens,[ref]$errors);if($errors.Count){throw ($errors|Out-String)}}}
[IO.File]::Copy($manifest,(Join-Path $stage 'package.json'),$false)
. (Join-Path $stage 'session-runtime.ps1')
$image='K:/_proj-26/winbridge/.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe'
$id='35bed536-4fb7-4e1c-81b7-649cd6566807'
Write-NewJson (Join-Path $stage 'package-intent.json') @{operationId=$id;launcherPid=19772;manifestSha256=$sha;automaticReplay=$false}
$raw=& $image --slot 204 run-package 19772 $id (Join-Path $stage 'package.json') $sha
if($LASTEXITCODE -ne 0){throw 'Original package response unknown; observe only'}
$r=($raw -join "`n")|ConvertFrom-Json;Write-NewJson (Join-Path $stage 'package-acceptance.json') $r
$r|ConvertTo-Json -Depth 12
