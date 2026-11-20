<# Run ordinary serve once on an offline, completed test installation. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][guid]$UpdateId,
    [Parameter(Mandatory)][guid]$SetId,
    [Parameter(Mandatory)][guid]$PreviousGeneration,
    [Parameter(Mandatory)][guid]$JournalIncarnation,
    [Parameter(Mandatory)][string]$TestInstanceId,
    [Parameter(Mandatory)][string]$ControllerUrl,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$GuardSha256,
    [Parameter(Mandatory)][string]$HistoryReceiptPath,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$HistoryReceiptSha256,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [ValidateRange(10,1200)][int]$TimeoutSeconds = 900
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ($env:OS -cne 'Windows_NT') { throw 'Native Windows validation required' }
# Native worker JSON and diagnostics contain UTF-8 even in a managed job
# without an interactive Windows console.
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

$runtime = [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetFullPath($RuntimeDirectory))
$report = [IO.Path]::GetFullPath($ReportDirectory)
if ((Split-Path -Leaf $runtime) -cne 'runtime-test' -or $TestInstanceId -cnotmatch '^installed-update-test-[0-9]+$' -or
    ([IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime))).DriveType -ne [IO.DriveType]::Fixed) {
    throw 'Expected an isolated installed-update test slot on a fixed disk'
}
foreach ($path in @($runtime, $report, (Split-Path -Parent $HistoryReceiptPath))) { Assert-SessionDirectory $path }
if (Test-Path -LiteralPath $report) { throw 'An attempt already has a report directory. Inspect its intent and result.' }

$worker = Join-Path $runtime 'winbridge-worker.exe'
$workerConfig = Join-Path $runtime 'winbridge-worker.local.json'
$updater = Join-Path $runtime 'winbridge-update.exe'
$updaterConfig = Join-Path $runtime 'winbridge-update.local.json'
$manifest = Join-Path $runtime 'winbridge-installed-set.json'
foreach ($path in @($worker, $workerConfig, $updater, $updaterConfig, $manifest, $HistoryReceiptPath)) {
    Assert-SessionFile $path
}
$config = Get-Content -LiteralPath $workerConfig -Raw | ConvertFrom-Json -AsHashtable
if ($config.instanceId -cne $TestInstanceId -or $config.worker.controllerUrl -cne $ControllerUrl -or
    $config.worker.Contains('controllerTopology')) {
    throw 'Worker config differs from the expected single-controller test scope'
}
$state = [IO.Path]::GetFullPath($config.stateDirectory)
$configSha256 = (Get-FileHash -LiteralPath $workerConfig -Algorithm SHA256).Hash.ToLowerInvariant()
Assert-SessionDirectory $state
$guard = Join-Path $state 'worker-update-guard.json'
$archive = Join-Path $state "worker-update-guard.completed-$UpdateId.json"

function Read-CliJson([string]$Image, [string[]]$Arguments) {
    $output = & $Image @Arguments
    if ($LASTEXITCODE -ne 0) { throw "CLI observation failed for $($Arguments[-1])" }
    ($output -join "`n") | ConvertFrom-Json -AsHashtable
}

