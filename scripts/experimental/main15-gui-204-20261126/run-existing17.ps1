$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$image='K:/_proj-26/winbridge/.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe'
$worker='K:/_proj-26/winbridge/runtime-test-204/winbridge-worker.exe';$cfg='K:/_proj-26/winbridge/runtime-test-204/winbridge-worker.local.json'
function Json($exe,$argv){$raw=& $exe @argv;if($LASTEXITCODE -ne 0){throw 'Original command unconfirmed; no replay'};($raw -join "`n")|ConvertFrom-Json}
$free=[IO.DriveInfo]::new('K:/').AvailableFreeSpace;if($free -lt 6GB){throw 'Below6GiB; no run'}
$r=Json $image @('--slot','204','status','19772','17')
if($r.run.phase -cne 'started' -or $r.run.pid -ne 27724 -or @($r.trackedUpdates).Count){throw 'Original run17 differs'}
if(Test-Path -LiteralPath 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-chain-results-204-20261126'){throw 'Chain already attempted; observe only'}
Write-NewJson (Join-Path $PSScriptRoot 'existing-run17.json') @{launcherPid=19772;run=17;workerPid=27724;availableWindowsBytes=$free;workerStartRepeated=$false}
$deadline=[DateTime]::UtcNow.AddMinutes(15)
do{$i=$null;try{$i=(Json $worker @('--config',$cfg,'info')).info}catch{Write-Output 'Waiting for original worker local IPC'};if($i -and $i.controllerConnection.state -ceq 'connected'){break};if([DateTime]::UtcNow -ge $deadline){throw 'Same TEST connection pending; no replay'};Start-Sleep -Seconds 2}while($true)
if($i.build.sourceCommit -cne 'de57aa4ec490290a5d0cd3864e4e4140200e0e06' -or $i.fencedRequests.context.journalIncarnation -cne '7d5b46d9-4264-4d1d-b7ab-69ab00890c70' -or $i.controllerConnection.url -cne 'ws://192.168.44.204:1144'){throw 'Connected TEST scope differs'}
Write-NewJson (Join-Path $PSScriptRoot 'run17-connected.json') $i
& (Join-Path $PSScriptRoot 'test-windows-installed-update-chain.ps1') -Mode full -Slot 204 -LauncherPid 19772 -RunNumber 17 -BeforeFixtureTaskId '5af17d7c-7f6f-41b1-bfbc-e25a5fd61691' -ExpectedBaselineSourceCommit 'de57aa4ec490290a5d0cd3864e4e4140200e0e06' -TargetsFile (Join-Path $PSScriptRoot 'targets.json') -ReportDirectory 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-chain-results-204-20261126'
exit $LASTEXITCODE
