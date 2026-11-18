<#
.SYNOPSIS
Prepare a first update-capable installation in an empty local runtime.
.DESCRIPTION
Use a reviewed Standard candidate and its exact source tree. Creates the local
configs, updater journal and installed-set manifest. Prints a verification receipt.
Does not start worker serve, open desktop windows or change an existing runtime.
#>
[CmdletBinding()]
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
    [Parameter(Mandatory)][string]$CargoExecutable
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
    return [IO.Path]::GetFullPath($Path)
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
$workerSettings = Get-Content -LiteralPath $template -Raw -Encoding utf8 | ConvertFrom-Json -AsHashtable
Assert-SessionFile $cargo
if (-not (Test-Path -LiteralPath $cargo -PathType Leaf)) { throw 'Use the actual toolchain executable from rustup which cargo' }
if (-not (Test-Path -LiteralPath $packages -PathType Container) -or -not (Test-Path -LiteralPath $cache -PathType Container)) {
    throw 'Source package and compiler cache directories must already exist'
}
if ($runtime -eq [IO.Path]::GetPathRoot($runtime)) { throw 'Drive root cannot be the runtime' }
if ((Test-Path -LiteralPath $runtime) -and @(Get-ChildItem -LiteralPath $runtime -Force).Count) {
    throw "Bootstrap requires an empty runtime; existing files preserved: $runtime"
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

$baseline = Read-CommandJson $verifier @('verify-source', $source, $ManifestSha256)
if ($baseline.kind -cne 'source_verified' -or $baseline.manifestSha256 -cne $ManifestSha256 -or
    $baseline.sourceCommit -cne $inspection.source.sourceCommit) {
    throw 'Installed source baseline differs from the reviewed candidate'
}

[IO.Directory]::CreateDirectory($runtime) | Out-Null
Assert-SessionDirectory $runtime
# CreateNew serializes cooperating bootstrap invocations. Retain the marker and
# any partial files so a retry cannot publish over an incomplete installation.
$claimPath = Join-Path $runtime '.winbridge-bootstrap.json'
Write-NewJson $claimPath @{schemaVersion=1; candidateReportSha256=$CandidateReportSha256; manifestSha256=$ManifestSha256}
if (@(Get-ChildItem -LiteralPath $runtime -Force).Count -ne 1) {
    throw 'Runtime changed during bootstrap; existing files preserved'
}
$workerConfig = Join-Path $runtime 'winbridge-worker.local.json'
$updaterConfig = Join-Path $runtime 'winbridge-update.local.json'
Write-NewJson $workerConfig $workerSettings
$null = Read-CommandJson $verifier @('check-worker-config', (Join-Path $candidate 'payload/winbridge-worker.exe'),
    $inspection.artifacts[0].image.sha256, $workerConfig, (File-Hash $workerConfig))
Write-NewJson (Join-Path $runtime 'winbridge-desktop.local.json') @{
    schemaVersion=1; workerConfigPath='winbridge-worker.local.json'
}
Write-NewJson $updaterConfig @{
    schemaVersion=4; sourceDirectory=$source; runtimeDirectory=$runtime; workerConfigPath=$workerConfig
    sourcePackagesDirectory=$packages
    build=@{powershellExecutable=(Join-Path $PSHOME 'pwsh.exe'); timeoutMs=1800000}
    installation=@{schemaVersion=1; cargoExecutable=$cargo; compilerCacheDirectory=$cache}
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
Write-NewJson (Join-Path $runtime 'winbridge-installed-set.json') $set
# Publish worker last. Until the marker and configs exist, there is no worker
# at the final path that could start in legacy mode.
$pending = Join-Path $runtime 'winbridge-worker.exe.pending'
Copy-NewImage $inspection.artifacts[0] $pending
$worker = Join-Path $runtime 'winbridge-worker.exe'
[IO.File]::Move($pending, $worker, $false)
$verified = Read-CommandJson $worker @('--config', $workerConfig, 'verify-runtime')
if ($verified.kind -cne 'worker_runtime_verification' -or -not $verified.readOnly -or
    $verified.identity.setId -cne $set.setId -or $verified.workerJournalOpened -ne $false -or
    $verified.schedulerStarted -ne $false -or $verified.updateAuthorityEnabled -ne $false) {
    throw 'Installed worker did not confirm the new runtime'
}
@{schemaVersion=1; kind='winbridge_updater_bootstrap'; passed=$true; workerStarted=$false
    runtimeDirectory=$runtime; sourceCommit=$inspection.source.sourceCommit
    workerConfig=$workerConfig; verification=$verified} | ConvertTo-Json -Depth 15
