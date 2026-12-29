<# Exercise the ordinary Desktop update entry once in a prepared test slot.
   Save/Exit starts one marked minimized test window. Headless tray validation opens no window. #>
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][string]$ObserverWorkerExecutable,
    [Parameter(Mandatory)][string]$RequestPath,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [Parameter(Mandatory)][guid]$ExpectedSetId,
    [Parameter(Mandatory)][guid]$ExpectedGeneration,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedSourceCommit,
    [switch]$ExpectBackgroundTray,
    [switch]$ExpectNoDesktop,
    [switch]$ExpectPreparationNotice,
    [int]$ExistingDesktopPid,
    [long]$ExistingDesktopStartedAtMs,
    [ValidateRange(60, 2400)][int]$TimeoutSeconds = 1920,
    [ValidateRange(1, 2400)][int]$IdleTimeoutSeconds = 600
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
# Status and JSONL records have phase-dependent fields. Keep the same parsing
# behavior when an operator invokes this script from a strict parent scope.
Set-StrictMode -Off
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$runtime = [IO.Path]::GetFullPath($RuntimeDirectory)
$observer = [IO.Path]::GetFullPath($ObserverWorkerExecutable)
$report = [IO.Path]::GetFullPath($ReportDirectory)
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT -or
    [IO.Path]::GetFileName($runtime) -notmatch '^runtime-test(?:-[0-9]+)?$' -or
    $observer.StartsWith($runtime + '\', [StringComparison]::OrdinalIgnoreCase) -or
    $report.Equals($runtime, [StringComparison]::OrdinalIgnoreCase) -or
    $report.StartsWith($runtime + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Expected a Windows test slot with an independent observer and report directory'
}
foreach ($directory in @($runtime, (Split-Path -Parent $observer), $report)) { Assert-SessionDirectory $directory }
foreach ($file in @($observer, $RequestPath)) { Assert-SessionFile $file }
if (Test-Path -LiteralPath $report) { throw 'Report location already exists. Retain the original observation.' }
$drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime))
$freeBytes = $drive.AvailableFreeSpace
if ($freeBytes -lt 6GB) {
    throw 'Windows update requires at least 6 GiB free'
}
$inputData = Get-Content -LiteralPath $RequestPath -Raw | ConvertFrom-Json
$key = $inputData.request.idempotencyKey
$target = $inputData.request.source.sourceCommit
$saveAndExit = $inputData.desktop -ceq 'save_and_exit'
$reuseDesktop = $PSBoundParameters.ContainsKey('ExistingDesktopPid') -or
    $PSBoundParameters.ContainsKey('ExistingDesktopStartedAtMs')
