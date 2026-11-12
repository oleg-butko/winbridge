<# Disposable loader/sharing probe. Never resumes a child or touches installed runtime. #>
param(
 [Parameter(Mandatory)][string]$Root,
 [Parameter(Mandatory)][string]$SourceImage,
 [Parameter(Mandatory)][string]$SourceSha256,
 [Parameter(Mandatory)][string]$NativeSha256
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$rootPath=[IO.Path]::GetFullPath($Root)
if($rootPath -cnotmatch '^K:\\_proj-26\\winbridge\\workspaces\\snapshot-fixture\\workflow-validation\\retained-desktop-image-sharing-[0-9a-f-]{36}$' -or $Root.Contains('..')){throw 'Fresh explicit owned probe root required'}
if(Test-Path -LiteralPath $rootPath){throw 'Existing probe preserved; observe the original task'}
function Assert-PlainPath([string]$Path){
 $at=[IO.Path]::GetFullPath($Path)
 while($at){
  if((Test-Path -LiteralPath $at) -and ((Get-Item -LiteralPath $at -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)){throw 'Reparse path refused'}
  $at=[IO.Path]::GetDirectoryName($at)
 }
}
Assert-PlainPath $rootPath;Assert-PlainPath $SourceImage
if(-not ([IO.Path]::GetFullPath($SourceImage)).Equals('K:\_proj-26\winbridge\workspaces\snapshot-fixture\workflow-validation\retained-updater-dev-20261112-121902-b8dfb1ce\artifact-query\fixture.exe',[StringComparison]::OrdinalIgnoreCase)){throw 'Frozen verified fixture query-copy required'}
if([IO.DriveInfo]::new('K:\').DriveType -ne [IO.DriveType]::Fixed){throw 'Local fixed disk required'}
$native=Join-Path $PSScriptRoot 'lib/desktop-image-sharing-probe.cs'
Assert-PlainPath $native
if((Get-FileHash -LiteralPath $native -Algorithm SHA256).Hash.ToLowerInvariant() -cne $NativeSha256){throw 'Native probe source changed'}
Add-Type -TypeDefinition ([IO.File]::ReadAllText($native))
[void][IO.Directory]::CreateDirectory($rootPath)
[IO.File]::WriteAllText((Join-Path $rootPath 'README.storage.txt'),'WinBridge retained image sharing probe. Preserve original task/PID/Job/partial logs; an unknown exit never authorizes replay or cleanup.')
$journal=[IO.File]::Open((Join-Path $rootPath 'observations.jsonl'),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
function Save-Observation($Value){
 $bytes=[Text.Encoding]::UTF8.GetBytes(($Value|ConvertTo-Json -Depth 12 -Compress)+"`n")
 $journal.Write($bytes,0,$bytes.Length);$journal.Flush($true)
}
$report=[ordered]@{schemaVersion=1;kind='winbridge_desktop_image_sharing_probe';probeCompleted=$false;loaderExclusionProved=$false;runtimeApplied=$false;windowsOpened=$false;networkStarted=$false;root=$rootPath;sourceImage=$SourceImage;sourceSha256=$SourceSha256;nativeSha256=$NativeSha256;availableBytes=[IO.DriveInfo]::new('K:\').AvailableFreeSpace;attempts=@();error=$null}
$gate=$null;$source=$null
function Invoke-LoadAttempt([string]$Phase,[string]$Image){
 $name='WinBridge-desktop-image-probe-'+[guid]::NewGuid().ToString('D')
 $attempt=[WinBridgeImageSharingProbeV1+Attempt]::new($Image,$rootPath,$name)
 Save-Observation @{phase=$Phase;state='created_or_no_start';attempt=$attempt;image=$Image;imageSha256=$SourceSha256}
 $attempt.RequestStop()
 $last=[Diagnostics.Stopwatch]::StartNew()
 while(-not $attempt.ObserveRetirement()){
  if($last.Elapsed.TotalSeconds -ge 5){Save-Observation @{phase=$Phase;state='original_exit_unconfirmed';attempt=$attempt};[Console]::WriteLine('Same probe attempt remains owned: '+$Phase+' PID '+$attempt.ProcessId);$last.Restart()}
  Start-Sleep -Milliseconds 50
 }
 $row=[ordered]@{phase=$Phase;processCreated=$attempt.ProcessCreated;noProcessCreated=$attempt.NoProcessCreated;createError=$attempt.CreateError;processId=$attempt.ProcessId;birth=$attempt.Birth;atomicJobMembership=$attempt.AtomicJobMembership;jobName=$attempt.JobName;codeResumed=$attempt.CodeResumed;retired=$attempt.Retired;exitCode=$attempt.ExitCode;diagnostic=$attempt.Diagnostic}
 Save-Observation $row
 $attempt.CloseRetired()
 if($row.codeResumed -or -not $row.retired -or ($row.processCreated -and (-not $row.atomicJobMembership -or -not $row.birth))){throw 'Original atomic process/Job evidence incomplete'}
 [Console]::WriteLine('Image sharing probe '+$Phase+': created='+$row.processCreated+' error='+$row.createError+' retired='+$row.retired)
 return $row
}
try{
 $source=[IO.File]::Open($SourceImage,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
 # Use the verified retained query copy: Cargo debug output is mutable. This
 # read-only copy source is held against writes/deletion and checked by exact SHA.
 # The owned copy/held image below still require a single-link file identity.
 $hash=[Security.Cryptography.SHA256]::Create()
 try{$actual=[Convert]::ToHexString($hash.ComputeHash($source)).ToLowerInvariant()}finally{$hash.Dispose()}
 $report['actualSourceSha256']=$actual
 if($actual -cne $SourceSha256){throw 'Source image changed'}
 $image=Join-Path $rootPath 'probe.exe';$renamed=Join-Path $rootPath 'renamed.exe'
 $target=[IO.File]::Open($image,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
 try{$source.Position=0;$source.CopyTo($target);$target.Flush($true)}finally{$target.Dispose()}
 $source.Dispose();$source=$null
 $report['sourceReadOnlyPinned']=$true
 $report.attempts+=Invoke-LoadAttempt 'baseline' $image
 if(-not $report.attempts[0].processCreated){throw 'Baseline loader admission failed; no exclusion inference'}
 $gate=[IO.File]::Open($image,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Delete)
 $report['heldImageIdentity']=[WinBridgeImageSharingProbeV1]::Identity($gate.SafeFileHandle)
 $hash=[Security.Cryptography.SHA256]::Create()
 try{$heldSha=[Convert]::ToHexString($hash.ComputeHash($gate)).ToLowerInvariant()}finally{$hash.Dispose()}
 if($heldSha -cne $SourceSha256){throw 'Held image bytes differ'}
 if([WinBridgeImageSharingProbeV1]::IdentityAtPath($image) -cne $report.heldImageIdentity){throw 'Image path rebound before loader probe'}
 $report.attempts+=Invoke-LoadAttempt 'held-before-rename' $image
 [IO.File]::Move($image,$renamed,$false)
 $report['renameSucceeded']=$true
 $report['afterRenameIdentity']=[WinBridgeImageSharingProbeV1]::Identity($gate.SafeFileHandle)
 if($report.afterRenameIdentity -cne $report.heldImageIdentity){throw 'Held image identity changed'}
 if([WinBridgeImageSharingProbeV1]::IdentityAtPath($renamed) -cne $report.heldImageIdentity){throw 'Renamed image path rebound'}
 $report.attempts+=Invoke-LoadAttempt 'held-after-rename' $renamed
 $gate.Dispose();$gate=$null
 if((Get-FileHash -LiteralPath $renamed -Algorithm SHA256).Hash.ToLowerInvariant() -cne $SourceSha256){throw 'Released image changed'}
 $report.attempts+=Invoke-LoadAttempt 'released-after-rename' $renamed
 if(-not $report.attempts[3].processCreated){throw 'Released loader admission failed'}
 $report.loaderExclusionProved=(-not $report.attempts[1].processCreated -and -not $report.attempts[2].processCreated -and $report.attempts[1].createError -in @(5,32) -and $report.attempts[2].createError -in @(5,32))
 $report.probeCompleted=$true
}catch{$report.error=$_.Exception.Message;Write-Output $report.error}
finally{
 if($null -ne $source){$source.Dispose()};if($null -ne $gate){$gate.Dispose()}
 Save-Observation $report;$journal.Dispose()
 [IO.File]::WriteAllText((Join-Path $rootPath 'report.json'),($report|ConvertTo-Json -Depth 15),[Text.UTF8Encoding]::new($false))
}
if(-not $report.probeCompleted){exit 1}
