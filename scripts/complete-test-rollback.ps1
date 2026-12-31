<# After native rollback and before launcher start, retire only the original
   TEST helper barrier. Keep request.json in place to prevent key reuse. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string]$Runtime,
 [Parameter(Mandatory)][guid]$UpdateId,
 [Parameter(Mandatory)]$Rollback,
 [Parameter(Mandatory)]$Prepared,
 [Parameter(Mandatory)]$Journal,
 [switch]$ReleasedV8,
 [switch]$ExpiredV6
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\session-runtime.ps1"
if($ReleasedV8 -and ($ExpiredV6 -or $Rollback.releaseAlreadyPersisted -ne $true -or
   $Rollback.releaseReissued -ne $false -or $Rollback.activeConfirmed -ne $false -or
   [guid]$Rollback.releaseCommandId -eq [guid]::Empty)){throw 'Invalid TEST release evidence'}
$kind=if($ReleasedV8){'released_test_rollback_finished'}elseif($ExpiredV6){'unfinalized_standard_rollback_finished'}else{'standard_rollback_finished'}
$request=$Prepared.request.request
$key=$request.idempotencyKey
if($Runtime -cne 'K:\_proj-26\winbridge\runtime-test-205' -or $UpdateId -eq [guid]::Empty -or
   $Rollback.kind -cne $kind -or $Rollback.updateId -cne "$UpdateId" -or
   $Rollback.workerLeaseReleased -ne $true -or $Rollback.workerStarted -ne $false -or
   $Rollback.archivedGuard.Replace('\\?\','') -ine "$Runtime\state\worker-update-guard.rollback-$UpdateId.json" -or
   $Journal.activeUpdateId -or $Journal.installationId -cne $request.expected.installationId -or
   $Journal.scopeSha256 -cne $request.expected.scopeSha256 -or
   $Journal.lastSequence -ne $Prepared.rollbackCheckpoint.journal.lastSequence){
 throw 'Expected the original completed TEST-205 rollback and idle checkpoint'
}
$hash=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($key))).ToLowerInvariant()
$dir=Join-Path $Runtime "update-state\management\$hash"
Assert-SessionDirectory $dir
$marker=Join-Path $dir 'helper-start.json'
$archive=Join-Path $dir "helper-start.rolled-back-$UpdateId.json"
foreach($file in @($marker,$archive,"$dir\request.json","$dir\origin.json","$dir\helper-spawned.json","$dir\helper-cleanup.json")){
 Assert-SessionFile $file
}
$locks=@()
try{
 foreach($path in @("$Runtime\state\worker.lock","$Runtime\update-state\owner.lock")){
  Assert-SessionDirectory (Split-Path $path)
  Assert-SessionFile $path
  $handle=[IO.File]::Open($path,'Open','ReadWrite','None')
  $locks+=$handle
  $handle.Lock(0,1)
 }
 $guard="$Runtime\state\worker-update-guard.rollback-$UpdateId.json"
 Assert-SessionFile $guard
 if(!(Test-Path $guard) -or (Test-Path "$Runtime\state\worker-update-guard.json")){
  throw 'Missing archived guard or active TEST guard'
 }
 $saved=(Get-Content "$dir\request.json" -Raw | ConvertFrom-Json -AsHashtable).request
 $origin=Get-Content "$dir\origin.json" -Raw | ConvertFrom-Json -AsHashtable
 if($saved.idempotencyKey -cne $key -or $saved.source.archiveSha256 -cne $request.source.archiveSha256 -or
    $saved.expected.installationId -cne $Journal.installationId -or $saved.expected.scopeSha256 -cne $Journal.scopeSha256 -or
    $origin.worker.process.processId -ne $Prepared.originalWorker.processId -or
    $origin.worker.process.birth -cne $Prepared.originalWorker.birth -or $origin.worker.generation -cne $Prepared.before.generation){
  throw 'Management history differs from the original TEST request'
 }
 if(-not (Test-Path $marker)){
  if((Test-Path $archive) -or (Test-Path "$dir\helper-spawned.json") -or (Test-Path "$dir\helper-cleanup.json")){
   throw 'Missing original TEST helper barrier'
  }
  # A cold worker can start its supervisor without the keeper's compiler helper.
  return
 }
 $markerHash=(Get-FileHash -LiteralPath $marker).Hash
 $start=Get-Content $marker -Raw|ConvertFrom-Json -AsHashtable
 $spawn=Get-Content "$dir\helper-spawned.json" -Raw|ConvertFrom-Json -AsHashtable
 $cleanup=Get-Content "$dir\helper-cleanup.json" -Raw|ConvertFrom-Json -AsHashtable
 if($cleanup.processExited -ne $true -or $cleanup.jobEmpty -ne $true -or $cleanup.readersJoined -ne $true -or
    $cleanup.error -or $cleanup.exitCode -ne 0 -or $start.commandSha256 -cne $cleanup.commandSha256 -or
    $spawn.commandSha256 -cne $cleanup.commandSha256 -or $start.jobName -cnotmatch '^WinBridge-managed-helper-[a-f0-9-]{36}$' -or
    $spawn.identity.jobName -cne $start.jobName -or $spawn.identity.hostId -cne $Prepared.originalWorker.hostId -or
    ($spawn.identity|ConvertTo-Json -Compress) -cne ($cleanup.identity|ConvertTo-Json -Compress)){
  throw 'Original TEST compiler exit or cleanup is unconfirmed'
 }
 Add-Type -Path "$PSScriptRoot\test-activation-archive-native.cs"
 if([WinBridgeTestArchiveV1]::ActiveProcesses($start.jobName) -ne 0){throw 'TEST compiler Job is occupied'}
 $pin=[WinBridgeTestArchiveV1]::PinDirectory($dir)
 try{
  $file=[IO.File]::Open($marker,'Open','Read',([IO.FileShare]::Read -bor [IO.FileShare]::Delete))
  try{
   $identity=[WinBridgeTestArchiveV1]::Identity($file.SafeFileHandle)
   $sha=(Get-FileHash -InputStream $file).Hash
   if($sha -cne $markerHash){throw 'Original TEST helper marker changed'}
   [WinBridgeTestArchiveV1]::MoveNew($marker,$archive)
   $moved=[IO.File]::OpenRead($archive)
   try{
    if([WinBridgeTestArchiveV1]::Identity($moved.SafeFileHandle) -cne $identity -or
       (Get-FileHash -InputStream $moved).Hash -cne $sha -or !(Test-Path "$dir\request.json")){
     throw 'TEST helper archive identity changed'
    }
   }finally{$moved.Dispose()}
  }finally{$file.Dispose()}
 }finally{$pin.Dispose()}
 return @{updateId="$UpdateId";key=$key;sha256=$sha.ToLowerInvariant();path=$archive}
}finally{foreach($lock in $locks){$lock.Dispose()}}
