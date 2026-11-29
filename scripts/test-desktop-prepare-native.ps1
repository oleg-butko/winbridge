<# Actual local IPC GUI save/exit gate. Never install or change firewall. #>
param(
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$SourceArchive,
    [Parameter(Mandatory)][string]$SourceArchiveSha256,
    [Parameter(Mandatory)][string]$ComponentReport,
    [Parameter(Mandatory)][string]$ComponentReportSha256,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [switch]$LateExit,
    [switch]$LoseReservationAck,
    [string]$CacheRoot='K:\_proj-26\winbridge\cache\validation-v1'
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
$lease=$null;$pins=@();$location=Get-Location
$oldIncremental=$env:CARGO_INCREMENTAL;$oldTarget=$env:CARGO_TARGET_DIR;$oldInput=$env:WINBRIDGE_DESKTOP_GATE_INPUT
foreach($path in @($SourceDirectory,$SourceArchive,$ComponentReport,$ReportDirectory)){Assert-WorkflowCachePath $path}
if($env:OS -cne 'Windows_NT' -or [IO.DriveInfo]::new('K:\').AvailableFreeSpace -lt 6GB){throw 'Windows and 6 GiB free required'}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Preserve existing desktop run; no replay'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$root=Join-Path (Split-Path $ReportDirectory -Parent) 'gui'
if(Test-Path -LiteralPath $root){throw 'Fresh owned GUI namespace required'}
[void][IO.Directory]::CreateDirectory($root)
$report=[ordered]@{schemaVersion=1;kind='desktop_prepare_native_run';lateExit=[bool]$LateExit;lostReservationAck=[bool]$LoseReservationAck;passed=$false;runtimeApplied=$false;networkStarted=$false;windowsOpened=$false;endToEndUpdateValidated=$false;harnessScriptSha256=(Get-FileHash -LiteralPath $PSCommandPath -Algorithm SHA256).Hash.ToLowerInvariant();storage=@{availableBytesBefore=[IO.DriveInfo]::new('K:\').AvailableFreeSpace};error=$null}
try {
    if((Get-FileHash -LiteralPath $SourceArchive -Algorithm SHA256).Hash.ToLowerInvariant() -cne $SourceArchiveSha256){throw 'Source archive changed'}
    if((Get-FileHash -LiteralPath $ComponentReport -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ComponentReportSha256){throw 'Component report changed'}
    $component=Get-Content -LiteralPath $ComponentReport -Raw|ConvertFrom-Json
    if(-not $component.passed -or $component.validationMode -cne 'full' -or $component.runtimeApplied -or $component.windowsOpened -or $component.networkStarted){throw 'Successful full component gate required before GUI'}
    $manifestPath=Join-Path $SourceDirectory 'winbridge-source-manifest.json'
    $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
    $manifestSha=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $images=Join-Path $root 'images';[void][IO.Directory]::CreateDirectory($images)
    foreach($role in @('worker','updater','fixture','desktop')){
        $matches=@($component.artifacts|Where-Object {$_.descriptor.role -ceq $role})
        if($matches.Count -ne 1){throw 'Missing/duplicate full component role'}
        $entry=$matches[0];Assert-WorkflowCachePath $entry.query.image.path
        if($entry.descriptor.build.sourceDirty -or $entry.descriptor.build.sourceCommit -cne $manifest.sourceCommit -or $entry.descriptor.build.sourceManifestSha256 -cne $manifestSha){throw 'Full component provenance differs'}
        $name=if($role -ceq 'updater'){'winbridge-update.exe'}else{'winbridge-'+$role+'.exe'}
        $copy=Join-Path $images $name;[IO.File]::Copy($entry.query.image.path,$copy,$false)
        if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256){throw 'Component image changed before GUI copy'}
    }
    # The independent baseline is the exact exported source, never a cache
    # source directory which a later candidate build may synchronize.
    Expand-Archive -LiteralPath $SourceArchive -DestinationPath (Join-Path $root 'unpacked')
    [IO.Directory]::Move((Join-Path $root 'unpacked/winbridge'),(Join-Path $root 'source'))
    $layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -Initialize
    $lease=[IO.File]::Open($layout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $mirror=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $SourceDirectory -Lease $lease -PinnedFiles ([ref]$pins)
    Set-Location -LiteralPath $mirror.source
    $env:CARGO_INCREMENTAL='0';$env:CARGO_TARGET_DIR=$layout.testTarget
    $input=Join-Path $root 'gate-input.json'
    $value=@{root=(Join-Path $root 'desktop-case');source=(Join-Path $root 'source');archive=$SourceArchive;target=@{archiveName=[IO.Path]::GetFileName($SourceArchive);archiveSha256=$SourceArchiveSha256;sourceCommit=$manifest.sourceCommit;manifestSha256=$manifestSha};images=$images;powershell=(Get-Command pwsh.exe).Source;validationCache=$CacheRoot}
    if($LateExit){$value.lateExit=$true}
    if($LoseReservationAck){$value.lostReservationAck=$true}
    [IO.File]::WriteAllText($input,($value|ConvertTo-Json -Depth 12),[Text.UTF8Encoding]::new($false))
    $env:WINBRIDGE_DESKTOP_GATE_INPUT=$input
    $report.windowsOpened=$null # GUI may start; absence of its marker is not proof of no window.
    & cargo.exe test -p winbridge-worker --features 'winbridge-worker/bundled-sqlite,winbridge-worker/update-validation,winbridge-update/bundled-sqlite,winbridge-update/update-validation' --test desktop_prepare_native --locked --offline -- --ignored --exact desktop_prepare_save_exit_reopen --test-threads=1 --nocapture 1> (Join-Path $ReportDirectory 'gui-test-stdout.log') 2> (Join-Path $ReportDirectory 'gui-test-stderr.log')
    $report.exitCode=$LASTEXITCODE
    if($LASTEXITCODE -ne 0){throw 'Actual GUI test failed; original context and logs preserved'}
    $summary=[IO.File]::ReadAllText((Join-Path $ReportDirectory 'gui-test-stdout.log'))
    if($summary -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){throw 'Positive exact GUI test summary missing'}
    $proof=Get-Content -LiteralPath (Join-Path $root 'desktop-case/desktop-validation.json') -Raw|ConvertFrom-Json
    $lateField=$proof.PSObject.Properties['lateExit']
    $actualLate=$null -ne $lateField -and $lateField.Value -eq $true
    if($proof.passed -ne $true -or $proof.runtimeApplied -ne $false -or $proof.networkStarted -ne $false -or $actualLate -ne [bool]$LateExit){throw 'Actual GUI proof missing/out of scope'}
    $ackField=$proof.PSObject.Properties['lostReservationAck']
    $actualLostAck=$null -ne $ackField -and $ackField.Value -eq $true
    if($actualLostAck -ne [bool]$LoseReservationAck){throw 'Lost reservation ACK proof differs from selected case'}
    $report.passed=$true
} catch {$report.error=$_.Exception.Message;Write-Output $report.error}
finally {
    Set-Location -LiteralPath $location
    foreach($pin in $pins){$pin.Dispose()};if($null -ne $lease){$lease.Dispose()}
    $env:CARGO_INCREMENTAL=$oldIncremental;$env:CARGO_TARGET_DIR=$oldTarget;$env:WINBRIDGE_DESKTOP_GATE_INPUT=$oldInput
    $case=Join-Path $root 'desktop-case'
    if(Test-Path -LiteralPath $case){
        if(Test-Path -LiteralPath (Join-Path $case 'gui-prepare.json')){$report.windowsOpened=$true}
        # Flat public evidence only. In particular never export the private
        # original-parent probe/nonce or runtime/config/journal directories.
        foreach($file in Get-ChildItem -LiteralPath $case -File){
            if($file.Name -match '^(desktop-|gui-|worker-)' -and $file.Name -notmatch '\.private\.' -and $file.Extension -in @('.json','.log')){[IO.File]::Copy($file.FullName,(Join-Path $ReportDirectory $file.Name),$false)}
        }
    }
    $report.storage.availableBytesAfter=[IO.DriveInfo]::new('K:\').AvailableFreeSpace
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.json'),($report|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))
    $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.ready.json'),(@{schemaVersion=1;files=$files}|ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false))
}
if(-not $report.passed){exit 1}
