<#
.SYNOPSIS
Verify a legacy-to-Standard bootstrap using a new local IPC-only test installation.
.DESCRIPTION
Creates its own legacy state, runs a task, verifies refusal while that worker
is running, then installs the reviewed candidate and checks the same history.
Preserves its test directory and logs. No Windows builds or Desktop windows.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RunDirectory,
    [Parameter(Mandatory)][string]$LegacyReleaseArchive,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$LegacyWorkerSha256,
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$CandidateDirectory,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$ManifestSha256,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{64}$')][string]$CandidateReportSha256,
    [Parameter(Mandatory)][string]$CargoExecutable
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
Set-StrictMode -Version Latest
if ($env:OS -cne 'Windows_NT') { throw 'Native Windows test required' }
. (Join-Path $PSScriptRoot 'session-runtime.ps1')

function Read-JsonCommand([string]$Executable, [string[]]$Arguments) {
    $raw = & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Worker CLI failed: $($Arguments[2])" }
    return ($raw -join "`n") | ConvertFrom-Json
}
function Sha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function Start-TestWorker([string]$Config, [string]$Label) {
    $process = Start-Process -FilePath $worker -ArgumentList @('--config', ('"'+$Config+'"'), 'serve') `
        -WorkingDirectory $runtime -WindowStyle Hidden -PassThru `
        -RedirectStandardOutput (Join-Path $run "$Label-stdout.log") -RedirectStandardError (Join-Path $run "$Label-stderr.log")
    $null = $process.Handle
    return $process
}
function Wait-WorkerReady($Process, [string]$Config) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($Process.HasExited) { throw "Test worker exited early: $($Process.ExitCode)" }
        $info = Get-SessionWorkerInfo $worker $Config
        if ($info) { return $info }
        Start-Sleep -Milliseconds 200
    } while ($timer.Elapsed.TotalSeconds -lt 30)
    throw 'Test worker IPC did not become ready'
}
function Stop-TestWorker($Process) {
    if (!$Process) { return }
    try {
        if (!$Process.HasExited) { $Process.Kill() }
        if (!$Process.WaitForExit(10000)) { throw 'Test worker exit could not be confirmed' }
    } finally { $Process.Dispose() }
}
function Run-TestTask([string]$Config, [string]$Label, [string]$Key) {
    $file = Join-Path $run "$Label-task.json"
    Write-NewJson $file @{
        protocolVersion=1;requestId=[Guid]::NewGuid().ToString();projectId='fixture';idempotencyKey=$Key;timeoutMs=10000
        command=@{kind='recipe';recipeId='fixture-success';arguments=@()}
    }
    $task = (Read-JsonCommand $worker @('--config',$Config,'submit',$file)).task
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($task.status -in @('queued','running') -and $timer.Elapsed.TotalSeconds -lt 15) {
        Start-Sleep -Milliseconds 100
        $task = (Read-JsonCommand $worker @('--config',$Config,'get',$task.taskId)).task
    }
    if ($task.status -cne 'succeeded' -or $task.exitCode -ne 0) { throw 'Fixture did not complete successfully' }
    return $task
}

