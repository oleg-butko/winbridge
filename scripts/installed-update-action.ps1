<# Short actions used by update-installed.py. Installation remains owned by the native updater. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Prepare','ReadPrepared','Start','Probe')][string]$Action,
 [Parameter(Mandatory)][string]$ParametersPath,
 [guid]$ExpectedUpdateId=[guid]::Empty
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
$p=Get-Content -LiteralPath $ParametersPath -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
$runtime=$p.runtimeDirectory
$config=Join-Path $runtime 'winbridge-worker.local.json'
$worker=Join-Path $runtime 'winbridge-worker.exe'
$request=Join-Path $PSScriptRoot 'request.json'
$prepared=Join-Path $PSScriptRoot 'prepared.json'
$observer=Join-Path $PSScriptRoot 'observer-worker.exe'
$observerUpdater=Join-Path $PSScriptRoot 'observer-updater.exe'
$checkpoint=Join-Path $PSScriptRoot 'rollback-checkpoint'
function Read-Native([string]$Image,[string[]]$Arguments){
 $text=& $Image @Arguments
 if($LASTEXITCODE -ne 0){throw "Native command failed: $Image $($Arguments -join ' ') (exit $LASTEXITCODE)"}
 return ($text -join "`n")|ConvertFrom-Json -AsHashtable
}
function Read-Prepared {
 $data=Get-Content -LiteralPath $prepared -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 $actual=Get-Content -LiteralPath $request -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 if($actual.request.idempotencyKey -cne $data.request.request.idempotencyKey -or
    (Get-FileHash -LiteralPath $request -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.requestSha256 -or
    (Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerSha256){
  throw 'Prepared request/observer changed; original files preserved'
 }
 return $data
}
function Read-Checkpoint($Data) {
 $requestPin=$Data.request.request
 $receiptPath=Join-Path $checkpoint 'snapshot.json'
 $archive=Join-Path $checkpoint 'source.zip'
 $database=Join-Path $checkpoint 'updates.sqlite'
 foreach($file in @($receiptPath,$archive,$database)){Assert-SessionFile $file}
 $receipt=Get-Content -LiteralPath $receiptPath -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
 if($receipt.kind -cne 'standard_rollback_checkpoint' -or $receipt.schemaVersion -ne 1 -or
    $receipt.idempotencyKey -cne $requestPin.idempotencyKey -or
    $receipt.baselineManifestSha256 -cne $requestPin.expected.baselineManifestSha256 -or
    $receipt.journal.installationId -cne $requestPin.expected.installationId -or
    $receipt.journal.scopeSha256 -cne $requestPin.expected.scopeSha256 -or $receipt.journal.activeUpdateId -or
    $receipt.archiveSha256 -cne $p.rollback.archiveSha256 -or
    (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant() -cne $receipt.archiveSha256 -or
    (Get-FileHash -LiteralPath $database -Algorithm SHA256).Hash.ToLowerInvariant() -cne $receipt.databaseSha256){
  throw 'Rollback checkpoint differs from the prepared request; no Start issued'
 }
 return @{path=$checkpoint;receiptSha256=(Get-FileHash -LiteralPath $receiptPath -Algorithm SHA256).Hash.ToLowerInvariant()
          databaseSha256=$receipt.databaseSha256;archiveSha256=$receipt.archiveSha256;journal=$receipt.journal}
}
switch($Action){
 'Prepare' {
  Assert-SessionDirectory $runtime
  foreach($file in @($worker,$config,(Join-Path $runtime 'winbridge-update.local.json'))){Assert-SessionFile $file}
  $free=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime)).AvailableFreeSpace
  if($free -lt 6GB){throw "Less than 6 GiB Windows free: $free"}
  $before=(Read-Native $worker @('--config',$config,'info')).info
  if($before.controllerConnection.state -cne 'connected' -or $before.journalRecoveryRequired -or $before.maintenanceError){throw 'Target worker is not healthy and connected'}
  $policy=Get-Content -LiteralPath (Join-Path $runtime 'winbridge-update.local.json') -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
  Assert-SessionDirectory $policy.sourcePackagesDirectory
  $destination=Join-Path $policy.sourcePackagesDirectory $p.source.archiveName
  Assert-SessionFile $destination
  if(-not (Test-Path -LiteralPath $destination)){
   [IO.File]::Copy($p.archivePath,$destination,$false)
  }
  if((Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant() -cne $p.source.archiveSha256){throw 'Source archive differs; existing bytes preserved'}
  $mode=$p.desktop
  if($mode -ceq 'auto'){
   $desktop=Join-Path $runtime 'winbridge-desktop.exe'
   $found=@(Get-CimInstance Win32_Process -Filter "Name='winbridge-desktop.exe'"|Where-Object {
    if(-not $_.ExecutablePath){throw 'Cannot identify an existing Desktop; no update requested'}
    $_.ExecutablePath.Replace('\\?\','') -ieq $desktop
   })
   $mode=if($found.Count){'save_and_exit'}else{'headless'}
  }
  [IO.File]::Copy($worker,$observer,$false)
  [IO.File]::Copy((Join-Path $runtime 'winbridge-update.exe'),$observerUpdater,$false)
  $args=@{RuntimeDirectory=$runtime;ArchiveName=$p.source.archiveName;ArchiveSha256=$p.source.archiveSha256
   ManifestSha256=$p.source.manifestSha256;SourceCommit=$p.source.sourceCommit;Desktop=$mode;Reason=$p.reason;RequestPath=$request}
  & (Join-Path $PSScriptRoot 'prepare-windows-installed-update.ps1') @args|Out-Host
  $preparedRequest=Get-Content -LiteralPath $request -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable
  $management=Read-Native $worker @('--config',$config,'update-info')
  if($management.worker.generation -cne $before.generation){throw 'Target changed during preparation; no Start issued'}
  $data=@{request=$preparedRequest;before=$before;originalWorker=$management.worker.process;availableWindowsBytesBefore=$free
   requestSha256=(Get-FileHash -LiteralPath $request -Algorithm SHA256).Hash.ToLowerInvariant()
   observerSha256=(Get-FileHash -LiteralPath $observer -Algorithm SHA256).Hash.ToLowerInvariant()
   observerUpdaterSha256=(Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant()}
  if($p.ContainsKey('rollback')){
   if($p.rollback.manifestSha256 -cne $preparedRequest.request.expected.baselineManifestSha256){throw 'Rollback archive differs from the installed source'}
   $null=Read-Native $observerUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','prepare-rollback-checkpoint',
       $preparedRequest.request.idempotencyKey,$p.rollback.archivePath,$p.rollback.archiveSha256,$checkpoint)
   $data.rollbackCheckpoint=Read-Checkpoint $data
  }
  Write-NewJson $prepared $data
  $result=Read-Prepared
 }
 'ReadPrepared' {$result=Read-Prepared}
 'Start' {
  $data=Read-Prepared
  if($p.ContainsKey('rollback')){
   $checkpointPin=Read-Checkpoint $data
   if(-not $data.ContainsKey('rollbackCheckpoint') -or $data.rollbackCheckpoint.path -cne $checkpointPin.path -or
      $data.rollbackCheckpoint.receiptSha256 -cne $checkpointPin.receiptSha256){throw 'Rollback checkpoint receipt changed'}
   if((Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerUpdaterSha256){
    throw 'Prepared updater observer changed; no Start issued'
   }
   $live=(Read-Native $observerUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')).info
   if(($live|ConvertTo-Json -Compress) -cne ($checkpointPin.journal|ConvertTo-Json -Compress)){
    throw 'Updater journal advanced after rollback preparation; no Start issued'
   }
  }
  # Create-only receipt prevents replay even if the caller loses its task ACK.
  Write-NewJson (Join-Path $PSScriptRoot 'start-intent.json') @{key=$data.request.request.idempotencyKey;issuedAtMs=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()}
  $text=& $observer --config $config update $request
  $code=$LASTEXITCODE
  Write-NewJson (Join-Path $PSScriptRoot 'start-result.json') @{exitCode=$code;output=($text -join "`n")}
  $result=@{startExitCode=$code;key=$data.request.request.idempotencyKey}
 }
 'Probe' {
  $data=Read-Prepared
  $key=$data.request.request.idempotencyKey
  try{$status=Read-Native $observer @('--config',$config,'update-status',$key)}catch{
   if($ExpectedUpdateId -eq [guid]::Empty -or -not $data.ContainsKey('observerUpdaterSha256')){throw}
   $managementError=$_.Exception.Message
   if((Get-FileHash -LiteralPath $observerUpdater -Algorithm SHA256).Hash.ToLowerInvariant() -cne $data.observerUpdaterSha256){throw 'Journal observer image changed'}
   $journal=Read-Native $observerUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status',$ExpectedUpdateId.ToString())
   # Debian validates the complete frozen request/root/scope before displaying this.
   # This is observation only; commit alone never confirms installation.
   $result=@{status=@{error=$managementError;operation=$null};info=$null;projection=$null;runtime=$null;supervisor=$null;startResult=$null;journalObservation=$journal}
   # The root phase alone can stay verifying_local after a failed continuation.
   # Read only the redacted, root-bound final coordinator error; never infer success.
   $log=Join-Path $runtime ('update/'+$ExpectedUpdateId.ToString()+'/supervisor/stderr.log')
   try{
    Assert-SessionFile $log
    $f=[IO.File]::Open($log,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    try{
     [void]$f.Seek([Math]::Max(0,$f.Length-1MB),[IO.SeekOrigin]::Begin)
     $reader=[IO.StreamReader]::new($f,[Text.Encoding]::UTF8,$true,4096,$true)
     try{
      while($null -ne ($line=$reader.ReadLine())){
       $prefix='WinBridge updater coordinator '
       if(-not $line.StartsWith($prefix)){continue}
       try{$event=$line.Substring($prefix.Length)|ConvertFrom-Json -AsHashtable}catch{continue}
       $outcome=$event['status']
       if($event['updateId'] -ceq $ExpectedUpdateId.ToString() -and $outcome -is [Collections.IDictionary] -and $outcome['phase'] -ceq 'indeterminate'){
        $reason=[string]$outcome['error']
        $result.coordinatorObservation=@{updateId=$event['updateId'];phase='indeterminate';stage=$outcome['stage'];error=$reason.Substring(0,[Math]::Min(2000,$reason.Length))}
       }
      }
     }finally{$reader.Dispose()}
    }finally{$f.Dispose()}
   }catch{$result.coordinatorLogError=$_.Exception.Message}
   break
  }
  $info=(Read-Native $observer @('--config',$config,'info')).info
  $result=@{status=$status;info=$info;projection=$null;runtime=$null;supervisor=$null;startResult=$null}
  $startResult=Join-Path $PSScriptRoot 'start-result.json'
  if(Test-Path -LiteralPath $startResult){$result.startResult=Get-Content -LiteralPath $startResult -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable}
  if($status.operation -and $status.operation.update -and $status.operation.update.phase -ceq 'committed'){
   $projection=Join-Path $runtime 'update-state/desktop-status.json'
   if(Test-Path -LiteralPath $projection){$result.projection=Get-Content -LiteralPath $projection -Raw -Encoding UTF8|ConvertFrom-Json -AsHashtable}
   $result.runtime=Read-Native $worker @('--config',$config,'verify-runtime')
   $result.supervisor=Read-Native (Join-Path $runtime 'winbridge-update.exe') @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','supervisor-status',$status.operation.update.updateId)
  }
 }
}
Write-Output ('WINBRIDGE_OPERATOR_RESULT='+($result|ConvertTo-Json -Depth 50 -Compress))
