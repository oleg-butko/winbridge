<# Isolated OS experiment, not an updater-dev/full admission or install proof.
   Keeps every native image/context. No GUI, network or resumed process. #>
param(
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$CacheRoot='K:\_proj-26\winbridge\cache\validation-v1'
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
foreach($path in @($SourceDirectory,$ReportDirectory,$CacheRoot)){Assert-WorkflowCachePath $path}
if($env:OS -cne 'Windows_NT' -or [IO.DriveInfo]::new('K:\').AvailableFreeSpace -lt 6GB){throw 'Native Windows and 6 GiB free required'}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Preserve original mapping experiment; no replay'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$location=Get-Location;$lease=$null;$pins=@()
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldWorkspace=$env:WINBRIDGE_BUILD_WORKSPACE;$oldJobs=$env:CARGO_BUILD_JOBS
$report=[ordered]@{schemaVersion=1;kind='desktop_image_mapping_experiment';passed=$false;runtimeApplied=$false;networkStarted=$false;windowsOpened=$false;endToEndUpdateValidated=$false;storage=@{availableBytesBefore=[IO.DriveInfo]::new('K:\').AvailableFreeSpace};error=$null}
try {
    $manifest=Join-Path $SourceDirectory 'winbridge-source-manifest.json'
    $report.sourceManifestSha256=(Get-FileHash -LiteralPath $manifest -Algorithm SHA256).Hash.ToLowerInvariant()
    $layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -Initialize
    $lease=[IO.File]::Open($layout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $mirror=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $SourceDirectory -Lease $lease -PinnedFiles ([ref]$pins)
    Set-Location -LiteralPath $mirror.source
    $env:CARGO_TARGET_DIR=$layout.testTarget;$env:CARGO_INCREMENTAL='0';$env:WINBRIDGE_BUILD_WORKSPACE=$mirror.source;$env:CARGO_BUILD_JOBS='2'
    $name='runtime_files::image_exclusion::tests::mapped_image_without_file_handles_requires_write_access_for_quiescence_check'
    $report.testName=$name
    & cargo.exe test -p winbridge-platform --lib $name --locked --offline -- --exact --test-threads=1 --nocapture 1> (Join-Path $ReportDirectory 'stdout.log') 2> (Join-Path $ReportDirectory 'stderr.log')
    $report.exitCode=$LASTEXITCODE
    $stdout=[IO.File]::ReadAllText((Join-Path $ReportDirectory 'stdout.log'))
    $stderr=[IO.File]::ReadAllText((Join-Path $ReportDirectory 'stderr.log'))
    $contextMatches=[regex]::Matches($stderr,'(?m)^WinBridge retained desktop move context: (.+)\r?$')
    if($contextMatches.Count -ne 1){throw 'Exactly one original retained mapping context required'}
    $context=[IO.Path]::GetFullPath($contextMatches[0].Groups[1].Value.Trim())
    $temp=[IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')+'\'
    if(-not $context.StartsWith($temp,[StringComparison]::OrdinalIgnoreCase) -or [IO.Path]::GetFileName($context) -notlike 'winbridge-retained-desktop-move-*'){throw 'Unexpected mapping context'}
    [WinBridgeCompilerSourcePinsV1]::CheckPath($context)
    $report.contextDirectory=$context
    foreach($name in @('mapped-view.json','mapped-view-retired','mapped-view-write-owner-denied.json','mapped-view-write-owner-released.json','mapped-view-write-owner-released-retired','mapped-view-write-owner-released-stdout.log','mapped-view-write-owner-released-stderr.log')){
        $path=Join-Path $context $name
        if(Test-Path -LiteralPath $path){[WinBridgeCompilerSourcePinsV1]::CheckPath($path);[IO.File]::Copy($path,(Join-Path $ReportDirectory $name),$false)}
    }
    if($report.exitCode -ne 0 -or $stdout -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){throw 'Exact native mapping test did not pass; preserve original context'}
    $proof=Get-Content -LiteralPath (Join-Path $ReportDirectory 'mapped-view.json') -Raw|ConvertFrom-Json
    if(-not $proof.actualImageView -or -not $proof.fileAndSectionHandlesClosed -or -not $proof.readDeleteControlAllowed -or $proof.desktopOwnerAllowed -or $proof.desktopOwnerError -ne 32 -or $proof.writeDataAllowed -or $proof.writeDataError -ne 32 -or -not $proof.noEntrypointExecuted -or -not $proof.noProcessCreated){throw 'Native image mapping evidence incomplete'}
    if(-not (Test-Path -LiteralPath (Join-Path $ReportDirectory 'mapped-view-retired')) -or -not (Test-Path -LiteralPath (Join-Path $ReportDirectory 'mapped-view-write-owner-released-retired'))){throw 'Original mapped view/owned loader Job retirement not confirmed'}
    $report.passed=$true
} catch {$report.error=$_.Exception.Message;Write-Output $report.error}
finally {
    Set-Location -LiteralPath $location
    foreach($pin in $pins){$pin.Dispose()};if($null -ne $lease){$lease.Dispose()}
    $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental;$env:WINBRIDGE_BUILD_WORKSPACE=$oldWorkspace;$env:CARGO_BUILD_JOBS=$oldJobs
    $report.storage.availableBytesAfter=[IO.DriveInfo]::new('K:\').AvailableFreeSpace
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.json'),($report|ConvertTo-Json -Depth 12),[Text.UTF8Encoding]::new($false))
    $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.ready.json'),(@{schemaVersion=1;files=$files}|ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false))
}
if(-not $report.passed){exit 1}
