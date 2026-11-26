$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false;[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$root='K:/_proj-26/winbridge';$stage=Join-Path $root '.winbridge/updater/staging/main15-gui-fixture-204-20261126';$p=Get-Content -LiteralPath (Join-Path $stage 'plan.json') -Raw|ConvertFrom-Json
. (Join-Path $p.source 'scripts/session-runtime.ps1')
function Json($image,$argv){$raw=& $image @argv;if($LASTEXITCODE -ne 0){throw 'Original TEST operation refused/unconfirmed; no replay'};($raw -join "`n")|ConvertFrom-Json}
if(Test-Path -LiteralPath (Join-Path $stage 'stop15-intent.json')){throw 'Same reset already attempted; inspect receipts'}
if([IO.Path]::GetFullPath($p.runtime) -ine [IO.Path]::GetFullPath((Join-Path $root 'runtime-test-204')) -or -not $p.exactProductionBinaries){throw 'Wrong TEST preparation'}
$worker=Join-Path $p.runtime 'winbridge-worker.exe';$cfg=Join-Path $p.runtime 'winbridge-worker.local.json'
$i=(Json $worker @('--config',$cfg,'info')).info
if($i.generation -cne '46cfab10-4651-452b-ad05-36ac766ffa0f' -or $i.build.sourceCommit -cne '2de5d672699cd0c5b074789476d28f3bd1dfd83a' -or $i.activeTaskCount -ne 0 -or $i.fencedRequests.context.journalIncarnation -cne '7032e8c9-3d22-4319-954d-159b65e2b754' -or $i.maintenanceError -or $i.journalRecoveryRequired){throw 'Old TEST differs/busy'}
$launcher=Join-Path $root '.winbridge/updater/test-launcher-204-service-v1/winbridge-test-launcher.exe'
$r=Json $launcher @('--slot','204','status','27368','15')
if($r.run.phase -cne 'started' -or $r.run.pid -ne 25236 -or @($r.trackedUpdates).Count){throw 'Original TEST owner differs'}
Write-NewJson (Join-Path $stage 'stop15-intent.json') @{launcherPid=27368;run=15;workerPid=25236;automaticReplay=$false}
$r=Json $launcher @('--slot','204','stop','27368','15');Write-NewJson (Join-Path $stage 'stop15-result.json') $r
if($r.run.phase -cne 'stopped' -or @($r.trackedUpdates).Count){throw 'Original TEST stop not confirmed'}
$testPath=[IO.Path]::GetFullPath($p.runtime).TrimEnd('\')+'\'
$remaining=@(Get-CimInstance Win32_Process -Filter "Name LIKE 'winbridge%'"|Where-Object {$_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','').StartsWith($testPath,[StringComparison]::OrdinalIgnoreCase)})
if($remaining.Count){throw 'TEST processes remain; no archive/reset'}
$locks=@()
try{foreach($name in @('state/worker.lock','update-state/owner.lock')){$h=[IO.File]::Open((Join-Path $p.runtime $name),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite);try{$h.Lock(0,1)}catch{$h.Dispose();throw};$locks+=@($h)}}finally{foreach($h in $locks){$h.Unlock(0,1);$h.Dispose()}}
$archive=Join-Path $root ('.winbridge/updater/archives/test15-before-gui-full-204-'+[DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffffffZ'));[void][IO.Directory]::CreateDirectory($archive)
Write-NewJson (Join-Path $stage 'archive-intent.json') @{runtime=$p.runtime;archive=$archive;ownedStopConfirmed=$true;locksVerifiedFree=$true;productionChanged=$false;automaticReplay=$false}
$code=@'
import contextlib,sqlite3,pathlib,sys
runtime=pathlib.Path(sys.argv[1]);archive=pathlib.Path(sys.argv[2])
for rel,name in [('state/journal.sqlite','worker-consistent.sqlite'),('update-state/updates.sqlite','updater-consistent.sqlite')]:
 p=runtime/rel
 with contextlib.closing(sqlite3.connect(p.resolve().as_uri()+'?mode=ro',uri=True)) as src,contextlib.closing(sqlite3.connect(archive/name)) as dst:
  src.backup(dst);assert dst.execute('pragma quick_check').fetchall()==[('ok',)];dst.execute('pragma journal_mode=DELETE')
print('Both consistent TEST backups closed')
'@
& 'C:/Python311/python.exe' -I -S -X utf8 -c $code $p.runtime $archive
if($LASTEXITCODE -ne 0){throw 'Consistent TEST backup failed; no directory moved'}
[IO.Directory]::Move($p.runtime,(Join-Path $archive 'runtime'));[void][IO.Directory]::CreateDirectory($p.runtime)
Write-NewJson (Join-Path $stage 'runtime-archived.json') @{archive=$archive;entireRuntimePreserved=$true;consistentBackupsClosed=$true;productionChanged=$false}
$args=@{RuntimeDirectory=$p.runtime;SourceDirectory=$p.source;CandidateDirectory=$p.candidate;CandidateSourceDirectory=$p.candidateSource;ManifestSha256=$p.sourceManifestSha256;CandidateReportSha256=$p.candidateReportSha256;WorkerConfigTemplate=$p.template;SourcePackagesDirectory=$p.packages;CompilerCacheDirectory=$p.cache;CargoExecutable=$p.cargo}
$raw=& (Join-Path $p.source 'scripts/initialize-windows-updater.ps1') @args
if(-not $? -or $LASTEXITCODE -ne 0){throw 'Fresh TEST initialization stopped; preserve partial runtime and archive'}
[IO.File]::WriteAllText((Join-Path $stage 'initialize-output.json'),($raw -join "`n"),[Text.UTF8Encoding]::new($false))
$verified=Json (Join-Path $p.runtime 'winbridge-worker.exe') @('--config',(Join-Path $p.runtime 'winbridge-worker.local.json'),'verify-runtime')
if($verified.identity.descriptor.build.sourceCommit -cne $p.sourceCommit){throw 'Fresh TEST role identity differs'}
$result=@{passed=$true;testRuntimeInitialized=$true;workerStarted=$false;productionChanged=$false;archive=$archive;sourceCommit=$p.sourceCommit;exactProductionBinaries=$true;nextRun=16;launcherPid=27368}
Write-NewJson (Join-Path $stage 'initialized.json') $result;Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/gui15-fixture-initialized.json' $result;$result|ConvertTo-Json -Depth 6
