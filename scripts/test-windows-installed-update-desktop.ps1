<# Exercise the ordinary Save/Exit entry once in a prepared Windows test slot.
   Run through an independent observer worker. One marked test window opens. #>
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][string]$ObserverWorkerExecutable,
    [Parameter(Mandatory)][string]$RequestPath,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [Parameter(Mandatory)][guid]$ExpectedSetId,
    [Parameter(Mandatory)][guid]$ExpectedGeneration,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedSourceCommit,
    [ValidateRange(60, 2400)][int]$TimeoutSeconds = 1920
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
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
if ($inputData.desktop -cne 'save_and_exit' -or -not $key -or $target -cnotmatch '^[0-9a-f]{40}$') {
    throw 'Expected a pinned Save/Exit update request'
}
$worker = Join-Path $runtime 'winbridge-worker.exe'
$config = Join-Path $runtime 'winbridge-worker.local.json'
$desktopPath = Join-Path $runtime 'winbridge-desktop.exe'
$projectionPath = Join-Path $runtime 'update-state/desktop-status.json'
function Read-WorkerJson([string]$Image, [string[]]$Arguments) {
    $raw = & $Image --config $config @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Worker command failed: $($Arguments[0])" }
    ($raw -join "`n") | ConvertFrom-Json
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
if (Get-Process -Name winbridge-desktop -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.Replace('\\?\', '') -ieq $desktopPath }) {
    throw 'An existing test Desktop is already running'
}
Write-NewJson (Join-Path $report 'request.json') $inputData
Write-NewJson (Join-Path $report 'baseline.json') @{
    workerPid = $info.worker.process.processId; generation = $ExpectedGeneration
    setId = $ExpectedSetId; sourceCommit = $ExpectedSourceCommit; freeBytes = $freeBytes
}

Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class WinBridgeUpdateTestWindow {
    private delegate bool Visit(IntPtr window, IntPtr parameter);
    [DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr parameter);
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);
    [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern int GetClassName(IntPtr window, StringBuilder name, int count);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern bool SetWindowText(IntPtr window, string title);
    public static bool Mark(uint pid) {
        IntPtr found = IntPtr.Zero;
        int count = 0;
        bool scanned = EnumWindows((window, parameter) => {
            GetWindowThreadProcessId(window, out uint owner);
            if (owner == pid && IsWindowVisible(window)) {
                var name = new StringBuilder(256);
                if (GetClassName(window, name, name.Capacity) != 0 && name.ToString() == "Tauri Window") {
                    found = window;
                    count++;
                }
            }
            return true;
        }, IntPtr.Zero);
        return scanned && count == 1 && SetWindowText(found, "WinBridge - TEST: update Save/Exit");
    }
}
'@

$desktop = Start-Process -FilePath $desktopPath -PassThru
try {
    $startup = [Diagnostics.Stopwatch]::StartNew()
    while (-not [WinBridgeUpdateTestWindow]::Mark([uint32]$desktop.Id)) {
        if ($desktop.HasExited -or $startup.Elapsed.TotalSeconds -ge 45) {
            throw 'Test Desktop did not expose its visible Tauri window'
        }
        Start-Sleep -Milliseconds 250
    }
    Write-Output "Marked Desktop PID $($desktop.Id)"
    $desktopLog = Join-Path $runtime 'logs/desktop.jsonl'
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
    $start = & $observer --config $config update (Join-Path $report 'request.json')
    Write-NewJson (Join-Path $report 'start.json') @{ exitCode = $LASTEXITCODE; output = $start }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $lastPhase = ''
    while ($clock.Elapsed.TotalSeconds -lt $TimeoutSeconds) {
        $raw = & $observer --config $config update-status $key 2>$null
        if ($LASTEXITCODE -eq 0) {
            $status = ($raw -join "`n") | ConvertFrom-Json
            $op = $status.operation
            if ($op) {
                $phase = "$($op.phase) $($op.update.phase) $($op.coordinator.stage)"
                if ($phase -cne $lastPhase) {
                    @{ phase = $op.phase; rootPhase = $op.update.phase; stage = $op.coordinator.stage
                       updateId = $op.update.updateId; elapsedMs = $op.elapsedMs; error = $op.error } | ConvertTo-Json -Compress
                    $lastPhase = $phase
                }
                if ($op.phase -in @('indeterminate', 'aborted') -or
                    $op.update.phase -in @('failed_before_cutover', 'manual_intervention', 'deferred')) {
                    # Record the actual exit before the enclosing runner can release its Job.
                    $exited = $desktop.WaitForExit(30000)
                    Write-NewJson (Join-Path $report 'result.json') @{
                        status = $status; passed = $false; desktopPid = $desktop.Id
                        desktopExitCode = if ($exited) { $desktop.ExitCode } else { $null }
                    }
                    throw "Original update requires inspection for key $key. $($op.error)"
                }
                if ($status.worker.build.sourceCommit -ceq $target -and $op.update.phase -ceq 'committed' -and
                    (Test-Path -LiteralPath $projectionPath -PathType Leaf)) {
                    $projection = Get-Content -LiteralPath $projectionPath -Raw | ConvertFrom-Json
                    if ($projection.updateId -ceq $op.update.updateId -and $projection.state -ceq 'worker_confirmed' -and
                        $projection.targetSourceCommit -ceq $target) {
                        $installed = Read-WorkerJson $worker @('verify-runtime')
                        $passed = $desktop.HasExited -and $desktop.ExitCode -eq 0 -and
                            $installed.identity.descriptor.build.sourceCommit -ceq $target
                        $result = @{ kind = 'terminal'; passed = $passed; desktopPid = $desktop.Id
                            desktopExitCode = if ($desktop.HasExited) { $desktop.ExitCode } else { $null }
                            projection = $projection; status = $status; runtime = $installed
                            freeBytes = $drive.AvailableFreeSpace }
                        Write-NewJson (Join-Path $report 'result.json') $result
                        $result | ConvertTo-Json -Depth 20 -Compress
                        if (-not $passed) { throw 'The original Desktop exit code or installed build failed verification' }
                        return
                    }
                }
            }
        }
        Start-Sleep -Seconds 10
    }
    throw "Observation expired. Keep the original key $key for status and recovery."
} finally {
    $desktop.Dispose()
}
