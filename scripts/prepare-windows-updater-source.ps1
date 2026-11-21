<# Prepare a pinned source archive for the first Standard installation. #>
[CmdletBinding(DefaultParameterSetName='Stage')]
param(
    [Parameter(Mandatory, ParameterSetName='Stage')]
    [Parameter(Mandatory, ParameterSetName='Publish')][string]$StageDirectory,
    [Parameter(Mandatory, ParameterSetName='StageInInstallation')][string]$InstallationRoot,
    [Parameter(Mandatory)][string]$VerifierExecutable,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$VerifierSha256,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
    [Parameter(Mandatory)][ValidatePattern('^(?:[0-9a-f]{40}|[0-9a-f]{64})$')][string]$SourceCommit,
    [Parameter(Mandatory, ParameterSetName='Stage')]
    [Parameter(Mandatory, ParameterSetName='StageInInstallation')][string]$SourceArchive,
    [Parameter(Mandatory, ParameterSetName='Stage')]
    [Parameter(Mandatory, ParameterSetName='StageInInstallation')][ValidatePattern('^[0-9a-f]{64}$')][string]$ArchiveSha256,
    [Parameter(Mandatory, ParameterSetName='Publish')][switch]$Publish,
    [Parameter(Mandatory, ParameterSetName='Publish')][string]$SourceDirectory,
    [Parameter(ParameterSetName='Publish')][ValidateNotNullOrEmpty()][string]$ArchiveDirectory,
    [Parameter(Mandatory, ParameterSetName='Publish')][ValidatePattern('^[0-9a-f]{64}$')][string]$PreviousManifestSha256
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ($env:OS -cne 'Windows_NT') { throw 'Native Windows source preparation required' }
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

function Full-DrivePath([string]$Path) {
    if ($Path -notmatch '^[A-Za-z]:[\\/]' -or $Path -match '(^|[\\/])\.\.([\\/]|$)') {
        throw "Expected an absolute drive path without traversal: $Path"
    }
    return [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($Path))
}
function Paths-Overlap([string]$First, [string]$Second) {
    return $First -ieq $Second -or
        $First.StartsWith($Second.TrimEnd('\')+'\', [StringComparison]::OrdinalIgnoreCase) -or
        $Second.StartsWith($First.TrimEnd('\')+'\', [StringComparison]::OrdinalIgnoreCase)
}
function Read-Verified([string[]]$Arguments) {
    $output = & $verifier @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Source verification failed: $($Arguments[0])" }
    return ($output -join "`n") | ConvertFrom-Json
}
function Assert-VerifiedSource([string]$Directory) {
    $verified = Read-Verified @('verify-source', $Directory, $ManifestSha256)
    if ($verified.kind -cne 'source_verified' -or $verified.manifestSha256 -cne $ManifestSha256 -or
        $verified.sourceCommit -cne $SourceCommit -or $verified.includesBuiltUi -ne $true) {
        throw 'Expected the pinned Standard source with built UI'
    }
}

$defaultStage = $PSCmdlet.ParameterSetName -eq 'StageInInstallation'
$stage = if ($defaultStage) {
    $root = Full-DrivePath $InstallationRoot
    if ($root -eq [IO.Path]::GetPathRoot($root) -or !(Test-Path -LiteralPath $root -PathType Container)) {
        throw 'Source staging requires an existing installation directory below the drive root'
    }
    Get-UpdaterWorkPath $root staging ('bootstrap-source-' + [guid]::NewGuid().ToString('N'))
} else {
    Full-DrivePath $StageDirectory
}
$stageParent = Split-Path -Parent $stage
$drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($stage))
Assert-SessionDirectory $stage
if ($stage -eq $drive.RootDirectory.FullName -or $drive.DriveType -ne [IO.DriveType]::Fixed -or
    (!$defaultStage -and !(Test-Path -LiteralPath $stageParent -PathType Container))) {
    throw 'Source staging requires a local fixed disk and an existing parent for an explicit stage path'
}
$verifier = Full-DrivePath $VerifierExecutable
Assert-SessionDirectory (Split-Path -Parent $verifier)
Assert-SessionFile $verifier
$pin = [IO.File]::Open($verifier, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
try {
    if ((Get-FileHash -InputStream $pin -Algorithm SHA256).Hash.ToLowerInvariant() -cne $VerifierSha256) {
        throw 'Source verifier differs from its pinned SHA-256'
    }
    $prepared = Join-Path $stage 'winbridge'
    if (!$Publish) {
        $archive = Full-DrivePath $SourceArchive
        Assert-SessionDirectory (Split-Path -Parent $archive)
        Assert-SessionFile $archive
        if (Test-Path -LiteralPath $stage) { throw "Source stage already exists: $stage" }
        $inputStream = [IO.File]::Open($archive, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        try {
            if ($inputStream.Length -gt 512MB -or $drive.AvailableFreeSpace -lt $inputStream.Length) {
                throw 'Archive exceeds the size limit or available storage'
            }
            if ((Get-FileHash -InputStream $inputStream -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ArchiveSha256) {
                throw 'Source archive differs from its pinned SHA-256'
            }
            if ($defaultStage) {
                Assert-SessionDirectory $stage
                [IO.Directory]::CreateDirectory($stageParent) | Out-Null
                Assert-SessionDirectory $stage
            }
            [void](New-Item -ItemType Directory -Path $stage)
            $copy = Join-Path $stage 'source.zip'
            $outputStream = [IO.File]::Open($copy, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
            try {
                $inputStream.Position = 0
                $inputStream.CopyTo($outputStream)
                $outputStream.Flush($true)
            } finally { $outputStream.Dispose() }
        } finally { $inputStream.Dispose() }
        $archivePin = [IO.File]::Open($copy, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
        try {
            $inspect = Read-Verified @('verify-archive', $copy, $ArchiveSha256, $ManifestSha256)
            if ($inspect.kind -cne 'source_archive_verified' -or $inspect.source.sourceCommit -cne $SourceCommit -or
                $inspect.source.includesBuiltUi -ne $true -or $drive.AvailableFreeSpace -lt $inspect.source.bytes) {
                throw 'Verified archive differs from the Standard source pin or exceeds available storage'
            }
            [IO.Compression.ZipFile]::ExtractToDirectory($copy, $stage, $false)
            Assert-VerifiedSource $prepared
        } finally { $archivePin.Dispose() }
        $receipt = @{schemaVersion=1; kind='winbridge_bootstrap_source_prepared'; stageDirectory=$stage; sourceDirectory=$prepared
            archiveSha256=$ArchiveSha256; manifestSha256=$ManifestSha256; sourceCommit=$SourceCommit}
        Write-NewJson (Join-Path $stage 'prepared.json') $receipt
        $receipt | ConvertTo-Json
        return
    }

    $source = Full-DrivePath $SourceDirectory
    $backup = if ($ArchiveDirectory) {
        Full-DrivePath $ArchiveDirectory
    } else {
        Get-UpdaterWorkPath (Split-Path -Parent $source) archives "legacy-source-$($PreviousManifestSha256.Substring(0,12))-$($ManifestSha256.Substring(0,12))"
    }
    $backupParent = Split-Path -Parent $backup
    foreach ($directory in @($source,$backup,$prepared)) { Assert-SessionDirectory $directory }
    if ([IO.Path]::GetPathRoot($source) -ine $drive.RootDirectory.FullName -or
        [IO.Path]::GetPathRoot($backup) -ine $drive.RootDirectory.FullName -or
        (Paths-Overlap $source $backup) -or (Paths-Overlap $source $stage) -or (Paths-Overlap $backup $stage) -or
        (Test-Path -LiteralPath $backup) -or ($ArchiveDirectory -and !(Test-Path -LiteralPath $backupParent -PathType Container))) {
        throw 'Source, stage and fresh archive require separate paths on the same local disk'
    }
    $readyPath = Join-Path $stage 'prepared.json'
    Assert-SessionFile $readyPath
    if ((Get-Item -LiteralPath $readyPath).Length -gt 65536) { throw 'Source stage receipt exceeds 64 KiB' }
    $ready = Get-Content -LiteralPath $readyPath -Raw | ConvertFrom-Json
    if ($ready.kind -cne 'winbridge_bootstrap_source_prepared' -or $ready.sourceDirectory -ine $prepared -or
        $ready.manifestSha256 -cne $ManifestSha256 -or $ready.sourceCommit -cne $SourceCommit) {
        throw 'Source stage receipt differs from the selected candidate'
    }
    Assert-VerifiedSource $prepared
    $previousManifest = Join-Path $source 'winbridge-source-manifest.json'
    Assert-SessionFile $previousManifest
    if ((Get-FileHash -LiteralPath $previousManifest -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PreviousManifestSha256) {
        throw 'Original source manifest changed since preparation'
    }
    if (!$ArchiveDirectory) {
        [IO.Directory]::CreateDirectory($backupParent) | Out-Null
    }
    Assert-SessionDirectory $backup
    $receipt = @{schemaVersion=1; kind='winbridge_bootstrap_source_publish'; sourceDirectory=$source
        archiveDirectory=$backup; previousManifestSha256=$PreviousManifestSha256
        stageSourceDirectory=$prepared; manifestSha256=$ManifestSha256; sourceCommit=$SourceCommit}
    Write-NewJson (Join-Path $stage 'publication-intent.json') $receipt
    try {
        [IO.Directory]::Move($source, $backup)
        $archivedManifest = Join-Path $backup 'winbridge-source-manifest.json'
        Assert-SessionFile $archivedManifest
        if ((Get-FileHash -LiteralPath $archivedManifest -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PreviousManifestSha256) {
            throw 'Original source archive differs after the move'
        }
        [IO.Directory]::Move($prepared, $source)
        Assert-VerifiedSource $source
        $receipt.passed = $true
        Write-NewJson (Join-Path $stage 'publication-result.json') $receipt
        $receipt | ConvertTo-Json
    } catch {
        throw "Source publication stopped. Preserve $source, $backup and $stage for recovery. $($_.Exception.Message)"
    }
} finally { $pin.Dispose() }
