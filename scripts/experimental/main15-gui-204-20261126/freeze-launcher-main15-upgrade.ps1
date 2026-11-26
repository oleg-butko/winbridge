$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$stage='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-launcher-upgrade-204-20261126';$from='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/launcher-main15-upgrade'
. 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge/scripts/session-runtime.ps1'
$hashes=Get-Content -LiteralPath (Join-Path $from 'hashes.json') -Raw|ConvertFrom-Json -AsHashtable
foreach($name in $hashes.Keys){if((Get-FileHash -LiteralPath (Join-Path $from $name) -Algorithm SHA256).Hash.ToLowerInvariant() -cne $hashes[$name]){throw 'Reviewed upgrade payload changed'};[IO.File]::Copy((Join-Path $from $name),(Join-Path $stage $name),$false)}
[IO.File]::Copy('K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge/scripts/session-runtime.ps1',(Join-Path $stage 'session-runtime.ps1'),$false)
foreach($name in @('start-baton.ps1','baton.ps1')){$tokens=$null;$errors=$null;[void][Management.Automation.Language.Parser]::ParseFile((Join-Path $stage $name),[ref]$tokens,[ref]$errors);if($errors.Count){throw ($errors|Out-String)}}
$text=Get-Content -LiteralPath (Join-Path $stage 'baton.ps1') -Raw;$cs=[regex]::Match($text,"(?s)Add-Type -TypeDefinition @'\r?\n(.*?)\r?\n'@");if(-not $cs.Success){throw 'Native process API class missing'};Add-Type -TypeDefinition $cs.Groups[1].Value
$inside=$false;if(-not [WBLauncherReplace]::IsProcessInJob([WBLauncherReplace]::GetCurrentProcess(),[IntPtr]::Zero,[ref]$inside) -or -not $inside){throw 'Managed-job negative fixture did not run in its Job'}
$files=@(foreach($name in @('start-baton.ps1','baton.ps1','replacement-plan.json','upgrade-context.json','session-runtime.ps1')){@{path=$name;sha256=(Get-FileHash -LiteralPath (Join-Path $stage $name) -Algorithm SHA256).Hash.ToLowerInvariant()}})
$m=Join-Path $stage 'package.json';Write-NewJson $m @{schemaVersion=1;slot='204';script='start-baton.ps1';files=$files;arguments=@()};$ctx=Get-Content -LiteralPath (Join-Path $stage 'upgrade-context.json') -Raw|ConvertFrom-Json
$v=@{ready=$true;operationId=$ctx.operationId;manifestPath=$m;manifestSha256=(Get-FileHash -LiteralPath $m -Algorithm SHA256).Hash.ToLowerInvariant();productionChanged=$false}
Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/launcher-main15-upgrade-ready.json' $v;$v|ConvertTo-Json -Compress
