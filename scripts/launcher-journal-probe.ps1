# The operator prepends the pinned observer, digest, runtime and update ID.
# A single read releases the shared launcher slot even if the root stops advancing.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ((Get-FileHash -LiteralPath $helper -Algorithm SHA256).Hash -ne $helperDigest) {
    throw 'Original session helper changed'
}
. $helper
Assert-SessionFile $observer
Assert-SessionFile (Join-Path $runtime 'winbridge-update.local.json')
if ((Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash -ne $digest) {
    throw 'Original journal observer changed'
}
$start = [Diagnostics.ProcessStartInfo]::new($observer)
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$start.StandardOutputEncoding = [Text.UTF8Encoding]::new($false)
foreach ($arg in @('--config', (Join-Path $runtime 'winbridge-update.local.json'), 'journal', 'status', $updateId)) {
    $start.ArgumentList.Add($arg)
}
$process = [Diagnostics.Process]::Start($start)
try {
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    if (-not $process.WaitForExit(60000)) {
        # Only the independent read-only CLI belongs to this probe.
        $process.Kill()
        throw 'Independent journal read timed out'
    }
    $text = $stdout.GetAwaiter().GetResult()
    $null = $stderr.GetAwaiter().GetResult()
    if ($process.ExitCode -ne 0) { throw 'Independent journal read failed' }
    $journal = $text | ConvertFrom-Json -AsHashtable
} finally { $process.Dispose() }
if ($journal.kind -cne 'update_journal' -or $journal.readOnly -ne $true -or $journal.update.updateId -cne $updateId) {
    throw 'Journal reply differs from the requested update'
}
$result = @{
    status = @{error='Independent journal observation'; operation=$null}
    journalObservation = @{kind=$journal.kind; readOnly=$true; info=$journal.info; update=$journal.update}
}
if ($journal.ContainsKey('activationProgress')) {
    $result.journalObservation.activationProgress = $journal.activationProgress
}
# Only the final redacted coordinator status for this root may leave the machine.
$log = Join-Path $runtime ('update/' + $updateId + '/supervisor/stderr.log')
try {
    Assert-SessionFile $log
    $share = [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete
    $file = [IO.File]::Open($log, [IO.FileMode]::Open, [IO.FileAccess]::Read, $share)
    try {
        [void]$file.Seek([Math]::Max(0, $file.Length - 1MB), [IO.SeekOrigin]::Begin)
        $reader = [IO.StreamReader]::new($file, [Text.Encoding]::UTF8, $true, 4096, $true)
        try {
            $prefix = 'WinBridge updater coordinator '
            while ($null -ne ($line = $reader.ReadLine())) {
                if (-not $line.StartsWith($prefix)) { continue }
                try { $event = $line.Substring($prefix.Length) | ConvertFrom-Json -AsHashtable } catch { continue }
                $status = $event['status']
                if ($event['updateId'] -ceq $updateId -and $status -is [Collections.IDictionary] -and $status['phase'] -ceq 'indeterminate') {
                    $reason = [string]$status['error']
                    $result.coordinatorObservation = @{updateId=$updateId; phase='indeterminate'
                        stage=$status['stage']; error=$reason.Substring(0, [Math]::Min(2000, $reason.Length))}
                }
            }
        } finally { $reader.Dispose() }
    } finally { $file.Dispose() }
} catch { $result.coordinatorLogError = 'Coordinator log unavailable' }
Write-Output ('WINBRIDGE_OPERATOR_RESULT=' + ($result | ConvertTo-Json -Depth 40 -Compress -EscapeHandling EscapeNonAscii))
