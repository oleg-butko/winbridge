# Shared sequential libtest stdout-arrival measurement for Cargo and prebuilt EXE.
function Invoke-LoggedLibtest {
    param([string]$Name,[string]$Executable,[string[]]$Arguments,[string]$ReportDirectory)
    $stdout=Join-Path $ReportDirectory ($Name+'.jsonl');$stderr=Join-Path $ReportDirectory ($Name+'.log')
    $started=[DateTime]::UtcNow.ToString('o');$timer=[Diagnostics.Stopwatch]::StartNew()
        # Libtest runs these groups sequentially. Record line arrival without
        # altering the test binary, arguments, or separation of stdout/stderr.
        $testArrival=[ordered]@{startedMs=$null;results=[Collections.Generic.List[object]]::new()}
        $totalTests=0
        $progressStride=1
        $lastReportMs=0
        $writer=[IO.StreamWriter]::new($stdout,$false,[Text.UTF8Encoding]::new($false))
        try {
            & $Executable @Arguments 2> $stderr | ForEach-Object {
                $arrived=$timer.ElapsedMilliseconds
                $writer.WriteLine([string]$_)
                if($_ -cmatch '^running ([0-9]+) tests?$'){
                    $testArrival.startedMs=$arrived
                    $lastReportMs=$arrived
                    $totalTests=[int]$Matches[1]
                    $progressStride=[Math]::Max(1,[int][Math]::Ceiling($totalTests/10))
                    Write-Information -InformationAction Continue "Compiler experiment: $Name results=0/$totalTests"
                } elseif($null -ne $testArrival.startedMs -and
                         $_ -cmatch '^test (\S+) \.\.\. (ok|FAILED|ignored)(?:,.*)?$'){
                    $testArrival.results.Add(@{name=$Matches[1];outcome=$Matches[2];atMs=$arrived})
                    $completed=$testArrival.results.Count
                    # Slow groups may take minutes to cross a 10% boundary.
                    # Emit only on a real result, never a timer heartbeat.
                    if ($arrived - $lastReportMs -ge 30000 -or $completed % $progressStride -eq 0 -or $completed -eq $totalTests -or $Matches[2] -ceq 'FAILED') {
                        $lastReportMs=$arrived
                        Write-Information -InformationAction Continue "Compiler experiment: $Name results=$completed/$totalTests latest=$($Matches[2]) test=$($Matches[1])"
                    }
                }
            }
            $code=$LASTEXITCODE
        } finally {
            $writer.Dispose()
        }
    $timer.Stop()
    return @{name=$Name;executable=$Executable;arguments=$Arguments;exitCode=$code;startedAt=$started;elapsedMs=$timer.ElapsedMilliseconds;stdout=[IO.Path]::GetFileName($stdout);stderr=[IO.Path]::GetFileName($stderr);testArrival=$testArrival}
}
