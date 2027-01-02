# Optional metadata for the committed probe. Never execute a path supplied by the journal.
param(
 [Parameter(Mandatory)][string]$RuntimeDirectory,
 [Parameter(Mandatory)][guid]$UpdateId,
 [Parameter(Mandatory)][System.Collections.IDictionary]$Supervisor,
 [Parameter(Mandatory)][System.Collections.IDictionary]$Prepared
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot/session-runtime.ps1"

$record=$Supervisor.record
$spec=$record.spec
$owner=$record.process
$id=$UpdateId.ToString()
if($UpdateId -eq [guid]::Empty -or $Supervisor.kind -cne 'supervisor_status' -or
   $Supervisor.physicalObservation -cne 'alive' -or $Supervisor.update.phase -cne 'committed' -or
   $Supervisor.update.updateId -cne $id -or $record.phase -cne 'keeper' -or $spec.updateId -cne $id -or
   $spec.worker.generation -cne $Prepared.before.generation -or
   $spec.worker.process.processId -ne $Prepared.originalWorker.processId -or
   $spec.worker.process.birth -cne $Prepared.originalWorker.birth){
 throw 'Unconfirmed supervisor owner'
}
$dir=Join-Path $RuntimeDirectory "update\$id\supervisor"
$image=Join-Path $dir 'winbridge-update.exe'
Assert-SessionDirectory $dir
Assert-SessionFile $image
if($spec.imagePath -ine $image -and $spec.imagePath -ine "\\?\$image"){throw 'Unexpected supervisor path'}
$live=Get-Process -Id $owner.processId
try {
 if($live.StartTime.ToFileTimeUtc().ToString() -cne $owner.birth -or
    ($live.Path -ine $image -and $live.Path -ine "\\?\$image")){throw 'Supervisor process changed'}
 # Deny writes and deletion between hashing and the metadata-only invocation.
 $pin=[IO.File]::Open($image,'Open','Read','Read')
 try {
  $sha=(Get-FileHash -InputStream $pin -Algorithm SHA256).Hash.ToLowerInvariant()
  if($sha -cne $spec.imageSha256 -or $live.HasExited){throw 'Supervisor image changed'}
  $text=& $image --build-info
  if($LASTEXITCODE -ne 0 -or $live.HasExited){throw 'Supervisor metadata unavailable'}
  $build=($text -join "`n")|ConvertFrom-Json -AsHashtable
  return @{updateId=$id;launchId=$spec.launchId;process=$owner;imageSha256=$sha;build=$build}
 }finally{$pin.Dispose()}
}finally{$live.Dispose()}
