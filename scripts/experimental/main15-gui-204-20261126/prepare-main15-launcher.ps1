$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false;[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$source=Join-Path $root '.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge';$stage=Join-Path $root '.winbridge/updater/staging/main15-launcher-upgrade-204-20261126'
. (Join-Path $source 'scripts/session-runtime.ps1');. (Join-Path $source 'scripts/lib/build-cache.ps1')
if(Test-Path -LiteralPath $stage){throw 'Launcher upgrade already prepared; preserve it'};[void][IO.Directory]::CreateDirectory($stage)
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Native launcher preflight refused'};($raw -join "`n")|ConvertFrom-Json}
$launcher=Join-Path $root '.winbridge/updater/test-launcher-204-service-v1/winbridge-test-launcher.exe'
$r=Json $launcher @('--slot','204','status','27368','16');if($r.run.phase -cne 'started' -or $r.run.pid -ne 25872 -or @($r.trackedUpdates).Count){throw 'Original TEST16 differs'}
$i=(Json (Join-Path $root 'runtime-test-204/winbridge-worker.exe') @('--config',(Join-Path $root 'runtime-test-204/winbridge-worker.local.json'),'info')).info
if($i.activeTaskCount -ne 0 -or $i.generation -cne '2625e501-044d-4156-b01f-9a8228d99d11'){throw 'TEST16 changed/busy'}
Write-NewJson (Join-Path $stage 'stop16-intent.json') @{run=16;pid=25872;automaticReplay=$false}
$r=Json $launcher @('--slot','204','stop','27368','16');Write-NewJson (Join-Path $stage 'stop16-result.json') $r
if($r.run.phase -cne 'stopped'){throw 'TEST16 stop unconfirmed'}
$free=[IO.DriveInfo]::new('K:/').AvailableFreeSpace;if($free -lt 6GB){throw 'Less than6GiB; no build'}
$layout=Get-ValidationCompilerCacheLayout -Root (Join-Path $root 'cache/installed-updates') -Initialize -RuntimeCache
$lease=$null;$pins=@();$location=Get-Location
try{
 $lease=[IO.File]::Open($layout.candidateLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
 $mirror=Sync-ValidationBuildSource -Layout $layout -Role runtime -SourceDirectory $source -Lease $lease -PinnedFiles ([ref]$pins)
 $cargo='K:/DevStore/rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/cargo.exe';$env:PATH=(Split-Path $cargo -Parent)+';'+$env:PATH;$env:RUSTC=Join-Path (Split-Path $cargo -Parent) 'rustc.exe';$env:CARGO_INCREMENTAL='0';$env:WINBRIDGE_BUILD_WORKSPACE=$mirror.source
 Set-Location $mirror.source
 & $cargo build -p winbridge-worker --bin winbridge-test-launcher --features bundled-sqlite --target-dir $layout.workspaceTarget --locked --offline 2>&1|Tee-Object -FilePath (Join-Path $stage 'build.log')
 if($LASTEXITCODE -ne 0){throw 'Reviewed launcher build failed'}
 $destination=Join-Path $root '.winbridge/updater/test-launcher-204-service-main15'
 if(Test-Path -LiteralPath $destination){throw 'New launcher destination occupied; no overwrite'};[void][IO.Directory]::CreateDirectory($destination)
 $new=Join-Path $destination 'winbridge-test-launcher.exe';[IO.File]::Copy((Join-Path $layout.workspaceTarget 'debug/winbridge-test-launcher.exe'),$new,$false)
 $old=Get-Process -Id 27368
 $v=@{ready=$true;oldLauncherPid=27368;oldLauncherBirth=$old.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();oldLauncherImage=$old.Path;newLauncher=$new;newLauncherSha256=(Get-FileHash -LiteralPath $new -Algorithm SHA256).Hash.ToLowerInvariant();sourceCommit='de57aa4ec490290a5d0cd3864e4e4140200e0e06';previousRun=16;previousRunStopped=$true;productionChanged=$false;availableWindowsBytesBefore=$free;availableWindowsBytesAfter=[IO.DriveInfo]::new('K:/').AvailableFreeSpace}
 Write-NewJson (Join-Path $stage 'replacement-plan.json') $v;Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/main15-launcher-prepared.json' $v;$v|ConvertTo-Json -Depth 5
}finally{Set-Location $location;foreach($p in $pins){$p.Dispose()};if($lease){$lease.Dispose()}}
