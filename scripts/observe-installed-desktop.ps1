<# Read-only evidence for an installed background Desktop. The caller separately
   verifies the installed set, committed journal, task history and keeper.
   Compare the returned formsSha256 locally. Never export form values. #>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RuntimeDirectory,
    [Parameter(Mandatory)][int]$DesktopId,
    [Parameter(Mandatory)][long]$Birth,
    [guid]$UpdateId = [guid]::Empty
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
Set-StrictMode -Off
$runtime = [IO.Path]::GetFullPath($RuntimeDirectory)
Assert-SessionDirectory $runtime
$image = Join-Path $runtime 'winbridge-desktop.exe'
Assert-SessionFile $image
$stateFile = Join-Path $runtime 'winbridge-desktop-state.local.json'
Assert-SessionFile $stateFile
$logDirectory = Join-Path $runtime 'logs'
Assert-SessionDirectory $logDirectory

function Read-FormSummary {
    # Notification cursors can advance without a user edit. Include preferences.
    try {
        $raw = [IO.File]::ReadAllText($stateFile, [Text.Encoding]::UTF8)
        $state = ConvertFrom-Json -InputObject $raw -AsHashtable -DateKind String
        # DesktopDraftState defaults omitted fields. Keep absence distinct from
        # an explicit null or a malformed value, and never rewrite the profile.
        if (!$state.ContainsKey('deliveryDrafts')) { $state.deliveryDrafts = @() }
        if ($state.schemaVersion -ne 1 -or $state.drafts -isnot [array] -or
            $state.deliveryDrafts -isnot [array] -or
            ($state.ContainsKey('notificationPreferences') -and
                $state.notificationPreferences -isnot [Collections.IDictionary])) {
            throw 'Unexpected Desktop state'
        }
        $forms = [ordered]@{drafts=$state.drafts; deliveryDrafts=$state.deliveryDrafts
            workflowProfiles=$state.workflowProfiles; preferences=$state.notificationPreferences}
        $bytes = [Text.Encoding]::UTF8.GetBytes((ConvertTo-Json -InputObject $forms -Depth 64 -Compress -WarningAction Stop))
        return @{formsSha256=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
            commandCount=$state.drafts.Count; deliveryCount=$state.deliveryDrafts.Count
            workflowCount=$state.workflowProfiles.Count}
    } catch { throw 'Could not read Desktop forms and preferences' }
}

$process = Get-Process -Id $DesktopId
try {
    $null = $process.Handle
    if ($process.HasExited -or $process.StartTime.ToFileTimeUtc() -ne $Birth -or
        $process.Path.Replace('\\?\', '') -ine $image) { throw 'Original Desktop identity differs' }
    $started = ([DateTimeOffset]$process.StartTime).ToUnixTimeMilliseconds()
    $summary = Read-FormSummary
    $events = @(foreach ($index in 0..5) {
        $name = if ($index) { "desktop.$index.jsonl" } else { 'desktop.jsonl' }
        $path = Join-Path $logDirectory $name
        Assert-SessionFile $path
        if (!(Test-Path -LiteralPath $path -PathType Leaf)) { continue }
        foreach ($line in Get-Content -LiteralPath $path -Encoding utf8) {
            try { $event = ConvertFrom-Json -InputObject $line -AsHashtable -ErrorAction Stop } catch { continue }
            if ($event.pid -eq $DesktopId -and $event.timestampMs -ge $started) { $event }
        }
    })
    $tray = @($events | Where-Object { $_.event -ceq 'native.background.tray' })
    if ($tray.Count -ne 1 -or $tray[0].details.mainVisible -ne $false -or !$tray[0].session) {
        throw 'Expected one background tray startup for the live Desktop'
    }
    if ($UpdateId -ne [guid]::Empty -and ($tray[0].details.desktopUpdateId -cne $UpdateId.ToString() -or
        $tray[0].details.desktopUpdateState -cne 'worker_confirmed')) { throw 'Tray does not confirm this update' }
    $session = @($events | Where-Object { $_.session -ceq $tray[0].session })
    $loads = @($session | Where-Object { $_.event -ceq 'state.end' -and $_.details.operation -ceq 'load' })
    $ready = @($session | Where-Object { $_.event -ceq 'desktop.prepare.ready' })
    if (!$loads.Count -or @($loads | Where-Object { $_.details.ok -ne $true }).Count -or !$ready.Count) {
        throw 'Desktop state load or Save/Exit readiness unconfirmed'
    }
    $draft = @($session | Where-Object { $_.event -cin @('ui.commandDraft.default','ui.commandDraft.restored',
        'ui.commandDraft.recipeUnavailable','ui.commandDraft.loadFailed') -and $_.details.window -ceq 'main' })
    if ($process.HasExited -or (Read-FormSummary).formsSha256 -cne $summary.formsSha256) {
        throw 'Desktop exited or forms changed during observation'
    }
    @{kind='desktop_state_observation'; processId=$DesktopId; birth=$Birth.ToString()
      trayUpdateId=$tray[0].details.desktopUpdateId; session=$tray[0].session
      loaded=$true; ready=$true; forms=$summary; commandEvents=@($draft.event | Where-Object { $_ })} |
        ConvertTo-Json -Depth 5 -Compress
} finally { $process.Dispose() }
