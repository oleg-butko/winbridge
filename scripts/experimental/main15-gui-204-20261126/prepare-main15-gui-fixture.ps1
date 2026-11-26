$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false;[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$stage=Join-Path $root '.winbridge/updater/staging/main15-gui-fixture-204-20261126';$shared='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126'
if(Test-Path -LiteralPath $stage){throw 'Fresh fixture preparation already exists; preserve it'}
$free=[IO.DriveInfo]::new('K:/').AvailableFreeSpace;if($free -lt 6GB){throw 'Less than6GiB; no preparation'}
$zip=Join-Path $shared 'store-wait-sources/winbridge-20261126T184633Z-de57aa4-8f41c254.zip'
if((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant() -cne 'f967d351b4a7cb461a6f1ac10611c1234c22b9a5499dd1d1b14d13f6b0fe9bc1'){throw 'Main source archive changed'}
Expand-Archive -LiteralPath $zip -DestinationPath $stage
$source=Join-Path $stage 'winbridge';. (Join-Path $source 'scripts/session-runtime.ps1')
$updater=Join-Path $root 'runtime/winbridge-update.exe'
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Readonly fixture input verification failed'};($raw -join "`n")|ConvertFrom-Json}
$null=Json $updater @('verify-source',$source,'889c2db2b0b7bada27dd5bfded6344eac62475741cba65b1e2d933c4d9e15304')
$candidate=Join-Path $root 'runtime/update/132ed189-7754-4164-ba34-26a6e352d3d0/candidate'
$report=Join-Path $candidate 'candidate-report.json';$reportSha='99c32f2152a49d7dc6fb504464d2f996f8c23104d9673f32ad412b16e77fcf2a'
if((Get-FileHash -LiteralPath $report -Algorithm SHA256).Hash.ToLowerInvariant() -cne $reportSha){throw 'Exact production candidate report changed'}
$r=Get-Content -LiteralPath $report -Raw|ConvertFrom-Json
$inspection=Json $updater @('inspect-candidate-files',$r.sourceDirectory,'889c2db2b0b7bada27dd5bfded6344eac62475741cba65b1e2d933c4d9e15304',$candidate,$reportSha)
if($inspection.artifacts.Count -ne 4){throw 'Expected exact four-role candidate'}
foreach($a in $inspection.artifacts){if($a.descriptor.build.sourceCommit -cne 'de57aa4ec490290a5d0cd3864e4e4140200e0e06' -or (Get-FileHash -LiteralPath (Join-Path $root ('runtime/'+$a.name)) -Algorithm SHA256).Hash.ToLowerInvariant() -cne $a.image.sha256){throw 'Candidate differs from installed main15 bytes'}}
$template=Join-Path $root '.winbridge/updater/staging/production-standard-runner-204-20261125/original-generated-fixture.json'
if((Get-FileHash -LiteralPath $template -Algorithm SHA256).Hash.ToLowerInvariant() -cne 'c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0'){throw 'Original generated template changed'}
$cfg=Get-Content -LiteralPath $template -Raw|ConvertFrom-Json
if($cfg.instanceId -cne 'installed-update-test-204' -or $cfg.nodeId -cne 'win204-updater-test' -or $cfg.worker.controllerUrl -cne 'ws://192.168.44.204:1144' -or $cfg.worker.controllerTopology -or $cfg.projects[0].allowDirectCommands -ne $false -or [IO.Path]::GetFullPath($cfg.stateDirectory) -ine [IO.Path]::GetFullPath((Join-Path $root 'runtime-test-204/state'))){throw 'Original TEST template scope differs'}
[IO.File]::Copy($template,(Join-Path $stage 'worker-template.json'),$false)
$packages='K:/VMs/shared/WinBridge/sources/launcher-slots-204-20261123'
$targets=@(
 @{path=$zip;name='winbridge-20261126T184633Z-de57aa4-8f41c254.zip';sha='f967d351b4a7cb461a6f1ac10611c1234c22b9a5499dd1d1b14d13f6b0fe9bc1'},
 @{path=(Join-Path $shared 'gui15-canary-sources/winbridge-20261126T230040Z-d6cf2fb-6b16e7a9.zip');name='winbridge-20261126T230040Z-d6cf2fb-6b16e7a9.zip';sha='d289e33b786b455387a691c9ec03c2daefbe6ce09aa39b5bb0681bc23e28eb4e'}
)
foreach($t in $targets){if((Get-FileHash -LiteralPath $t.path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $t.sha){throw 'Target ZIP changed'};$to=Join-Path $packages $t.name;if(-not (Test-Path -LiteralPath $to)){[IO.File]::Copy($t.path,$to,$false)};if((Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash.ToLowerInvariant() -cne $t.sha){throw 'Published TEST source collision'}}
$plan=@{ready=$true;productionChanged=$false;testRuntimeChanged=$false;stage=$stage;source=$source;candidate=$candidate;candidateSource=$r.sourceDirectory;candidateReportSha256=$reportSha;template=(Join-Path $stage 'worker-template.json');templateSha256='c00c690e00b644ec4b754db5ce3b8c728b32ec8600ba2c92f924892536b576b0';runtime=(Join-Path $root 'runtime-test-204');packages=$packages;cache=(Join-Path $root 'cache/installed-updates');cargo='K:/DevStore/rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/cargo.exe';sourceCommit='de57aa4ec490290a5d0cd3864e4e4140200e0e06';sourceManifestSha256='889c2db2b0b7bada27dd5bfded6344eac62475741cba65b1e2d933c4d9e15304';availableWindowsBytesBefore=$free;exactProductionBinaries=$true}
Write-NewJson (Join-Path $stage 'plan.json') $plan;Write-NewJson (Join-Path $shared 'gui15-fixture-prepared.json') $plan;$plan|ConvertTo-Json -Depth 5
