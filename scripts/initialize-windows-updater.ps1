<#
.SYNOPSIS
Prepare the first update-capable installation in a local runtime.
.DESCRIPTION
Use a reviewed Standard candidate and its exact source tree. Creates the local
configs, updater journal and installed-set manifest. Prints a verification receipt.
An existing legacy installation requires its exact worker hash. The default
archive is under .winbridge\updater\archives beside the runtime directory.
Worker and Desktop must already be stopped. Leaves existing state in place and
never starts either process.
For a legacy installation, -PlanOnly checks the same inputs while it is running.
Pass the reported config hash as -LegacyConfigSha256 at installation time.
#>
[CmdletBinding(DefaultParameterSetName='Fresh')]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$CandidateDirectory,
    [string]$CandidateSourceDirectory,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$CandidateReportSha256,
    [Parameter(Mandatory)][string]$WorkerConfigTemplate,
    [Parameter(Mandatory)][string]$SourcePackagesDirectory,
    [Parameter(Mandatory)][string]$CompilerCacheDirectory,
    [Parameter(Mandatory)][string]$CargoExecutable,
    [switch]$NotifyDesktopInTray,
    [Parameter(Mandatory, ParameterSetName='Legacy')][ValidatePattern('^[0-9a-f]{64}$')][string]$LegacyWorkerSha256,
    [Parameter(ParameterSetName='Legacy')][ValidateNotNullOrEmpty()][string]$ArchiveDirectory,
    [Parameter(ParameterSetName='Legacy')][ValidatePattern('^[0-9a-f]{64}$')][string]$LegacyConfigSha256,
    [Parameter(ParameterSetName='Legacy')][switch]$PlanOnly
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ($env:OS -cne 'Windows_NT') { throw 'Native Windows bootstrap requires Windows' }
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

