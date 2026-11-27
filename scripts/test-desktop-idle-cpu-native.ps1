# Exact retained EXE only, same local worker, hidden/visible window per image.
param(
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [Parameter(Mandatory)][string]$ImagesJson,
    [string]$CacheRoot='K:/_proj-26/winbridge/cache/validation-v1'
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
$root=Join-Path (Split-Path $ReportDirectory -Parent) 'desktop-idle-case'
$inputFile=Join-Path (Split-Path $ReportDirectory -Parent) 'desktop-idle-input.json'
$drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($root))
foreach($path in @($SourceDirectory,$ReportDirectory,$root,$inputFile)){Assert-WorkflowCachePath $path}
if ($env:OS -cne 'Windows_NT' -or $drive.AvailableFreeSpace -lt 6GB){throw 'Windows and 6 GiB free required'}
if ((Test-Path -LiteralPath $ReportDirectory) -or (Test-Path -LiteralPath $root)){throw 'Previous CPU run preserved'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$report=[ordered]@{schemaVersion=1;kind='desktop_idle_native_run';passed=$false;installedRuntimeChanged=$false;
    availableBytesBefore=$drive.AvailableFreeSpace;error=$null}
$lease=$null;$pins=@();$location=Get-Location
$oldTarget=$env:CARGO_TARGET_DIR;$oldIncremental=$env:CARGO_INCREMENTAL
$previousInput=$env:WINBRIDGE_DESKTOP_IDLE_INPUT
try {
    $images=$ImagesJson|ConvertFrom-Json -AsHashtable
    $layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -Initialize
    $lease=[IO.File]::Open($layout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $mirror=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $SourceDirectory -Lease $lease -PinnedFiles ([ref]$pins)
    $inputData=@{root=$root;powershell=(Get-Command pwsh.exe -ErrorAction Stop).Source;
        windowProbe=(Join-Path $SourceDirectory 'scripts/lib/desktop-idle-window.ps1');
        worker=$images.worker;baseline=$images.baseline;candidate=$images.candidate}
    $bytes=[Text.UTF8Encoding]::new($false).GetBytes(($inputData|ConvertTo-Json -Depth 10))
    $inputHandle=[IO.File]::Open($inputFile,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
    try{$inputHandle.Write($bytes,0,$bytes.Length);$inputHandle.Flush($true)}finally{$inputHandle.Dispose()}
    $env:CARGO_TARGET_DIR=$layout.testTarget;$env:CARGO_INCREMENTAL='0'
    $env:WINBRIDGE_DESKTOP_IDLE_INPUT=$inputFile
    Set-Location -LiteralPath $mirror.source
    if($drive.AvailableFreeSpace -lt 6GB){throw 'Less than 6 GiB free before benchmark build'}
    Write-Output 'Desktop CPU fixture: both TEST windows will open after a tray sample'
    & cargo.exe test -p winbridge-worker --features 'winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation' --test desktop_prepare_native --locked --offline -- --ignored --exact idle_cpu::desktop_idle_cpu_pair --test-threads=1 --nocapture 1> (Join-Path $ReportDirectory 'test-stdout.log') 2> (Join-Path $ReportDirectory 'test-stderr.log')
    $report.exitCode=$LASTEXITCODE
    if($report.exitCode -ne 0){throw 'Isolated Desktop CPU fixture failed'}
    if([IO.File]::ReadAllText((Join-Path $ReportDirectory 'test-stdout.log')) -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){
        throw 'Positive exact Desktop CPU test result missing'
    }
    if(!(Test-Path -LiteralPath (Join-Path $root 'desktop-idle.json') -PathType Leaf)){
        throw 'Missing CPU and cleanup evidence'
    }
    $report.passed=$true
} catch {$report.error=$_.Exception.Message;Write-Output $report.error}
finally {
    Set-Location -LiteralPath $location
    foreach($pin in $pins){$pin.Dispose()};if($null -ne $lease){$lease.Dispose()}
    $env:CARGO_TARGET_DIR=$oldTarget;$env:CARGO_INCREMENTAL=$oldIncremental
    $env:WINBRIDGE_DESKTOP_IDLE_INPUT=$previousInput
    foreach($relative in @('desktop-idle.json','worker-process.json','worker-cleanup.json','worker-stderr.log',
        'baseline/desktop-process.json','baseline/desktop-cleanup.json','baseline/desktop-stderr.log',
        'candidate/desktop-process.json','candidate/desktop-cleanup.json','candidate/desktop-stderr.log',
        'baseline/logs/desktop.jsonl','candidate/logs/desktop.jsonl')){
        $from=Join-Path $root $relative
        if(Test-Path -LiteralPath $from -PathType Leaf){
            [IO.File]::Copy($from,(Join-Path $ReportDirectory ($relative.Replace('/','-'))),$false)
        }
    }
    if(Test-Path -LiteralPath $root){
        foreach($sample in Get-ChildItem -LiteralPath $root -Filter 'sample-*.json' -File){
            [IO.File]::Copy($sample.FullName,(Join-Path $ReportDirectory $sample.Name),$false)
        }
    }
    $report.availableBytesAfter=$drive.AvailableFreeSpace
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.json'),($report|ConvertTo-Json -Depth 8))
    $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|ForEach-Object {
        @{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant()}
    })
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.ready.json'),(@{schemaVersion=1;files=$files}|ConvertTo-Json -Depth 6))
}
if(!$report.passed){Get-Content -LiteralPath (Join-Path $ReportDirectory 'test-stderr.log') -Tail 20 -ErrorAction SilentlyContinue;exit 1}
