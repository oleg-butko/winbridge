<# Verify and archive one exact guard in an offline validation runtime. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][string]$HelperExecutable,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$HelperSha256,
    [Parameter(Mandatory)][guid]$UpdateId,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$GuardSha256
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ($env:OS -cne 'Windows_NT') { throw 'Native Windows validation required' }
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

$runtime = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($RuntimeDirectory))
if ((Split-Path -Leaf $runtime) -cnotmatch '^runtime-test(?:-20[45])?$') {
    throw 'Fixture requires a stable test runtime'
}
Assert-SessionDirectory $runtime
$config = Join-Path $runtime 'winbridge-worker.local.json'
$worker = Join-Path $runtime 'winbridge-worker.exe'
$updater = Join-Path $runtime 'winbridge-update.exe'
$updaterConfig = Join-Path $runtime 'winbridge-update.local.json'
foreach ($path in @($config,$worker,$updater,$updaterConfig,$HelperExecutable)) {
    Assert-SessionFile $path
}
Assert-SessionDirectory (Split-Path -Parent $HelperExecutable)
$settings = Get-Content -LiteralPath $config -Raw | ConvertFrom-Json
$state = [IO.Path]::GetFullPath($settings.stateDirectory)
Assert-SessionDirectory $state

function Read-JsonCli([string]$Executable, [string[]]$Arguments) {
    $output = & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Original CLI observation failed in $Executable" }
    ($output -join "`n") | ConvertFrom-Json
}
function Hash-File([string]$Path) {
    Assert-SessionFile $Path
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function State-Files {
    $hashes = [ordered]@{}
    foreach ($journal in @((Join-Path $state 'journal.sqlite'),(Join-Path $runtime 'update-state/updates.sqlite'))) {
        $hashes[$journal] = Hash-File $journal
        if (Test-Path -LiteralPath ($journal + '-wal')) { $hashes[$journal + '-wal'] = Hash-File ($journal + '-wal') }
    }
    $hashes | ConvertTo-Json -Compress
}

$guard = Join-Path $state 'worker-update-guard.json'
$archive = Join-Path $state "worker-update-guard.completed-$UpdateId.json"
if ((Hash-File $guard) -cne $GuardSha256 -or (Test-Path -LiteralPath $archive)) {
    throw 'Expected original guard and a fresh archive path'
}
$before = State-Files
$baseline = Read-JsonCli $worker @('--config',$config,'verify-runtime')
$root = Read-JsonCli $updater @('--config',$updaterConfig,'journal','status',[string]$UpdateId)
if ($root.update.updateId -cne [string]$UpdateId -or $root.update.phase -cne 'committed' -or $null -ne $root.info.activeUpdateId) {
    throw 'Expected the nominated committed update and no active updater'
}
$helper = [IO.File]::Open($HelperExecutable,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try {
    if ((Get-FileHash -InputStream $helper -Algorithm SHA256).Hash.ToLowerInvariant() -cne $HelperSha256) {
        throw 'Helper SHA-256 differs from the compiled report'
    }
    $argv = @('--config',$config,'reconcile-completed-restart',$runtime)
    $wrongId = & $HelperExecutable @argv ([string][guid]::NewGuid()) 2>&1
    if ($LASTEXITCODE -eq 0 -or ($wrongId -join "`n") -notmatch 'differs from the exact requested update' -or
        (Hash-File $guard) -cne $GuardSha256 -or (State-Files) -cne $before) {
        throw 'Wrong-ID refusal did not preserve guard and journals'
    }
    $result = Read-JsonCli $HelperExecutable ($argv + [string]$UpdateId)
    if ($result.updateId -cne [string]$UpdateId -or
        $result.archivedGuard.Replace('\\?\','') -ine $archive -or
        (Test-Path -LiteralPath $guard) -or (Hash-File $archive) -cne $GuardSha256) {
        throw 'Original guard archive did not verify'
    }
    $duplicate = & $HelperExecutable @argv ([string]$UpdateId) 2>&1
    if ($LASTEXITCODE -eq 0 -or ($duplicate -join "`n") -notmatch 'no startup guard to reconcile' -or
        (Hash-File $archive) -cne $GuardSha256 -or (State-Files) -cne $before) {
        throw 'Repeated request did not preserve archive and journals'
    }
    $final = Read-JsonCli $worker @('--config',$config,'verify-runtime')
    $beforeImage = $baseline.identity | Select-Object * -ExcludeProperty process | ConvertTo-Json -Depth 10 -Compress
    $afterImage = $final.identity | Select-Object * -ExcludeProperty process | ConvertTo-Json -Depth 10 -Compress
    if ($beforeImage -cne $afterImage) { throw 'Installed runtime identity changed' }
    @{kind='completed_restart_guard_archived';updateId=[string]$UpdateId;archive=$archive;
        archiveSha256=$GuardSha256;wrongIdRefused=$true;repeatRefused=$true;journalsEqual=$true;
        setId=$final.identity.setId;sourceCommit=$final.identity.descriptor.build.sourceCommit} |
        ConvertTo-Json -Depth 5 -Compress
} finally { $helper.Dispose() }
