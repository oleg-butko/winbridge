<# Two local-process OS experiments. No networking, install or Job limit changes. #>
param(
  [Parameter(Mandatory)][string]$SourceDirectory,
  [Parameter(Mandatory)][string]$SourceArchiveSha256,
  [Parameter(Mandatory)][string]$ValidationCacheDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory,
  [switch]$BootstrapExclusion,
  [switch]$KeeperProbe,
  [switch]$KeeperCreation,
  [switch]$WorkerAuthorization,
  [switch]$BridgeEntry,
  [switch]$BridgeAbort,
  [switch]$BridgeClosing,
  [switch]$KeeperDiscovery,
  [switch]$BootstrapFiles,
  [switch]$BootstrapSupport,
  [switch]$SessionConfigs,
  [switch]$FreshAdmission,
  [string]$Sdk25Updater,
  [string]$Sdk25Sha256,
  [switch]$BootstrapSql,
  [switch]$StartupGuards,
  [switch]$KeeperLaunchPrimitives,
  [switch]$KeeperExit,
  [string]$SourceArchiveName
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
if(([int][bool]$BridgeClosing+[int][bool]$BridgeAbort+[int][bool]$BridgeEntry+[int][bool]$WorkerAuthorization+[int][bool]$KeeperCreation+[int][bool]$FreshAdmission+[int][bool]$SessionConfigs+[int][bool]$BootstrapSupport+[int][bool]$KeeperDiscovery+[int][bool]$BootstrapExclusion+[int][bool]$KeeperProbe+[int][bool]$BootstrapFiles+[int][bool]$KeeperLaunchPrimitives+[int][bool]$KeeperExit+[int][bool]$BootstrapSql+[int][bool]$StartupGuards) -gt 1){throw 'Choose one native profile'}
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
foreach($path in @($SourceDirectory,$ValidationCacheDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
if($SourceArchiveSha256 -cnotmatch '^[0-9a-f]{64}$'){throw 'Pinned source archive SHA required'}
$source=[IO.Path]::GetFullPath($SourceDirectory);$work=Split-Path $source -Parent
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing lifetime report preserved'}
New-Item -ItemType Directory -Path $ReportDirectory|Out-Null
$spikeReport=[ordered]@{schemaVersion=1;kind='activation_lifetime_keeper_native_gate';platform='windows';passed=$false;sourceArchiveSha256=$SourceArchiveSha256;runtimeApplied=$false;installedRuntimeApplied=$false;windowsOpened=$false;networkStarted=$false;error=$null;commands=@();storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace}}
if($BootstrapExclusion){$spikeReport.kind='activation_bootstrap_exclusion_native_gate'}
if($KeeperProbe){$spikeReport.kind='keeper_probe_native_gate'}
if($KeeperCreation){$spikeReport.kind='keeper_creation_native_gate'}
if($BridgeEntry){$spikeReport.kind='bridge_owner_entry_retention_native_gate'}
if($BridgeAbort){$spikeReport.kind='bridge_abort_intent_native_gate'}
if($BridgeClosing){$spikeReport.kind='bridge_abort_closing_native_gate'}
if($WorkerAuthorization){$spikeReport.kind='worker_bridge_authorization_client_native_gate'}
if($KeeperDiscovery){$spikeReport.kind='keeper_discovery_native_gate'}
if($BootstrapFiles){$spikeReport.kind='bootstrap_files_native_gate'}
if($BootstrapSupport){$spikeReport.kind='bootstrap_support_native_gate'}
if($SessionConfigs){$spikeReport.kind='original_session_configs_native_gate'}
if($FreshAdmission){$spikeReport.kind='fresh_admission_sql_native_gate'}
if($BootstrapSql){$spikeReport.kind='bootstrap_sql_timing_native_gate'}
if($StartupGuards){$spikeReport.kind='startup_file_guards_native_gate'}
if($KeeperLaunchPrimitives){$spikeReport.kind='keeper_launch_primitives_native_gate'}
if($KeeperExit){$spikeReport.kind='keeper_exit_native_gate'}
$sdk25Pin=$null;$oldSdk25=$env:WINBRIDGE_SDK25_UPDATER
$lease=$null;$compilerSourcePins=@();$location=Get-Location
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldInput=$env:WINBRIDGE_LIFETIME_SPIKE_INPUT
$oldClosingProof=$env:WINBRIDGE_BRIDGE_CLOSING_NATIVE_PROOF
$oldClosingImage=$env:WINBRIDGE_BRIDGE_CLOSING_IMAGE
$oldAuthorizationProof=$env:WINBRIDGE_WORKER_AUTHORIZATION_NATIVE_PROOF
$oldCreationProof=$env:WINBRIDGE_KEEPER_CREATION_NATIVE_PROOF
$oldDiscoveryProof=$env:WINBRIDGE_KEEPER_DISCOVERY_NATIVE_PROOF
$oldProbeProof=$env:WINBRIDGE_KEEPER_PROBE_NATIVE_PROOF;$oldFilesInput=$env:WINBRIDGE_BOOTSTRAP_FILES_INPUT;$oldExitInput=$env:WINBRIDGE_KEEPER_EXIT_NATIVE_INPUT
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
$oldEncoding=[Console]::OutputEncoding;$oldPipelineEncoding=$OutputEncoding
$casesRoot=Join-Path $work 'cases'
try {
  if($env:OS -cne 'Windows_NT' -or $spikeReport.storage.availableBytesBefore -lt 6GB){throw 'Windows and 6 GiB free required'}
  $manifestPath=Join-Path $source 'winbridge-source-manifest.json';Assert-SessionFile $manifestPath
  $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
  if($manifest.schemaVersion -ne 1 -or $manifest.dirty){throw 'Clean source manifest required'}
  foreach($entry in $manifest.files){
    $path=Join-Path $source $entry.path;Assert-SessionFile $path
    if((Get-Item -LiteralPath $path).Length -ne $entry.bytes -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256){throw "Source mismatch: $($entry.path)"}
  }
  $spikeReport.sourceCommit=$manifest.sourceCommit
  $spikeReport.sourceManifestSha256=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
  if(Test-Path -LiteralPath $casesRoot){throw 'Existing lifetime cases preserved'}
  New-Item -ItemType Directory -Path $casesRoot|Out-Null
  $inputPath=Join-Path $work 'lifetime-input.json';Write-NewJson $inputPath @{schemaVersion=1;root=$casesRoot}
  $env:WINBRIDGE_LIFETIME_SPIKE_INPUT=$inputPath
  $cacheLayout=Get-ValidationCompilerCacheLayout -Root $ValidationCacheDirectory -Initialize;$env:CARGO_TARGET_DIR=$cacheLayout.testTarget;Assert-WorkflowCachePath $env:CARGO_TARGET_DIR
  if(-not(Test-Path -LiteralPath $env:CARGO_TARGET_DIR -PathType Container)){throw 'Explicit retained build cache required'}
  $lease=[IO.File]::Open($cacheLayout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
  $env:CARGO_INCREMENTAL='0';$env:TEMP=Join-Path $work 'lifetime-temp';$env:TMP=$env:TEMP
  New-Item -ItemType Directory -Path $env:TEMP|Out-Null
  [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$OutputEncoding=[Text.UTF8Encoding]::new($false)
  $spikeReport.compilerSourceMirror=Sync-ValidationBuildSource -Layout $cacheLayout -Role tests -SourceDirectory $source -Lease $lease -PinnedFiles ([ref]$compilerSourcePins)
  Set-Location -LiteralPath $spikeReport.compilerSourceMirror.source
  $spikeCases=@(
    @{name='two-generation';test='resident_keeper_launches_next_updater_outside_old_worker_job_without_breakaway'},
    @{name='keeper-loss';test='keeper_process_loss_kills_waiting_worker_without_recovery_or_limit_changes'}
  )
  if($BootstrapExclusion){$spikeCases=@(@{name='pinned-process-exclusion';exact='infrastructure::tests::pinned_process_requires_exact_live_identity_and_observes_owned_exit'})+$spikeCases}
  if($BridgeClosing){
    $spikeCases=@(@{name='bridge-closing-updater-build';closingBuild=$true},@{name='bridge-closing';closingProbe='supervisor::keeper_launch::creation::tests::native::bridge_abort_closing_reports_once_and_releases_entry_pins_on_normal_exit'})
    $env:WINBRIDGE_BRIDGE_CLOSING_NATIVE_PROOF=Join-Path $ReportDirectory 'bridge-closing-proof.json'
    $env:WINBRIDGE_BRIDGE_CLOSING_IMAGE=Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe'
  }elseif($BridgeAbort){
    $spikeCases=@(@{name='bridge-abort';probe='supervisor::keeper_launch::creation::tests::native::bridge_abort_intent_latches_only_original_peer_before_sql_without_replaying_authorization'})
    $env:WINBRIDGE_BRIDGE_ABORT_NATIVE_PROOF=Join-Path $ReportDirectory 'bridge-abort-proof.json'
  }elseif($BridgeEntry){
    $spikeCases=@(@{name='bridge-entry';probe='supervisor::keeper_launch::creation::tests::native::bridge_owner_entry_retains_original_pins_after_unknown_authorization_without_replay'})
    $env:WINBRIDGE_BRIDGE_ENTRY_NATIVE_PROOF=Join-Path $ReportDirectory 'bridge-entry-proof.json'
  }elseif($WorkerAuthorization){
    $spikeCases=@(@{name='worker-authorization';probe='supervisor::keeper_launch::creation::tests::native::original_worker_authorization_preserves_nonce_pins_after_lost_or_changed_reply'})
    $env:WINBRIDGE_WORKER_AUTHORIZATION_NATIVE_PROOF=Join-Path $ReportDirectory 'worker-authorization-proof.json'
  }
  if($KeeperCreation){
    $spikeCases=@(@{name='keeper-creation';probe='supervisor::keeper_launch::creation::tests::native::only_the_retained_created_child_can_attest_before_sql'})
    $env:WINBRIDGE_KEEPER_CREATION_NATIVE_PROOF=Join-Path $ReportDirectory 'keeper-creation-proof.json'
  }
  if($KeeperProbe){
    $spikeCases=@(@{name='keeper-probe';probe='supervisor::keeper_probe::tests::native::original_child_probe_uses_real_peer_and_exact_handles'})
    $env:WINBRIDGE_KEEPER_PROBE_NATIVE_PROOF=Join-Path $ReportDirectory 'keeper-probe-proof.json'
  }
  if($KeeperDiscovery){
    $env:WINBRIDGE_KEEPER_DISCOVERY_NATIVE_PROOF=Join-Path $ReportDirectory 'keeper-discovery-proof.json'
    $spikeCases=@(@{name='keeper-discovery';probe='supervisor::keeper_probe::discovery::tests::native::original_child_discovers_live_keeper_without_opening_updater_journal'})
  }
  if($SessionConfigs){
    $spikeCases=@(@{name='session-configs';sessionConfigs=$true;expectedTests=3})
  }
  if($FreshAdmission){
    Assert-SessionFile $Sdk25Updater
    if($Sdk25Sha256 -cnotmatch '^[0-9a-f]{64}$'){throw 'Explicit SDK25 image SHA required'}
    $sdk25Pin=[IO.File]::Open($Sdk25Updater,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
    if((Get-FileHash -LiteralPath $Sdk25Updater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $Sdk25Sha256){throw 'Retained SDK25 image changed'}
    $env:WINBRIDGE_SDK25_UPDATER=$Sdk25Updater
    $spikeCases=@(
      @{name='fresh-migration';migration=$true;expectedTests=7;expectedIgnored=1},
      @{name='fresh-admission';admission=$true;expectedTests=3},
      @{name='sdk25-refusal';updaterIgnored='journal::migrating_owner::tests::actual_sdk25_reader_refuses_the_migrated_schema_without_changing_it'}
    )
  }
  if($BootstrapSupport){
    $spikeCases=@(@{name='bootstrap-support-build';build=$true},@{name='bootstrap-support-model';supportModel=$true;expectedTests=4},@{name='bootstrap-support-cli';integration='bootstrap_support_cli';expectedTests=2})
  }
  if($BootstrapFiles){
    if([string]::IsNullOrEmpty($SourceArchiveName) -or $SourceArchiveName.Contains('/') -or $SourceArchiveName.Contains('\') -or $SourceArchiveName.Contains(':')){throw 'Exact source archive basename required'}
    $filesInput=Join-Path $work 'bootstrap-files-input.json'
    Write-NewJson $filesInput @{source=@{archiveName=$SourceArchiveName;archiveSha256=$SourceArchiveSha256;manifestSha256=$spikeReport.sourceManifestSha256;sourceCommit=$manifest.sourceCommit};candidate=(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe');proof=(Join-Path $ReportDirectory 'bootstrap-files-proof.json')}
    $env:WINBRIDGE_BOOTSTRAP_FILES_INPUT=$filesInput
    $spikeCases=@(@{name='bootstrap-files-build';build=$true},@{name='bootstrap-files';files='bootstrap::files::native::fresh_helper_and_config_pins_allow_only_the_intended_file_access'})
  }
  if($KeeperLaunchPrimitives){
    $spikeCases=@(
      @{name='dual-job-launch';exact='infrastructure::tests::keeper_launch_requires_two_existing_jobs_and_an_exact_local_parent'},
      @{name='predecessor-exit';updaterExact='runtime_replacement::physical::activation_files::activation_process::finalization::keeper::predecessor_tests::retained_predecessor_handle_rejects_live_missing_and_changed_exit_claims'}
    )
  }
  if($BootstrapSql){
    $spikeCases=@(@{name='bootstrap-sql';updaterExact='journal::activation_finalization::tests::keeper_tests::known_bootstrap_fact_requires_original_owner_root_and_unstarted_supervisor'})
  }
  if($StartupGuards){
    $spikeCases=@(@{name='startup-guards-build';build=$true},@{name='startup-guards';updaterExact='supervisor::tests::coherent_startup_snapshot_keeps_current_file_checks_and_rejects_mixed_scope'})
  }
  if($KeeperExit){
    $env:WINBRIDGE_KEEPER_EXIT_NATIVE_INPUT=Join-Path $work 'keeper-exit-input.json'
    Write-NewJson $env:WINBRIDGE_KEEPER_EXIT_NATIVE_INPUT @{root=$casesRoot;proof=(Join-Path $ReportDirectory 'keeper-exit-proof.json')}
    $spikeCases=@(
      @{name='dual-job-launch';exact='infrastructure::tests::keeper_launch_requires_two_existing_jobs_and_an_exact_local_parent'},
      @{name='keeper-exit';keeperExit='supervisor::keeper_control::exit_tests::keeper_exit_waits_for_known_successor_original_job_and_readers'}
    )
  }
  foreach($spikeCase in $spikeCases){
    $arguments=@()
    if(-not $spikeCase.ContainsKey('exact') -and -not $spikeCase.ContainsKey('updaterExact') -and -not $spikeCase.ContainsKey('keeperExit') -and -not $spikeCase.ContainsKey('probe') -and -not $BridgeClosing -and -not $BootstrapFiles -and -not $StartupGuards -and -not $BootstrapSupport -and -not $SessionConfigs -and -not $FreshAdmission){$arguments=@('test','-p','winbridge-platform','--lib','--locked','--offline','--','--exact',('lifetime_spike::'+$spikeCase.test),'--ignored','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('exact')){$arguments=@('test','-p','winbridge-platform','--lib','--locked','--offline','--','--exact',$spikeCase.exact,'--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('updaterExact')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$spikeCase.updaterExact,'--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('keeperExit')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$spikeCase.keeperExit,'--ignored','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('probe')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$spikeCase.probe,'--ignored','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('sessionConfigs')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','bootstrap::configs::tests::','--locked','--offline','--','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('supportModel')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','bootstrap_support::tests::','--locked','--offline','--','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('integration')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--test',$spikeCase.integration,'--locked','--offline','--','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('build')){$arguments=@('build','-p','winbridge-update','--features','bundled-sqlite','--bin','winbridge-update','--locked','--offline')}
    if($spikeCase.ContainsKey('files')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$spikeCase.files,'--ignored','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('migration')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','journal::migrating_owner::tests::','--locked','--offline','--','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('admission')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','journal::activation_finalization::tests::keeper_tests::bridge_admission_','--locked','--offline','--','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('updaterIgnored')){$arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$spikeCase.updaterIgnored,'--ignored','--test-threads=1','--nocapture')}
    if($spikeCase.ContainsKey('closingBuild')){$arguments=@('build','-p','winbridge-update','--features','winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation','--bin','winbridge-update','--locked','--offline')}
    if($spikeCase.ContainsKey('closingProbe')){$arguments=@('test','-p','winbridge-update','--features','winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation','--lib','--locked','--offline','--','--exact',$spikeCase.closingProbe,'--ignored','--test-threads=1','--nocapture')}
    $started=[DateTimeOffset]::UtcNow;$log=$spikeCase.name+'.log'
    Write-Output ("Lifetime OS experiment: "+$spikeCase.name+"; installed worker stays active; no windows or networking")
    & cargo @arguments 2>&1|Tee-Object -FilePath (Join-Path $ReportDirectory $log)|Out-Host
    $code=$LASTEXITCODE
    $spikeReport.commands+=@{executable='cargo';name=$spikeCase.name;arguments=$arguments;exitCode=$code;startedAt=$started.ToString('o');elapsedMs=[long]([DateTimeOffset]::UtcNow-$started).TotalMilliseconds;log=$log}
    if($code -ne 0){throw ('Lifetime experiment failed: '+$spikeCase.name+'; preserve original cases')}
    $text=Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw
    $expectedTests=if($spikeCase.ContainsKey('expectedTests')){[int]$spikeCase.expectedTests}else{1}
    $expectedIgnored=if($spikeCase.ContainsKey('expectedIgnored')){[int]$spikeCase.expectedIgnored}else{0}
    if(-not $spikeCase.ContainsKey('build') -and -not $spikeCase.ContainsKey('closingBuild') -and $text -notmatch ('test result: ok\. '+$expectedTests+' passed; 0 failed; '+$expectedIgnored+' ignored;')){throw 'Exact native experiment was not selected'}
    if($BootstrapFiles -and $spikeCase.ContainsKey('files')){Assert-SessionFile (Join-Path $ReportDirectory 'bootstrap-files-proof.json')}
    if($spikeCase.ContainsKey('keeperExit')){Assert-SessionFile (Join-Path $ReportDirectory 'keeper-exit-proof.json')}
    if($BridgeEntry){Assert-SessionFile $env:WINBRIDGE_BRIDGE_ENTRY_NATIVE_PROOF}
    if($BridgeClosing -and $spikeCase.ContainsKey('closingProbe')){Assert-SessionFile $env:WINBRIDGE_BRIDGE_CLOSING_NATIVE_PROOF}
    if($BridgeAbort){Assert-SessionFile $env:WINBRIDGE_BRIDGE_ABORT_NATIVE_PROOF}
    if($WorkerAuthorization){Assert-SessionFile $env:WINBRIDGE_WORKER_AUTHORIZATION_NATIVE_PROOF}
    if($KeeperCreation){Assert-SessionFile $env:WINBRIDGE_KEEPER_CREATION_NATIVE_PROOF}
    if($KeeperProbe){Assert-SessionFile $env:WINBRIDGE_KEEPER_PROBE_NATIVE_PROOF}
    if($KeeperDiscovery){Assert-SessionFile $env:WINBRIDGE_KEEPER_DISCOVERY_NATIVE_PROOF}
    if(-not $spikeCase.ContainsKey('exact') -and -not $BridgeClosing -and -not $BridgeAbort -and -not $BridgeEntry -and -not $WorkerAuthorization -and -not $KeeperCreation -and -not $KeeperProbe -and -not $KeeperDiscovery -and -not $BootstrapFiles -and -not $KeeperLaunchPrimitives -and -not $KeeperExit -and -not $BootstrapSql -and -not $StartupGuards -and -not $BootstrapSupport -and -not $SessionConfigs -and -not $FreshAdmission){Assert-SessionFile (Join-Path $casesRoot ($spikeCase.name+'/proof.json'))}
  }
  $spikeReport.passed=$true
} catch {$spikeReport.error=$_.Exception.Message}
finally {
  Set-Location -LiteralPath $location
  foreach($pin in $compilerSourcePins){$pin.Dispose()}
  if($sdk25Pin){$sdk25Pin.Dispose()}
  $env:WINBRIDGE_SDK25_UPDATER=$oldSdk25
  if($lease){$lease.Dispose()}
  $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:WINBRIDGE_LIFETIME_SPIKE_INPUT=$oldInput
  $env:WINBRIDGE_BRIDGE_CLOSING_NATIVE_PROOF=$oldClosingProof
  $env:WINBRIDGE_BRIDGE_CLOSING_IMAGE=$oldClosingImage
  $env:WINBRIDGE_WORKER_AUTHORIZATION_NATIVE_PROOF=$oldAuthorizationProof
  $env:WINBRIDGE_KEEPER_CREATION_NATIVE_PROOF=$oldCreationProof
  $env:WINBRIDGE_KEEPER_DISCOVERY_NATIVE_PROOF=$oldDiscoveryProof
  $env:TEMP=$oldTemp;$env:TMP=$oldTmp;$env:WINBRIDGE_KEEPER_PROBE_NATIVE_PROOF=$oldProbeProof;$env:WINBRIDGE_BOOTSTRAP_FILES_INPUT=$oldFilesInput;$env:WINBRIDGE_KEEPER_EXIT_NATIVE_INPUT=$oldExitInput
  [Console]::OutputEncoding=$oldEncoding;$OutputEncoding=$oldPipelineEncoding
  try { foreach($mode in @('two-generation','keeper-loss')){
    $directory=Join-Path $casesRoot $mode
    if(Test-Path -LiteralPath $directory -PathType Container){
      foreach($file in (Get-ChildItem -LiteralPath $directory -File)){
        $knownJson=@('metadata','task-domain','task-leaf','task','cancelled-task','old-worker','old-keeper','start-next','request-next','start-next-keeper','new-worker','new-keeper','survived','stop-old-worker','old-keeper-done','stop-new-worker','new-keeper-done','crash-old-keeper','proof')
        $knownNames=@($knownJson|ForEach-Object {$_.ToString()+'.json';$_.ToString()+'.json.ready'})
        $knownNames+=@('old-keeper','old-worker','new-keeper','new-worker','task')|ForEach-Object {$_.ToString()+'.stdout';$_.ToString()+'.stderr'}
        if($knownNames -cnotcontains $file.Name -or $file.Length -gt 65536){throw 'Unexpected diagnostic preserved locally'}
        Assert-SessionFile $file.FullName
        [IO.File]::Copy($file.FullName,(Join-Path $ReportDirectory ($mode+'-'+$file.Name)),$false)
      }
    }
  }} catch {$spikeReport.passed=$false;$spikeReport.error=([string]$spikeReport.error+'; diagnostic capture: '+$_.Exception.Message);Write-Output $spikeReport.error}
  $spikeReport.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace
  Write-NewJson (Join-Path $ReportDirectory 'report.json') $spikeReport
  $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
  Write-NewJson (Join-Path $ReportDirectory 'report.ready.json') @{schemaVersion=1;files=$files}
}
if(-not $spikeReport.passed){exit 1}
