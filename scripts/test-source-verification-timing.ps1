<# Full-content A/B verification of one retained source tree. Local-only: no
   service/owner/journal/network/UI, no writes to the reference or runtime. #>
param(
  [Parameter(Mandatory)][string]$SourceDirectory,
  [Parameter(Mandatory)][string]$SourceArchiveSha256,
  [Parameter(Mandatory)][string]$ReferenceUpdater,
  [Parameter(Mandatory)][string]$ReferenceUpdaterSha256,
  [Parameter(Mandatory)][string]$ReferenceSource,
  [Parameter(Mandatory)][string]$ReferenceManifestSha256,
  [Parameter(Mandatory)][string]$ValidationCacheDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory,
  [switch]$IncludeBreakdown
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
foreach($path in @($SourceDirectory,$ReferenceSource,$ValidationCacheDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
foreach($sha in @($SourceArchiveSha256,$ReferenceUpdaterSha256,$ReferenceManifestSha256)){if($sha -cnotmatch '^[0-9a-f]{64}$'){throw 'Exact SHA-256 required'}}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing report preserved'}
New-Item -ItemType Directory -Path $ReportDirectory|Out-Null
$source=[IO.Path]::GetFullPath($SourceDirectory);$work=Split-Path $source -Parent
$report=[ordered]@{schemaVersion=1;kind='source_verification_timing';passed=$false;sourceArchiveSha256=$SourceArchiveSha256;referenceUpdater=$ReferenceUpdater;referenceUpdaterSha256=$ReferenceUpdaterSha256;referenceSource=$ReferenceSource;referenceManifestSha256=$ReferenceManifestSha256;runtimeApplied=$false;installedRuntimeApplied=$false;networkStarted=$false;windowsOpened=$false;commands=@();samples=@();error=$null;storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace}}
$lease=$null;$referencePin=$null;$location=Get-Location
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
function Assert-Hash([string]$Path,[string]$Expected){
  Assert-SessionFile $Path
  if((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $Expected){throw "Input changed: $Path"}
}
try{
  if($env:OS -cne 'Windows_NT' -or $report.storage.availableBytesBefore -lt 6GB){throw 'Windows and 6 GiB required; no cleanup'}
  $manifestPath=Join-Path $source 'winbridge-source-manifest.json';Assert-SessionFile $manifestPath
  $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
  if($manifest.schemaVersion -ne 1 -or $manifest.dirty){throw 'Clean manifest required'}
  foreach($f in $manifest.files){$path=Join-Path $source $f.path;Assert-Hash $path $f.sha256;if((Get-Item -LiteralPath $path).Length -ne $f.bytes){throw 'Source size changed'}}
  $report.sourceCommit=$manifest.sourceCommit
  $report.sourceManifestSha256=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
  Assert-Hash (Join-Path $ReferenceSource 'winbridge-source-manifest.json') $ReferenceManifestSha256
  Assert-Hash $ReferenceUpdater $ReferenceUpdaterSha256
  $referencePin=[IO.File]::Open($ReferenceUpdater,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
  $cacheLayout=Get-ValidationCompilerCacheLayout -Root $ValidationCacheDirectory -Initialize;$env:CARGO_TARGET_DIR=$cacheLayout.testTarget;Assert-WorkflowCachePath $env:CARGO_TARGET_DIR
  if(-not(Test-Path -LiteralPath $env:CARGO_TARGET_DIR -PathType Container)){throw 'Existing owned build cache required'}
  $lease=[IO.File]::Open($cacheLayout.testLock,[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
  $env:CARGO_INCREMENTAL='0';$env:TEMP=Join-Path $work 'source-verify-temp';$env:TMP=$env:TEMP
  New-Item -ItemType Directory -Path $env:TEMP|Out-Null
  Set-Location -LiteralPath $source
  foreach($command in @(
    @{name='source-guards';arguments=@('test','-p','winbridge-workspace-sync','--lib','source_tree::hashing::tests::','--locked','--offline','--','--test-threads=1','--nocapture')},
    @{name='updater-build';arguments=@('build','-p','winbridge-update','--features','bundled-sqlite','--bin','winbridge-update','--locked','--offline')}
  )){
    $clock=[Diagnostics.Stopwatch]::StartNew();$arguments=$command.arguments;$log=$command.name+'.log'
    & cargo @arguments 2>&1|Tee-Object -FilePath (Join-Path $ReportDirectory $log)|Out-Host
    $code=$LASTEXITCODE;$clock.Stop()
    $report.commands+=@{executable='cargo';name=$command.name;arguments=$arguments;exitCode=$code;elapsedMs=$clock.ElapsedMilliseconds;log=$log}
    if($code -ne 0){throw 'Cargo command failed'}
    if($command.name -ceq 'source-guards' -and (Get-Content -LiteralPath (Join-Path $ReportDirectory $log) -Raw) -notmatch 'test result: ok\. 3 passed; 0 failed; 0 ignored;'){throw 'All Windows source guards required'}
  }
  $candidate=Join-Path $env:CARGO_TARGET_DIR 'debug/winbridge-update.exe';Assert-SessionFile $candidate
  $report.candidateSha256=(Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash.ToLowerInvariant()
  $build=@(& $candidate --build-info) -join "`n";if($LASTEXITCODE -ne 0){throw 'Candidate identity query failed'}
  $report.candidateBuild=$build|ConvertFrom-Json
  if($report.candidateBuild.sourceCommit -cne $report.sourceCommit -or $report.candidateBuild.sourceDirty -or $report.candidateBuild.sourceManifestSha256 -cne $report.sourceManifestSha256){throw 'Candidate build identity differs'}
  $referenceResult=$null;$ordinal=0
  foreach($arm in @('A','B','A','B','B','A','A','B')){
    $exe=if($arm -ceq 'A'){$ReferenceUpdater}else{$candidate}
    $clock=[Diagnostics.Stopwatch]::StartNew()
    $text=@(& $exe verify-source $ReferenceSource $ReferenceManifestSha256) -join "`n"
    $code=$LASTEXITCODE;$clock.Stop();if($code -ne 0){throw 'Full source verification failed'}
    $result=$text|ConvertFrom-Json
    if($null -eq $referenceResult){$referenceResult=$text}
    if($text -cne $referenceResult -or $result.manifestSha256 -cne $ReferenceManifestSha256 -or -not $result.readOnly){throw 'A/B verified contents differ'}
    $report.samples+=@{arm=$arm;warmup=($ordinal -lt 2);elapsedMs=$clock.ElapsedMilliseconds;executable=$exe;arguments=@('verify-source',$ReferenceSource,$ReferenceManifestSha256);result=$result}
    Write-Output ('Source verification sample {0}/8: arm={1}, warmup={2}, elapsedMs={3}, files={4}' -f ($ordinal+1),$arm,($ordinal -lt 2),$clock.ElapsedMilliseconds,$result.fileCount)
    $ordinal++
  }
  if($IncludeBreakdown){
    $arguments=@('verify-source-timing',$ReferenceSource,$ReferenceManifestSha256)
    $text=@(& $candidate @arguments) -join "`n";$code=$LASTEXITCODE
    $report.includeBreakdown=$true
    $report.breakdownCommand=@{executable=$candidate;arguments=$arguments;exitCode=$code}
    $breakdown=$text|ConvertFrom-Json
    Write-NewJson (Join-Path $ReportDirectory 'source-breakdown.json') $breakdown
    if($code -ne 0 -or -not $breakdown.passed -or $breakdown.error -or -not $breakdown.readOnly -or ($breakdown.verified|ConvertTo-Json -Depth 10 -Compress) -cne ($result|ConvertTo-Json -Depth 10 -Compress)){throw 'Source breakdown failed or changed verified contents'}
  }
  Assert-Hash $candidate $report.candidateSha256
  Assert-Hash $ReferenceUpdater $ReferenceUpdaterSha256
  Assert-Hash (Join-Path $ReferenceSource 'winbridge-source-manifest.json') $ReferenceManifestSha256
  $report.passed=$true
}catch{$report.error=$_.Exception.Message;Write-Output $report.error}
finally{
  Set-Location -LiteralPath $location
  if($referencePin){$referencePin.Dispose()};if($lease){$lease.Dispose()}
  $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:TEMP=$oldTemp;$env:TMP=$oldTmp
  $report.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace
  Write-NewJson (Join-Path $ReportDirectory 'report.json') $report
  $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
  Write-NewJson (Join-Path $ReportDirectory 'report.ready.json') @{schemaVersion=1;files=$files}
}
if(-not $report.passed){exit 1}
