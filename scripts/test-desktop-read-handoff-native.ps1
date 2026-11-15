<# Kernel/file experiment only. No install, network, GUI or process startup. #>
param(
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$CacheRoot='K:\_proj-26\winbridge\cache\validation-v1',
    [switch]$ObserverOnly,
    [switch]$HeadlessOnly
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
if($ObserverOnly -and $HeadlessOnly){throw 'Select exactly one native handoff subset'}
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
foreach($path in @($SourceDirectory,$ReportDirectory,$CacheRoot)){Assert-WorkflowCachePath $path}
if($env:OS -cne 'Windows_NT' -or [IO.DriveInfo]::new('K:\').AvailableFreeSpace -lt 6GB){throw 'Native Windows and 6 GiB free required'}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Preserve original handoff attempt; no replay'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$location=Get-Location;$lease=$null;$pins=@()
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL;$oldWorkspace=$env:WINBRIDGE_BUILD_WORKSPACE;$oldJobs=$env:CARGO_BUILD_JOBS
$report=[ordered]@{schemaVersion=1;kind='desktop_read_handoff_experiment';passed=$false;runtimeApplied=$false;networkStarted=$false;windowsOpened=$false;endToEndUpdateValidated=$false;commands=@();storage=@{availableBytesBefore=[IO.DriveInfo]::new('K:\').AvailableFreeSpace};error=$null}
try {
    $manifest=Join-Path $SourceDirectory 'winbridge-source-manifest.json'
    $report.sourceManifestSha256=(Get-FileHash -LiteralPath $manifest -Algorithm SHA256).Hash.ToLowerInvariant()
    $report.sourceCommit=(Get-Content -LiteralPath $manifest -Raw|ConvertFrom-Json).sourceCommit
    $layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -Initialize
    $lease=[IO.File]::Open($layout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $mirror=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $SourceDirectory -Lease $lease -PinnedFiles ([ref]$pins)
    Set-Location -LiteralPath $mirror.source
    $env:CARGO_TARGET_DIR=$layout.testTarget;$env:CARGO_INCREMENTAL='0';$env:WINBRIDGE_BUILD_WORKSPACE=$mirror.source;$env:CARGO_BUILD_JOBS='2'
    $groups=@(
        @{name='image-read-handoff';package='winbridge-platform';filter='runtime_files::image_exclusion::read_handoff::tests::';expected=3},
        @{name='read-cohort';package='winbridge-update';filter='runtime_replacement::physical::file_custody::tests::';expected=2},
        @{name='shutdown-scope';package='winbridge-update';filter='journal::desktop_exit::tests::desktop_shutdown_scope_rejects_different_worker_owner_runtime_or_earlier_edge';expected=1}
    )
    if($ObserverOnly){$groups=@(@{name='desktop-observer';package='winbridge-worker';target='update_shutdown';filter='replacement::observer_';expected=2})}
    if($HeadlessOnly){$groups=@(
        @{name='headless-actor';package='winbridge-update';filter='supervisor::desktop::tests::';expected=6},
        @{name='headless-snapshot';package='winbridge-update';filter='journal::desktop_exit::tests::headless_snapshot_requires_original_supervisor_owner_and_no_desktop_history';expected=1}
    )}
    foreach($group in $groups){
        $available=[IO.DriveInfo]::new('K:\').AvailableFreeSpace
        if($available -lt 6GB){$report.blockedBefore=$group.name;throw 'Less than 6 GiB before next handoff group'}
        $arguments=@('test','-p',$group.package)
        if($group.ContainsKey('target')){$arguments+=@('--test',$group.target)}else{$arguments+='--lib'}
        $arguments+=$group.filter
        if($group.package -cin @('winbridge-update','winbridge-worker')){$arguments+=@('--features','winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation')}
        $arguments+=@('--locked','--offline','--','--test-threads=1','--nocapture')
        Write-Output ('Native handoff group: '+$group.name)
        $timer=[Diagnostics.Stopwatch]::StartNew()
        & cargo.exe @arguments 1> (Join-Path $ReportDirectory ($group.name+'-stdout.log')) 2> (Join-Path $ReportDirectory ($group.name+'-stderr.log'))
        $code=$LASTEXITCODE;$timer.Stop()
        $report.commands+=@{name=$group.name;arguments=$arguments;exitCode=$code;elapsedMs=$timer.ElapsedMilliseconds;availableBytesBefore=$available;availableBytesAfter=[IO.DriveInfo]::new('K:\').AvailableFreeSpace}
        $stdout=[IO.File]::ReadAllText((Join-Path $ReportDirectory ($group.name+'-stdout.log')))
        $summary=[regex]::Matches($stdout,'test result: ok\. ([0-9]+) passed; 0 failed; 0 ignored;')
        if($code -ne 0 -or $summary.Count -ne 1 -or [int]$summary[0].Groups[1].Value -ne $group.expected){throw ('Exact native handoff group failed: '+$group.name)}
    }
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