$run = [IO.Path]::GetFullPath($RunDirectory)
Assert-SessionDirectory $run
if (Test-Path -LiteralPath $run) { throw 'Test run directory already exists' }
$drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($run))
if ($drive.DriveType -ne [IO.DriveType]::Fixed) { throw 'Local fixed disk required' }
$freeBytesBefore = $drive.AvailableFreeSpace
$runtime = Join-Path $run 'runtime'
$project = Join-Path $runtime 'project'
$state = Join-Path $runtime 'state'
$archive = Join-Path $run '.winbridge' 'updater' 'archives' "legacy-runtime-$($LegacyWorkerSha256.Substring(0,12))-$($ManifestSha256.Substring(0,12))"
$packages = Join-Path $run 'packages'
$cache = Join-Path $run 'cache'
$legacyConfig = Join-Path $runtime 'winbridge-worker.multi-controller.json'
$fixedConfig = Join-Path $runtime 'winbridge-worker.local.json'
$desktopConfig = Join-Path $runtime 'winbridge-desktop.local.json'
$desktopState = Join-Path $runtime 'winbridge-desktop-state.local.json'
$worker = Join-Path $runtime 'winbridge-worker.exe'
foreach ($path in @($project,$packages,$cache)) { [IO.Directory]::CreateDirectory($path) | Out-Null }
$zip = [IO.Compression.ZipFile]::OpenRead([IO.Path]::GetFullPath($LegacyReleaseArchive))
try {
    $entry = $zip.GetEntry('winbridge-worker.exe')
    if (!$entry -or $entry.Length -gt 100MB) { throw 'Expected legacy worker release artifact' }
    [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $worker, $false)
} finally { $zip.Dispose() }
if ((Sha256 $worker) -cne $LegacyWorkerSha256) { throw 'Legacy worker image hash differs' }
$reportFile = Join-Path $CandidateDirectory 'candidate-report.json'
if ((Sha256 $reportFile) -cne $CandidateReportSha256) { throw 'Candidate report hash differs' }
$candidate = Get-Content -LiteralPath $reportFile -Raw | ConvertFrom-Json
foreach ($name in @('winbridge-fixture.exe','winbridge-desktop.exe')) {
    $sourceImage = Join-Path (Join-Path $CandidateDirectory 'payload') $name
    $artifact = @($candidate.artifacts | Where-Object name -CEQ $name)
    if ($artifact.Count -ne 1 -or (Sha256 $sourceImage) -cne $artifact[0].sha256) { throw "Candidate image changed: $name" }
    [IO.File]::Copy($sourceImage,(Join-Path $runtime $name),$false)
}
Write-NewJson $legacyConfig @{
    schemaVersion=1;instanceId='legacy-test-'+[Guid]::NewGuid().ToString('N');nodeId='windows-legacy-test';stateDirectory=$state
    worker=@{keepRunningOnUiExit=$true}
    projects=@(@{id='fixture';workspaceRoot=$project;allowDirectCommands=$false;maxConcurrentMutations=1
        recipes=@(@{id='fixture-success';executable=(Join-Path $runtime 'winbridge-fixture.exe');arguments=@('success');workingDirectory='.';timeoutMs=10000})})
}
Write-NewJson $fixedConfig @{fixtureMarker='original unused config'}
$reportDirectory = Join-Path $runtime 'logs'
Write-NewJson $desktopConfig @{schemaVersion=1;workerConfigPath=[IO.Path]::GetFileName($legacyConfig);reportDirectory=$reportDirectory}
Write-NewJson $desktopState @{fixtureMarker='original form state'}
$oldConfigSha = Sha256 $legacyConfig
$oldDesktopStateSha = Sha256 $desktopState
$oldFixedSha = Sha256 $fixedConfig
$oldDesktopSha = Sha256 $desktopConfig
$boot = @{
    RuntimeDirectory=$runtime;SourceDirectory=$SourceDirectory;CandidateDirectory=$CandidateDirectory;ManifestSha256=$ManifestSha256
    CandidateReportSha256=$CandidateReportSha256;WorkerConfigTemplate=$legacyConfig;SourcePackagesDirectory=$packages
    CompilerCacheDirectory=$cache;CargoExecutable=$CargoExecutable;LegacyWorkerSha256=$LegacyWorkerSha256
}
$initializer = Join-Path $PSScriptRoot 'initialize-windows-updater.ps1'
$old = Start-TestWorker $legacyConfig 'legacy'
try {
    $legacyInfo = Wait-WorkerReady $old $legacyConfig
    $task = Run-TestTask $legacyConfig 'before' 'legacy-history'
    $output = Read-JsonCommand $worker @('--config',$legacyConfig,'output',$task.taskId,'0')
    if (@($output.chunks | Where-Object stream -CEQ 'stdout').Count -eq 0 -or
        @($output.chunks | Where-Object stream -CEQ 'stderr').Count -eq 0) { throw 'Expected both legacy output streams' }
    $plan = ((& $initializer @boot -PlanOnly) -join "`n") | ConvertFrom-Json
    if ($plan.kind -cne 'winbridge_updater_legacy_plan' -or $plan.readOnly -ne $true -or
        $plan.legacyConfigSha256 -cne $oldConfigSha -or $plan.archiveDirectory -ine $archive -or
        $plan.stateDirectory -ine $state -or $old.Id -notin $plan.liveProcesses.processId -or
        @($plan.archiveFiles).Count -ne 5 -or $old.HasExited -or (Test-Path -LiteralPath (Join-Path $run '.winbridge')) -or
        (Test-Path -LiteralPath (Join-Path $runtime '.winbridge-bootstrap.json')) -or
        (Test-Path -LiteralPath (Join-Path $runtime 'update-state')) -or (Sha256 $worker) -cne $LegacyWorkerSha256) {
        throw 'Read-only planning did not verify the expected live installation and archive'
    }
    $refusal = $null
    try { $null = & $initializer @boot } catch { $refusal = $_.Exception.Message }
    if ($refusal -notlike '*still running*' -or (Test-Path -LiteralPath $archive) -or (Sha256 $worker) -cne $LegacyWorkerSha256) {
        throw 'Bootstrap must refuse the live worker before writes'
    }
} finally { Stop-TestWorker $old }