function Get-PinnedHash([string]$Path) {
    Assert-SessionFile $Path
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

# Require the original, still-active file. Keep a previous archive or failed attempt intact.
Assert-SessionFile $archive
if (-not (Test-Path -LiteralPath $guard -PathType Leaf) -or
    (Get-PinnedHash $guard) -cne $GuardSha256 -or (Test-Path -LiteralPath $archive)) {
    throw 'Expected original guard and unused archive path'
}
$guardData = Get-Content -LiteralPath $guard -Raw | ConvertFrom-Json -AsHashtable
if ($guardData.spec.updateId -cne [string]$UpdateId -or $guardData.spec.journalIncarnation -cne [string]$JournalIncarnation) {
    throw 'Startup guard belongs to another update or worker journal'
}
if ((Get-PinnedHash $manifest) -cne $ManifestSha256 -or
    (Get-PinnedHash $HistoryReceiptPath) -cne $HistoryReceiptSha256) {
    throw 'Installed manifest or history receipt differs from its expected hash'
}
$installed = Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json -AsHashtable
foreach ($image in @($worker, $updater)) {
    $entry = @($installed.artifacts | Where-Object { $_.name -ceq (Split-Path -Leaf $image) })
    if ($entry.Count -ne 1 -or (Get-PinnedHash $image) -cne $entry[0].sha256) {
        throw 'Installed command image differs from its manifest'
    }
}
$history = Get-Content -LiteralPath $HistoryReceiptPath -Raw | ConvertFrom-Json -AsHashtable
if (-not $history.task.taskId -or $history.task.status -cne 'succeeded' -or
    $history.task.exitCode -ne 0 -or @($history.chunks).Count -lt 1) {
    throw 'Expected a pinned successful fixture with captured output'
}

$running = @(Get-CimInstance Win32_Process -Filter "Name='winbridge-worker.exe' OR Name='winbridge-desktop.exe' OR Name='winbridge-update.exe'")
if (@($running | Where-Object { -not $_.ExecutablePath -or
    $_.ExecutablePath.Replace('\\?\','').StartsWith($runtime + '\', [StringComparison]::OrdinalIgnoreCase) }).Count) {
    throw 'Test runtime still has live processes or their paths cannot be confirmed. Stop the exact test cohort first.'
}
$journalPath = Join-Path $runtime 'update-state/updates.sqlite'
Assert-SessionDirectory (Split-Path -Parent $journalPath)
function Get-UpdaterJournalHashes {
    $hashes = [ordered]@{ main = Get-PinnedHash $journalPath }
    $wal = $journalPath + '-wal'
    Assert-SessionFile $wal
    # A readonly SQLite connection can materialize a zero-length WAL.
    $item = Get-Item -LiteralPath $wal -ErrorAction SilentlyContinue
    if ($item -and $item.Length -gt 0) {
        $hashes.wal = Get-PinnedHash $wal
    }
    $hashes | ConvertTo-Json -Compress
}
$journalHashes = Get-UpdaterJournalHashes
$root = Read-CliJson $updater @('--config', $updaterConfig, 'journal', 'status', [string]$UpdateId)
if ($root.info.activeUpdateId -or $root.update.updateId -cne [string]$UpdateId -or $root.update.phase -cne 'committed') {
    throw 'Expected the exact committed update with no active updater operation'
}
$verified = Read-CliJson $worker @('--config', $workerConfig, 'verify-runtime')
if ($verified.kind -cne 'worker_runtime_verification' -or $verified.identity.setId -cne [string]$SetId -or
    $verified.identity.manifestSha256 -cne $ManifestSha256) {
    throw 'Original installed worker no longer matches the pinned set'
}
Write-NewJson (Join-Path $report 'intent.json') @{
    updateId=$UpdateId; setId=$SetId; previousGeneration=$PreviousGeneration; journalIncarnation=$JournalIncarnation
    guardSha256=$GuardSha256; manifestSha256=$ManifestSha256; originalTaskId=$history.task.taskId
    runtimeDirectory=$runtime; controller=$ControllerUrl; workerStarted=$false
}

# Run the ordinary entry point under the caller's managed Windows test job.
# This process will be shut down after the probe and does not run another update.
$start = [Diagnostics.ProcessStartInfo]::new($worker)
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$start.StandardOutputEncoding = [Text.UTF8Encoding]::new($false)
$start.StandardErrorEncoding = [Text.UTF8Encoding]::new($false)
foreach ($argValue in @('--config', $workerConfig, 'serve')) { $start.ArgumentList.Add($argValue) }
$process = [Diagnostics.Process]::new()
$process.StartInfo = $start
$proof = @{ kind='completed_cold_start'; updateId=$UpdateId; passed=$false; cleanupConfirmed=$false }
$stdout = $null
$stderr = $null
$started = $false
try {
    $started = $process.Start()
    if (-not $started) { throw 'Windows did not start the test worker' }
    $proof.processId = $process.Id
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($process.HasExited) { throw 'Owned worker exited before cold-start readiness' }
        $info = Get-SessionWorkerInfo $worker $workerConfig
        if ($info -and $info.controllerConnection -and $info.controllerConnection.state -ceq 'connected') { break }
        Start-Sleep -Milliseconds 750
    } while ($clock.Elapsed.TotalSeconds -lt $TimeoutSeconds)
    if (-not $info -or -not $info.controllerConnection -or $info.controllerConnection.state -cne 'connected' -or
        $info.controllerConnection.url -cne $ControllerUrl -or -not $info.controllerConnection.sessionId -or
        -not $info.controllerConnection.lastConfirmedAtMs -or
        $info.instanceId -cne $TestInstanceId -or $info.build.buildId -cne $verified.identity.descriptor.build.buildId -or
        -not $info.generation -or $info.generation -ceq [string]$PreviousGeneration -or
        $info.fencedRequests.context.journalIncarnation -cne [string]$JournalIncarnation -or
        $info.activeTaskCount -ne 0 -or $info.maintenanceError -or $info.journalRecoveryRequired) {
        throw 'Cold worker did not confirm the test controller and original journal with a new generation'
    }
    $management = Read-CliJson $worker @('--config', $workerConfig, 'update-info')
    $birth = [string]$process.StartTime.ToUniversalTime().ToFileTimeUtc()
    if ($management.error -or $management.worker.process.processId -ne $process.Id -or
        $management.worker.process.birth -cne $birth -or
        $management.worker.configSha256 -cne $configSha256 -or $management.worker.generation -cne $info.generation) {
        throw 'Management observation did not come from the newly started process'
    }
    if ((Test-Path -LiteralPath $guard) -or (Get-PinnedHash $archive) -cne $GuardSha256 -or
        (Get-PinnedHash $manifest) -cne $ManifestSha256) {
        throw 'Cold startup did not archive the original guard and retain the installed set'
    }
    $task = (Read-CliJson $worker @('--config', $workerConfig, 'get', $history.task.taskId)).task
    $output = (Read-CliJson $worker @('--config', $workerConfig, 'output', $history.task.taskId)).chunks
    $observed = @{ task=$task; chunks=$output }
    Write-NewJson (Join-Path $report 'observed-history.json') $observed
    foreach ($key in @('task', 'chunks')) {
        if ((ConvertTo-Json -InputObject $observed[$key] -Depth 30 -Compress) -cne
            (ConvertTo-Json -InputObject $history[$key] -Depth 30 -Compress)) {
            throw "Historical task $key differs after cold start"
        }
    }
    $after = Read-CliJson $updater @('--config', $updaterConfig, 'journal', 'status', [string]$UpdateId)
    if ((Get-UpdaterJournalHashes) -cne $journalHashes -or
        (ConvertTo-Json -InputObject $after -Depth 30 -Compress) -cne
        (ConvertTo-Json -InputObject $root -Depth 30 -Compress)) {
        throw 'Updater journal observation changed during cold start'
    }
    $proof.generation = $info.generation
    $proof.processBirth = $birth
    $proof.journalIncarnation = $JournalIncarnation
    $proof.controllerConnection = $info.controllerConnection
    $proof.archivedGuardSha256 = $GuardSha256
    $proof.updaterJournalUnchanged = $true
    $proof.originalTaskId = $task.taskId
    $proof.passed = $true
} catch {
    $proof.error = $_.Exception.Message
    throw
} finally {
    try {
        if ($started) {
            if (-not $process.HasExited) { $process.Kill($true) }
            if (-not $process.WaitForExit(15000)) { throw 'Owned cold worker termination is unconfirmed' }
            $proof.exitCode = $process.ExitCode
            if ($stdout -and -not $stdout.Wait(5000)) { throw 'Owned stdout pipe did not close' }
            if ($stderr -and -not $stderr.Wait(5000)) { throw 'Owned stderr pipe did not close' }
            if ($stdout) { $proof.stdout = $stdout.Result }
            if ($stderr) { $proof.stderr = $stderr.Result }
        }
        $proof.cleanupConfirmed = $true
        if ($proof.passed) {
            $prefix = 'WinBridge: guard завершённого обновления сохранён в '
            $lines = @($proof.stderr -split '\r?\n' | Where-Object { $_.StartsWith($prefix, [StringComparison]::Ordinal) })
            if ($lines.Count -ne 1 -or $lines[0].Substring($prefix.Length).Replace('\\?\','') -ine $archive) {
                $proof.passed = $false
                $proof.error = 'The owned serve process did not report archiving the exact guard'
            }
        }
    } catch {
        $proof.passed = $false
        $proof.cleanupError = $_.Exception.Message
        throw
    } finally {
        $process.Dispose()
        Write-NewJson (Join-Path $report 'result.json') $proof
    }
}
if (-not $proof.passed) { throw $proof.error }
$proof | ConvertTo-Json -Depth 10 -Compress
