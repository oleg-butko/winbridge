<# Invoked only by installed-update-action.ps1 for an exclusively held TEST-205.
   The original worker owns abort. Never dispatch a new build or replace a DB. #>
if($Action -cne 'RecoverTestBuild' -or $runtime -cne 'K:\_proj-26\winbridge\runtime-test-205' -or
   $ExpectedUpdateId -eq [guid]::Empty -or $p['verifyHistory'] -ne $true){throw 'Expected TEST-205 with history'}
Assert-SessionDirectory $runtime
Assert-SessionDirectory $PSScriptRoot
$data=Read-Prepared
if($ExpectedRequestSha256 -cne $data.requestSha256){throw 'Prepared request changed'}
$pin=Read-PreparedCheckpoint $data
$id=$ExpectedUpdateId.ToString()
$req=(Get-Content -LiteralPath $request -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable).request
$key=$req.idempotencyKey
$base=$req.expected.baselineManifestSha256
$target=$req.source.manifestSha256
$ucfg=Join-Path $runtime 'winbridge-update.local.json'
Assert-SessionFile $ucfg
$src=(Get-Content -LiteralPath $ucfg -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable).sourceDirectory
# This fixture only accepts a dedicated, verified staging tree, never working src.
if($src -notmatch '^K:\\_proj-26\\winbridge\\\.winbridge\\updater\\staging\\standard205-[0-9a-f-]{36}\\prepared\\winbridge$'){
 throw 'Unexpected TEST source location'
}
Assert-SessionDirectory $src
function Read-OriginalStatus {
 # Read-only observations may miss a busy pipe. Never retry update-abort.
 $timer=[Diagnostics.Stopwatch]::StartNew()
 while($true){
  $text=& $observer --config $config update-status $key 2>$null
  if($LASTEXITCODE -eq 0){break}
  if($timer.Elapsed.TotalSeconds -ge 90){throw 'Original TEST status unavailable. Preserve the attempt'}
  Start-Sleep -Seconds 3
 }
 $s=($text -join "`n")|ConvertFrom-Json -AsHashtable
 $w=$s.worker
 if($s.error -or $s.operation.key -cne $key -or $s.operation.update.updateId -cne $id -or
    $w.generation -cne $data.before.generation -or $w.configSha256 -cne $req.expected.workerConfigSha256 -or
    $w.build.sourceManifestSha256 -cne $base -or $w.process.processId -ne $data.originalWorker.processId -or
    $w.process.birth -cne $data.originalWorker.birth){throw 'Original TEST worker or operation changed'}
 return $s.operation
}
function Read-OriginalRoot {
 $j=Read-Native $observerUpdater @('--config',$ucfg,'journal','status',$id)
 if($j.info.installationId -cne $req.expected.installationId -or $j.info.scopeSha256 -cne $req.expected.scopeSha256 -or
    $j.update.updateId -cne $id -or $j.update.request.idempotencyKey -cne $key -or
    $j.update.request.source.archiveSha256 -cne $req.source.archiveSha256 -or
    $j.update.request.expected.baselineManifestSha256 -cne $base){throw 'Original journal differs'}
 return $j
}
function Confirm-Source($Path,$Hash){
 Assert-SessionDirectory $Path
 $v=Read-Native $observerUpdater @('verify-source',$Path,$Hash)
 if($v.kind -cne 'source_verified' -or $v.manifestSha256 -cne $Hash){throw 'Source verification failed'}
}
$op=Read-OriginalStatus
$j=Read-OriginalRoot
if($op.phase -cne 'indeterminate' -or $j.info.activeUpdateId -cne $id -or $j.update.phase -cne 'building'){
 throw 'Not awaiting resolution of the original build'
}
$b=Read-Native $observerUpdater @('--config',$ucfg,'journal','build-status',$id)
$rec=$b.record
if($b.kind -cne 'update_build_inspection' -or $b.physicalKind -cne 'empty' -or $b.rootProcessMatches -or
   $rec.spec.updateId -cne $id -or $rec.spec.requestKey -cne 'supervisor-candidate-build-v1' -or $rec.spec.runtimeDirectory.Replace('\\?\','') -ine $runtime -or
   $rec.spec.sourceDirectory.Replace('\\?\','') -ine $src -or $rec.spec.sourceManifestSha256 -cne $target -or
   $rec.phase -cne 'completed' -or $rec.outcome -cne 'failed' -or $rec.cleanupVerified -ne $true -or
   !$rec.process -or !$rec.spec.jobName -or $null -eq $rec.exitCode -or $rec.exitCode -eq 0){
 throw 'No confirmed failed compiler exit and empty Job. Preserve original attempt'
}
Confirm-Source $src $target
$archive=Join-Path $checkpoint 'source.zip'
$null=Read-Native $observerUpdater @('verify-archive',$archive,$pin.archiveSha256,$base)
$restore=Join-Path $PSScriptRoot 'test-original'
$old=Join-Path $restore 'winbridge'
$candidate=Join-Path $PSScriptRoot 'test-failed-source'
if((Test-Path -LiteralPath $restore) -or (Test-Path -LiteralPath $candidate)){throw 'Existing recovery preserved'}
[IO.Compression.ZipFile]::ExtractToDirectory($archive,$restore)
Confirm-Source $old $base
$evidence=@{updateId=$id;buildAttempt=$rec.spec.attemptId;exitCode=$rec.exitCode;job=$b.physicalKind;generation=$data.before.generation}
Write-NewJson (Join-Path $PSScriptRoot 'test-abort-intent.json') $evidence
$null=Read-Native $observer @('--config',$config,'update-abort',$key)
$clock=[Diagnostics.Stopwatch]::StartNew()
do {
 Start-Sleep -Seconds 4
 $j=Read-OriginalRoot
 if(!$j.info.activeUpdateId -and $j.update.phase -ceq 'failed_before_cutover'){
  $op=Read-OriginalStatus
  if($op.phase -ceq 'aborted'){break}
 }elseif($j.info.activeUpdateId -cne $id -or $j.update.phase -cnotin @('building','aborting')){
  throw 'Unexpected journal transition after abort'
 }
 if($clock.Elapsed.TotalSeconds -ge 360){throw 'Abort unconfirmed. Observe the same key'}
}while($true)
$supervisor=Read-Native $observerUpdater @('--config',$ucfg,'journal','supervisor-status',$id)
if($supervisor.record.phase -cne 'stopped' -or $supervisor.record.spec.updateId -cne $id){throw 'Supervisor stop unconfirmed'}
Confirm-Source $src $target
$j=Read-OriginalRoot
if($j.info.activeUpdateId -or $j.update.phase -cne 'failed_before_cutover'){throw 'Abort journal unconfirmed'}
[IO.Directory]::Move($src,$candidate)
try{[IO.Directory]::Move($old,$src)}catch{
 if(!(Test-Path -LiteralPath $src)){[IO.Directory]::Move($candidate,$src)}
 throw
}
Confirm-Source $src $base
Confirm-Source $candidate $target
$null=Read-Native $worker @('--config',$config,'verify-runtime')
$info=(Read-Native $observer @('--config',$config,'info')).info
if($info.generation -cne $data.before.generation -or !$info.maintenanceAvailable -or $info.journalRecoveryRequired -or
   $info.controllerConnection.state -cne 'connected' -or (Read-OriginalStatus).phase -cne 'aborted'){throw 'Original worker unconfirmed'}
$history=Read-TaskHistory $data.history.through
if($history.sha256 -cne $data.history.sha256){throw 'Task history differs'}
$evidence.kind='test_build_failure_recovered'
$evidence.rootPhase=$j.update.phase
$evidence.revision=$j.update.revision
$evidence.history=$history
$evidence.sourceManifestSha256=$base
$evidence.failedSource=$candidate
Write-NewJson (Join-Path $PSScriptRoot 'test-recovered.json') $evidence
$evidence
