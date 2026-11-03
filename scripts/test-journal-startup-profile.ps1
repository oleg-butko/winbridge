<# Historical SQLite timing on a NEW cold copy. Never opens archived SQLite.
   Optional owner comparison uses disposable backups only. No UI or network. #>
param(
  [Parameter(Mandatory)][string]$SourceDirectory,
  [Parameter(Mandatory)][string]$SourceArchiveSha256,
  [Parameter(Mandatory)][string]$ArchiveDirectory,
  [Parameter(Mandatory)][string]$ArchivePlanSha256,
  [Parameter(Mandatory)][string]$UpdateId,
  [Parameter(Mandatory)][string]$LaunchId,
  [Parameter(Mandatory)][string]$ValidationCacheDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory,
  [switch]$OwnerClaimComparison
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/test-activation-archive.ps1')
foreach($path in @($SourceDirectory,$ArchiveDirectory,$ValidationCacheDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
foreach($sha in @($SourceArchiveSha256,$ArchivePlanSha256)){if($sha -cnotmatch '^[0-9a-f]{64}$'){throw 'Pinned SHA required'}}
foreach($id in @($UpdateId,$LaunchId)){if($id -cnotmatch '^[0-9a-f-]{36}$' -or ([guid]$id).ToString() -cne $id){throw 'Canonical UUID required'}}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing report preserved'}
New-Item -ItemType Directory -Path $ReportDirectory|Out-Null
$source=[IO.Path]::GetFullPath($SourceDirectory);$work=Split-Path $source -Parent
$report=[ordered]@{schemaVersion=1;kind='journal_startup_profile';passed=$false;sourceArchiveSha256=$SourceArchiveSha256;archiveDirectory=$ArchiveDirectory;archivePlanSha256=$ArchivePlanSha256;updateId=$UpdateId;launchId=$LaunchId;writerOpened=$false;ownerCreated=$false;runtimeApplied=$false;installedRuntimeApplied=$false;networkStarted=$false;windowsOpened=$false;error=$null;commands=@();copiedFiles=@();storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace}}
if($OwnerClaimComparison){$report.kind='disposable_journal_owner_profile';$report.originalWriterOpened=$false;$report.originalOwnerCreated=$false;$report.disposableCopiesOnly=$true}
$pins=[Collections.Generic.List[IDisposable]]::new();$lease=$null;$chain=$null;$location=Get-Location
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldInput=$env:WINBRIDGE_JOURNAL_STARTUP_PROFILE
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
try{
  if($env:OS -cne 'Windows_NT' -or $report.storage.availableBytesBefore -lt 6GB){throw 'Windows and 6 GiB required; no cleanup'}
  $manifestPath=Join-Path $source 'winbridge-source-manifest.json';Assert-SessionFile $manifestPath
  $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
  if($manifest.schemaVersion -ne 1 -or $manifest.dirty){throw 'Clean source required'}
  foreach($f in $manifest.files){$path=Join-Path $source $f.path;Assert-SessionFile $path;if((Get-Item -LiteralPath $path).Length -ne $f.bytes -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $f.sha256){throw 'Source changed'}}
  $report.sourceCommit=$manifest.sourceCommit;$report.sourceManifestSha256=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
  $planPath=Join-Path $ArchiveDirectory 'plan.json';Assert-SessionFile $planPath
  if((Get-FileHash -LiteralPath $planPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ArchivePlanSha256){throw 'Archive plan changed'}
  $plan=Get-Content -LiteralPath $planPath -Raw|ConvertFrom-Json
  $complete=Get-Content -LiteralPath (Join-Path $ArchiveDirectory 'complete.json') -Raw|ConvertFrom-Json
  if($plan.kind -cne 'winbridge_test_runtime_archive' -or $plan.archiveDirectory -cne $ArchiveDirectory -or -not $complete.passed -or -not $complete.oldPathsNotRewritten -or $complete.planSha256 -cne $ArchivePlanSha256){throw 'Completed archive required'}
  $retiredPath=Join-Path $plan.binding.runDirectory 'runtime-retirement.json'
  if((Get-FileHash -LiteralPath $retiredPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $plan.retirementProofSha256){throw 'Retirement changed'}
  Assert-TestArchiveRetirement ([pscustomobject]@{binding=$plan.binding;markerSha256=$plan.markerSha256}) (Get-Content -LiteralPath $retiredPath -Raw|ConvertFrom-Json)
  Assert-TestArchiveNoProcesses (Get-ActivationTestLocalPath $plan.binding.runtimeDirectory)
  $updates=@(@($plan.entries|Where-Object {$_.name -ceq 'update'})[0].snapshot|Where-Object {$_.directory -and $_.path -cmatch '^[0-9a-f-]{36}$'}|ForEach-Object {$_.path})
  if($updates.Count -ne 2 -or $updates -cnotcontains $UpdateId){throw 'Exact two retained test roots required'}
  $previous=@($updates|Where-Object {$_ -cne $UpdateId})[0];$report.previousUpdateId=$previous
  $copy=Join-Path $work 'journal-read-copy';if(Test-Path -LiteralPath $copy){throw 'Existing diagnostic copy preserved'}
  New-Item -ItemType Directory -Path $copy|Out-Null
  $entries=@(@($plan.entries|Where-Object {$_.name -ceq 'update-state'})[0].snapshot)
  $state=Join-Path $ArchiveDirectory 'update-state';$chain=Open-TestArchiveDirectoryChain $state
  if($chain.identity -cne @($entries|Where-Object {$_.path -ceq ''})[0].identity){throw 'Archived directory identity changed'}
  $sources=@()
  foreach($entry in @($entries|Where-Object {$_.path -cin @('updates.sqlite','updates.sqlite-wal','updates.sqlite-shm')})){
    if($entry.directory -or $entry.bytes -gt 256MB){throw 'Invalid bounded SQLite entry'}
    $path=Join-Path $state $entry.path;Assert-SessionFile $path
    $stream=[IO.File]::Open($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read);$pins.Add($stream)
    if($stream.Length -ne $entry.bytes -or [WinBridgeTestArchiveV1]::Identity($stream.SafeFileHandle) -cne $entry.identity){throw 'Archived file identity/size changed'}
    $sha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($stream)).ToLowerInvariant();if($sha -cne $entry.sha256){throw 'Archived file content changed'}
    $sources+=@{stream=$stream;entry=$entry}
  }
  if(@($sources|Where-Object {$_.entry.path -ceq 'updates.sqlite'}).Count -ne 1){throw 'Cold database missing'}
  foreach($s in $sources){
    $s.stream.Position=0;$destination=[IO.File]::Open((Join-Path $copy $s.entry.path),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try{$s.stream.CopyTo($destination);$destination.Flush($true)}finally{$destination.Dispose()}
    $report.copiedFiles+=@{path=$s.entry.path;bytes=$s.entry.bytes;sha256=$s.entry.sha256;originalIdentity=$s.entry.identity}
  }
  $db=@($report.copiedFiles|Where-Object {$_.path -ceq 'updates.sqlite'})[0]
  $inputPath=Join-Path $work 'journal-startup-profile-input.json'
  $proofName=if($OwnerClaimComparison){'journal-owner-proof.json'}else{'journal-startup-proof.json'}
  Write-NewJson $inputPath @{schemaVersion=1;directory=$copy;databaseSha256=$db.sha256;updateId=$UpdateId;launchId=$LaunchId;previousUpdateId=$previous;proof=(Join-Path $ReportDirectory $proofName)}
  $env:WINBRIDGE_JOURNAL_STARTUP_PROFILE=$inputPath;$cacheLayout=Get-ValidationCompilerCacheLayout -Root $ValidationCacheDirectory -Initialize;$env:CARGO_TARGET_DIR=$cacheLayout.testTarget;Assert-WorkflowCachePath $env:CARGO_TARGET_DIR
  $lease=[IO.File]::Open($cacheLayout.testLock,[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
  $env:CARGO_INCREMENTAL='0';$env:TEMP=Join-Path $work 'journal-profile-temp';$env:TMP=$env:TEMP;New-Item -ItemType Directory -Path $env:TEMP|Out-Null
  Set-Location -LiteralPath $source
  $testName=if($OwnerClaimComparison){'journal::native_owner_profile::existing_owner_comparison_preserves_history_on_disposable_backups'}else{'journal::native_startup_profile::historical_journal_reads_keep_validation_without_owner_or_effects'}
  $arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact',$testName,'--ignored','--test-threads=1','--nocapture')
  if($OwnerClaimComparison){
    $guards=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','journal::existing_owner::tests::','--locked','--offline','--','--test-threads=1','--nocapture')
    $clock=[Diagnostics.Stopwatch]::StartNew();& cargo @guards 2>&1|Tee-Object -FilePath (Join-Path $ReportDirectory 'journal-owner-guards.log')|Out-Host
    $code=$LASTEXITCODE;$clock.Stop();$report.commands+=@{executable='cargo';arguments=$guards;exitCode=$code;elapsedMs=$clock.ElapsedMilliseconds;log='journal-owner-guards.log'}
    if($code -ne 0 -or (Get-Content -LiteralPath (Join-Path $ReportDirectory 'journal-owner-guards.log') -Raw) -notmatch 'test result: ok\. 8 passed; 0 failed; 0 ignored;'){throw 'Exact ownership guards failed or not selected'}
  }
  if($OwnerClaimComparison){$report.writerOpened=$true;$report.ownerCreated=$true}
  $clock=[Diagnostics.Stopwatch]::StartNew();& cargo @arguments 2>&1|Tee-Object -FilePath (Join-Path $ReportDirectory 'journal-startup.log')|Out-Host
  $code=$LASTEXITCODE;$clock.Stop();$report.commands+=@{executable='cargo';arguments=$arguments;exitCode=$code;elapsedMs=$clock.ElapsedMilliseconds;log='journal-startup.log'}
  if($code -ne 0 -or (Get-Content -LiteralPath (Join-Path $ReportDirectory 'journal-startup.log') -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){throw 'Exact readonly profile failed or not selected'}
  foreach($s in $sources){$s.stream.Position=0;if([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($s.stream)).ToLowerInvariant() -cne $s.entry.sha256){throw 'Original archive changed during profile'}}
  if((Get-FileHash -LiteralPath $planPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ArchivePlanSha256){throw 'Archive plan changed after profile'}
  [IO.File]::Copy($planPath,(Join-Path $ReportDirectory 'archive-plan.json'),$false)
  $report.passed=$true
}catch{$report.error=$_.Exception.Message;Write-Output $report.error}
finally{
  Set-Location -LiteralPath $location
  if($lease){$lease.Dispose()};foreach($pin in $pins){$pin.Dispose()};if($chain){foreach($pin in $chain.pins){$pin.Dispose()}}
  $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:WINBRIDGE_JOURNAL_STARTUP_PROFILE=$oldInput;$env:TEMP=$oldTemp;$env:TMP=$oldTmp
  $report.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace
  Write-NewJson (Join-Path $ReportDirectory 'report.json') $report
  $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
  Write-NewJson (Join-Path $ReportDirectory 'report.ready.json') @{schemaVersion=1;files=$files}
}
if(-not $report.passed){exit 1}
