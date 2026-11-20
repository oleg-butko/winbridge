<# Verify a Standard source package and save one request for the running installation. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][ValidatePattern('^winbridge-[0-9]{8}T[0-9]{6}Z-[0-9a-f]{7}-[0-9a-f]{8}\.zip$')][string]$ArchiveName,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ArchiveSha256,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
    [Parameter(Mandatory)][ValidatePattern('^(?:[0-9a-f]{40}|[0-9a-f]{64})$')][string]$SourceCommit,
    [Parameter(Mandatory)][ValidateSet('headless', 'save_and_exit')][string]$Desktop,
    [Parameter(Mandatory)][string]$Reason,
    [Parameter(Mandatory)][string]$RequestPath
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) { throw 'Run this command on Windows' }
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

function Read-UpdateJson([string]$Image, [string[]]$Arguments, [string]$Step) {
    $output = & $Image @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Step failed (exit code $LASTEXITCODE). Request was not prepared." }
    return ($output -join "`n") | ConvertFrom-Json -AsHashtable
}

if ([Text.Encoding]::UTF8.GetByteCount($Reason) -gt 2048 -or $Reason -match '\p{Cc}') {
    throw 'Update reason requires 1–2048 UTF-8 bytes without control characters'
}
$runtime = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($RuntimeDirectory))
$requestFile = [IO.Path]::GetFullPath($RequestPath)
Assert-SessionDirectory $runtime
Assert-SessionDirectory ([IO.Path]::GetDirectoryName($requestFile))
Assert-SessionFile $requestFile
if (Test-Path -LiteralPath $requestFile) { throw "Use a new request path. Existing file preserved: $requestFile" }

$worker = Join-Path $runtime 'winbridge-worker.exe'
$updater = Join-Path $runtime 'winbridge-update.exe'
$config = Join-Path $runtime 'winbridge-worker.local.json'
$updateConfig = Join-Path $runtime 'winbridge-update.local.json'
foreach ($file in @($worker, $updater, $config, $updateConfig)) { Assert-SessionFile $file }

$installed = Read-UpdateJson $worker @('--config', $config, 'verify-runtime') 'Installed runtime verification'
$settings = Get-Content -Raw -Encoding UTF8 -LiteralPath $updateConfig | ConvertFrom-Json -AsHashtable
if ($installed.kind -cne 'worker_runtime_verification' -or $settings.schemaVersion -ne 4 -or
    -not $settings.installation -or -not $settings.sourcePackagesDirectory) {
    throw 'Expected a verified Standard installation with a configured source packages directory'
}
$archive = Join-Path $settings.sourcePackagesDirectory $ArchiveName
$verified = Read-UpdateJson $updater @('verify-archive', $archive, $ArchiveSha256, $ManifestSha256) 'Source archive verification'
if ($verified.kind -cne 'source_archive_verified' -or $verified.readOnly -ne $true -or
    $verified.archiveSha256 -cne $ArchiveSha256 -or $verified.source.manifestSha256 -cne $ManifestSha256 -or
    $verified.source.sourceCommit -cne $SourceCommit -or $verified.source.includesBuiltUi -ne $true) {
    throw 'Expected the exact published Standard archive with built UI'
}

$info = Read-UpdateJson $worker @('--config', $config, 'update-info') 'Live update management inspection'
$baseline = $info.installation
$build = $info.worker.build
$journal = Read-UpdateJson $updater @('--config', $updateConfig, 'journal', 'status') 'Update journal inspection'
if ($info.managementVersion -ne 1 -or $info.error -or -not $baseline -or
    -not $build.buildId -or $build.buildId -cne $installed.identity.descriptor.build.buildId -or
    $baseline.workerBuildId -cne $build.buildId -or $baseline.workerConfigSha256 -cne $info.worker.configSha256 -or
    $baseline.baselineManifestSha256 -cne $build.sourceManifestSha256 -or
    $journal.info.installationId -cne $baseline.installationId -or $journal.info.scopeSha256 -cne $baseline.scopeSha256) {
    throw 'Installed runtime, live worker or source baseline differs. Resolve the mismatch before requesting an update.'
}
if ($journal.info.activeUpdateId) { throw "Update $($journal.info.activeUpdateId) is active. Inspect that operation first." }
if ($build.sourceCommit -ceq $SourceCommit -or $baseline.baselineManifestSha256 -ceq $ManifestSha256) {
    throw 'This source revision is already installed'
}
$source = Read-UpdateJson $updater @('verify-source', $settings.sourceDirectory, $baseline.baselineManifestSha256) 'Installed source verification'
if ($source.kind -cne 'source_verified' -or $source.manifestSha256 -cne $baseline.baselineManifestSha256 -or
    $source.sourceCommit -cne $build.sourceCommit) {
    throw 'Installed source tree differs from the live worker'
}

$key = 'standard-' + [guid]::NewGuid().ToString('D')
$status = Read-UpdateJson $worker @('--config', $config, 'update-status', $key) 'Update key inspection'
if ($status.managementVersion -ne 1 -or $status.error -or $status.operation -or
    $status.worker.generation -cne $info.worker.generation -or $status.worker.configSha256 -cne $info.worker.configSha256) {
    throw 'Worker changed during preparation or the request key is already in use'
}

Write-NewJson $requestFile @{
    request = @{
        contractVersion = 1
        idempotencyKey = $key
        source = @{ archiveName = $ArchiveName; archiveSha256 = $ArchiveSha256; manifestSha256 = $ManifestSha256; sourceCommit = $SourceCommit }
        expected = $baseline
    }
    desktop = $Desktop.ToLowerInvariant()
    reason = $Reason
}
@{ requestPath = $requestFile; idempotencyKey = $key; installedSourceCommit = $build.sourceCommit; targetSourceCommit = $SourceCommit } |
    ConvertTo-Json -Compress