function Full-DrivePath([string]$Path) {
    if ($Path -notmatch '^[A-Za-z]:[\\/]' -or $Path -match '(^|[\\/])\.\.([\\/]|$)') {
        throw "Expected an absolute drive path without traversal: $Path"
    }
    return [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($Path))
}
function Read-CommandJson([string]$Executable, [string[]]$Arguments) {
    $output = & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Bootstrap command failed: $Executable $($Arguments[0]); exit $LASTEXITCODE" }
    return ($output -join "`n") | ConvertFrom-Json
}
function File-Hash([string]$Path) {
    Assert-SessionFile $Path
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Paths-Overlap([string]$First, [string]$Second) {
    return $First.Equals($Second, [StringComparison]::OrdinalIgnoreCase) -or
        $First.StartsWith($Second.TrimEnd('\')+'\', [StringComparison]::OrdinalIgnoreCase) -or
        $Second.StartsWith($First.TrimEnd('\')+'\', [StringComparison]::OrdinalIgnoreCase)
}
function Get-LegacyRuntimeProcesses([string]$Runtime) {
    foreach ($process in Get-CimInstance Win32_Process -Filter "Name='winbridge-worker.exe' OR Name='winbridge-desktop.exe' OR Name='winbridge-fixture.exe' OR Name='winbridge-update.exe'") {
        $path = [string]$process.ExecutablePath
        if (!$path) { throw 'Cannot identify a live WinBridge process; preserve the existing installation' }
        if ($path -cmatch '^\\\\\?\\[A-Za-z]:\\') { $path = $path.Substring(4) }
        if ([IO.Path]::GetFullPath($path).StartsWith($Runtime+'\', [StringComparison]::OrdinalIgnoreCase)) {
            @{ processId = $process.ProcessId; executablePath = $path }
        }
    }
}
function Assert-LegacyStopped([string]$Runtime) {
    $processes = @(Get-LegacyRuntimeProcesses $Runtime)
    if ($processes.Count) {
        $process = $processes[0]
        throw "Stop the existing WinBridge processes before installing. PID $($process.processId) is still running: $($process.executablePath)"
    }
}
function Assert-LegacyStateReady([string]$State) {
    foreach ($marker in @('worker-update-guard.json','journal-recovery.required','journal-source-retired.required')) {
        if (Test-Path -LiteralPath (Join-Path $State $marker)) { throw "Resolve the existing state guard before installing: $marker" }
    }
}
function Write-NewConfiguration([string]$Path, [byte[]]$Bytes) {
    Assert-SessionFile $Path
    $file = [IO.File]::Open($Path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try { $file.Write($Bytes, 0, $Bytes.Length); $file.Flush($true) } finally { $file.Dispose() }
}
function Copy-NewImage($Artifact, [string]$Destination) {
    $source = Join-Path (Join-Path $candidate 'payload') $Artifact.name
    if ((File-Hash $source) -cne $Artifact.image.sha256) { throw "Candidate image changed: $($Artifact.name)" }
    Assert-SessionDirectory (Split-Path -Parent $Destination)
    Assert-SessionFile $Destination
    [IO.File]::Copy($source, $Destination, $false)
    if ((File-Hash $Destination) -cne $Artifact.image.sha256) { throw "Runtime copy differs: $Destination" }
}

$runtime = Full-DrivePath $RuntimeDirectory
$source = Full-DrivePath $SourceDirectory
$candidate = Full-DrivePath $CandidateDirectory
$buildSource = if ($CandidateSourceDirectory) { Full-DrivePath $CandidateSourceDirectory } else { $source }
$cache = Full-DrivePath $CompilerCacheDirectory
$packages = Full-DrivePath $SourcePackagesDirectory
$cargo = Full-DrivePath $CargoExecutable
$template = Full-DrivePath $WorkerConfigTemplate
$legacy = $PSCmdlet.ParameterSetName -eq 'Legacy'
foreach ($directory in @($runtime, $source, $buildSource, $candidate, $cache, (Join-Path $candidate 'payload'))) {
    Assert-SessionDirectory $directory
    if ([IO.DriveInfo]::new([IO.Path]::GetPathRoot($directory)).DriveType -ne [IO.DriveType]::Fixed) {
        throw "Bootstrap requires a local fixed disk: $directory"
    }
}
Assert-SessionDirectory $packages
Assert-SessionDirectory (Split-Path -Parent $template)
Assert-SessionFile $template
if ((Get-Item -LiteralPath $template).Length -gt 65536) { throw 'Worker config template exceeds 64 KiB' }
$workerBytes = [IO.File]::ReadAllBytes($template)
if ($workerBytes.Length -gt 65536) { throw 'Worker config template exceeds 64 KiB' }
$configSha256 = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($workerBytes)).ToLowerInvariant()
Assert-SessionFile $cargo
if (-not (Test-Path -LiteralPath $cargo -PathType Leaf)) { throw 'Use the actual toolchain executable from rustup which cargo' }
if (-not (Test-Path -LiteralPath $packages -PathType Container) -or -not (Test-Path -LiteralPath $cache -PathType Container)) {
    throw 'Source package and compiler cache directories must already exist'
}
if ($runtime -eq [IO.Path]::GetPathRoot($runtime)) { throw 'Drive root cannot be the runtime' }
if ((Paths-Overlap $source $runtime) -or (Paths-Overlap $cache $source) -or (Paths-Overlap $cache $runtime)) {
    throw 'Source, runtime and compiler cache must be separate directories'
}
if (!$legacy -and (Test-Path -LiteralPath $runtime) -and @(Get-ChildItem -LiteralPath $runtime -Force).Count) {
    throw "Bootstrap requires an empty runtime; existing files preserved: $runtime"
}
$worker = Join-Path $runtime 'winbridge-worker.exe'
$workerConfig = Join-Path $runtime 'winbridge-worker.local.json'
$desktopConfig = Join-Path $runtime 'winbridge-desktop.local.json'
$desktopSettings = @{schemaVersion=1; workerConfigPath='winbridge-worker.local.json'}
$claimPath = Join-Path $runtime '.winbridge-bootstrap.json'
$manifest = Join-Path $runtime 'winbridge-installed-set.json'
$pending = Join-Path $runtime 'winbridge-worker.exe.pending'
$updaterConfig = Join-Path $runtime 'winbridge-update.local.json'
$archive = $null
$originalFiles = @()
if ($legacy) {
    $workerSettings = [Text.Encoding]::UTF8.GetString($workerBytes).TrimStart([char]0xFEFF) | ConvertFrom-Json -AsHashtable
    if (!$PlanOnly) { Assert-LegacyStopped $runtime }
    foreach ($path in @($claimPath, $manifest, $pending, $updaterConfig, (Join-Path $runtime 'winbridge-update.exe'), (Join-Path $runtime 'update-state'))) {
        if (Test-Path -LiteralPath $path) { throw "Existing updater or incomplete bootstrap preserved: $path" }
    }
    if ([IO.Path]::GetDirectoryName($template) -ine $runtime) {
        throw 'Expected the configuration of the former worker in this runtime'
    }
    $state = Full-DrivePath $workerSettings.stateDirectory
    Assert-SessionDirectory $state
    if ([IO.DriveInfo]::new([IO.Path]::GetPathRoot($state)).DriveType -ne [IO.DriveType]::Fixed) { throw 'Legacy state requires a local fixed disk' }
    $stateLockPath = Join-Path $state 'worker.lock'
    foreach ($path in @($stateLockPath, (Join-Path $state 'journal.sqlite'))) {
        Assert-SessionFile $path
        if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Expected existing legacy state file: $path" }
    }
    Assert-LegacyStateReady $state
    $archive = if ($ArchiveDirectory) {
        Full-DrivePath $ArchiveDirectory
    } else {
        Get-UpdaterWorkPath (Split-Path -Parent $runtime) archives "legacy-runtime-$($LegacyWorkerSha256.Substring(0,12))-$($ManifestSha256.Substring(0,12))"
    }
    Assert-SessionDirectory $archive
    if ((Test-Path -LiteralPath $archive) -or [IO.Path]::GetPathRoot($archive) -ine [IO.Path]::GetPathRoot($runtime)) {
        throw 'Legacy archive must be a new directory on the same local drive'
    }
    foreach ($path in @($runtime, $source, $buildSource, $candidate, $cache, $state)) {
        if (Paths-Overlap $archive $path) { throw 'Legacy archive must be separate from runtime, source, state, candidate and cache' }
    }
    foreach ($path in @($worker, (Join-Path $runtime 'winbridge-desktop.exe'), (Join-Path $runtime 'winbridge-fixture.exe'), $workerConfig, $desktopConfig)) {
        Assert-SessionFile $path
        if (Test-Path -LiteralPath $path -PathType Leaf) {
            $originalFiles += @{name=[IO.Path]::GetFileName($path);sha256=File-Hash $path}
        }
    }
    if ($originalFiles.Count -eq 0 -or $originalFiles[0].name -cne 'winbridge-worker.exe' -or
        $originalFiles[0].sha256 -cne $LegacyWorkerSha256) {
        throw 'The legacy worker differs from the supplied executable hash'
    }
    if (Test-Path -LiteralPath $desktopConfig) {
        if ((Get-Item -LiteralPath $desktopConfig).Length -gt 65536) { throw 'Desktop configuration exceeds 64 KiB' }
        $desktopSettings = Get-Content -LiteralPath $desktopConfig -Raw -Encoding utf8 | ConvertFrom-Json -AsHashtable
        if ($desktopSettings['schemaVersion'] -ne 1 -or $desktopSettings['workerConfigPath'] -isnot [string] -or
            [string]::IsNullOrWhiteSpace($desktopSettings['workerConfigPath']) -or
            @($desktopSettings.Keys | Where-Object { $_ -cnotin @('schemaVersion','workerConfigPath','reportDirectory') }).Count) {
            throw 'Existing Desktop configuration format is unsupported; preserve it'
        }
        $reportDirectory = $desktopSettings['reportDirectory']
        if ($null -ne $reportDirectory -and ($reportDirectory -isnot [string] -or
            ![IO.Path]::IsPathFullyQualified($reportDirectory) -or $reportDirectory -match '(^|[\\/])\.\.([\\/]|$)')) {
            throw 'Existing Desktop reportDirectory must be absolute and without traversal'
        }
        $desktopSettings.workerConfigPath = 'winbridge-worker.local.json'
    }
}

$reportPath = Join-Path $candidate 'candidate-report.json'
if ((File-Hash $reportPath) -cne $CandidateReportSha256 -or (Get-Item -LiteralPath $reportPath).Length -gt 2MB) {
    throw 'Candidate report differs from its reviewed SHA-256 or size limit'
}
$report = Get-Content -LiteralPath $reportPath -Raw -Encoding utf8 | ConvertFrom-Json
$record = @($report.artifacts | Where-Object name -CEQ 'winbridge-update.exe')
$verifier = Join-Path $candidate 'payload/winbridge-update.exe'
if ($record.Count -ne 1 -or (File-Hash $verifier) -cne $record[0].sha256) {
    throw 'Candidate verifier differs from the pinned report'
}
$support = Read-CommandJson $verifier @('--bootstrap-support')
if ($support.kind -cne 'winbridge_updater_bootstrap_support' -or $support.buildFlavor -cne 'standard' -or
    $support.sameSchemaBootstrapContract -ne 1) { throw 'Current Standard updater required' }
$inspection = Read-CommandJson $verifier @('inspect-candidate-files', $buildSource, $ManifestSha256, $candidate, $CandidateReportSha256)
$names = @('winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe')
if ($inspection.kind -cne 'candidate_file_inspection' -or -not $inspection.readOnly -or
    $inspection.source.manifestSha256 -cne $ManifestSha256 -or
    ($inspection.artifacts.name -join '/') -cne ($names -join '/')) {
    throw 'Expected exactly four verified candidate images in manifest order'
}
if ($NotifyDesktopInTray) {
    $desktopImage = Join-Path $candidate 'payload/winbridge-desktop.exe'
    if ((Read-CommandJson $verifier @('desktop-background-support', $desktopImage)) -ne $true) {
        throw 'Candidate does not support tray notification. Runtime has not been modified.'
    }
}

$baseline = Read-CommandJson $verifier @('verify-source', $source, $ManifestSha256)
if ($baseline.kind -cne 'source_verified' -or $baseline.manifestSha256 -cne $ManifestSha256 -or
    $baseline.sourceCommit -cne $inspection.source.sourceCommit) {
    throw 'Installed source baseline differs from the reviewed candidate'
}

function Assert-WorkerConfiguration([string]$ConfigPath, [string]$ExpectedSha256) {
    $null = Read-CommandJson $verifier @('check-worker-config', (Join-Path $candidate 'payload/winbridge-worker.exe'),
        $inspection.artifacts[0].image.sha256, $ConfigPath, $ExpectedSha256)
}
if ($legacy -and $LegacyConfigSha256 -and $LegacyConfigSha256 -cne $configSha256) {
    throw 'Legacy worker configuration differs from the supplied configuration hash'
}
Assert-WorkerConfiguration $template $configSha256
if ($legacy) {
    if ($PlanOnly) {
        @{schemaVersion=1; kind='winbridge_updater_legacy_plan'; readOnly=$true
            runtimeDirectory=$runtime; sourceDirectory=$source; sourceCommit=$inspection.source.sourceCommit
            candidateReportSha256=$CandidateReportSha256; manifestSha256=$ManifestSha256
            legacyWorkerSha256=$LegacyWorkerSha256; legacyConfigSha256=$configSha256
            legacyConfigPath=$template; stateDirectory=$state; archiveDirectory=$archive
            archiveFiles=$originalFiles; liveProcesses=@(Get-LegacyRuntimeProcesses $runtime)
            availableBytes=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime)).AvailableFreeSpace
        } | ConvertTo-Json -Depth 10
        return
    }
}
$stateLock = $null
try {
    if ($legacy) {
        $stateLock = [IO.File]::Open($stateLockPath, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
        Assert-LegacyStopped $runtime
        Assert-LegacyStateReady $state
        if ((File-Hash $template) -cne $configSha256) { throw 'Legacy configuration changed during preflight' }
    }
    [IO.Directory]::CreateDirectory($runtime) | Out-Null
    Assert-SessionDirectory $runtime
    # CreateNew serializes cooperating bootstrap invocations, including legacy moves.
    Write-NewJson $claimPath @{schemaVersion=1; candidateReportSha256=$CandidateReportSha256; manifestSha256=$ManifestSha256; legacyArchive=$archive}
    if ($legacy) {
        Assert-SessionDirectory $archive
        if (Test-Path -LiteralPath $archive) { throw 'Legacy archive became occupied' }
        [IO.Directory]::CreateDirectory($archive) | Out-Null
        Write-NewJson (Join-Path $archive 'legacy-runtime.json') @{
            schemaVersion=1; runtimeDirectory=$runtime; workerConfig=$template; workerConfigSha256=$configSha256; files=$originalFiles
        }
        foreach ($entry in $originalFiles) {
            $from = Join-Path $runtime $entry.name
            $to = Join-Path $archive $entry.name
            Assert-LegacyStopped $runtime
            if ((File-Hash $from) -cne $entry.sha256) { throw "Legacy file changed: $from" }
            [IO.File]::Move($from, $to, $false)
            if ((File-Hash $to) -cne $entry.sha256) { throw "Archived file differs: $to" }
        }
    } else {
        if (@(Get-ChildItem -LiteralPath $runtime -Force).Count -ne 1) {
            throw 'Runtime changed during bootstrap; existing files preserved'
        }
    }
    Write-NewConfiguration $workerConfig $workerBytes
    Assert-WorkerConfiguration $workerConfig $configSha256
    Write-NewJson $desktopConfig $desktopSettings
    $installationPolicy = @{schemaVersion=1; cargoExecutable=$cargo; compilerCacheDirectory=$cache}
    if ($NotifyDesktopInTray) { $installationPolicy.notifyDesktopInTray = $true }
    Write-NewJson $updaterConfig @{
        schemaVersion=4; sourceDirectory=$source; runtimeDirectory=$runtime; workerConfigPath=$workerConfig
        sourcePackagesDirectory=$packages
        build=@{powershellExecutable=(Join-Path $PSHOME 'pwsh.exe'); timeoutMs=1800000}
        installation=$installationPolicy
    }

    $init = Read-CommandJson $verifier @('--config', $updaterConfig, 'journal', 'init')
    if ($init.kind -cne 'update_journal' -or $init.info.activeUpdateId -or $init.update) {
        throw 'Expected a fresh updater journal'
    }
    foreach ($artifact in ($inspection.artifacts | Select-Object -Skip 1)) {
        Copy-NewImage $artifact (Join-Path $runtime $artifact.name)
    }
    $set = @{
        schemaVersion=1; kind='winbridge_installed_set'; setId=[Guid]::NewGuid().ToString()
        installationId=$init.info.installationId; scopeSha256=$init.info.scopeSha256
        artifacts=@(foreach ($artifact in $inspection.artifacts) {
            @{name=$artifact.name; bytes=$artifact.image.bytes; sha256=$artifact.image.sha256; descriptor=$artifact.descriptor}
        })
    }
    Write-NewJson $manifest $set
    # Publish worker last. Until the marker and configs exist, there is no worker
    # at the final path that could start in legacy mode.
    Copy-NewImage $inspection.artifacts[0] $pending
    [IO.File]::Move($pending, $worker, $false)
    $verified = Read-CommandJson $worker @('--config', $workerConfig, 'verify-runtime')
    if ($verified.kind -cne 'worker_runtime_verification' -or -not $verified.readOnly -or
        $verified.identity.setId -cne $set.setId -or $verified.workerJournalOpened -ne $false -or
        $verified.schedulerStarted -ne $false -or $verified.updateAuthorityEnabled -ne $false) {
        throw 'Installed worker did not confirm the new runtime'
    }
    @{schemaVersion=1; kind='winbridge_updater_bootstrap'; passed=$true; workerStarted=$false
        runtimeDirectory=$runtime; sourceCommit=$inspection.source.sourceCommit
        workerConfig=$workerConfig; verification=$verified; legacyArchive=$archive} | ConvertTo-Json -Depth 15
} catch {
    if ($legacy -and (Test-Path -LiteralPath $claimPath)) {
        throw "Legacy bootstrap stopped. Preserve $runtime and $archive for recovery. $($_.Exception.Message)"
    }
    throw
} finally {
    if ($null -ne $stateLock) { $stateLock.Dispose() }
}