$journal = Join-Path $state 'journal.sqlite'
$journalSha = Sha256 $journal
$fresh = $boot.Clone()
$fresh.Remove('LegacyWorkerSha256')
$refusal = $null
try { $null = & $initializer @fresh } catch { $refusal = $_.Exception.Message }
if ($refusal -notlike '*requires an empty runtime*') { throw 'Default bootstrap must refuse an existing runtime' }
$wrong = $boot.Clone()
$wrong.LegacyWorkerSha256 = '0'*64
$refusal = $null
try { $null = & $initializer @wrong } catch { $refusal = $_.Exception.Message }
if ($refusal -notlike '*differs from the supplied executable hash*' -or (Test-Path -LiteralPath $archive) -or
    (Test-Path -LiteralPath (Join-Path $runtime '.winbridge-bootstrap.json'))) { throw 'Bootstrap must refuse a foreign image before writes' }
$guard = Join-Path $state 'journal-recovery.required'
Write-NewJson $guard @{fixtureMarker='test recovery barrier'}
try {
    $refusal = $null
    try { $null = & $initializer @boot } catch { $refusal = $_.Exception.Message }
    if ($refusal -notlike '*Resolve the existing state guard*' -or (Test-Path -LiteralPath $archive) -or
        (Test-Path -LiteralPath (Join-Path $runtime '.winbridge-bootstrap.json'))) { throw 'Bootstrap must preserve an existing recovery barrier' }
} finally { [IO.File]::Delete($guard) }
$refusal = $null
try { $null = & $initializer @boot -LegacyConfigSha256 ('0'*64) } catch { $refusal = $_.Exception.Message }
if ($refusal -notlike '*differs from the supplied configuration hash*' -or
    (Test-Path -LiteralPath $archive) -or (Test-Path -LiteralPath (Join-Path $runtime '.winbridge-bootstrap.json'))) {
    throw 'Bootstrap must refuse a changed configuration before writes'
}
$result = ((& $initializer @boot -LegacyConfigSha256 $plan.legacyConfigSha256) -join "`n") | ConvertFrom-Json
if (!$result.passed -or $result.workerStarted -or $result.legacyArchive -ine $archive -or
    (Sha256 $journal) -cne $journalSha -or (Sha256 $legacyConfig) -cne $oldConfigSha -or (Sha256 $fixedConfig) -cne $oldConfigSha -or
    (Sha256 $desktopState) -cne $oldDesktopStateSha -or (Sha256 (Join-Path $archive 'winbridge-worker.exe')) -cne $LegacyWorkerSha256 -or
    (Sha256 (Join-Path $archive 'winbridge-worker.local.json')) -cne $oldFixedSha -or
    (Sha256 (Join-Path $archive 'winbridge-desktop.local.json')) -cne $oldDesktopSha) { throw 'Legacy files, state or configuration were displaced' }
$desktop = Get-Content -LiteralPath $desktopConfig -Raw | ConvertFrom-Json
if ($desktop.workerConfigPath -cne 'winbridge-worker.local.json' -or $desktop.reportDirectory -cne $reportDirectory) { throw 'Desktop config was not preserved and rebound' }
$new = Start-TestWorker $fixedConfig 'standard'
try {
    $newInfo = Wait-WorkerReady $new $fixedConfig
    $preserved = (Read-JsonCommand $worker @('--config',$fixedConfig,'get',$task.taskId)).task
    $preservedOutput = Read-JsonCommand $worker @('--config',$fixedConfig,'output',$task.taskId,'0')
    if (($preserved | ConvertTo-Json -Depth 20 -Compress) -cne ($task | ConvertTo-Json -Depth 20 -Compress) -or
        ($preservedOutput | ConvertTo-Json -Depth 20 -Compress) -cne ($output | ConvertTo-Json -Depth 20 -Compress) -or
        $newInfo.fencedRequests.context.journalIncarnation -cne $legacyInfo.fencedRequests.context.journalIncarnation -or
        $newInfo.generation -ceq $legacyInfo.generation) { throw 'Task history or journal identity differs after bootstrap' }
    $management = Read-JsonCommand $worker @('--config',$fixedConfig,'update-info')
    if ($management.error -or $management.worker.build.sourceCommit -cne $result.sourceCommit) { throw 'Installed management did not bind to the new worker' }
    $nextTask = Run-TestTask $fixedConfig 'after' 'after-migration'
} finally { Stop-TestWorker $new }
$proof = @{kind='legacy-bootstrap-test';passed=$true;sourceCommit=$result.sourceCommit;legacyTask=$task.taskId;newTask=$nextTask.taskId
    deliveredBytes=($output.chunks | ForEach-Object {$_.bytes.Count} | Measure-Object -Sum).Sum
    journalIncarnation=$newInfo.fencedRequests.context.journalIncarnation;legacyArchive=$archive;stateDirectory=$state
    livePlanReadOnly=$true;refusedWrongConfigHash=$true
    refusedLive=$true;refusedWrongImage=$true;refusedRecovery=$true;freshRefusedOccupied=$true
    freeBytesBefore=$freeBytesBefore;freeBytesAfter=$drive.AvailableFreeSpace}
Write-NewJson (Join-Path $run 'legacy-bootstrap-proof.json') $proof
$proof | ConvertTo-Json -Compress
