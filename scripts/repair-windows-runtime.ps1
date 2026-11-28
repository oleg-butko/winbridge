<# Outside-Job, whole-set installation repair. Preserves both existing journals
and every configuration byte. Does not start/stop worker or claim updater success.
Prepare may run while idle worker is live. Apply requires all runtime processes
already stopped by their owner; the caller restarts/observes exactly one worker.
#>
[CmdletBinding(DefaultParameterSetName='Prepare')]
param(
 [Parameter(Mandatory,ParameterSetName='Prepare')][string]$RuntimeDirectory,
 [Parameter(Mandatory,ParameterSetName='Prepare')][string]$SourceDirectory,
 [Parameter(Mandatory,ParameterSetName='Prepare')][string]$CandidateDirectory,
 [Parameter(Mandatory,ParameterSetName='Prepare')][string]$CandidateSourceDirectory,
 [Parameter(Mandatory,ParameterSetName='Prepare')][ValidatePattern('^[a-f0-9]{64}$')][string]$ManifestSha256,
 [Parameter(Mandatory,ParameterSetName='Prepare')][ValidatePattern('^[a-f0-9]{64}$')][string]$CandidateReportSha256,
 [Parameter(Mandatory,ParameterSetName='Prepare')][string]$ReportDirectory,
 [Parameter(Mandatory,ParameterSetName='Apply')][switch]$Apply,
 [Parameter(Mandatory,ParameterSetName='Restore')][switch]$Restore,
 [Parameter(Mandatory,ParameterSetName='Apply')][Parameter(Mandatory,ParameterSetName='Restore')][string]$PlanPath,
 [Parameter(Mandatory,ParameterSetName='Apply')][Parameter(Mandatory,ParameterSetName='Restore')][ValidatePattern('^[a-f0-9]{64}$')][string]$PlanSha256,
 [string]$PythonExecutable='python.exe'
)
$ErrorActionPreference='Stop';$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
function Json([string]$Image,[string[]]$Argv){
 $raw=& $Image @Argv
 if($LASTEXITCODE -ne 0){throw 'Native repair check failed; preserve same plan/receipt'}
 return ($raw -join "`n")|ConvertFrom-Json
}
function Hash([string]$Path){Assert-SessionFile $Path;(Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()}
function Assert-Local([string]$Path){
 if($Path -notmatch '^[A-Za-z]:[\\/]' -or $Path -match '(^|[\\/])\.\.([\\/]|$)'){throw 'Absolute local drive path required'}
 Assert-SessionDirectory (Split-Path -Parent $Path)
 if([IO.DriveInfo]::new([IO.Path]::GetPathRoot($Path)).DriveType -ne [IO.DriveType]::Fixed){throw 'Repair requires a local fixed disk'}
}
$helper=Join-Path $PSScriptRoot 'repair_runtime.py'
if($PSCmdlet.ParameterSetName -ceq 'Prepare'){
 foreach($path in @($RuntimeDirectory,$SourceDirectory,$CandidateDirectory,$CandidateSourceDirectory,$ReportDirectory)){
  Assert-Local $path;Assert-SessionDirectory $path
 }
 if(Test-Path -LiteralPath $ReportDirectory){throw 'Existing preparation preserved; use its original plan'}
 $runtime=[IO.Path]::GetFullPath($RuntimeDirectory).TrimEnd('\')
 $candidate=[IO.Path]::GetFullPath($CandidateDirectory).TrimEnd('\')
 $verifier=Join-Path $candidate 'payload/winbridge-update.exe'
 $report=Join-Path $candidate 'candidate-report.json'
 if((Hash $report) -cne $CandidateReportSha256){throw 'Frozen candidate report differs'}
 $candidateReport=Get-Content -LiteralPath $report -Raw|ConvertFrom-Json
 $entry=@($candidateReport.artifacts|Where-Object name -CEQ 'winbridge-update.exe')
 if($entry.Count -ne 1 -or (Hash $verifier) -cne $entry[0].sha256){throw 'Candidate verifier image differs'}
 $inspection=Json $verifier @('inspect-candidate-files',$CandidateSourceDirectory,$ManifestSha256,$candidate,$CandidateReportSha256)
 $source=Json $verifier @('verify-source',$SourceDirectory,$ManifestSha256)
 if($source.manifestSha256 -cne $ManifestSha256){throw 'Frozen installation source differs'}
 $original=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'verify-runtime')
 if($original.kind -cne 'worker_runtime_verification' -or -not $original.readOnly){throw 'Original installed set not verified'}
 $workerEntry=@($inspection.artifacts|Where-Object name -CEQ 'winbridge-worker.exe')
 $null=Json $verifier @('check-worker-config',(Join-Path $candidate 'payload/winbridge-worker.exe'),$workerEntry[0].image.sha256,(Join-Path $runtime 'winbridge-worker.local.json'),(Hash (Join-Path $runtime 'winbridge-worker.local.json')))
 [void][IO.Directory]::CreateDirectory($ReportDirectory)
 Write-NewJson (Join-Path $ReportDirectory 'candidate-inspection.json') $inspection
 Write-NewJson (Join-Path $ReportDirectory 'original-verification.json') $original
 $result=Json $PythonExecutable @('-I','-S','-X','utf8',$helper,'prepare',$runtime,$SourceDirectory,$candidate,(Join-Path $ReportDirectory 'candidate-inspection.json'),$ReportDirectory)
 $result|ConvertTo-Json -Depth 5
 return
}
Assert-Local $PlanPath;Assert-SessionFile $PlanPath
if((Hash $PlanPath) -cne $PlanSha256){throw 'Frozen repair plan changed'}
$p=Get-Content -LiteralPath $PlanPath -Raw|ConvertFrom-Json
$runtime=$p.runtime;$stage=$p.staging
foreach($path in @($runtime,$stage,$p.currentSource,$p.source,$p.candidate)){Assert-Local $path;Assert-SessionDirectory $path}
if([IO.DriveInfo]::new([IO.Path]::GetPathRoot($runtime)).AvailableFreeSpace -lt 6GB){throw 'Below 6GiB; no repair'}
Add-Type -TypeDefinition @'
using System;using System.Runtime.InteropServices;
public static class WinBridgeRepairJob {
 [DllImport("kernel32.dll",SetLastError=true)] public static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool inside);
 [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
}
'@
$inside=$true
if(-not [WinBridgeRepairJob]::IsProcessInJob([WinBridgeRepairJob]::GetCurrentProcess(),[IntPtr]::Zero,[ref]$inside) -or $inside){throw 'Repair must run through the external launcher outside Windows Job'}
function Assert-Stopped{
 foreach($process in @(Get-CimInstance Win32_Process)){
  if($process.Name -in @('winbridge-worker.exe','winbridge-update.exe','winbridge-desktop.exe','winbridge-fixture.exe') -and -not $process.ExecutablePath){throw 'Cannot identify a WinBridge process'}
  $image=([string]$process.ExecutablePath).Replace('\\?\','')
  if($image.StartsWith($runtime+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Runtime process remains; owner must stop and confirm its complete Job first'}
 }
}
Assert-Stopped
$locks=@();$oldGuard=$env:WINBRIDGE_RUNTIME_REPAIR_GUARDED
try{
 foreach($path in @((Join-Path (Split-Path $runtime -Parent) '.winbridge/updater/archives.lock'),(Join-Path $runtime 'state/worker.lock'),(Join-Path $runtime 'update-state/owner.lock'))){
  $handle=[IO.File]::Open($path,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite)
  try{$handle.Lock(0,1)}catch{$handle.Dispose();throw};$locks+=@($handle)
 }
 Assert-Stopped
 $env:WINBRIDGE_RUNTIME_REPAIR_GUARDED='1'
 if($PSCmdlet.ParameterSetName -ceq 'Restore'){
  $receipt=Json $PythonExecutable @('-I','-S','-X','utf8',$helper,'restore',$PlanPath,$PlanSha256)
  $verified=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'verify-runtime')
  $source=Json (Join-Path $runtime 'winbridge-update.exe') @('verify-source',$p.currentSource,$p.oldSourceSha256)
  @{kind='winbridge_offline_repair_restored';receipt=$receipt;verification=$verified;source=$source;workerStarted=$false}|ConvertTo-Json -Depth 20
  return
 }
 $oldUpdater=Join-Path $runtime 'winbridge-update.exe'
 $before=Json $oldUpdater @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')
 if(-not $before.readOnly -or $before.info.activeUpdateId){throw 'Original updater journal is not settled'}
 Write-NewJson (Join-Path $stage 'journal-before.json') $before
 $env:WINBRIDGE_RUNTIME_REPAIR_GUARDED='1'
 $applied=Json $PythonExecutable @('-I','-S','-X','utf8',$helper,'apply',$PlanPath,$PlanSha256)
 try{
  $verified=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'verify-runtime')
  $source=Json (Join-Path $runtime 'winbridge-update.exe') @('verify-source',$p.currentSource,$p.targetSourceSha256)
  $after=Json (Join-Path $runtime 'winbridge-update.exe') @('--config',(Join-Path $runtime 'winbridge-update.local.json'),'journal','status')
  if($verified.identity.setId -cne $p.newSet.setId -or $verified.workerJournalOpened -ne $false -or
     ($after.info|ConvertTo-Json -Compress) -cne ($before.info|ConvertTo-Json -Compress)){
   throw 'Repaired native identity or preserved updater journal differs'
  }
  $result=@{kind='winbridge_offline_repair_verified';passed=$true;operationId=$p.operationId;verification=$verified;source=$source;
   recovery=$applied.recovery;history=$applied.history;workerStarted=$false;ordinaryUpdateConfirmed=$false;bothJournalsPreserved=$true}
  Write-NewJson (Join-Path $stage 'repair-native-verified.json') $result
  $result|ConvertTo-Json -Depth 20
 }catch{
  $failure=$_.Exception.Message
  $null=Json $PythonExecutable @('-I','-S','-X','utf8',$helper,'restore',$PlanPath,$PlanSha256)
  $null=Json (Join-Path $runtime 'winbridge-worker.exe') @('--config',(Join-Path $runtime 'winbridge-worker.local.json'),'verify-runtime')
  throw ('Repair native verification failed; original files restored, worker remains stopped: '+$failure)
 }
}finally{
 $env:WINBRIDGE_RUNTIME_REPAIR_GUARDED=$oldGuard
 foreach($handle in $locks){$handle.Unlock(0,1);$handle.Dispose()}
}
