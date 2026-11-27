<# Ordinary installed GUI updates in one launcher run. No cold restart or replay.
   TargetsFile is an array of archiveName/archiveSha256/manifestSha256/sourceCommit.
   Bootstrap and the initial launcher-owned fixture must already be confirmed. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('full')][string]$Mode,
 [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
 [Parameter(Mandatory)][uint32]$LauncherPid,
 [Parameter(Mandatory)][ValidateRange(1,[long]::MaxValue)][long]$RunNumber,
 [Parameter(Mandatory)][guid]$BeforeFixtureTaskId,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedBaselineSourceCommit,
 [Parameter(Mandatory)][string]$TargetsFile,
 [Parameter(Mandatory)][string]$ReportDirectory,
 [string]$LauncherExecutable
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
Assert-SessionFile $TargetsFile
$targets=@(Get-Content -LiteralPath $TargetsFile -Raw|ConvertFrom-Json)
if($targets.Count -lt 2 -or $targets.Count -gt 64){throw 'A chain requires 2 to 64 target packages'}
$previous=$ExpectedBaselineSourceCommit
foreach($target in $targets){
 if($target.archiveName -isnot [string] -or $target.archiveName -cnotmatch '^[A-Za-z0-9][A-Za-z0-9._-]*\.zip$' -or
    $target.archiveSha256 -isnot [string] -or $target.archiveSha256 -cnotmatch '^[0-9a-f]{64}$' -or
    $target.manifestSha256 -isnot [string] -or $target.manifestSha256 -cnotmatch '^[0-9a-f]{64}$' -or
    $target.sourceCommit -isnot [string] -or $target.sourceCommit -cnotmatch '^[0-9a-f]{40}$' -or
    $target.sourceCommit -ceq $previous){throw 'Invalid target package or unchanged source identity; no update issued'}
 $previous=$target.sourceCommit
}
$root='K:\_proj-26\winbridge'
$reportRoot=[IO.Path]::GetFullPath($ReportDirectory).TrimEnd('\')
Assert-SessionDirectory $reportRoot
if(-not $reportRoot.StartsWith((Join-Path $root '.winbridge/updater/staging')+'\',[StringComparison]::OrdinalIgnoreCase) -or
   (Test-Path -LiteralPath $reportRoot)){throw 'Use a new owned staging report directory'}
$launcher=if($LauncherExecutable){[IO.Path]::GetFullPath($LauncherExecutable)}else{Join-Path $root ".winbridge/updater/test-launcher-$Slot/winbridge-test-launcher.exe"}
Assert-SessionFile $launcher
$raw=& $launcher --slot $Slot status $LauncherPid $RunNumber
if($LASTEXITCODE -ne 0){throw 'Launcher status unconfirmed; no update issued'}
$status=($raw -join "`n")|ConvertFrom-Json
if($status.error -or $status.successorTrackingVersion -ne 1 -or $status.run.id -ne $RunNumber -or
   $status.run.phase -cne 'started' -or @($status.trackedUpdates).Count){throw 'Expected the original live launcher run with successor tracking'}
[void][IO.Directory]::CreateDirectory($reportRoot)
$summary=@{passed=$false;mode=$Mode;slot=$Slot;launcherPid=$LauncherPid;runNumber=$RunNumber;
 automaticReplay=$false;coldRestartsBetweenUpdates=0;anchorFixtureTaskId=$BeforeFixtureTaskId.ToString();
 phase='prepared';cycles=@();error=$null}
Write-NewJson (Join-Path $reportRoot 'targets.json') $targets
$baseline=$ExpectedBaselineSourceCommit;$previousUpdate=[guid]::Empty
try {
 for($index=0;$index -lt $targets.Count;$index++){
  $target=$targets[$index];$last=$index -eq $targets.Count-1
  $cycleRoot=Join-Path $reportRoot ('cycle-{0:D2}' -f ($index+1))
  $arguments=@{Mode=$Mode;Slot=$Slot;LauncherPid=$LauncherPid;RunNumber=$RunNumber;
   BeforeFixtureTaskId=$BeforeFixtureTaskId;ExpectedBaselineSourceCommit=$baseline;
   ArchiveName=$target.archiveName;ArchiveSha256=$target.archiveSha256;
   ManifestSha256=$target.manifestSha256;SourceCommit=$target.sourceCommit;ReportDirectory=$cycleRoot;
   PreviousUpdateId=$previousUpdate;KeepRunningForNextUpdate=(-not $last);LauncherExecutable=$LauncherExecutable}
  $summary.phase="cycle-$($index+1)-issued"
  # Durable intent precedes the child script's one-time update request.
  Write-NewJson (Join-Path $reportRoot ('cycle-{0:D2}-intent.json' -f ($index+1))) $arguments
  Write-Output "WinBridge TEST chain: update $($index+1)/$($targets.Count); source $baseline -> $($target.sourceCommit); same launcher run $RunNumber"
  $timer=[Diagnostics.Stopwatch]::StartNew()
  & (Join-Path $PSScriptRoot 'test-windows-installed-update-cycle.ps1') @arguments
  if($LASTEXITCODE -ne 0){throw 'Cycle refused/unconfirmed; inspect the same run/request/key; no replay'}
  $cycle=Get-Content -LiteralPath (Join-Path $cycleRoot 'cycle-result.json') -Raw|ConvertFrom-Json
  $expectedPhase=if($last){'stopped'}else{'running-successor-tracked'}
  if(-not $cycle.passed -or $cycle.phase -cne $expectedPhase -or $cycle.launcherPid -ne $LauncherPid -or
     $cycle.runNumber -ne $RunNumber -or -not $cycle.historyPreserved -or -not $cycle.entireDesktopStatePreserved -or
     $cycle.soundEnabled -ne $false){throw 'Cycle confirmation incomplete; preserve the same attempt'}
  $next=[guid]::Parse($cycle.updateId)
  if($next -eq [guid]::Empty -or @($summary.cycles|Where-Object {$_.updateId -ceq $next.ToString()}).Count){throw 'Update identity is empty or reused'}
  $summary.cycles+=@{updateId=$next.ToString();sourceCommit=$target.sourceCommit;key=$cycle.key;
   phase=$cycle.phase;elapsedMs=$timer.ElapsedMilliseconds;timings=$cycle.timings;reportDirectory=$cycleRoot}
  $previousUpdate=$next;$baseline=$target.sourceCommit
 }
 $summary.passed=$true;$summary.phase='stopped'
}catch{$summary.error=$_.Exception.Message;Write-Output $summary.error}
finally{Write-NewJson (Join-Path $reportRoot 'chain-result.json') $summary}
Write-Output ($summary|ConvertTo-Json -Depth 16 -Compress)
if(-not $summary.passed){exit 1}