if (($ExpectNoDesktop -and ($saveAndExit -or $ExpectBackgroundTray)) -or
    (-not $saveAndExit -and ($inputData.desktop -cne 'headless' -or (-not $ExpectBackgroundTray -and -not $ExpectNoDesktop))) -or
    ($ExpectPreparationNotice -and -not $saveAndExit) -or
    ($reuseDesktop -and (-not $saveAndExit -or $ExistingDesktopPid -le 0 -or $ExistingDesktopStartedAtMs -le 0)) -or
    -not $key -or $target -cnotmatch '^[0-9a-f]{40}$') {
    throw 'Expected a pinned Save/Exit or explicit headless tray/no-Desktop request'
}
$worker = Join-Path $runtime 'winbridge-worker.exe'
$config = Join-Path $runtime 'winbridge-worker.local.json'
$updater = Join-Path $runtime 'winbridge-update.exe'
$updaterConfig = Join-Path $runtime 'winbridge-update.local.json'
$desktopPath = Join-Path $runtime 'winbridge-desktop.exe'
$desktopLog = Join-Path $runtime 'logs/desktop.jsonl'
$projectionPath = Join-Path $runtime 'update-state/desktop-status.json'
function Assert-NoTestDesktop {
    foreach ($process in @(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'")) {
        if (-not $process.ExecutablePath) { throw 'Cannot identify live Desktop; preserve this attempt' }
        if ($process.ExecutablePath.Replace('\\?\', '') -ieq $desktopPath) {
            throw 'Headless no-Desktop check found a Desktop in the test runtime'
        }
    }
}
if ($ExpectNoDesktop) {
    Assert-SessionFile $updaterConfig
    $updaterSettings = Get-Content -LiteralPath $updaterConfig -Raw | ConvertFrom-Json
    $trayPreference = $updaterSettings.installation.PSObject.Properties['notifyDesktopInTray']
    if (-not $updaterSettings.installation -or
        ($trayPreference -and ($trayPreference.Value -isnot [bool] -or $trayPreference.Value))) {
        throw 'No-Desktop check requires background tray notification disabled'
    }
    Assert-NoTestDesktop
}
if ($ExpectBackgroundTray) {
    $windowProbe = Join-Path $PSScriptRoot 'lib/native-desktop-windows.ps1'
    Assert-SessionDirectory (Split-Path -Parent $windowProbe)
    Assert-SessionFile $windowProbe
    . $windowProbe
    Assert-SessionFile $updaterConfig
    $updaterSettings = Get-Content -LiteralPath $updaterConfig -Raw | ConvertFrom-Json
    if ($true -ne $updaterSettings.installation.notifyDesktopInTray) {
        throw 'Test installation has not enabled background tray notification'
    }
}
function Register-UpdateProgress([hashtable]$Seen, $Revision, [string]$Phase, [string]$Stage) {
    if ($null -eq $Revision) {
        if ($Seen.revision -ge 0 -or $Phase -notin @('admitting','starting_supervisor','building_fresh_updater')) { return $false }
        $Revision = -1
        $Stage = ''
    }
    if ($Revision -lt $Seen.revision) { return $false }
    $advanced = $Revision -gt $Seen.revision
    if ($advanced) {
        $Seen.revision = $Revision
        $Seen.stages.Clear()
    }
    # Journal-only views omit the management phase and coordinator stage.
    # Never forget either on a disconnect within the same revision.
    $rank = [array]::IndexOf(@('admitting', 'starting_supervisor', 'building_fresh_updater',
        'preparing_candidate', 'preparing_desktop', 'continuing'), $Phase)
    if ($rank -gt $Seen.rank) {
        $Seen.rank = $rank
        $advanced = $true
    }
    if ($Stage -and $Phase -ceq 'awaiting_controller') {
        $step = [array]::IndexOf(@('controller-issued','controller-confirmed','lifetime-issued','lifetime-confirmed'), $Stage) + 1
        if ($step -gt [int]$Seen.activationRank) {
            $Seen.activationRank = $step
            $advanced = $true
        }
    } elseif ($Stage -and $Seen.stages.Add($Stage)) { $advanced = $true }
    return $advanced
}
function Read-WorkerJson([string]$Image, [string[]]$Arguments) {
    $raw = & $Image --config $config @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Worker command failed: $($Arguments[0])" }
    ($raw -join "`n") | ConvertFrom-Json
}
function Read-CoordinatorStop([string]$LogPath, [guid]$UpdateId) {
    Assert-SessionDirectory (Split-Path -Parent $LogPath)
    Assert-SessionFile $LogPath
    $prefix = 'WinBridge updater coordinator '
    $observed = @(foreach ($line in (Get-Content -LiteralPath $LogPath -Tail 300 -ErrorAction SilentlyContinue)) {
        if (-not $line.StartsWith($prefix, [StringComparison]::Ordinal)) { continue }
        try { $event = $line.Substring($prefix.Length) | ConvertFrom-Json -ErrorAction Stop } catch { continue }
        if ($event.updateId -ceq [string]$UpdateId -and $event.automaticReplay -is [bool] -and -not $event.automaticReplay -and
            $event.status.phase -ceq 'indeterminate' -and $event.status.stage -and $event.status.error) {
            $event
        }
    })
    if ($observed.Count -gt 1) { throw 'Multiple terminal records for the original coordinator' }
    if ($observed.Count -eq 1) { return $observed[0] }
}
function Read-RootJournal([guid]$UpdateId) {
    # The worker endpoint disappears during cutover. This is progress evidence
    # from the SAME installation, never authority to resume or stop a process.
    if (-not (Test-Path -LiteralPath $updater -PathType Leaf)) { return $null }
    try {
        $raw = & $updater --config $updaterConfig journal status $UpdateId 2>$null
        if ($LASTEXITCODE -ne 0) { return $null }
        $view = ($raw -join "`n") | ConvertFrom-Json
    } catch { return $null } # The updater image can itself be mid-replacement.
    if ($view.kind -cne 'update_journal' -or $view.readOnly -ne $true -or
        ($view.activationProgress -and ($view.info.activeUpdateId -cne [string]$UpdateId -or
            $view.update.phase -cne 'awaiting_controller' -or
            $view.activationProgress -cnotin @('controller-issued','controller-confirmed','lifetime-issued','lifetime-confirmed'))) -or
        $view.info.installationId -cne $inputData.request.expected.installationId -or
        $view.info.scopeSha256 -cne $inputData.request.expected.scopeSha256 -or
        $view.update.updateId -cne [string]$UpdateId) {
        throw 'Readonly cutover progress belongs to another installation/update; retain original context'
    }
    return $view
}
function Read-PreparationNotice([string]$LogPath, [int]$DesktopId, [guid]$UpdateId, [long]$StartedAt, [long]$ObservedThrough) {
    $directory = Split-Path -Parent $LogPath
    Assert-SessionDirectory $directory
    $events = @(foreach ($index in 0..5) {
        $path = if ($index -eq 0) { $LogPath } else { Join-Path $directory "desktop.$index.jsonl" }
        Assert-SessionFile $path
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { continue }
        foreach ($line in (Get-Content -LiteralPath $path -ErrorAction Stop)) {
            try { $event = $line | ConvertFrom-Json -ErrorAction Stop } catch { continue }
            if ($event.pid -eq $DesktopId -and $event.details.updateId -ceq [string]$UpdateId -and
                $event.timestampMs -ge $StartedAt -and $event.timestampMs -le $ObservedThrough -and
                $event.event -cin @('native.updater.notice.shown', 'native.updater.notice.unavailable')) {
                $event
            }
        }
    })
    $shown = @($events | Where-Object { $_.event -ceq 'native.updater.notice.shown' })
    $passed = $events.Count -eq 1 -and $shown.Count -eq 1 -and
        $shown[0].details.requestId -cmatch '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$' -and
        $shown[0].timestampMs -lt $shown[0].details.deadlineAtMs
    return @{ passed = $passed; events = $events; requestedAtMs = $StartedAt; observedThroughMs = $ObservedThrough }
}
function Add-PreparationEvidence([hashtable]$Result, [guid]$UpdateId) {
    if (-not $noticeProbe) { return }
    try {
        $noticeProbe.Stop()
        $exitAt = if ($desktop.HasExited) {
            ([DateTimeOffset]$desktop.ExitTime).ToUnixTimeMilliseconds()
        }
        $observedThrough = if ($null -ne $exitAt) { $exitAt } else { [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
        $Result.preparationNotice = Read-PreparationNotice $desktopLog $desktop.Id $UpdateId $requestStartedAt $observedThrough
        $Result.preparationNotice.originalExitAtMs = $exitAt
        $Result.noticeFocus = @{ visibleSamples = $noticeProbe.VisibleSamples
            foregroundSamples = $noticeProbe.ForegroundSamples; otherForegroundSamples = $noticeProbe.OtherForegroundSamples }
        if (-not $Result.preparationNotice.passed) {
            $Result.preparationNoticeError = 'Original Desktop did not log exactly one on-time notice for this update'
        } elseif ($noticeProbe.ForegroundSamples -gt 0 -or $noticeProbe.OtherForegroundSamples -eq 0) {
            $Result.preparationNoticeError = 'The preparation notice foreground check did not pass'
        }
    } catch { $Result.preparationNoticeError = $_.Exception.Message }
    if ($Result.preparationNoticeError) { $Result.passed = $false }
}
function Wait-OriginalKeeper([guid]$UpdateId) {
    # This is a readiness observation, never authority to adopt/terminate a PID.
    # The launcher still owns and verifies the original Child and actual Job.
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 120) {
        $raw = & $updater --config $updaterConfig journal supervisor-status $UpdateId 2>$null
        if ($LASTEXITCODE -eq 0) {
            $view = ($raw -join "`n") | ConvertFrom-Json
            $original = $view.record.spec.worker.process
            $expected = $info.worker.process
            if ($view.update.updateId -cne [string]$UpdateId -or
                $view.record.spec.updateId -cne [string]$UpdateId -or
                $original.processId -ne $expected.processId -or $original.birth -cne $expected.birth -or
                $original.hostId -cne $expected.hostId -or $original.sessionId -ne $expected.sessionId -or
                $view.journal.installationId -cne $inputData.request.expected.installationId) {
                throw 'Keeper observation differs from this exact original worker/update'
            }
            if ($view.record.phase -ceq 'keeper' -and $view.update.phase -ceq 'committed' -and
                -not $view.journal.activeUpdateId) {
                return @{ confirmed = $true; readOnly = $true; elapsedMs = $timer.ElapsedMilliseconds
                    updateId = [string]$UpdateId; supervisor = $view.record.process
                    originalWorker = $original; grantsStopAuthority = $false }
            }
        }
        Start-Sleep -Milliseconds 500
    }
    throw 'Committed update has not confirmed keeper retirement; preserve this same run/key'
}
function Wait-BackgroundTray([guid]$UpdateId) {
    $log = Join-Path $runtime "update/$UpdateId/supervisor/stderr.log"
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt 60) {
        $launches = @(foreach ($line in (Get-Content -LiteralPath $log -Tail 200 -ErrorAction SilentlyContinue)) {
            $prefix = 'WinBridge Desktop tray '
            if ($line.StartsWith($prefix, [StringComparison]::Ordinal)) {
                $event = $line.Substring($prefix.Length) | ConvertFrom-Json
                if ($event.updateId -ceq [string]$UpdateId) { $event }
            }
        })
        if ($launches.Count -gt 1) { throw 'Background action ran more than once for the same update' }
        if ($launches.Count -eq 1) {
            $launch = $launches[0]
            if ($launch.event -cne 'post_update_desktop_launch' -or -not $launch.processCreated -or $launch.error) {
                throw "Original background launch failed. $($launch.error)"
            }
            $process = Get-Process -Id $launch.processId -ErrorAction Stop
            if (-not $process.Path -or $process.Path.Replace('\\?\', '') -ine $desktopPath) {
                throw 'Background process differs from the installed Desktop image path'
            }
            $started = ([DateTimeOffset]$process.StartTime).ToUnixTimeMilliseconds()
            foreach ($line in (Get-Content -LiteralPath $desktopLog -Tail 200 -ErrorAction SilentlyContinue)) {
                try { $event = $line | ConvertFrom-Json -ErrorAction Stop } catch { continue }
                if ($event.pid -ne $launch.processId -or $event.timestampMs -lt $started -or
                    $event.event -cne 'native.background.tray') { continue }
                if ($event.details.mainVisible -ne $false -or
                    $event.details.desktopUpdateId -cne [string]$UpdateId -or
                    $event.details.desktopUpdateState -cne 'worker_confirmed') {
                    throw 'Background tray did not present the exact update with its main window hidden'
                }
                $windows = @(Get-NativeDesktopWindows $process.Id)
                Assert-NativeDesktopHidden $windows
                if ($process.HasExited) { throw 'Background Desktop exited during the window check' }
                return @{ supervisor = $launch; desktop = $event; windows = $windows }
            }
        }
        Start-Sleep -Milliseconds 500
    }
    throw 'The new Desktop did not confirm background tray readiness within 60 seconds'
}
$verified = Read-WorkerJson $worker @('verify-runtime')
$info = Read-WorkerJson $observer @('update-info')
if ($verified.kind -cne 'worker_runtime_verification' -or
    $verified.identity.setId -cne [string]$ExpectedSetId -or
    $info.error -or $info.worker.generation -cne [string]$ExpectedGeneration -or
    $info.worker.build.sourceCommit -cne $ExpectedSourceCommit) {
    throw 'Installed runtime or live worker differs from the given baseline'
}
foreach ($field in @('installationId', 'scopeSha256', 'workerBuildId', 'workerConfigSha256', 'baselineManifestSha256')) {
    if (-not $info.installation.$field -or $info.installation.$field -cne $inputData.request.expected.$field) {
        throw "Update request differs from the installed baseline: $field"
    }
}
$previous = Read-WorkerJson $observer @('update-status', $key)
if ($previous.operation -or $previous.error) { throw 'Original key already exists or cannot be checked. Observe it first.' }
$existing = @(Get-Process -Name winbridge-desktop -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.Replace('\\?\', '') -ieq $desktopPath })
if ($reuseDesktop -and ($existing.Count -ne 1 -or $existing[0].Id -ne $ExistingDesktopPid)) {
    throw 'Existing Save/Exit requires the exact original test Desktop PID'
}
if (-not $reuseDesktop -and $existing.Count) {
    throw 'An existing test Desktop is already running'
}
Write-NewJson (Join-Path $report 'request.json') $inputData
Write-NewJson (Join-Path $report 'baseline.json') @{
    workerPid = $info.worker.process.processId; generation = $ExpectedGeneration
    setId = $ExpectedSetId; sourceCommit = $ExpectedSourceCommit; freeBytes = $freeBytes
}

$desktop = $null
$noticeProbe = $null
try {
    if ($saveAndExit) {
        Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
public static class WinBridgeUpdateTestWindow {
    private delegate bool Visit(IntPtr window, IntPtr parameter);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr parameter);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr window);
    [DllImport("user32.dll")] private static extern bool ShowWindowAsync(IntPtr window, int command);
    [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr window, StringBuilder name, int count);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetWindowText(IntPtr window, StringBuilder title, int count);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern bool SetWindowText(IntPtr window, string title);
    public static bool Mark(uint pid) {
        IntPtr found = IntPtr.Zero;
        int count = 0;
        bool scanned = EnumWindows((window, parameter) => {
            GetWindowThreadProcessId(window, out uint owner);
            if (owner == pid) {
                var name = new StringBuilder(256);
                if (GetClassName(window, name, name.Capacity) != 0 && name.ToString() == "Tauri Window") {
                    found = window;
                    count++;
                }
            }
            return true;
        }, IntPtr.Zero);
        if (!scanned || count != 1 || !SetWindowText(found, "WinBridge - TEST: update Save/Exit")) return false;
        if (IsWindowVisible(found) && IsIconic(found)) return true;
        ShowWindowAsync(found, 7); // SW_SHOWMINNOACTIVE; keep automated main window minimized
        return false;
    }

    public sealed class NoticeProbe : IDisposable {
        private readonly CancellationTokenSource stop = new CancellationTokenSource();
        private readonly Task sampling;
        public int VisibleSamples { get; private set; }
        public int ForegroundSamples { get; private set; }
        public int OtherForegroundSamples { get; private set; }
        public NoticeProbe(uint pid) {
            sampling = Task.Run(() => {
                var title = new StringBuilder(160);
                while (!stop.IsCancellationRequested) {
                    if (!EnumWindows((window, parameter) => {
                        GetWindowThreadProcessId(window, out uint owner);
                        if (owner != pid || !IsWindowVisible(window) || GetWindowText(window, title, title.Capacity) == 0 ||
                            title.ToString() != "WinBridge · ТЕСТОВОЕ обновление") return true;
                        VisibleSamples++;
                        IntPtr foreground = GetForegroundWindow();
                        if (foreground == window) ForegroundSamples++;
                        else if (foreground != IntPtr.Zero) OtherForegroundSamples++;
                        return true;
                    }, IntPtr.Zero)) throw new InvalidOperationException("Could not enumerate notice windows");
                    stop.Token.WaitHandle.WaitOne(40);
                }
            });
        }
        public void Stop() {
            stop.Cancel();
            sampling.GetAwaiter().GetResult();
        }
        public void Dispose() {
            try { Stop(); } finally { stop.Dispose(); }
        }
    }
}
'@

        if ($reuseDesktop) {
            $desktop = $existing[0]
            $null = $desktop.Handle
            if ($desktop.HasExited -or ([DateTimeOffset]$desktop.StartTime).ToUnixTimeMilliseconds() -ne $ExistingDesktopStartedAtMs -or
                $desktop.MainModule.FileName.Replace('\\?\', '') -ine $desktopPath) {
                throw 'Existing test Desktop is no longer the original process'
            }
        } else {
            $desktop = Start-Process -FilePath $desktopPath -ArgumentList '--background' -PassThru
        }
        $startup = [Diagnostics.Stopwatch]::StartNew()
        while (-not [WinBridgeUpdateTestWindow]::Mark([uint32]$desktop.Id)) {
            if ($desktop.HasExited -or $startup.Elapsed.TotalSeconds -ge 45) {
                throw 'Test Desktop did not expose its minimized Tauri window'
            }
            Start-Sleep -Milliseconds 250
        }
        Write-Output "Marked Desktop PID $($desktop.Id)"
        $desktopStartedAt = ([DateTimeOffset]$desktop.StartTime).ToUnixTimeMilliseconds()
        $ready = $false
        while (-not $ready -and -not $desktop.HasExited -and $startup.Elapsed.TotalSeconds -lt 45) {
            foreach ($line in (Get-Content -LiteralPath $desktopLog -Tail 200 -ErrorAction SilentlyContinue)) {
                try { $event = $line | ConvertFrom-Json -ErrorAction Stop } catch { continue }
                if ($event.pid -ne $desktop.Id -or $event.timestampMs -lt $desktopStartedAt) { continue }
                if ($event.event -ceq 'desktop.prepare.unavailable') {
                    Write-NewJson (Join-Path $report 'desktop-readiness.json') $event
                    throw "Desktop opened but its Save/Exit channel is unavailable. $($event.details.error)"
                }
                if ($event.event -ceq 'desktop.prepare.ready') {
                    Write-NewJson (Join-Path $report 'desktop-readiness.json') $event
                    $ready = $true
                    break
                }
            }
            if (-not $ready) { Start-Sleep -Milliseconds 250 }
        }
        if (-not $ready) { throw 'Desktop Save/Exit channel readiness was not confirmed. Update was not started.' }
        if ($ExpectPreparationNotice) {
            $noticeProbe = [WinBridgeUpdateTestWindow+NoticeProbe]::new([uint32]$desktop.Id)
        }
    }
    $observerSha256 = (Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash.ToLowerInvariant()
    $requestStartedAt = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
    $start = Invoke-WinBridgeManagedStart $observer $config (Join-Path $report 'request.json')
    Write-NewJson (Join-Path $report 'start.json') @{
        key = $key; observerSha256 = $observerSha256; elapsedMs = $start.elapsedMs
        exitCode = $start.exitCode; output = $start.stdout; stderr = $start.stderr
    }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $lastPhase = ''
    $lastJournalRevision = $null
    $seen = @{revision=-1; rank=-1; stages=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)}
    $nextReportMs = 0
    $idle = [Diagnostics.Stopwatch]::StartNew()
    $observedUpdateId = $null
    $observedStatus = $null
    while ($clock.Elapsed.TotalSeconds -lt $TimeoutSeconds) {
        if ($idle.Elapsed.TotalSeconds -ge $IdleTimeoutSeconds) {
            throw "No progress for $IdleTimeoutSeconds seconds at revision $($seen.revision). Preserve original key $key."
        }
        $raw = & $observer --config $config update-status $key 2>$null
        $workerStatusAvailable = $LASTEXITCODE -eq 0
        if ($workerStatusAvailable) {
            $status = ($raw -join "`n") | ConvertFrom-Json
            $op = $status.operation
            if ($op) {
                if (!$observedUpdateId -and !$op.update -and !$status.error -and $op.key -ceq $key -and
                    (Register-UpdateProgress $seen $null $op.phase)) { $idle.Restart() }
                if ($op.update -and $op.key -ceq $key -and $op.update.request.idempotencyKey -ceq $key) {
                    $currentUpdateId = [guid]$op.update.updateId
                    if ($observedUpdateId -and $currentUpdateId -ne $observedUpdateId) {
                        throw 'The managed key returned a different update ID'
                    }
                    $observedUpdateId = $currentUpdateId
                    $observedStatus = $status
                    if (Register-UpdateProgress $seen $op.update.revision $op.phase $op.coordinator.stage) {
                        $idle.Restart()
                    }
                }
                $rootPhase = if ($op.update) { $op.update.phase }
                $stage = if ($op.coordinator) { $op.coordinator.stage }
                $updateId = if ($op.update) { $op.update.updateId }
                $phase = "$($op.phase) $rootPhase $stage"
                if ($phase -cne $lastPhase -or $clock.ElapsedMilliseconds -ge $nextReportMs) {
                    @{ phase = $op.phase; rootPhase = $rootPhase; stage = $stage
                       revision = if ($seen.revision -ge 0) { $seen.revision }; idleSecondsRemaining = [Math]::Max(0.0, [Math]::Ceiling($IdleTimeoutSeconds - $idle.Elapsed.TotalSeconds))
                       updateId = $updateId; elapsedMs = $op.elapsedMs; error = $op.error } | ConvertTo-Json -Compress
                    $nextReportMs = $clock.ElapsedMilliseconds + 60000
                    $lastPhase = $phase
                }
                if ($op.phase -in @('indeterminate', 'aborted') -or
                    $rootPhase -in @('failed_before_cutover', 'manual_intervention', 'deferred')) {
                    # Record the actual exit before the enclosing runner can release its Job.
                    $exited = $desktop -and $desktop.WaitForExit(30000)
                    $result = @{
                        status = $status; passed = $false; desktopPid = if ($desktop) { $desktop.Id } else { $null }
                        desktopExitCode = if ($exited) { $desktop.ExitCode } else { $null }
                    }
                    if ($observedUpdateId) { Add-PreparationEvidence $result $observedUpdateId }
                    Write-NewJson (Join-Path $report 'result.json') $result
                    throw "Original update requires inspection for key $key. $($op.error)"
                }
                if ($status.worker.build.sourceCommit -ceq $target -and $rootPhase -ceq 'committed' -and
                    (Test-Path -LiteralPath $projectionPath -PathType Leaf)) {
                    $projection = Get-Content -LiteralPath $projectionPath -Raw | ConvertFrom-Json
                    if ($projection.updateId -ceq $op.update.updateId -and $projection.state -ceq 'worker_confirmed' -and
                        $projection.targetSourceCommit -ceq $target) {
                        $installed = Read-WorkerJson $worker @('verify-runtime')
                        $exitedCleanly = -not $desktop -or ($desktop.HasExited -and $desktop.ExitCode -eq 0)
                        $passed = $exitedCleanly -and
                            $installed.identity.descriptor.build.sourceCommit -ceq $target
                        $result = @{ kind = 'terminal'; passed = $passed
                            desktopPid = if ($desktop) { $desktop.Id } else { $null }
                            desktopExitCode = if ($desktop -and $desktop.HasExited) { $desktop.ExitCode } else { $null }
                            projection = $projection; status = $status; runtime = $installed
                            freeBytes = $drive.AvailableFreeSpace }
                        Add-PreparationEvidence $result ([guid]$op.update.updateId)
                        if ($passed -and $ExpectBackgroundTray) {
                            try { $result.backgroundTray = Wait-BackgroundTray ([guid]$op.update.updateId) }
                            catch { $result.passed = $false; $result.backgroundTrayError = $_.Exception.Message }
                        }
                        if ($result.passed -and $ExpectNoDesktop) {
                            try {
                                Assert-NoTestDesktop
                                $result.noDesktop = @{ confirmed = $true; notifyDesktopInTray = $false }
                            } catch { $result.passed = $false; $result.noDesktopError = $_.Exception.Message }
                        }
                        if ($result.passed) {
                            try { $result.keeperReadiness = Wait-OriginalKeeper ([guid]$op.update.updateId) }
                            catch { $result.passed = $false; $result.keeperReadinessError = $_.Exception.Message }
                        }
                        Write-NewJson (Join-Path $report 'result.json') $result
                        $result | ConvertTo-Json -Depth 20 -Compress
                        if (-not $result.passed) { throw "Installed build, original Exit or Desktop notification verification failed. $($result.preparationNoticeError) $($result.backgroundTrayError) $($result.keeperReadinessError)" }
                        return
                    }
                }
            }
        }
        # The original worker can exit before its management endpoint reports
        # the coordinator failure. Pair that event with the durable launch.
        if ($observedUpdateId) {
            if (-not $workerStatusAvailable) {
                $journalProgress = Read-RootJournal $observedUpdateId
                if ($journalProgress) {
                    $revision = $journalProgress.update.revision
                    $step = $journalProgress.activationProgress
                    $newRevision = $null -eq $lastJournalRevision -or $revision -gt $lastJournalRevision
                    $advanced = Register-UpdateProgress $seen $revision $journalProgress.update.phase $step
                    if ($advanced -and $idle.Elapsed.TotalSeconds -lt $IdleTimeoutSeconds) {
                        $idle.Restart()
                    }
                    if ($newRevision -or $advanced) {
                        $lastJournalRevision = $revision
                        $progress = @{ source = 'updater_journal'; readOnly = $true; grantsAuthority = $false
                            updateId = [string]$observedUpdateId; rootPhase = $journalProgress.update.phase
                            rootRevision = $revision; stage = $step; elapsedMs = $clock.ElapsedMilliseconds }
                        $suffix = if ($newRevision) { '' } else { "-$step" }
                        Write-NewJson (Join-Path $report ('cutover-journal-{0:D4}{1}.json' -f $revision,$suffix)) $progress
                        $progress | ConvertTo-Json -Compress
                    }
                }
            }
            $logPath = Join-Path $runtime "update/$observedUpdateId/supervisor/stderr.log"
            $stop = Read-CoordinatorStop $logPath $observedUpdateId
            if ($stop) {
                Assert-SessionFile $updater
                Assert-SessionFile $updaterConfig
                $rawSupervisor = & $updater --config $updaterConfig journal supervisor-status $observedUpdateId 2>$null
                if ($LASTEXITCODE -eq 0) {
                    $supervisor = ($rawSupervisor -join "`n") | ConvertFrom-Json
                    if ($stop.launchId -and $supervisor.record.spec.launchId -ceq $stop.launchId -and
                        $supervisor.record.spec.updateId -ceq [string]$observedUpdateId) {
                        $result = @{ kind = 'coordinator_stopped'; passed = $false
                            coordinator = $stop; launch = $supervisor.record; lastWorkerStatus = $observedStatus
                            desktopPid = if ($desktop) { $desktop.Id } else { $null }
                            desktopExitCode = if ($desktop -and $desktop.HasExited) { $desktop.ExitCode } else { $null } }
                        Add-PreparationEvidence $result $observedUpdateId
                        Write-NewJson (Join-Path $report 'result.json') $result
                        throw "Original update requires inspection for key $key. $($stop.status.error)"
                    }
                }
            }
        }
        $remainingMs = $IdleTimeoutSeconds * 1000.0 - $idle.Elapsed.TotalMilliseconds
        Start-Sleep -Milliseconds ([int][Math]::Min(10000.0, [Math]::Max(0.0, $remainingMs)))
    }
    throw "Observation expired. Keep the original key $key for status and recovery."
} finally {
    if ($noticeProbe) {
        try { $noticeProbe.Dispose() }
        catch { Write-Warning "Preparation notice sampler stopped with an error. $($_.Exception.Message)" }
    }
    if ($desktop) { $desktop.Dispose() }
}
