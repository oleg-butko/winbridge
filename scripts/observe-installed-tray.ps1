<# Read one launch receipt from the original keeper. Never opens a Desktop. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][guid]$UpdateId
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
if ($UpdateId -eq [guid]::Empty) { throw 'Missing original update ID' }
$dir = Join-Path $RuntimeDirectory "update/$UpdateId/supervisor"
$log = Join-Path $dir 'stderr.log'
Assert-SessionDirectory $dir
Assert-SessionFile $log
$prefix = 'WinBridge Desktop tray '
$launches = @(foreach ($line in Get-Content -LiteralPath $log -Encoding utf8) {
    if (!$line.StartsWith($prefix, [StringComparison]::Ordinal)) { continue }
    $event = $line.Substring($prefix.Length) | ConvertFrom-Json -AsHashtable
    if ($event.event -ceq 'post_update_desktop_launch' -and $event.updateId -ceq $UpdateId.ToString()) {
        $event
    }
})
if (!$launches.Count) { return @{pending='Waiting for the keeper tray launch receipt'} }
if ($launches.Count -ne 1) { return @{error='Multiple Desktop launch receipts for the same update'} }
$launch = $launches[0]
if ($launch.processCreated -isnot [bool] -or !$launch.processCreated -or $launch.error -or $launch.processId -le 0) {
    return @{error='Keeper could not launch Desktop. Inspect the original supervisor log.'}
}
$process = Get-Process -Id $launch.processId -ErrorAction SilentlyContinue
if (!$process) { return @{error='Desktop exited after the keeper launch'} }
try {
    $birth = $process.StartTime.ToFileTimeUtc()
    $raw = & "$PSScriptRoot/observe-installed-desktop.ps1" -RuntimeDirectory $RuntimeDirectory `
        -DesktopId $process.Id -Birth $birth -UpdateId $UpdateId
    return ($raw | ConvertFrom-Json -AsHashtable)
} finally { $process.Dispose() }
