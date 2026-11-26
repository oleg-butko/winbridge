$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-launcher-upgrade-204-20261126'
. (Join-Path $stage 'session-runtime.ps1')
$image='K:/_proj-26/winbridge/.winbridge/updater/test-launcher-204-service-v1/winbridge-test-launcher.exe'
$id='7af592a5-ca7a-474a-960a-aab6f6383194'
function Json($argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Launcher response failed; observe same operation'};($raw -join "`n")|ConvertFrom-Json}
$m=Join-Path $stage 'package.json';$sha='9d4dd2016889aaa3a913656845e667bc608607e1e2fd7745c41c5d6924acbe3d'
if((Get-FileHash -LiteralPath $m -Algorithm SHA256).Hash.ToLowerInvariant() -cne $sha){throw 'Package changed'}
$r=Json @('--slot','204','run-package','27368',$id,$m,$sha)
$deadline=[DateTime]::UtcNow.AddSeconds(90)
do{$r=Json @('--slot','204','package-status','27368',$id);if($r.operation.phase -ceq 'exited'){break};if([DateTime]::UtcNow -ge $deadline){throw 'Observe original package; no replay'};Start-Sleep -Milliseconds 500}while($true)
if($r.operation.exitCode -ne 0){throw 'Baton start failed; no GO'}
$ready=Get-Content -LiteralPath (Join-Path $stage 'baton-ready.json') -Raw|ConvertFrom-Json
if(-not $ready.oldLauncherPinned -or -not $ready.newImagePinned -or -not $ready.outsideJob){throw 'Baton not ready'}
Write-NewJson (Join-Path $stage 'parent-package-exited.json') $r
Write-NewJson (Join-Path $stage 'replace-go.json') @{operationId=$id;parentExitedZero=$true}
$deadline=[DateTime]::UtcNow.AddSeconds(100)
do{if(Test-Path -LiteralPath (Join-Path $stage 'replacement-error.json')){throw (Get-Content -LiteralPath (Join-Path $stage 'replacement-error.json') -Raw)};if(Test-Path -LiteralPath (Join-Path $stage 'replacement-completed.json')){Get-Content -LiteralPath (Join-Path $stage 'replacement-completed.json') -Raw;break};if([DateTime]::UtcNow -ge $deadline){throw 'Observe existing replacement; no replay'};Start-Sleep -Milliseconds 500}while($true)
