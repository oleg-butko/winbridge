<# Abandon an owned failed TEST update, archive its closed runtime and bootstrap anew.
Never resumes the update or rewrites its journals. Requires recoveryVersion=2 launcher.
BootstrapPlan is JSON containing only the initialize-windows-updater input names below.
An existing ReportDirectory means observe the original attempt, never replay it.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('203','204','205')][string]$Slot,
    [Parameter(Mandatory)][uint32]$LauncherPid,
    [Parameter(Mandatory)][ValidateRange(1, 9223372036854775806)][long]$RunNumber,
    [Parameter(Mandatory)][guid]$UpdateId,
    [Parameter(Mandatory)][string]$BootstrapPlan,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$LauncherExecutable
)
$ErrorActionPreference='Stop'
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$root='K:\_proj-26\winbridge'
$name=if($Slot -eq '203'){'runtime-test'}else{"runtime-test-$Slot"}
$runtime=Join-Path $root $name
$archive=Join-Path $root ".winbridge/updater/archives/$name-unconfirmed-$UpdateId"
$launcher=if($LauncherExecutable){[IO.Path]::GetFullPath($LauncherExecutable)}else{Join-Path $root ".winbridge/updater/test-launcher-$Slot/winbridge-test-launcher.exe"}
function Outside-Runtime([string]$Path) {
    if(-not [IO.Path]::IsPathFullyQualified($Path) -or $Path -match '(^|[\\/])\.\.([\\/]|$)'){throw 'Expected absolute path without traversal'}
    $full=[IO.Path]::GetFullPath($Path).TrimEnd('\','/')
    foreach($excluded in @($runtime,$archive)){
        if($full.Equals($excluded,[StringComparison]::OrdinalIgnoreCase) -or $full.StartsWith($excluded+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Recovery inputs and reports must be outside the runtime/archive'}
    }
}
Outside-Runtime $ReportDirectory
Assert-SessionDirectory $ReportDirectory
if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing attempt preserved; inspect its intent/result, do not replay'}
Outside-Runtime $BootstrapPlan
Assert-SessionDirectory (Split-Path -Parent $BootstrapPlan)
Assert-SessionFile $BootstrapPlan
$plan=Get-Content -LiteralPath $BootstrapPlan -Raw | ConvertFrom-Json -AsHashtable
$required=@('SourceDirectory','CandidateDirectory','ManifestSha256','CandidateReportSha256','SourcePackagesDirectory','CompilerCacheDirectory','CargoExecutable')
foreach($key in $required){if(-not ($plan[$key] -is [string]) -or -not $plan[$key]){throw "Missing bootstrap input: $key"}}
foreach($key in $plan.Keys){if($key -notin ($required+@('CandidateSourceDirectory'))){throw "Unsupported bootstrap input: $key"}}
foreach($key in @('SourceDirectory','CandidateDirectory','CandidateSourceDirectory','SourcePackagesDirectory','CompilerCacheDirectory','CargoExecutable')){
    if($plan[$key]){Outside-Runtime $plan[$key]}
}
foreach($key in @('ManifestSha256','CandidateReportSha256')){if($plan[$key] -cnotmatch '^[0-9a-f]{64}$'){throw "Invalid digest: $key"}}
Assert-SessionDirectory $runtime
Assert-SessionDirectory $archive
if(Test-Path -LiteralPath $archive){throw 'Existing archive preserved'}
Assert-SessionFile $launcher
$configPath=Join-Path $runtime 'winbridge-worker.local.json'
Assert-SessionFile $configPath
$configBytes=[IO.File]::ReadAllBytes($configPath)
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$report=@{passed=$false;slot=$Slot;runNumber=$RunNumber;updateId="$UpdateId";updateOutcome='unconfirmed';phase='preflight';archive=$archive;automaticReplay=$false;error=$null}
$index=0
function Invoke-Json([string]$Image,[string[]]$Arguments){
    $script:index++;$stem=Join-Path $ReportDirectory ("command-{0:D3}" -f $script:index)
    $output=& $Image @Arguments 2> ($stem+'.stderr.log');$code=$LASTEXITCODE
    [IO.File]::WriteAllText(($stem+'.json'),($output -join "`n"),[Text.UTF8Encoding]::new($false))
    if($code -ne 0){throw "Command refused/unconfirmed: $stem; preserve attempt, no replay"}
    return (($output -join "`n")|ConvertFrom-Json)
}
try {
    $status=Invoke-Json $launcher @('--slot',$Slot,'status',"$LauncherPid","$RunNumber")
    if($status.error -or $status.recoveryVersion -ne 2 -or $status.run.id -ne $RunNumber -or $status.run.phase -notin @('started','indeterminate')){throw 'Need original running launcher with recoveryVersion=2 and original run; recovery not sent'}
    # Check exact candidate before stopping anything. No build or GUI is launched.
    $candidate=$plan.CandidateDirectory;$reportFile=Join-Path $candidate 'candidate-report.json'
    Assert-SessionDirectory $candidate;Assert-SessionFile $reportFile
    if((Get-FileHash -LiteralPath $reportFile -Algorithm SHA256).Hash.ToLowerInvariant() -cne $plan.CandidateReportSha256){throw 'Candidate report hash differs'}
    $candidateReport=Get-Content -LiteralPath $reportFile -Raw|ConvertFrom-Json
    $verifier=Join-Path $candidate 'payload/winbridge-update.exe'
    Assert-SessionDirectory (Split-Path $verifier -Parent);Assert-SessionFile $verifier
    $entry=@($candidateReport.artifacts|Where-Object name -CEQ 'winbridge-update.exe')
    if($entry.Count -ne 1 -or (Get-FileHash -LiteralPath $verifier -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry[0].sha256){throw 'Candidate verifier differs'}
    $buildSource=if($plan.CandidateSourceDirectory){$plan.CandidateSourceDirectory}else{$plan.SourceDirectory}
    $null=Invoke-Json $verifier @('inspect-candidate-files',$buildSource,$plan.ManifestSha256,$candidate,$plan.CandidateReportSha256)
    $null=Invoke-Json $verifier @('verify-source',$plan.SourceDirectory,$plan.ManifestSha256)
    Write-NewJson (Join-Path $ReportDirectory 'recovery-intent.json') @{slot=$Slot;launcherPid=$LauncherPid;runNumber=$RunNumber;updateId="$UpdateId";archive=$archive;automaticReplay=$false}
    $report.phase='recover-issued'
    $recovered=Invoke-Json $launcher @('--slot',$Slot,'recover',"$LauncherPid","$RunNumber","$UpdateId")
    if($recovered.error -or $recovered.run.id -ne $RunNumber -or $recovered.run.phase -cne 'recovered' -or $recovered.run.recoveredUpdateId -cne "$UpdateId"){throw 'Recovery exit proof not confirmed; preserve runtime'}
    $report.phase='archive'
    # The launcher proved owner/worker/whole Job exit and released both stores.
    # Move the whole directory, including SQLite WAL files; never copy a live DB.
    Assert-SessionDirectory $runtime;Assert-SessionDirectory $archive
    if(-not ([Convert]::ToBase64String($configBytes) -ceq [Convert]::ToBase64String([IO.File]::ReadAllBytes($configPath)))){throw 'Test config changed during recovery'}
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $archive))
    [IO.Directory]::Move($runtime,$archive)
    Write-NewJson (Join-Path $ReportDirectory 'archive-completed.json') @{archive=$archive;updateOutcome='unconfirmed';journalsRewritten=$false}
    $report.phase='initialize'
    $plan.RuntimeDirectory=$runtime
    $plan.WorkerConfigTemplate=Join-Path $archive 'winbridge-worker.local.json'
    & (Join-Path $PSScriptRoot 'initialize-windows-updater.ps1') @plan
    if(-not $?){throw 'Fresh initialization failed; archive preserved'}
    $report.phase='start-issued'
    $next=$RunNumber+1
    Write-NewJson (Join-Path $ReportDirectory 'start-intent.json') @{launcherPid=$LauncherPid;runNumber=$next;automaticReplay=$false}
    $started=Invoke-Json $launcher @('--slot',$Slot,'start',"$LauncherPid","$next")
    if($started.error -or $started.run.id -ne $next -or $started.run.phase -cne 'started'){throw 'Fresh worker start unconfirmed; observe same run'}
    $report.phase='started';$report.nextRunNumber=$next;$report.workerPid=$started.run.pid;$report.passed=$true
    # Connection/fixture/Standard acceptance remain separate, truthful checks.
}catch{$report.error=$_.Exception.Message;Write-Output $report.error}
finally{Write-NewJson (Join-Path $ReportDirectory 'report.json') $report}
Write-Output ($report|ConvertTo-Json -Depth 8 -Compress)
if(-not $report.passed){exit 1}
