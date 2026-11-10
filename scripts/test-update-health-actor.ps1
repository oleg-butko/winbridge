<#
.SYNOPSIS
Run the isolated full-candidate health actor gate; never install or open desktop.
#>
param(
  [Parameter(Mandatory)][string]$SourceDirectory,
  [Parameter(Mandatory)][string]$SourceArchiveSha256,
  [Parameter(Mandatory)][string]$TargetArchivePath,
  [Parameter(Mandatory)][string]$TargetArchiveSha256,
  [Parameter(Mandatory)][string]$ValidationCacheDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory,
  [switch]$DrainGate,
  [switch]$ShutdownMainGate,
  [switch]$ShutdownMainSupplemental,
  [switch]$FinalStateBackupGate,
  [switch]$FinalStateBackupFaults,
  [switch]$RuntimePreparationGate,
  [switch]$RuntimePreparationFaults,
  [switch]$RuntimeReplacementGate,
  [switch]$RuntimeReplacementFaults,
  [switch]$ActivationPreparationGate,
  [switch]$ActivationFilesGate,
  [switch]$ActivationProcessGate,
  [switch]$ActivationStateGate,
  [switch]$ActivationWriterGate,
  [switch]$ActivationServiceGate,
  [switch]$ActivationControllerGate,
  [switch]$ActivationLifetimeGate,
  [switch]$ActivationLifetimeReadyLossGate,
  [switch]$ResidentConnectionGate,
  [switch]$ActivationFinalizationGate,
  [switch]$KeeperRetirementGate,
  [switch]$NextBootstrapGate,
  [switch]$TwoGenerationsGate,
  [switch]$OriginalSessionGate,
  [switch]$OriginalSessionAdmittedGate,
  [switch]$OriginalSessionPreSqlGate,
  [switch]$OriginalSessionAdmittedPreSqlGate,
  [string]$OriginalSessionCandidateInput,
  [string]$OriginalSessionCandidateInputSha256,
  [string]$SecondTargetArchivePath,
  [string]$SecondTargetArchiveSha256,
  [string]$Worker17ReferenceSha256,
  [string]$Worker17Reference,
  [string]$FixtureInstanceId,
  [string]$FixtureControllerUrl,
  [string]$TestRuntimeDirectory = 'K:\_proj-26\winbridge\runtime-test',
  [string]$InstalledWorker = 'K:\_proj-26\winbridge\runtime\winbridge-worker.exe',
  [string]$MigrationReferenceFile,
  [string]$MigrationReferenceSha256,
  [string]$PreviousUpdaterExecutable,
  [string]$PreviousUpdaterSha256
)
$ErrorActionPreference='Stop'
$originalModes=@($OriginalSessionGate,$OriginalSessionAdmittedGate,$OriginalSessionPreSqlGate,$OriginalSessionAdmittedPreSqlGate | Where-Object {$_})
if($originalModes.Count -gt 1){throw 'Select exactly one original-session scenario'}
$originalPreSql=$OriginalSessionPreSqlGate -or $OriginalSessionAdmittedPreSqlGate
$originalAdmitted=$OriginalSessionAdmittedGate -or $OriginalSessionAdmittedPreSqlGate
if($originalPreSql -or $originalAdmitted){$OriginalSessionGate=$true}
$originalKind=if($originalPreSql){
  if($originalAdmitted){'original_session_admitted_pre_sql_parent5'}else{'original_session_pre_sql_parent5'}
}elseif($originalAdmitted){'original_session_admitted_parent5'}else{'original_session_parent5'}
if($OriginalSessionGate){
 if($TwoGenerationsGate -or $NextBootstrapGate -or $KeeperRetirementGate){throw 'Select original-session fixture explicitly'}
 if(-not $OriginalSessionCandidateInput -or $OriginalSessionCandidateInputSha256 -cnotmatch '^[0-9a-f]{64}$'){throw 'Pinned original-session candidate input required'}
 $KeeperRetirementGate=$true
}elseif($OriginalSessionCandidateInput -or $OriginalSessionCandidateInputSha256){throw 'Candidate26 input requires exact original-session mode'}
if($TwoGenerationsGate){if($NextBootstrapGate){throw 'Select Main33 explicitly'};$NextBootstrapGate=$true}
if(-not ($TwoGenerationsGate -or $OriginalSessionGate) -and ($SecondTargetArchivePath -or $SecondTargetArchiveSha256)){throw 'Third source requires explicit Main33 mode'}
if(($TwoGenerationsGate -or $OriginalSessionGate) -and (-not $SecondTargetArchivePath -or -not $SecondTargetArchiveSha256)){throw 'Main33 requires both third ZIP path and SHA256'}
if($NextBootstrapGate){if($KeeperRetirementGate){throw 'Select Main32 explicitly'};$KeeperRetirementGate=$true}
if($KeeperRetirementGate){if($ActivationFinalizationGate){throw 'Select Main31 explicitly'};$ActivationFinalizationGate=$true}
if($ActivationFinalizationGate){if($ResidentConnectionGate -or $ActivationLifetimeReadyLossGate -or $ActivationLifetimeGate -or $ActivationControllerGate -or $ActivationServiceGate){throw 'Select Main30 explicitly'};$ResidentConnectionGate=$true}
if($ResidentConnectionGate){if($ActivationLifetimeReadyLossGate -or $ActivationLifetimeGate -or $ActivationControllerGate -or $ActivationServiceGate){throw 'Select Main29 explicitly'};$ActivationLifetimeReadyLossGate=$true}
if($ActivationLifetimeReadyLossGate){if($ActivationLifetimeGate){throw 'Select Main28 explicitly'};$ActivationLifetimeGate=$true}
if($ActivationLifetimeGate){if($ActivationControllerGate -or $ActivationServiceGate){throw 'Select Main27 explicitly'};$ActivationControllerGate=$true}
if($ActivationControllerGate){if($ActivationServiceGate){throw 'Select Main25 or Main26 explicitly, not both'};$ActivationServiceGate=$true}
if([bool]$Worker17Reference -ne [bool]$Worker17ReferenceSha256){throw 'Retained worker17 reference requires both path and SHA256'}
if($ActivationServiceGate){if($ActivationWriterGate -or $ActivationStateGate -or $ActivationProcessGate -or $ActivationFilesGate -or $ActivationPreparationGate){throw 'Select one native gate mode'};$ActivationWriterGate=$true}
if($ActivationServiceGate -and ($FixtureInstanceId -cnotmatch '^[A-Za-z0-9_-]{1,64}$' -or $FixtureControllerUrl -cnotmatch '^ws://(?:[0-9]{1,3}\.){3}[0-9]{1,3}:1144/?$')){throw 'Predeclared isolated instance ID and literal private IPv4 controller1144 required; start that controller before this gate'}
if($ActivationWriterGate){if($ActivationStateGate -or $ActivationProcessGate -or $ActivationFilesGate -or $ActivationPreparationGate){throw 'Select one native gate mode'};$ActivationStateGate=$true}
if($ActivationStateGate){if($ActivationProcessGate -or $ActivationFilesGate -or $ActivationPreparationGate){throw 'Select one native gate mode'};$ActivationProcessGate=$true}
if($ActivationProcessGate){if($ActivationFilesGate -or $ActivationPreparationGate){throw 'Select one native gate mode'};$ActivationFilesGate=$true}
if($ActivationFilesGate){if($ActivationPreparationGate){throw 'Select one native gate mode'};$ActivationPreparationGate=$true}
if($ActivationPreparationGate){if($RuntimeReplacementGate -or $RuntimeReplacementFaults){throw 'Select one native gate mode'};$RuntimeReplacementGate=$true}
if($RuntimeReplacementFaults){if($RuntimeReplacementGate){throw 'Select one native gate mode'};$RuntimeReplacementGate=$true}
if($RuntimeReplacementGate){if($RuntimePreparationGate -or $RuntimePreparationFaults -or $DrainGate -or $ShutdownMainGate -or $ShutdownMainSupplemental -or $FinalStateBackupGate -or $FinalStateBackupFaults){throw 'Select one native gate mode'};$RuntimePreparationGate=$true}
if($RuntimePreparationFaults){if($RuntimePreparationGate){throw 'Select one native gate mode'};$RuntimePreparationGate=$true}
if($RuntimePreparationGate){if($DrainGate -or $ShutdownMainSupplemental -or $FinalStateBackupGate -or $FinalStateBackupFaults){throw 'Select one native gate mode'};$FinalStateBackupGate=$true}
if($FinalStateBackupFaults){if($DrainGate -or $ShutdownMainSupplemental -or $FinalStateBackupGate){throw 'Select one native gate mode'};$FinalStateBackupGate=$true}
if($ShutdownMainSupplemental){$ShutdownMainGate=$true}
if($FinalStateBackupGate){if($DrainGate -or $ShutdownMainSupplemental){throw 'Select one native gate mode'};$ShutdownMainGate=$true}
if($DrainGate -and $ShutdownMainGate){throw 'Select one native gate mode'}
Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
if($TwoGenerationsGate -or $OriginalSessionGate){. (Join-Path $PSScriptRoot 'lib/test-two-generations-profile.ps1')}
if($ActivationServiceGate){. (Join-Path $PSScriptRoot 'lib/test-activation-archive.ps1')}
foreach($path in @($SourceDirectory,$ValidationCacheDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
foreach($sha in @($SourceArchiveSha256,$TargetArchiveSha256)){if($sha -cnotmatch '^[0-9a-f]{64}$'){throw 'Exact source archive SHA required'}}
$source=[IO.Path]::GetFullPath($SourceDirectory)
$cache=[IO.Path]::GetFullPath($ValidationCacheDirectory)
$manifestPath=Join-Path $source 'winbridge-source-manifest.json'
$manifest=Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
if($manifest.dirty -or -not $manifest.includesBuiltUi){throw 'Clean exported source with built UI required'}
New-Item -ItemType Directory -Path $ReportDirectory -Force | Out-Null
$report=[ordered]@{schemaVersion=1;kind='candidate_health_native_gate';platform='windows';passed=$false;sourceCommit=$manifest.sourceCommit;sourceArchiveSha256=$SourceArchiveSha256;commands=@();runtimeApplied=$(if($RuntimeReplacementGate){$null}else{$false});installedRuntimeApplied=$false;windowsOpened=$false;error=$null;storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace}}
$oldOriginalPreflight=$env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT;$oldOriginalPreflightSha=$env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT_SHA256
$oldShutdownInput=$env:WINBRIDGE_SHUTDOWN_GATE_INPUT
$report.runtimeArchive=$null
$oldActivationInput=$env:WINBRIDGE_ACTIVATION_MIGRATION_INPUT
$oldWorkerMigrationInput=$env:WINBRIDGE_WRITER_WORKER_MIGRATION_INPUT
$oldAttributionMigrationInput=$env:WINBRIDGE_ATTRIBUTION_MIGRATION_INPUT
$oldPreviousUpdater=$env:WINBRIDGE_PREVIOUS_UPDATER10
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldInput=$env:WINBRIDGE_HEALTH_GATE_INPUT;$oldProof=$env:WINBRIDGE_HEALTH_GATE_PROOF
$oldConsoleEncoding=[Console]::OutputEncoding;$oldPipelineEncoding=$OutputEncoding
$oldTemp=$env:TEMP;$oldTmp=$env:TMP;$oldLocation=Get-Location
$oldParentPrefixExport=[Environment]::GetEnvironmentVariable('WINBRIDGE_PARENT_PREFIX_EXPORT_V1','Process')
if($TwoGenerationsGate -or $OriginalSessionGate){$env:WINBRIDGE_PARENT_PREFIX_EXPORT_V1='1'}else{[Environment]::SetEnvironmentVariable('WINBRIDGE_PARENT_PREFIX_EXPORT_V1',$null,'Process')}
$lease=$null;$compilerSourcePins=@();$activationReservation=$null
try {
  if($env:OS -cne 'Windows_NT' -or $report.storage.availableBytesBefore -lt 6GB){throw 'Windows local disk with at least 6 GiB required; no cleanup'}
  [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$OutputEncoding=[Text.UTF8Encoding]::new($false)
  foreach($f in $manifest.files){$p=Join-Path $source $f.path;Assert-SessionFile $p;if((Get-Item -LiteralPath $p).Length -ne $f.bytes -or (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() -cne $f.sha256){throw "Source manifest mismatch: $($f.path)"}}
  Assert-SessionFile $TargetArchivePath
  if((Get-FileHash -LiteralPath $TargetArchivePath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $TargetArchiveSha256){throw 'Target archive SHA mismatch'}
  $zip=[IO.Compression.ZipFile]::OpenRead($TargetArchivePath)
  try {
    $entry=$zip.GetEntry('winbridge/winbridge-source-manifest.json');if(-not $entry -or $entry.Length -gt 4MB){throw 'Bounded target source manifest required'}
    $stream=$entry.Open();$memory=[IO.MemoryStream]::new()
    try {$stream.CopyTo($memory);$bytes=$memory.ToArray()} finally {$stream.Dispose();$memory.Dispose()}
  } finally {$zip.Dispose()}
  $targetManifest=[Text.Encoding]::UTF8.GetString($bytes) | ConvertFrom-Json
  if($targetManifest.dirty -or -not $targetManifest.includesBuiltUi -or $targetManifest.sourceCommit -ceq $manifest.sourceCommit){throw 'Distinct clean target generation with built UI required'}
  $pin=@{archiveName=[IO.Path]::GetFileName($TargetArchivePath);archiveSha256=$TargetArchiveSha256;manifestSha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant();sourceCommit=$targetManifest.sourceCommit}
  if($TwoGenerationsGate -or $OriginalSessionGate){
    $secondPin=Get-Main33SecondSourcePin -ArchivePath $SecondTargetArchivePath -ArchiveSha256 $SecondTargetArchiveSha256 -ProducerCommit $manifest.sourceCommit -BaselinePin $pin
    $report.secondTarget=$secondPin;$report.productionAdmissionPassed=$false;$report.productionRefusalChecked=$false
  }
  if($ActivationControllerGate){
    # Distinct profiles Main26=19/21 and Main27=19/22, never inferred from proof.
    $checks=@(@{path='apps/worker/src/store.rs';pattern='(?m)^pub const JOURNAL_SCHEMA_VERSION: u32 = ([0-9]+);\r?$';version=19},@{path='apps/update/src/journal.rs';pattern='(?m)^pub const UPDATE_SCHEMA_VERSION: u32 = ([0-9]+);\r?$';version=$(if($NextBootstrapGate -or $OriginalSessionGate){25}elseif($KeeperRetirementGate){24}elseif($ActivationFinalizationGate){23}elseif($ActivationLifetimeGate){22}else{21})})
    $zip=[IO.Compression.ZipFile]::OpenRead($TargetArchivePath)
    try {
      foreach($check in $checks){
        $localText=[IO.File]::ReadAllText((Join-Path $source $check.path))
        $entry=$zip.GetEntry('winbridge/'+$check.path);if(-not $entry){throw 'Missing fixed Main26 SDK source'}
        $reader=[IO.StreamReader]::new($entry.Open());try{$targetText=$reader.ReadToEnd()}finally{$reader.Dispose()}
        foreach($text in @($localText,$targetText)){
          $found=[regex]::Matches($text,$check.pattern)
          if($found.Count -ne 1 -or [int]$found[0].Groups[1].Value -ne $check.version){throw 'Selected Main26/Main27 SDK differs before any build'}
        }
      }
    }finally{$zip.Dispose()}
    $report.profile=if($NextBootstrapGate -or $OriginalSessionGate){'worker19-updater25'}elseif($KeeperRetirementGate){'worker19-updater24'}elseif($ActivationFinalizationGate){'worker19-updater23'}elseif($ActivationLifetimeGate){'worker19-updater22'}else{'worker19-updater21'}
  }
  if($ActivationPreparationGate -and -not $ActivationServiceGate){
    Assert-SessionFile $MigrationReferenceFile
    if($MigrationReferenceSha256 -cnotmatch '^[0-9a-f]{64}$' -or (Get-FileHash -LiteralPath $MigrationReferenceFile -Algorithm SHA256).Hash.ToLowerInvariant() -cne $MigrationReferenceSha256){throw 'Pinned migration reference SHA required'}
    $reference=Get-Content -LiteralPath $MigrationReferenceFile -Raw|ConvertFrom-Json
    if($ActivationWriterGate){
      if($reference.kind -cne 'journal_writer_migration_reference' -or $reference.schemaVersion -ne 1 -or $reference.updater.kind -cne 'activation_schema18_reference' -or $reference.worker.kind -cne 'journal_schema16_reference'){throw 'Actual18 updater and actual16 worker references required'}
      $updaterReference=$reference.updater
      $workerMigrationInput=Join-Path (Split-Path $source -Parent) 'worker-journal-migration-input.json'
      Write-NewJson $workerMigrationInput @{root=(Join-Path (Split-Path $source -Parent) 'worker-journal-migration-case');reference=$reference.worker;proof=(Join-Path $ReportDirectory 'worker-journal-activation-migration-proof.json')}
      $env:WINBRIDGE_WRITER_WORKER_MIGRATION_INPUT=$workerMigrationInput
    } else {
      if($reference.kind -cne 'activation_schema17_reference' -or $reference.schemaVersion -ne 1){throw 'Unexpected activation migration reference'}
      $updaterReference=$reference
    }
    $migrationInput=Join-Path (Split-Path $source -Parent) 'activation-migration-input.json'
    Write-NewJson $migrationInput @{root=(Join-Path (Split-Path $source -Parent) 'activation-migration-case');reference=$updaterReference;proof=(Join-Path $ReportDirectory 'activation-migration-proof.json')}
    $env:WINBRIDGE_ACTIVATION_MIGRATION_INPUT=$migrationInput
    $report.migrationReferenceSha256=$MigrationReferenceSha256
  }
  $pwsh=(Get-Command pwsh.exe -ErrorAction Stop).Source
  $inputPath=Join-Path (Split-Path $source -Parent) 'health-input.json'
  if($DrainGate){
    Assert-SessionFile $PreviousUpdaterExecutable
    if($PreviousUpdaterSha256 -cnotmatch '^[0-9a-f]{64}$' -or (Get-FileHash -LiteralPath $PreviousUpdaterExecutable -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PreviousUpdaterSha256){throw 'Pinned schema10 updater reference required'}
    $env:WINBRIDGE_PREVIOUS_UPDATER10=[IO.Path]::GetFullPath($PreviousUpdaterExecutable)
    $report.kind='candidate_drain_native_gate'
  }
  Write-NewJson $inputPath @{schemaVersion=1;target=$pin;archive=[IO.Path]::GetFullPath($TargetArchivePath);powershell=$pwsh;validationCache=$cache;drainGate=[bool]$DrainGate}
  $report.target=$pin
  $cacheLayout=Get-ValidationCompilerCacheLayout -Root $cache -Initialize
  $env:CARGO_TARGET_DIR=$cacheLayout.testTarget
  $report.compilerCacheLayout=$cacheLayout
  $lock=$cacheLayout.testLock;Assert-SessionFile $lock
  $lease=[IO.File]::Open($lock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
  $report.compilerSourceMirror=Sync-ValidationBuildSource -Layout $cacheLayout -Role tests -SourceDirectory $source -Lease $lease -PinnedFiles ([ref]$compilerSourcePins)
  $buildSource=$report.compilerSourceMirror.source
  $env:CARGO_INCREMENTAL='0';$env:WINBRIDGE_HEALTH_GATE_INPUT=$inputPath;$env:WINBRIDGE_HEALTH_GATE_PROOF=Join-Path $ReportDirectory 'candidate-health-actor-proof.json'
  $env:TEMP=Join-Path (Split-Path $source -Parent) 'test-temp';$env:TMP=$env:TEMP;New-Item -ItemType Directory -Path $env:TEMP | Out-Null
  Set-Location -LiteralPath $buildSource
  $commands=@(
    @{name='health-rehearsal-entry';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--test','update_rehearsal','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-transition-fsm';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','driver_transition_proof','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-image-hash';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','marker_detection_never_shortcuts','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-atomic-parent';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','health_acceptance_hook','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-receipt-contract';arguments=@('test','-p','winbridge-protocol','--test','worker_update_receipt','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-supervisor-build';arguments=@('build','-p','winbridge-update','--features','bundled-sqlite','--locked','--offline')},
    @{name='health-worker-receipt';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','command_receipt_lookup','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-drain-capacity';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','drain_lets_accepted','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='health-full-pipeline';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','update_control::tests::health::health_actor_full_candidate_roundtrip','--locked','--offline','--','--exact','--ignored','--test-threads=1','--nocapture')}
  )
  if($DrainGate){
    $commands=@(
      @{name='drain-data-and-journal';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','drain','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='drain-v13-admission';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','candidate_drain_requires_health','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='drain-v12-worker-observation';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','drain_observation_preserves','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ShutdownMainGate){
    $report.kind=if($RuntimeReplacementFaults){'runtime_replacement_faults_native_gate'}elseif($RuntimeReplacementGate){'runtime_replacement_main_native_gate'}elseif($RuntimePreparationFaults){'runtime_preparation_faults_native_gate'}elseif($RuntimePreparationGate){'runtime_preparation_main_native_gate'}elseif($FinalStateBackupFaults){'state_backup_faults_native_gate'}elseif($FinalStateBackupGate){'state_backup_main_native_gate'}elseif($ShutdownMainSupplemental){'shutdown_main_supplemental_native_gate'}else{'shutdown_main_native_gate'}
    $caseRoot=Join-Path (Split-Path $source -Parent) 'shutdown-main-cases'
    New-Item -ItemType Directory -Path $caseRoot | Out-Null
    $oldStage=Join-Path (Split-Path $source -Parent) 'shutdown-old-set'
    $shutdownInput=Join-Path (Split-Path $source -Parent) 'shutdown-main-input.json'
    $shutdownArguments=@{root=$caseRoot;target=$pin;archive=[IO.Path]::GetFullPath($TargetArchivePath);oldImages=(Join-Path $oldStage 'payload');powershell=$pwsh;validationCache=$cache;supplemental=[bool]$ShutdownMainSupplemental;finalBackup=[bool]$FinalStateBackupGate;backupFaults=[bool]$FinalStateBackupFaults}
    if($RuntimePreparationGate){$shutdownArguments.runtimePreparation=$true}
    if($RuntimeReplacementGate){$shutdownArguments.runtimeReplacement=$true}
    if($ActivationPreparationGate){$shutdownArguments.activationPreparation=$true;$report.kind='activation_preparation_main_native_gate'}
    if($ActivationFilesGate){
      $validationSupervisor=Join-Path (Split-Path $source -Parent) 'activation-validation-updater.exe'
      $shutdownArguments.activationFiles=$true;$shutdownArguments.validationUpdater=$validationSupervisor
      $report.kind='activation_files_main_native_gate'
    }
    if($RuntimeReplacementFaults){$shutdownArguments.replacementFaults=$true;$shutdownArguments.validationUpdater=(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe')}
    if($RuntimePreparationFaults){$shutdownArguments.preparationFaults=$true;$shutdownArguments.validationUpdater=(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe')}
    if($ActivationProcessGate){$shutdownArguments.activationProcess=$true;$report.kind='activation_process_main_native_gate'}
    if($ActivationStateGate){$shutdownArguments.activationState=$true;$report.kind='activation_state_main_native_gate'}
    if($ActivationWriterGate){$shutdownArguments.activationWriter=$true;$report.kind='activation_writer_main_native_gate'}
    if($ActivationServiceGate){$shutdownArguments.activationService=$true;$shutdownArguments.controllerUrl=$FixtureControllerUrl;$shutdownArguments.instanceId=$FixtureInstanceId;$report.kind='activation_service_main_native_gate'}
    if($ActivationControllerGate){$shutdownArguments.activationController=$true;$report.kind='activation_controller_main_native_gate'}
    if($ActivationLifetimeGate){$shutdownArguments.activationLifetime=$true;$report.kind='activation_lifetime_main_native_gate'}
    if($ActivationLifetimeReadyLossGate){$shutdownArguments.lifetimeReadyLoss=$true;$report.kind='activation_lifetime_ready_loss_main_native_gate'}
    if($ResidentConnectionGate){$shutdownArguments.residentConnection=$true;$report.kind='activation_resident_main_native_gate'}
    if($ActivationFinalizationGate){$shutdownArguments.activationFinalization=$true;$report.kind='activation_finalization_main_native_gate'}
    if($KeeperRetirementGate){$shutdownArguments.keeperRetirement=$true;$report.kind='activation_keeper_main_native_gate'}
    if($NextBootstrapGate -or $OriginalSessionGate){$shutdownArguments.nextBootstrap=$true;$report.kind='activation_bootstrap_main_native_gate'}
    if($TwoGenerationsGate -or $OriginalSessionGate){
      $shutdownArguments.secondTarget=@{source=$secondPin;archive=[IO.Path]::GetFullPath($SecondTargetArchivePath)}
      $report.kind='activation_two_generations_main_native_gate'
      $refusalRoot=Join-Path (Split-Path $source -Parent) 'support-main-cases'
      New-Item -ItemType Directory -Path $refusalRoot|Out-Null
      $refusalInput=Join-Path (Split-Path $source -Parent) 'main33-production-refusal-input.json'
      Write-NewJson $refusalInput @{root=$refusalRoot;target=$secondPin;archive=[IO.Path]::GetFullPath($SecondTargetArchivePath);oldImages=(Join-Path $oldStage 'payload');powershell=$pwsh;validationCache=$cache;candidateSupport=$true;compatibleDrain=$true}
    }
    if($OriginalSessionGate){
      Assert-SessionFile $OriginalSessionCandidateInput
      $candidate=Get-Item -LiteralPath $OriginalSessionCandidateInput
      if($candidate.Length -gt 65536 -or (Get-FileHash -LiteralPath $candidate.FullName -Algorithm SHA256).Hash.ToLowerInvariant() -cne $OriginalSessionCandidateInputSha256){throw 'Candidate26 input changed/oversized'}
      $shutdownArguments.originalSession=Get-Content -Raw -LiteralPath $candidate.FullName|ConvertFrom-Json
      $modeProperty=$shutdownArguments.originalSession.PSObject.Properties['firstMode']
      $actualMode=if($modeProperty){$modeProperty.Value}else{'no_sql_attempt'}
      $expectedMode=if($originalAdmitted){'admitted_before_source'}else{'no_sql_attempt'}
      if($actualMode -isnot [string] -or $actualMode -cne $expectedMode){throw 'Candidate first mode differs from explicit selector'}
      $reentryProperty=$shutdownArguments.originalSession.PSObject.Properties['reentryMode']
      $actualReentry=if($reentryProperty){$reentryProperty.Value}else{'opening_conflict'}
      $expectedReentry=if($originalPreSql){'pre_sql_abort'}else{'opening_conflict'}
      if($actualReentry -isnot [string] -or $actualReentry -cne $expectedReentry){throw 'Candidate reentry mode differs from explicit selector'}
      $report.kind=$originalKind+'_native_gate'
      $report.originalSession=$shutdownArguments.originalSession
      $env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT=$candidate.FullName;$env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT_SHA256=$OriginalSessionCandidateInputSha256
    }
    if(-not $ActivationServiceGate){Write-NewJson $shutdownInput $shutdownArguments}
    $env:WINBRIDGE_SHUTDOWN_GATE_INPUT=$shutdownInput
    $mainTest=if($RuntimeReplacementFaults){'actual_main_preserves_replacement_faults_without_retry'}elseif($RuntimeReplacementGate){'actual_main_and_supervisor_replace_runtime_without_activation'}else{'actual_main_and_supervisor_confirm_exact_shutdown_without_runtime_replacement'}
    if($ActivationPreparationGate){$mainTest='actual_main_prepares_activation_without_launch_or_cold_adoption'}
    if($ActivationFilesGate){$mainTest='actual_main_binds_activation_files_without_launch_or_cold_adoption'}
    if($ActivationProcessGate){$mainTest='actual_main_launches_one_private_receiver_before_state_handoff'}
    if($ActivationStateGate){$mainTest='actual_main_hands_the_existing_state_to_the_same_private_receiver'}
    if($ActivationWriterGate){$mainTest='actual_main_activates_one_journal_writer_without_service_or_replay'}
    if($ActivationServiceGate){$mainTest='actual_main_activates_one_local_service_without_controller_or_replay'}
    if($ActivationControllerGate){$mainTest='actual_main_connects_same_verified_worker_to_controller_without_commit_or_replay'}
    if($ActivationLifetimeGate){$mainTest='actual_main_enters_same_child_lifetime_and_observes_after_original_deadline_without_replay'}
    if($ActivationLifetimeReadyLossGate){$mainTest='actual_main_reconciles_partial_lifetime_ready_after_original_deadline_without_replay'}
    if($ResidentConnectionGate){$mainTest='actual_main_observes_resident_connection_after_partial_ready_without_replay'}
    if($ActivationFinalizationGate){$mainTest='actual_main_finalizes_same_worker_after_lost_v8_reply_without_replay'}
    if($KeeperRetirementGate){$mainTest='actual_main_retires_coordinator_without_losing_worker_job_or_readers'}
    if($NextBootstrapGate){$mainTest='actual_active_worker_bootstraps_next_coordinator'}
    if($OriginalSessionGate){
      $mainTest=if($originalPreSql){
        if($originalAdmitted){'actual_parent5_original_session_closes_v2_before_sql_from_owner7'}else{'actual_parent5_original_session_closes_v2_before_sql_from_owner5'}
      }elseif($originalAdmitted){'actual_parent5_original_session_closes_admitted_v1_then_reenters_from_owner7'}else{'actual_parent5_original_session_aborts_before_sql_then_closes_migrated_reentry'}
    }
    if($TwoGenerationsGate){$mainTest='actual_active_worker_completes_two_isolated_native_update_generations'}
    # The Main fixture copies its supervisor from validationUpdater. Building a
    # validation test harness alone does not enable diagnostics in that process.
    $supervisorFeatures=if($ActivationFilesGate){'bundled-sqlite,update-validation'}else{'bundled-sqlite'}
    $commands=@(
      @{name='health-supervisor-build';arguments=@('build','-p','winbridge-update','--features',$supervisorFeatures,'--locked','--offline')},
      @{name='shutdown-old-real-set';executable=$pwsh;arguments=@('-NoProfile','-NonInteractive','-File',(Join-Path $source 'scripts/build-windows-update.ps1'),'-SourceDirectory',$source,'-ManifestSha256',(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant(),'-StagingDirectory',$oldStage,'-VerifierExecutable',(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe'),'-ValidationCacheDirectory',$cache)},
      @{name='shutdown-main-pipeline';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact',$mainTest,'--ignored','--test-threads=1','--nocapture')}
    )
    if($TwoGenerationsGate -or $OriginalSessionGate){
      $commands=@(
        @{name='main33-parent-prefix-metadata';executable=$pwsh;arguments=@('-NoProfile','-NonInteractive','-File',(Join-Path $source 'scripts/test-two-generations-profile.ps1'),'-WorkDirectory',(Join-Path (Split-Path $source -Parent) 'main33-prefix-metadata'))}
      )+@($commands | Where-Object {$_.name -cne 'shutdown-main-pipeline'})+@(
        @{name='main33-production-refusal';shutdownInput=$refusalInput;minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact','candidate_support::actual_main_blocks_incompatible_production_drain_before_worker_effects','--ignored','--test-threads=1','--nocapture')},
        @($commands | Where-Object {$_.name -ceq 'shutdown-main-pipeline'})[0]
      )
    }
    if($ActivationServiceGate){
      # Freeze the initial validation image AFTER ordinary old-role builds and
      # BEFORE creating config/manifest/journal. Cargo test uses exactly this binary.
      $commands=@($commands | Where-Object {$_.name -cne 'shutdown-main-pipeline'})+@(
        @{name='service-validation-worker-build';arguments=@('build','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--bin','winbridge-worker','--locked','--offline')},
        @{name='service-history-epoch-check';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact','activation_writer::local_service_history_hash_allows_only_the_exact_policy_owner_epoch','--test-threads=1','--nocapture')},
        @{name='service-cache-layout-check';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact','cached_build_links_are_not_runtime_image_permissions','--test-threads=1','--nocapture')},
        @($commands | Where-Object {$_.name -ceq 'shutdown-main-pipeline'})[0]
      )
    }
  }
  if($FinalStateBackupGate){
    $commands=@(
      @{name='backup-empty-wal-fingerprint';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','journal_fingerprint_allows_only_empty_wal_creation_and_detects_data_changes','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='backup-crash-observation';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','post_crash_observation_retries_only_transient_read_io','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='backup-data-and-ledger';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','state_backup','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='backup-sqlite-wal-and-pins';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','store::archive','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='backup-exact-entry';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--test','state_backup_export','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($RuntimePreparationGate){
    $commands=@(
      @{name='runtime-preparation-driver-and-ledger';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','runtime_preparation','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='runtime-preparation-directory-pins';arguments=@('test','-p','winbridge-platform','--lib','source_files::tests::directory_pin','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($RuntimeReplacementGate){
    $commands=@(
      @{name='runtime-replacement-observer-sharing';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','replacement::observer_reads_owned_file_without_weakening_owner','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='runtime-replacement-model-ledger-and-directory';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','runtime_replacement','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='runtime-replacement-original-custody';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','custody_busy_restores_same_arc','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='runtime-replacement-contract';arguments=@('test','-p','winbridge-protocol','--test','update_health','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  # Worker IPC fixtures launch this executable. Reused caches may still hold an
  # older updater that correctly refuses the freshly migrated journal.
  if($ActivationPreparationGate -and -not $ActivationServiceGate){
    $migrationTest=if($ActivationWriterGate){'activation_writer_migration'}else{'activation_migration'}
    $commands=@(
      @{name='activation-data-ledger';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','activation','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-contract';arguments=@('test','-p','winbridge-protocol','--test','update_activation_preparation','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-mailbox';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','activation_preparation_v20','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-actual-migration';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--test',$migrationTest,'--locked','--offline','--','--ignored','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationFilesGate){
    $commands=@(
      @{name='activation-files-primitives';arguments=@('test','-p','winbridge-platform','--lib','runtime_files::read_handoff::tests','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-marker-search';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','marker_detection_','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-files-contract';arguments=@('test','-p','winbridge-protocol','--test','update_activation_files','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-files-mailbox';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','activation_files_v21','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationProcessGate){
    $commands=@(
      @{name='activation-process-fixture-build';arguments=@('build','-p','winbridge-worker','--features','bundled-sqlite','--bin','winbridge-fixture','--locked','--offline')},
      @{name='activation-process-atomic-create';arguments=@('test','-p','winbridge-platform','--lib','windows_atomic::tests::atomic_argv_stdio_and_membership_before_resume','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='activation-process-contract';arguments=@('test','-p','winbridge-protocol','--test','update_activation_process','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-process-mailbox';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','activation_process_v22','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-process-owner-io';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','activation::owner_stack','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-process-owner-state';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','launch_actor_never_recreates','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationStateGate){
    $commands=@(
      @{name='activation-state-boundary-probes';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','validation::tests::state_','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-contract';arguments=@('test','-p','winbridge-protocol','--test','update_activation_state','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-mailbox';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','activation_state_v23','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-owner';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','state_actor_never_reconstructs','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-journal';arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','physical_journal_readonly','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-release';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','shutdown::state::handoff::tests','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='activation-state-original-pins';arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','shutdown::state::tests','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationWriterGate){
    $commands=@(
      @{name='writer-model-and-ledger';minimum=19;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','writer','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-worker-sql';minimum=11;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','store::activation::tests','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-existing-open';minimum=7;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','store::activation_open::tests','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-view-contract';minimum=2;arguments=@('test','-p','winbridge-protocol','--test','update_activation_writer_view','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-mailbox';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','activation_writer_v24','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-send-trace';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','writer_trace_is_create_new','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='writer-actual-worker-migration';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--test','journal_activation_migration','--locked','--offline','--','--ignored','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationServiceGate -and $Worker17ReferenceSha256){
    if(-not $Worker17Reference -or -not [IO.Path]::IsPathFullyQualified($Worker17Reference) -or
      [IO.Path]::GetFullPath($Worker17Reference).Equals([IO.Path]::GetFullPath($InstalledWorker),[StringComparison]::OrdinalIgnoreCase)){
      throw 'Explicit retained worker17 path required, separate from InstalledWorker'
    }
    Assert-SessionDirectory (Split-Path $Worker17Reference -Parent)
    Assert-SessionFile $Worker17Reference
    if($Worker17ReferenceSha256 -cnotmatch '^[0-9a-f]{64}$' -or (Get-FileHash -LiteralPath $Worker17Reference -Algorithm SHA256).Hash.ToLowerInvariant() -cne $Worker17ReferenceSha256){throw 'Exact released worker17 reference SHA required'}
    $attributionInput=Join-Path (Split-Path $source -Parent) 'attribution-migration-input.json'
    Write-NewJson $attributionInput @{root=(Join-Path (Split-Path $source -Parent) 'worker17-to19-cold');reference=$Worker17Reference;referenceSha256=$Worker17ReferenceSha256;powershell=$pwsh;proof=(Join-Path $ReportDirectory 'worker-journal-attribution-migration-proof.json')}
    $env:WINBRIDGE_ATTRIBUTION_MIGRATION_INPUT=$attributionInput
    $commands=@(@{name='worker17-to19-cold-migration';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','attribution_migration','--locked','--offline','--','--exact','actual_seventeen_history_migrates_to_nineteen_without_replay_or_old_worker_write','--ignored','--test-threads=1','--nocapture')})+$commands
    $report.worker17ReferenceSha256=$Worker17ReferenceSha256
    $report.worker17Reference=$Worker17Reference
  }
  if($ActivationServiceGate){
    $commands=@($commands | Where-Object {$_.name -cne 'writer-actual-worker-migration'})
    $report.migrationChecked=$false
    $report.migrationScope='Main25 only; retained19-to20/refusal is a separate required gate'
    if($ActivationControllerGate){$report.migrationScope='Main26 only; actual retained20-to21 copy migration is a separately verified gate'}
  }
  if($ActivationControllerGate){
    $commands=@(
      @{name='main-driver-owner-stack';minimum=2;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','update_control::validation::owner_stack::tests','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='controller-model-ledger';minimum=28;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','controller','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='controller-v26-mailbox';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','update_control::tests::activation_controller_v26_observes_but_never_starts_from_cold_history_or_old_contract','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='controller-view-contract';minimum=2;arguments=@('test','-p','winbridge-protocol','--test','update_activation_controller_view','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='controller-local-lifecycle';minimum=2;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite','--lib','store::activation_service_open::tests::controller','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationLifetimeGate){
    $report.migrationScope=if($ResidentConnectionGate){'Main29 readonly V7; retained21-to22 migration is separately verified'}elseif($ActivationLifetimeReadyLossGate){'Main28 partial Ready only; retained21-to22 migration is separately verified'}else{'Main27 lifetime only; retained21-to22 migration is separately verified'}
    $commands=@(
      @{name='lifetime-model-and-actor';minimum=12;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','lifetime','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='lifetime-v27-mailbox';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','update_control::tests::activation_lifetime_v27_observes_but_never_starts_from_cold_history_or_old_contract','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='lifetime-view-contract';minimum=2;arguments=@('test','-p','winbridge-protocol','--test','update_activation_lifetime_view','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationLifetimeReadyLossGate){
    $commands=@(
      @{name='lifetime-ready-loss-native-boundaries';minimum=5;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','lifetime_ready_loss','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ResidentConnectionGate){
    $commands=@(
      @{name='resident-model-and-actor';minimum=13;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','resident','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='resident-v28-mailbox';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','update_control::tests::resident_connection_v28_cannot_adopt_cold_history_or_change_legacy_views','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='resident-os-peer';minimum=1;arguments=@('test','-p','winbridge-transport','--lib','local_peer','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='resident-fixture-reply';minimum=3;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_activation_fixture_reply','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($ActivationFinalizationGate){
    $report.migrationScope='Main30 actual V8/Active confirmation; permanent keeper and next generation remain separate'
    $commands=@(
      @{name='finalization-model-ledger';minimum=24;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','finalization','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='finalization-v29-mailbox';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','update_control::tests::finalization_v29_cannot_adopt_saved_data_and_old_views_keep_their_shape','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='finalization-reply-budget';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','local_service::lifetime::finalization_reply_wait_tests::accepted_v8_reply_outlives_generic_ipc_deadline_without_a_second_delivery','--locked','--offline','--','--exact','--test-threads=1','--nocapture')},
      @{name='finalization-known-seal-bounds';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--lib','local_service::lifetime::finalization_mailbox::continuation_tests::','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($KeeperRetirementGate){
    $report.migrationScope='Main31 actual original keeper retirement and new OS owner; next-generation bootstrap remains separate'
    $commands=@(@{name='keeper-control-duplicates';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','supervisor::tests::supervisor_dispatch_preserves_duplicate_field_rejection_for_both_wire_contracts','--locked','--offline','--','--exact','--test-threads=1','--nocapture')})+$commands
    $commands=@(@{name='keeper-control-cold';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','supervisor::tests::keeper_control_rejects_cold_unbound_and_malformed_requests_without_retiring','--locked','--offline','--','--exact','--test-threads=1','--nocapture')})+$commands
  }
  if($NextBootstrapGate -or $OriginalSessionGate){
    $report.migrationScope='Main32 first real workflow/keeper plus actual next bootstrap; second full workflow remains separate'
    $commands=@(
      @{name='bootstrap-launch-guards';minimum=7;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','bootstrap::launch::tests::','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='bootstrap-diagnostics-retention';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','bootstrap::diagnostic_tests::','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='startup-existing-owner';minimum=8;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','journal::existing_owner::tests::','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='startup-coherent-snapshot';minimum=1;arguments=@('test','-p','winbridge-update','--features','bundled-sqlite,update-validation','--lib','supervisor::tests::coherent_startup_snapshot_','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  if($TwoGenerationsGate -or $OriginalSessionGate){
    $report.migrationScope='Main33 two isolated native-v13 cycles; separate production-v19 refusal; no public installation'
    $commands=@(
      @{name='main33-bootstrap-retirement';minimum=5;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_bootstrap_retirement','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='main33-isolated-support-profile';minimum=2;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_native_support','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='main33-generation-binding';minimum=4;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_fixture_context','--locked','--offline','--','--test-threads=1','--nocapture')},
      @{name='main33-process-queue';minimum=2;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','fixture_gate','--locked','--offline','--','--test-threads=1','--nocapture')}
    )+$commands
  }
  $commands=@($commands | Where-Object {$_.name -ceq 'health-supervisor-build'})+@($commands | Where-Object {$_.name -ceq 'activation-process-fixture-build'})+@($commands | Where-Object {$_.name -cne 'health-supervisor-build' -and $_.name -cne 'activation-process-fixture-build'})
  if($RuntimePreparationFaults -or $RuntimeReplacementFaults){
    $commands[0].arguments=@('build','-p','winbridge-update','--features','bundled-sqlite,update-validation','--locked','--offline')
  }
  Write-Output 'Health native timing scope: reported Cargo/test durations include nested work and are not additive'
  if($OriginalSessionGate){
    $policy=@{name='original-session-input-policy';minimum=21;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','resident_observation_retry','--test','original_session_dispatch','--test','original_session_phase','--test','retired_owner_probe','--test','fixture_export_policy','--test','keeper_prefix_projection','--test','original_session_signal','--test','original_session_fixture_input','--locked','--offline','--','--test-threads=1')}
    if($originalPreSql){
      $policy.arguments=@('test','--test','original_session_publication')+@($policy.arguments | Select-Object -Skip 1)
      $policy.minimum++
    }
    $preflight=@{name='original-session-candidate-preflight';minimum=1;arguments=@('test','-p','winbridge-worker','--features','bundled-sqlite,update-validation','--test','update_shutdown','--locked','--offline','--','--exact','original_session_candidate_is_pinned_before_runtime_reservation','--ignored','--test-threads=1','--nocapture')}
    $archivePolicy=@{name='original-session-archive-policy';executable=$pwsh;arguments=@('-NoProfile','-NonInteractive','-File',(Join-Path $PSScriptRoot 'test-original-session-archive.ps1'),'-WorkDirectory',(Join-Path (Split-Path $source -Parent) 'original-session-archive-policy'),'-Fixture',(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-fixture.exe'))}
    $retirementPolicy=@{name='original-session-retirement-metadata-policy';executable=$pwsh;arguments=@('-NoProfile','-NonInteractive','-File',(Join-Path $PSScriptRoot 'test-parent5-retirement-profile.ps1'))}
    $parent5Archive=@{name='original-session-parent5-archive-policy';executable=$pwsh;arguments=@('-NoProfile','-NonInteractive','-File',(Join-Path $PSScriptRoot 'test-original-session-archive.ps1'),'-WorkDirectory',(Join-Path (Split-Path $source -Parent) 'original-session-parent5-archive-policy'),'-Fixture',(Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-fixture.exe'),'-Parent5')}
    $commands=@($commands|Where-Object {$_.name -ceq 'health-supervisor-build'})+@($commands|Where-Object {$_.name -ceq 'activation-process-fixture-build'})+@($policy,$preflight,$retirementPolicy,$archivePolicy,$parent5Archive)+@($commands|Where-Object {$_.name -cnotin @('health-supervisor-build','activation-process-fixture-build')})
  }
  foreach($command in $commands){
    $log=$command.name+'.log';$arguments=$command.arguments
    $commandStarted=[DateTime]::UtcNow
    $commandTimer=[Diagnostics.Stopwatch]::StartNew()
    Write-Output "Health native gate: $($command.name); started $($commandStarted.ToString('o')); installed runtime remains active"
    $executable=if($command.ContainsKey('executable')){$command.executable}else{'cargo.exe'}
    $priorCommandShutdownInput=$env:WINBRIDGE_SHUTDOWN_GATE_INPUT
    try {
      if($command.ContainsKey('shutdownInput')){$env:WINBRIDGE_SHUTDOWN_GATE_INPUT=$command.shutdownInput}
      & $executable @arguments 2>&1 | Tee-Object -FilePath (Join-Path $ReportDirectory $log)
      $code=$LASTEXITCODE
    }finally{$env:WINBRIDGE_SHUTDOWN_GATE_INPUT=$priorCommandShutdownInput}
    $commandTimer.Stop()
    $text=Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw
    $cargoBuildMs=0.0;$testExecutionMs=0.0
    foreach($match in [regex]::Matches($text,'Finished [^\r\n]*? in (?:(\d+)m )?([0-9.]+)s')){
      $cargoBuildMs+=1000*(60*[double]::Parse(('0'+$match.Groups[1].Value),[Globalization.CultureInfo]::InvariantCulture)+[double]::Parse($match.Groups[2].Value,[Globalization.CultureInfo]::InvariantCulture))
    }
    foreach($match in [regex]::Matches($text,'test result: [^\r\n]*?finished in ([0-9.]+)s')){
      $testExecutionMs+=1000*[double]::Parse($match.Groups[1].Value,[Globalization.CultureInfo]::InvariantCulture)
    }
    $report.commands+=@{name=$command.name;arguments=$arguments;exitCode=$code;log=$log;startedAt=$commandStarted.ToString('o');elapsedMs=$commandTimer.ElapsedMilliseconds;cargoBuildMs=[long]$cargoBuildMs;testExecutionMs=[long]$testExecutionMs;reportedDurationsIncludeNestedWork=$true;reportedDurationsAreAdditive=$false}
    Write-Output "Health native timing: $($command.name); total $($commandTimer.ElapsedMilliseconds)ms; Cargo build $([long]$cargoBuildMs)ms; test bodies $([long]$testExecutionMs)ms; exit $code"
    $commandFailure=if($code -ne 0){"Health native command failed: $($command.name), exit $code; see $log"}else{$null}
    if($ActivationServiceGate -and $command.name -ceq 'shutdown-main-pipeline'){
      try {
        $retirement=Join-Path $caseRoot 'runtime-retirement.json'
        if(Test-Path -LiteralPath $retirement -PathType Leaf){
          $retirementSha=(Get-FileHash -LiteralPath $retirement -Algorithm SHA256).Hash.ToLowerInvariant()
          $archive=Archive-TestWorkerActivationRuntime -Reservation $activationReservation -RetirementProof $retirement -RetirementProofSha256 $retirementSha
          $report.runtimeArchive=$archive
          if($OriginalSessionGate){
            [IO.File]::Copy($retirement,(Join-Path $ReportDirectory 'runtime-retirement.json'),$false)
            foreach($name in @('plan.json','complete.json','slot-control.json')){
              [IO.File]::Copy((Join-Path $archive.directory $name),(Join-Path $ReportDirectory ('runtime-archive-'+$name)),$false)
            }
          }

        }else{throw 'Native retirement evidence missing; test slot preserved and blocked, no automatic new runtime'}
      }catch{if($commandFailure){throw ($commandFailure+'; retirement/archive failure: '+$_.Exception.Message)};throw}
    }
    if($commandFailure){throw $commandFailure}
    if(($TwoGenerationsGate -or $OriginalSessionGate) -and $command.name -ceq 'main33-production-refusal'){
      Copy-Main33PublicEvidence -Path (Join-Path $refusalRoot 'proof.json') -ReportDirectory $ReportDirectory -Name 'main33-production-refusal-proof.json'
      $report.productionRefusalChecked=$true
    }
    if($command.ContainsKey('minimum')){
      $counts=[regex]::Matches((Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw),'test result: ok\. ([0-9]+) passed; 0 failed;')
      $selected=0;foreach($count in $counts){$selected+=[int]$count.Groups[1].Value}
      if($selected -lt $command.minimum){throw "Required native tests were not selected: $($command.name)"}
    }
    if($ActivationServiceGate -and $command.name -ceq 'service-cache-layout-check'){
      $initialWorker=Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-worker.exe'
      $initialSha=(Get-FileHash -LiteralPath $initialWorker -Algorithm SHA256).Hash.ToLowerInvariant()
      $activationReservation=Open-TestWorkerActivationRuntime -Directory $TestRuntimeDirectory -InstalledWorker $InstalledWorker -Image $initialWorker -Sha256 $initialSha -RunDirectory $caseRoot -SourceCommit $manifest.sourceCommit -SourceManifestSha256 (Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
      $shutdownArguments.runtime=@{directory=$activationReservation.binding.runtimeDirectory;markerSha256=$activationReservation.markerSha256}
      Write-NewJson $shutdownInput $shutdownArguments
      $report.activationReservation=$activationReservation.binding
      $report.activationMarkerSha256=$activationReservation.markerSha256
      Release-TestWorkerActivationImagePin $activationReservation
    }
    if($ActivationFilesGate -and $command.name -ceq 'health-supervisor-build'){
      # Other cargo feature variants may replace debug/winbridge-update.exe.
      # Freeze this exact validation build before running those commands.
      $builtSupervisor=Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe'
      [IO.File]::Copy($builtSupervisor,$validationSupervisor,$false)
      $report.validationSupervisorSha256=(Get-FileHash -LiteralPath $validationSupervisor -Algorithm SHA256).Hash.ToLowerInvariant()
      if((Get-FileHash -LiteralPath $builtSupervisor -Algorithm SHA256).Hash.ToLowerInvariant() -cne $report.validationSupervisorSha256){throw 'Validation supervisor copy differs'}
    }
    if($RuntimePreparationGate -and $command.name -in @('runtime-preparation-driver-and-ledger','runtime-preparation-directory-pins')){
      $minimum=if($command.name -ceq 'runtime-preparation-driver-and-ledger'){16}else{1}
      $counts=[regex]::Matches((Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw),'test result: ok\. ([0-9]+) passed; 0 failed;')
      $passed=0;foreach($count in $counts){$passed+=[int]$count.Groups[1].Value}
      if($passed -lt $minimum){throw "Expected preparation tests were not selected: $($command.name)"}
    }
    if($RuntimeReplacementGate -and $command.name -like 'runtime-replacement-*'){
      $minimum=if($command.name -ceq 'runtime-replacement-model-ledger-and-directory'){15}elseif($command.name -ceq 'runtime-replacement-contract'){3}else{1}
      $counts=[regex]::Matches((Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw),'test result: ok\. ([0-9]+) passed; 0 failed;')
      $passed=0;foreach($count in $counts){$passed+=[int]$count.Groups[1].Value}
      if($passed -lt $minimum){throw "Expected replacement tests were not selected: $($command.name)"}
    }
  }
  if($ShutdownMainGate){[IO.File]::Copy((Join-Path $caseRoot 'proof.json'),$env:WINBRIDGE_HEALTH_GATE_PROOF,$false)}
  $proof=Get-Content -LiteralPath $env:WINBRIDGE_HEALTH_GATE_PROOF -Raw | ConvertFrom-Json
  $expectedKind=if($RuntimeReplacementFaults){'runtime_replacement_faults_native_proof'}elseif($RuntimeReplacementGate){'runtime_replacement_main_native_proof'}elseif($RuntimePreparationFaults){'runtime_preparation_faults_native_proof'}elseif($RuntimePreparationGate){'runtime_preparation_main_native_proof'}elseif($FinalStateBackupFaults){'state_backup_faults_native_proof'}elseif($FinalStateBackupGate){'state_backup_main_native_proof'}elseif($ShutdownMainSupplemental){'shutdown_main_supplemental_proof'}elseif($ShutdownMainGate){'shutdown_main_native_proof'}elseif($DrainGate){'candidate_drain_actor_proof'}else{'candidate_health_actor_proof'}
  if($ActivationPreparationGate){$expectedKind='activation_preparation_main_native_proof'}
  if($ActivationFilesGate){$expectedKind='activation_files_main_native_proof'}
  if($ActivationProcessGate){$expectedKind='activation_process_main_native_proof'}
  if($ActivationStateGate){$expectedKind='activation_state_main_native_proof'}
  if($ActivationWriterGate){$expectedKind='activation_writer_main_native_proof'}
  if($ActivationServiceGate){$expectedKind='activation_service_main_native_proof'}
  if($ActivationControllerGate){$expectedKind='activation_controller_main_native_proof'}
  if($ActivationLifetimeGate){$expectedKind='activation_lifetime_main_native_proof'}
  if($ActivationLifetimeReadyLossGate){$expectedKind='activation_lifetime_ready_loss_main_native_proof'}
  if($ResidentConnectionGate){$expectedKind='activation_resident_main_native_proof'}
  if($ActivationFinalizationGate){$expectedKind='activation_finalization_main_native_proof'}
  if($KeeperRetirementGate){$expectedKind='activation_keeper_main_native_proof'}
  if($NextBootstrapGate){$expectedKind='activation_bootstrap_main_native_proof'}
  if($OriginalSessionGate){$expectedKind=$originalKind+'_native_proof'}
  if($TwoGenerationsGate){$expectedKind='activation_two_generations_main_native_proof'}
  $expectedCases=if($RuntimeReplacementFaults){4}elseif($RuntimePreparationFaults){3}elseif($FinalStateBackupFaults){4}elseif($FinalStateBackupGate){1}elseif($ShutdownMainSupplemental){2}else{4}
  $expectedRuntimeApplied=if($RuntimeReplacementFaults){$null}else{[bool]$RuntimeReplacementGate}
  if($proof.kind -cne $expectedKind -or $proof.passed -ne $true -or $proof.runtimeApplied -ne $expectedRuntimeApplied -or $proof.windowsOpened -ne $false -or $proof.cases.Count -ne $expectedCases){throw 'Actual health actor proof incomplete'}
  if($RuntimeReplacementGate){if($proof.installedRuntimeApplied -ne $false){throw 'Installed runtime must remain unchanged'};$report.runtimeApplied=$proof.runtimeApplied}
  $report.passed=$true
} catch {$report.error=$_.Exception.Message;Write-Output ("Health gate failed: "+$report.error)} finally {
  try { if($ShutdownMainGate -and (Get-Variable caseRoot -ErrorAction SilentlyContinue)){
    foreach($caseName in @('None','LostAck','DelayedReply','ReceiptWriteDenied','DelayedInstanceLock','SupervisorCrashBeforeExit','None-ExistingDestination','None-ExitAfterCopy','None-WrongInputReport','None-HoldBeforeCopy','None-PreparationExistingDirectory','None-PreparationChangedCandidate','None-PreparationHoldBeforeReceipt','None-ReplacementExistingDirectory','None-ReplacementLockedOldFile','None-ReplacementReceiptWriteDenied','None-ReplacementHoldBeforeReceipt')){
      $caseDirectory=Join-Path $caseRoot $caseName
      foreach($logName in @('stdout.log','stderr.log','validation-error.json','final-backup-observed.json','lock-helper-stdout.log','lock-helper-stderr.log','backup-helper-fault.json','backup-helper-held.json','pre-crash-proof.json','bootstrap-observed.json','bootstrap-complete.json','original-session-observed.json','original-activation-jobs.json','original-activation-jobs.ready','original-roots-before.json','original-worker-rows-before.json','activation-process-creating.json','activation-process-created.json','activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json')){
        $path=Join-Path $caseDirectory $logName
        if(Test-Path -LiteralPath $path -PathType Leaf){[IO.File]::Copy($path,(Join-Path $ReportDirectory ($caseName+'-'+$logName)),$false)}
      }
      $saved=Join-Path $caseDirectory 'supervisor.json'
      if(Test-Path -LiteralPath $saved -PathType Leaf){
        $sup=Get-Content -LiteralPath $saved -Raw | ConvertFrom-Json
        $updateId=$sup.spec.updateId
        if($updateId -cmatch '^[0-9a-f-]{36}$'){
          $diagnosticRuntime=Join-Path $caseDirectory 'runtime'
          if($ActivationServiceGate -and $report.runtimeArchive){$diagnosticRuntime=$report.runtimeArchive.directory}
          elseif($ActivationServiceGate -and $activationReservation){$diagnosticRuntime=$activationReservation.binding.runtimeDirectory}
          if($ActivationServiceGate){
            foreach($traceName in @('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json','lifetime-ready-loss-validation.json','activation-lifetime-ready-body-loss.json')){
              $trace=Join-Path $diagnosticRuntime ('update/'+$updateId+'/'+$traceName)
              if(Test-Path -LiteralPath $trace -PathType Leaf){[IO.File]::Copy($trace,(Join-Path $ReportDirectory ($caseName+'-'+$traceName)),$false)}
            }
          }
          $path=Join-Path $diagnosticRuntime ('update/'+$updateId+'/supervisor/stderr.log')
          if(Test-Path -LiteralPath $path -PathType Leaf){[IO.File]::Copy($path,(Join-Path $ReportDirectory ($caseName+'-supervisor-stderr.log')),$false)}
          if($NextBootstrapGate -or $OriginalSessionGate){
            # The next coordinator has its own sibling update ID. Scanning
            # only the first update silently loses its startup failure log.
            $diagnostics=@(Get-ChildItem -LiteralPath (Join-Path $diagnosticRuntime 'update') -Recurse -File | Where-Object {$_.Name -like '*stderr*.log' -or $_.Name -like '*stdout*.log'} | Sort-Object FullName)
            if($diagnostics.Count -gt 64){throw 'Too many bootstrap diagnostic logs; preserved locally'}
            $index=0
            foreach($diagnostic in $diagnostics){
              Assert-SessionFile $diagnostic.FullName
              if($diagnostic.Length -gt 8MB){throw 'Oversized bootstrap diagnostic log; preserved locally'}
              [IO.File]::Copy($diagnostic.FullName,(Join-Path $ReportDirectory ($caseName+'-bootstrap-diag-'+$index+'-'+$diagnostic.Name)),$false)
              $index++
            }
          }
          if($OriginalSessionGate){
            $phaseRoot=Join-Path $caseDirectory 'bootstrap-fixture'
            $originalFiles=@('original-trigger.result.json','original-trigger.result.ready.json')
            if($originalPreSql){
              $originalFiles+=@('original-trigger.json','original-trigger.ready','original-trigger.v2-child-pinned.ready','original-trigger.v2-pre-sql-receiver.ready')
            }
            foreach($file in @(Get-ChildItem -LiteralPath $phaseRoot -File | Where-Object {$_.Name -like 'original-trigger.phase-*.json' -or $_.Name -cin $originalFiles})){
              Assert-SessionFile $file.FullName
              if($file.Length -gt 256KB){throw 'Oversized original-session public evidence'}
              [IO.File]::Copy($file.FullName,(Join-Path $ReportDirectory ('original-session-'+$file.Name)),$false)
            }
            $bridgeRoot=Join-Path $diagnosticRuntime 'update-bridge'
            $logs=@(if(Test-Path -LiteralPath $bridgeRoot){Get-ChildItem -LiteralPath $bridgeRoot -Recurse -File | Where-Object {$_.Name -in @('stdout.log','stderr.log')} | Sort-Object FullName})
            if($report.passed -and $logs.Count -ne 4){throw 'Expected exact two child output pairs'}
            $i=0;foreach($file in $logs){Assert-SessionFile $file.FullName;if($file.Length -gt 8MB){throw 'Oversized original child output'};[IO.File]::Copy($file.FullName,(Join-Path $ReportDirectory ('original-child-'+$i+'-'+$file.Name)),$false);$i++}
          }
          if($TwoGenerationsGate -or $OriginalSessionGate){Export-Main33PublicEvidence -CaseDirectory $caseDirectory -DiagnosticRuntime $diagnosticRuntime -ReportDirectory $ReportDirectory -AllowIncomplete:$(-not $report.passed)}
        }
      }
    }
  }
  if($ActivationWriterGate){
    foreach($name in @('old16-worker-stdout.log','old16-worker-stderr.log')){
      $path=Join-Path (Split-Path $source -Parent) ('worker-journal-migration-case/'+$name)
      if(Test-Path -LiteralPath $path -PathType Leaf){[IO.File]::Copy($path,(Join-Path $ReportDirectory ('migration-'+$name)),$false)}
    }
  }
  } catch {
    if($TwoGenerationsGate -or $OriginalSessionGate){$report.passed=$false;$report.error=([string]$report.error+'; Required Main33 export failed: '+$_.Exception.Message)}
    Write-Output ('Case diagnostic export failed: '+$_.Exception.Message)
  }
  $report.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace
  if($activationReservation){Close-TestWorkerActivationRuntime $activationReservation}
  foreach($pin in $compilerSourcePins){$pin.Dispose()}
  if($lease){$lease.Dispose()}
  [Environment]::SetEnvironmentVariable('WINBRIDGE_PARENT_PREFIX_EXPORT_V1',$oldParentPrefixExport,'Process')
  $env:WINBRIDGE_SHUTDOWN_GATE_INPUT=$oldShutdownInput
  $env:WINBRIDGE_ACTIVATION_MIGRATION_INPUT=$oldActivationInput
  $env:WINBRIDGE_WRITER_WORKER_MIGRATION_INPUT=$oldWorkerMigrationInput
  $env:WINBRIDGE_ATTRIBUTION_MIGRATION_INPUT=$oldAttributionMigrationInput
  $env:WINBRIDGE_PREVIOUS_UPDATER10=$oldPreviousUpdater;$env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:WINBRIDGE_HEALTH_GATE_INPUT=$oldInput;$env:WINBRIDGE_HEALTH_GATE_PROOF=$oldProof;$env:TEMP=$oldTemp;$env:TMP=$oldTmp
  $env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT=$oldOriginalPreflight;$env:WINBRIDGE_ORIGINAL_CANDIDATE_PREFLIGHT_SHA256=$oldOriginalPreflightSha
  [Console]::OutputEncoding=$oldConsoleEncoding;$OutputEncoding=$oldPipelineEncoding
  Set-Location -LiteralPath $oldLocation
  Write-NewJson (Join-Path $ReportDirectory 'report.json') $report
  $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File | Sort-Object Name | ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
  Write-NewJson (Join-Path $ReportDirectory 'report.ready.json') @{schemaVersion=1;files=$files}
}
if(-not $report.passed){exit 1}
