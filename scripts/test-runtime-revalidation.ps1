<# Readonly timing on one completed owned-test archive. No worker/network/UI. #>
param(
  [Parameter(Mandatory)][string]$SourceDirectory,
  [Parameter(Mandatory)][string]$SourceArchiveSha256,
  [Parameter(Mandatory)][string]$ReferenceFile,
  [Parameter(Mandatory)][string]$ReferenceSha256,
  [Parameter(Mandatory)][string]$ValidationCacheDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
foreach($path in @($SourceDirectory,$ValidationCacheDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
foreach($sha in @($SourceArchiveSha256,$ReferenceSha256)){if($sha -cnotmatch '^[0-9a-f]{64}$'){throw 'Exact source/reference SHA required'}}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing result preserved'}
New-Item -ItemType Directory -Path $ReportDirectory|Out-Null
$source=[IO.Path]::GetFullPath($SourceDirectory);$work=Split-Path $source -Parent
$report=[ordered]@{schemaVersion=1;kind='runtime_revalidation_native_gate';platform='windows';passed=$false;sourceArchiveSha256=$SourceArchiveSha256;referenceSha256=$ReferenceSha256;runtimeApplied=$false;installedRuntimeApplied=$false;windowsOpened=$false;networkStarted=$false;error=$null;commands=@();storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace}}
$lease=$null;$location=Get-Location
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldInput=$env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
$oldEncoding=[Console]::OutputEncoding;$oldPipelineEncoding=$OutputEncoding
try {
  if($env:OS -cne 'Windows_NT' -or $report.storage.availableBytesBefore -lt 6GB){throw 'Windows and 6 GiB free required; no cleanup'}
  $manifestPath=Join-Path $source 'winbridge-source-manifest.json';Assert-SessionFile $manifestPath
  $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
  if($manifest.schemaVersion -ne 1 -or $manifest.dirty){throw 'Clean source manifest required'}
  foreach($f in $manifest.files){
    $path=Join-Path $source $f.path;Assert-SessionFile $path
    if((Get-Item -LiteralPath $path).Length -ne $f.bytes -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $f.sha256){throw "Source mismatch: $($f.path)"}
  }
  $report.sourceCommit=$manifest.sourceCommit
  $report.sourceManifestSha256=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
  Assert-SessionFile $ReferenceFile
  [IO.File]::Copy($ReferenceFile,(Join-Path $ReportDirectory 'reference.json'),$false)
  if((Get-FileHash -LiteralPath (Join-Path $ReportDirectory 'reference.json') -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ReferenceSha256){throw 'Archived runtime reference changed'}
  $reference=Get-Content -LiteralPath (Join-Path $ReportDirectory 'reference.json') -Raw|ConvertFrom-Json
  Assert-SessionDirectory $reference.archiveDirectory
  if((Split-Path $reference.archiveDirectory -Leaf) -cnotmatch '^runtime-archive-[0-9a-f-]{36}$'){throw 'Completed owned-test archive required'}
  foreach($entry in @(@{name='plan.json';sha=$reference.archivePlanSha256},@{name='winbridge-installed-set.json';sha=$reference.manifestSha256})){
    $path=Join-Path $reference.archiveDirectory $entry.name;Assert-SessionFile $path
    if((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha){throw 'Retained archive input changed'}
    $copy=Join-Path $ReportDirectory $(if($entry.name -ceq 'plan.json'){'archive-plan.json'}else{'runtime-manifest.json'})
    [IO.File]::Copy($path,$copy,$false)
    if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha){throw 'Retained archive metadata copy changed'}
  }
  $inputFile=Join-Path $work 'runtime-revalidation-input.json'
  Write-NewJson $inputFile @{schemaVersion=1;reference=$reference;proof=(Join-Path $ReportDirectory 'runtime-revalidation-proof.json')}
  $env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT=$inputFile
  $cacheLayout=Get-ValidationCompilerCacheLayout -Root $ValidationCacheDirectory -Initialize;$env:CARGO_TARGET_DIR=$cacheLayout.testTarget;Assert-WorkflowCachePath $env:CARGO_TARGET_DIR
  if(-not (Test-Path -LiteralPath $env:CARGO_TARGET_DIR -PathType Container)){throw 'Retained native cache required'}
  $lease=[IO.File]::Open($cacheLayout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
  $env:CARGO_INCREMENTAL='0';$env:TEMP=Join-Path $work 'runtime-revalidation-temp';$env:TMP=$env:TEMP
  New-Item -ItemType Directory -Path $env:TEMP|Out-Null
  [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$OutputEncoding=[Text.UTF8Encoding]::new($false)
  Set-Location -LiteralPath $source
  $arguments=@('test','-p','winbridge-update','--features','bundled-sqlite','--lib','--locked','--offline','--','--exact','installed_set::native_revalidation::archived_runtime_serial_and_parallel_keep_identical_full_content_checks','--ignored','--test-threads=1','--nocapture')
  $started=[DateTimeOffset]::UtcNow
  & cargo @arguments 2>&1|Tee-Object -FilePath (Join-Path $ReportDirectory 'runtime-revalidation.log')|Out-Host
  $code=$LASTEXITCODE
  $report.commands+=@{executable='cargo';arguments=$arguments;exitCode=$code;elapsedMs=[long]([DateTimeOffset]::UtcNow-$started).TotalMilliseconds;log='runtime-revalidation.log'}
  $log=Get-Content -LiteralPath (Join-Path $ReportDirectory 'runtime-revalidation.log') -Raw
  if($code -ne 0 -or $log -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){throw 'Exact native runtime experiment failed or was not selected'}
  Assert-SessionFile (Join-Path $ReportDirectory 'runtime-revalidation-proof.json')
  $report.passed=$true
} catch {$report.error=$_.Exception.Message;throw}
finally {
  Set-Location -LiteralPath $location
  if($lease){$lease.Dispose()}
  $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT=$oldInput
  $env:TEMP=$oldTemp;$env:TMP=$oldTmp
  [Console]::OutputEncoding=$oldEncoding;$OutputEncoding=$oldPipelineEncoding
  $report.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($source)).AvailableFreeSpace
  Write-NewJson (Join-Path $ReportDirectory 'report.json') $report
  $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
  Write-NewJson (Join-Path $ReportDirectory 'report.ready.json') @{schemaVersion=1;files=$files}
}
