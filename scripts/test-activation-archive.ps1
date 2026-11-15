param([Parameter(Mandatory)][string]$WorkDirectory,[Parameter(Mandatory)][string]$Fixture)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/test-activation-runtime.ps1')
[void](Get-ActivationTestLocalPath $WorkDirectory)
Assert-SessionFile $Fixture
if(Test-Path -LiteralPath $WorkDirectory){throw 'Fresh archive-test directory required'}
[IO.Directory]::CreateDirectory($WorkDirectory)|Out-Null
$oldTemp=$env:TEMP;$oldTmp=$env:TMP
$env:TEMP=Join-Path $WorkDirectory 'compiler-temp';$env:TMP=$env:TEMP
[IO.Directory]::CreateDirectory($env:TEMP)|Out-Null
$scopes=[Collections.Generic.List[object]]::new();$child=$null;$locked=$null
$roleJobs=[Collections.Generic.List[IDisposable]]::new()
$checks=[Collections.Generic.List[string]]::new()
$directoryPin=$null;$directoryChain=$null
function Refuses([scriptblock]$Action){
 $rejected=$false;try{& $Action|Out-Null}catch{$rejected=$true}
 if(-not $rejected){throw "Archive policy accepted unsafe action: $Action"}
}
try{
 . (Join-Path $PSScriptRoot 'lib/test-activation-archive.ps1')
 # No child file handles may accidentally supply the directory exclusion.
 $empty=Join-Path $WorkDirectory 'empty-pinned-directory'
 $emptyMoved=Join-Path $WorkDirectory 'released-empty-directory'
 [IO.Directory]::CreateDirectory($empty)|Out-Null
 $directoryPin=[WinBridgeTestArchiveV1]::PinDirectory($empty)
 $directoryId=[WinBridgeTestArchiveV1]::Identity($directoryPin)
 Refuses {[WinBridgeTestArchiveV1]::MoveNew($empty,$emptyMoved)}
 if(-not [IO.Directory]::Exists($empty) -or [IO.Directory]::Exists($emptyMoved)){throw 'Directory pin did not retain original name'}
 $directoryPin.Dispose();$directoryPin=$null
 [WinBridgeTestArchiveV1]::MoveNew($empty,$emptyMoved)
 $directoryPin=[WinBridgeTestArchiveV1]::PinDirectory($emptyMoved)
 if([WinBridgeTestArchiveV1]::Identity($directoryPin) -cne $directoryId){throw 'Released directory move changed File ID'}
 $directoryPin.Dispose();$directoryPin=$null
 $checks.Add('empty-directory-native-pin-excludes-rename-until-release')

 $ancestor=Join-Path $WorkDirectory 'pinned-ancestor'
 $leaf=Join-Path $ancestor 'leaf'
 $ancestorMoved=Join-Path $WorkDirectory 'released-ancestor'
 [IO.Directory]::CreateDirectory($leaf)|Out-Null
 $directoryChain=Open-TestArchiveDirectoryChain $leaf
 Refuses {[WinBridgeTestArchiveV1]::MoveNew($ancestor,$ancestorMoved)}
 [IO.File]::WriteAllText((Join-Path $leaf 'live-child.txt'),'child writes remain allowed')
 if([IO.File]::ReadAllText((Join-Path $leaf 'live-child.txt')) -cne 'child writes remain allowed'){throw 'Child write failed while directory chain pinned'}
 foreach($pin in $directoryChain.pins){$pin.Dispose()};$directoryChain=$null
 [WinBridgeTestArchiveV1]::MoveNew($ancestor,$ancestorMoved)
 if([IO.File]::ReadAllText((Join-Path $ancestorMoved 'leaf/live-child.txt')) -cne 'child writes remain allowed'){throw 'Ancestor move changed child bytes'}
 $checks.Add('directory-chain-freezes-ancestor-and-permits-child-writes')
 & (Join-Path $PSScriptRoot 'test-activation-retirement-profile.ps1')
 $installed=Join-Path $WorkDirectory 'production/winbridge-worker.exe'
 $sha=(Get-FileHash -LiteralPath $Fixture -Algorithm SHA256).Hash.ToLowerInvariant()
 function New-ArchiveCase([string]$Name){
  $base=Join-Path $WorkDirectory $Name;$run=Join-Path $base 'run';$runtime=Join-Path $base 'runtime'
  [IO.Directory]::CreateDirectory($run)|Out-Null
  $reservation=Open-TestWorkerActivationRuntime -Directory $runtime -InstalledWorker $installed -Image $Fixture -Sha256 $sha -RunDirectory $run -SourceCommit ('a'*40) -SourceManifestSha256 ('b'*64)
  Release-TestWorkerActivationImagePin $reservation
  $jobName='WinBridge-archive-fixture-'+$reservation.binding.reservationId
  $job=[WinBridgeTestArchiveV1+FixtureJob]::new($jobName)
  # The flag alone is deliberately insufficient; live Job/process tests below
  # must refuse it until the actual retained fixture has exited.
  $proof=Join-Path $run 'runtime-retirement.json'
  Write-NewJson $proof @{schemaVersion=1;kind='winbridge_activation_runtime_retirement';scenario='owned-fixture';reservationId=$reservation.binding.reservationId;markerSha256=$reservation.markerSha256;sourceCommit=$reservation.binding.sourceCommit;runtimeDirectory=$runtime;runDirectory=$run;nativeExitConfirmed=$true;jobNames=@($jobName)}
  $case=[pscustomobject]@{reservation=$reservation;root=$runtime;run=$run;proof=$proof;proofSha256=(Get-FileHash -LiteralPath $proof -Algorithm SHA256).Hash.ToLowerInvariant();job=$job;jobName=$jobName}
  $scopes.Add($case)
  return $case
 }
 function Run-Archive($Case,[scriptblock]$After=$null){
  Archive-TestWorkerActivationRuntime $Case.reservation $Case.proof $Case.proofSha256 -AfterMoveForTest $After
 }
 # Synthetic role metadata is deliberately not evidence of an activation. Each
 # real occupied Job must override all its optimistic JSON cleanup flags.
 $roles=New-ArchiveCase 'two-generation-job-policy'
 $guardian='WinBridge-shutdown-main-validation-'+[guid]::NewGuid().ToString('D')
 $sentinelName='WinBridge-shutdown-sentinel-validation-'+[guid]::NewGuid().ToString('D')
 $names=@($guardian,('Global\WinBridge-Activation-'+([guid]::NewGuid().ToString('N')*2)),('Global\WinBridge-Activation-'+([guid]::NewGuid().ToString('N')*2)),$sentinelName)
 foreach($name in $names){$roleJobs.Add([WinBridgeTestArchiveV1+FixtureJob]::new($name))}
 $identity=@{jobName=$sentinelName;hostId='synthetic-role-policy';sessionId=1;processId=101;creationTime=[long]134380000000000001}
 $roleProof=[pscustomobject]@{
  schemaVersion=1;kind='winbridge_activation_runtime_retirement';scenario='native-main-two-generations'
  reservationId=$roles.reservation.binding.reservationId;markerSha256=$roles.reservation.markerSha256
  sourceCommit=$roles.reservation.binding.sourceCommit;runtimeDirectory=$roles.root;runDirectory=$roles.run
  nativeExitConfirmed=$true;executionBodyCompleted=$true;archivalOnly=$true;newActivationPermit=$false;jobNames=$names
  activationJobs=@(
   @{updateId=[guid]::NewGuid().ToString('D');identity=@{jobName=$names[1];hostId='synthetic-role-policy';sessionId=1;processId=202;creationTime=[long]134380000000000002}},
   @{updateId=[guid]::NewGuid().ToString('D');identity=@{jobName=$names[2];hostId='synthetic-role-policy';sessionId=1;processId=303;creationTime=[long]134380000000000003}})
  sentinelRetirement=@{schemaVersion=1;identity=$identity;processExited=$true;jobEmpty=$true;readersFinished=$true;originalOwnerCleanupOnly=$true
   survived=@{schemaVersion=1;stage='after-main-guardian-cleanup';identity=$identity;process=@{hostId='synthetic-role-policy';sessionId=1;processId=101;birth='134380000000000001'};alive=$true;ownJobMembership=$true;outsideJobs=@($guardian)}}
 }
 Assert-TestArchiveRetirement $roles.reservation $roleProof
 for($index=0;$index -lt $names.Count;$index++){
  $si=[Diagnostics.ProcessStartInfo]::new($roles.reservation.runtime.executable)
  $si.UseShellExecute=$false;$si.CreateNoWindow=$true;$si.WorkingDirectory=$roles.run;$si.ArgumentList.Add('long')
  $child=[Diagnostics.Process]::Start($si);$roleJobs[$index].Assign($child.Handle)
  if([WinBridgeTestArchiveV1]::ActiveProcesses($names[$index]) -eq 0){throw 'Role fixture did not occupy its original Job'}
  Refuses {Assert-TestArchiveRetirement $roles.reservation $roleProof}
  $child.Kill();if(-not $child.WaitForExit(15000)){throw 'Role fixture exit unknown; preserve attempt'}
  $child.Dispose();$child=$null
  $until=[DateTime]::UtcNow.AddSeconds(10)
  while([WinBridgeTestArchiveV1]::ActiveProcesses($names[$index]) -ne 0){if([DateTime]::UtcNow -gt $until){throw 'Role Job exit unknown'};Start-Sleep -Milliseconds 25}
  Assert-TestArchiveRetirement $roles.reservation $roleProof
 }
 $checks.Add('all-four-actual-jobs-override-synthetic-cleanup-flags')
 $bad=New-ArchiveCase 'unknown'
 [IO.File]::WriteAllText((Join-Path $bad.root 'manual.txt'),'preserve unknown file')
 Refuses {Run-Archive $bad}
 if([IO.File]::ReadAllText((Join-Path $bad.root 'manual.txt')) -cne 'preserve unknown file'){throw 'Unknown data changed'}
 $checks.Add('unknown-entry-preserved')

 $linked=New-ArchiveCase 'hardlink'
 $p=Join-Path $linked.root 'winbridge-worker.local.json';[IO.File]::WriteAllText($p,'opaque fixture')
 New-Item -ItemType HardLink -Path (Join-Path $linked.run 'alias') -Target $p|Out-Null
 Refuses {Run-Archive $linked}
 if([IO.File]::ReadAllText($p) -cne 'opaque fixture'){throw 'Linked data changed'}
 $checks.Add('hardlinked-data-preserved')

 $reparse=New-ArchiveCase 'junction'
 $outside=Join-Path $reparse.run 'outside';[IO.Directory]::CreateDirectory($outside)|Out-Null
 [IO.File]::WriteAllText((Join-Path $outside 'keep.txt'),'outside unchanged')
 New-Item -ItemType Junction -Path (Join-Path $reparse.root 'update') -Target $outside|Out-Null
 Refuses {Run-Archive $reparse}
 if([IO.File]::ReadAllText((Join-Path $outside 'keep.txt')) -cne 'outside unchanged'){throw 'Junction target changed'}
 $checks.Add('junction-target-preserved')

 $collisionSource=Join-Path $WorkDirectory 'move-source.txt'
 $collisionTarget=Join-Path $WorkDirectory 'move-target.txt'
 [IO.File]::WriteAllText($collisionSource,'source preserved')
 [IO.File]::WriteAllText($collisionTarget,'target preserved')
 Refuses {[WinBridgeTestArchiveV1]::MoveNew($collisionSource,$collisionTarget)}
 if([IO.File]::ReadAllText($collisionSource) -cne 'source preserved' -or [IO.File]::ReadAllText($collisionTarget) -cne 'target preserved'){throw 'Native move overwrote/deleted collision data'}
 $checks.Add('native-move-never-overwrites-collision')
 $occupied=New-ArchiveCase 'occupied'
 $occupiedArchive=Join-Path $occupied.run ('runtime-archive-'+$occupied.reservation.binding.reservationId)
 [IO.Directory]::CreateDirectory($occupiedArchive)|Out-Null
 [IO.File]::WriteAllText((Join-Path $occupiedArchive 'keep.txt'),'existing archive preserved')
 Refuses {Run-Archive $occupied}
 if([IO.File]::ReadAllText((Join-Path $occupiedArchive 'keep.txt')) -cne 'existing archive preserved' -or -not (Test-Path -LiteralPath $occupied.reservation.marker)){throw 'Occupied archive changed'}
 $checks.Add('occupied-archive-and-source-preserved')

 $case=New-ArchiveCase 'successful'
 $config=Join-Path $case.root 'winbridge-worker.local.json'
 Write-NewJson $config @{originalRuntimePath=$case.root;fixture='no secret or production config'}
 $configBytes=[IO.File]::ReadAllBytes($config)
 $state=Join-Path $case.root 'update-state';[IO.Directory]::CreateDirectory($state)|Out-Null
 # Opaque bytes test conservation, not SQLite validity or a migration proof.
 [IO.File]::WriteAllBytes((Join-Path $state 'opaque-state.bin'),[byte[]]@(0,1,2,255,4))
 $source=Join-Path $case.root 'update/поколение/Привет ✓.txt'
 [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($source))|Out-Null
 [IO.File]::WriteAllText($source,'immutable fixture Привет ✓',[Text.UTF8Encoding]::new($false))
 $snapshot=Get-TestArchiveSnapshot (Join-Path $case.root 'update')
 $workerIdentity=$null
 $stream=[IO.File]::OpenRead($case.reservation.runtime.executable)
 try{$workerIdentity=[WinBridgeTestArchiveV1]::Identity($stream.SafeFileHandle)}finally{$stream.Dispose()}
 Refuses {Archive-TestWorkerActivationRuntime $case.reservation $case.proof ('0'*64)}
 $checks.Add('wrong-retirement-hash-refused')
 $locked=[IO.File]::Open($config,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
 Refuses {Run-Archive $case}
 $locked.Dispose();$locked=$null
 if($case.reservation.phase -cne 'image_released'){throw 'Refused inventory consumed the original reservation'}
 $checks.Add('open-data-handle-refused-before-moves')

 $si=[Diagnostics.ProcessStartInfo]::new($case.reservation.runtime.executable)
 $si.UseShellExecute=$false;$si.CreateNoWindow=$true;$si.WorkingDirectory=$case.run;$si.ArgumentList.Add('long')
 $child=[Diagnostics.Process]::Start($si);$case.job.Assign($child.Handle)
 Refuses {Run-Archive $case}
 if([WinBridgeTestArchiveV1]::ActiveProcesses($case.jobName) -eq 0){throw 'Actual fixture Job not occupied'}
 $checks.Add('actual-live-job-overrides-retirement-flag')
 $child.Kill();if(-not $child.WaitForExit(15000)){throw 'Fixture exit unconfirmed'};$child.Dispose();$child=$null
 $until=[DateTime]::UtcNow.AddSeconds(10)
 while([WinBridgeTestArchiveV1]::ActiveProcesses($case.jobName) -ne 0){if([DateTime]::UtcNow -gt $until){throw 'Fixture Job exit unconfirmed'};Start-Sleep -Milliseconds 25}
 Refuses {Run-Archive $case {param($Index) if($Index -eq 0){throw 'Injected lost move result after the actual OS rename'}}}
 if($case.reservation.phase -cne 'archive_failed' -or -not (Test-Path -LiteralPath (Join-Path $case.root 'winbridge-activation-archive.pending.json'))){throw 'Interrupted archive did not preserve the plan/blocker'}
 Refuses {Open-TestWorkerRuntime $case.root $installed $Fixture $sha}
 $checks.Add('lost-result-keeps-plan-and-blocks-new-run')
 $archived=Run-Archive $case
 Assert-TestArchiveSnapshot $snapshot (Join-Path $archived.directory 'update')
 if([Convert]::ToBase64String($configBytes) -cne [Convert]::ToBase64String([IO.File]::ReadAllBytes((Join-Path $archived.directory 'winbridge-worker.local.json')))){throw 'Serialized paths/config bytes changed'}
 $stream=[IO.File]::OpenRead((Join-Path $archived.directory 'winbridge-worker.exe'))
 try{if([WinBridgeTestArchiveV1]::Identity($stream.SafeFileHandle) -cne $workerIdentity){throw 'Archive copied instead of preserving inode'}}finally{$stream.Dispose()}
 if(@(Get-ChildItem -Force -LiteralPath $case.root|Where-Object {$_.Name -cnotin @('winbridge-test-runtime.json','.winbridge-test-runtime.lock')}).Count){throw 'Archive left slot data behind'}
 $checks.Add('all-identities-bytes-and-serialized-paths-preserved')
 Close-TestWorkerActivationRuntime $case.reservation
 Refuses {Run-Archive $case}
 $checks.Add('closed-reservation-cannot-adopt-archive')
 $nextRun=Join-Path (Split-Path $case.run -Parent) 'next-run';[IO.Directory]::CreateDirectory($nextRun)|Out-Null
 $next=Open-TestWorkerActivationRuntime -Directory $case.root -InstalledWorker $installed -Image $Fixture -Sha256 $sha -RunDirectory $nextRun -SourceCommit ('a'*40) -SourceManifestSha256 ('b'*64)
 try{
  if($next.runtime.executable -cne $case.reservation.runtime.executable -or $next.binding.reservationId -ceq $case.reservation.binding.reservationId){throw 'Stable path/new generation scope changed'}
 }finally{Close-TestWorkerActivationRuntime $next}
 $checks.Add('same-executable-path-fresh-reservation-after-archive')
 # GUI state is accepted only with evidence of the exact owned files.
 $guiCase=New-ArchiveCase 'desktop-state-evidence'
 $guiState=Join-Path $guiCase.root 'winbridge-desktop-state.local.json'
 [void][IO.Directory]::CreateDirectory((Join-Path $guiCase.root 'logs'))
 [IO.File]::WriteAllText((Join-Path $guiCase.root 'logs/desktop.jsonl'),'owned GUI diagnostic')
 [IO.File]::WriteAllBytes((Join-Path $guiCase.root 'logs/desktop.lock'),[byte[]]@())
 [void][IO.Directory]::CreateDirectory((Join-Path $guiCase.root 'update-state'))
 $guiLease=Join-Path $guiCase.root 'update-state/desktop-launch.lock'
 [IO.File]::WriteAllText($guiState,'{"scope":"owned archive fixture"}')
 [IO.File]::WriteAllBytes($guiLease,[byte[]]@())
 $guiStateSnapshot=Get-TestArchiveSnapshot $guiState
 $guiLeaseSnapshot=Get-TestArchiveSnapshot $guiLease
 $guiEvidence=[pscustomobject]@{schemaVersion=1;kind='main33_original_desktop_exit';passed=$true;ownedGuiJobEmpty=$true;automaticReopen=$false;runtimeDirectory=$guiCase.root;
  stateFile=@{path=$guiState;fileIdentity=$guiStateSnapshot[0].identity;bytes=$guiStateSnapshot[0].bytes;sha256=$guiStateSnapshot[0].sha256};launchLeaseIdentity=$guiLeaseSnapshot[0].identity}
 if((ConvertTo-TestArchiveEvidenceLocalPath $guiCase.root) -cne $guiCase.root -or
  (ConvertTo-TestArchiveEvidenceLocalPath ('\\?\'+$guiCase.root)) -cne $guiCase.root){throw 'Ordinary/verbatim local evidence paths differ'}
 foreach($badPath in @('\\?\UNC\server\share\state.json',($guiCase.root+'\..\winbridge-desktop-state.local.json'),($guiState+':alternate'),($guiState+'.'))){
  $guiEvidence.stateFile.path=$badPath
  Refuses {Archive-TestWorkerActivationRuntime $guiCase.reservation $guiCase.proof $guiCase.proofSha256 -DesktopEvidence $guiEvidence}
  if($null -ne $guiCase.reservation.archive -or -not [IO.File]::Exists($guiState)){throw 'Rejected GUI path changed original files/plan'}
 }
 $checks.Add('ambiguous-device-traversal-stream-and-trailing-dot-gui-paths-refused')
 $guiEvidence.runtimeDirectory='\\?\'+$guiCase.root
 $guiEvidence.stateFile.path='\\?\'+$guiState
 $checks.Add('ordinary-and-rust-verbatim-gui-evidence-paths-bound-to-same-local-files')
 Refuses {Run-Archive $guiCase}
 $checks.Add('undeclared-gui-data-preserved')
 $guiExpectedHash=$guiEvidence.stateFile.sha256
 $guiEvidence.stateFile.sha256='0'*64
 Refuses {Archive-TestWorkerActivationRuntime $guiCase.reservation $guiCase.proof $guiCase.proofSha256 -DesktopEvidence $guiEvidence}
 if(-not [IO.File]::Exists($guiState) -or -not [IO.File]::Exists($guiLease) -or $null -ne $guiCase.reservation.archive){throw 'Bad GUI evidence changed original runtime/plan'}
 $guiEvidence.stateFile.sha256=$guiExpectedHash
 $checks.Add('wrong-gui-state-hash-refused-before-moves')
 $guiArchive=Archive-TestWorkerActivationRuntime $guiCase.reservation $guiCase.proof $guiCase.proofSha256 -DesktopEvidence $guiEvidence
 Assert-TestArchiveSnapshot $guiStateSnapshot (Join-Path $guiArchive.directory 'winbridge-desktop-state.local.json')
 Assert-TestArchiveSnapshot $guiLeaseSnapshot (Join-Path $guiArchive.directory 'update-state/desktop-launch.lock')
 $checks.Add('exact-gui-file-identities-and-bytes-archived')
 # Closed Desktop state is conserved under distinct headless evidence, with no
 # synthetic GUI Saved/Exited receipt and no required logs directory.
 $headlessCase=New-ArchiveCase 'headless-state-evidence'
 $headlessState=Join-Path $headlessCase.root 'winbridge-desktop-state.local.json'
 [IO.File]::WriteAllText($headlessState,'{"schemaVersion":1,"drafts":[]}')
 [void][IO.Directory]::CreateDirectory((Join-Path $headlessCase.root 'update-state'))
 $headlessLease=Join-Path $headlessCase.root 'update-state/desktop-launch.lock'
 [IO.File]::WriteAllBytes($headlessLease,[byte[]]@())
 $stateSnapshot=Get-TestArchiveSnapshot $headlessState
 $leaseSnapshot=Get-TestArchiveSnapshot $headlessLease
 $ready=[pscustomobject]@{phase='headless';driverActive=$false;exitCustodyHeld=$false;outbox=$null}
 $blocked=@()
 foreach($index in @(1,2)){
  $jobName='WinBridge-desktop-fixture-'+$PID+'-'+[guid]::NewGuid().ToString()
  $job=[WinBridgeTestArchiveV1+FixtureJob]::new($jobName);$roleJobs.Add($job)
  $blocked+=@([pscustomobject]@{exitCode=3;ownedJobEmpty=$true;identity=@{jobName=$jobName}})
 }
 $headlessEvidence=[pscustomobject]@{schemaVersion=1;kind='main33_original_headless_preparation';passed=$true;
  noGuiSaveOrExit=$true;automaticReopen=$false;runtimeDirectory=('\\?\'+$headlessCase.root);prepared=$ready;duplicate=$ready;blockedLaunches=$blocked;
  stateFile=@{path=('\\?\'+$headlessState);fileIdentity=$stateSnapshot[0].identity;bytes=$stateSnapshot[0].bytes;sha256=$stateSnapshot[0].sha256};launchLeaseIdentity=$leaseSnapshot[0].identity}
 Refuses {Run-Archive $headlessCase}
 Refuses {Archive-TestWorkerActivationRuntime $headlessCase.reservation $headlessCase.proof $headlessCase.proofSha256 -DesktopEvidence $guiEvidence -HeadlessEvidence $headlessEvidence}
 $checks.Add('headless-state-requires-one-explicit-disposition')
 $headlessEvidence.stateFile.sha256='0'*64
 Refuses {Archive-TestWorkerActivationRuntime $headlessCase.reservation $headlessCase.proof $headlessCase.proofSha256 -HeadlessEvidence $headlessEvidence}
 if($null -ne $headlessCase.reservation.archive){throw 'Wrong headless state created archive plan'}
 $headlessEvidence.stateFile.sha256=$stateSnapshot[0].sha256
 $checks.Add('wrong-headless-state-refused-before-moves')
 $headlessArchive=Archive-TestWorkerActivationRuntime $headlessCase.reservation $headlessCase.proof $headlessCase.proofSha256 -HeadlessEvidence $headlessEvidence
 Assert-TestArchiveSnapshot $stateSnapshot (Join-Path $headlessArchive.directory 'winbridge-desktop-state.local.json')
 Assert-TestArchiveSnapshot $leaseSnapshot (Join-Path $headlessArchive.directory 'update-state/desktop-launch.lock')
 if(Test-Path -LiteralPath (Join-Path $headlessArchive.directory 'logs')){throw 'Headless archive manufactured GUI logs'}
 $checks.Add('headless-state-and-lease-conserved-without-GUI-receipts-or-logs')
 Write-Output ('ACTIVATION_ARCHIVE_POLICY '+(@{schemaVersion=1;passed=$true;checks=@($checks.ToArray());checksPassed=$checks.Count;archiveDirectory=$archived.directory;planSha256=$archived.planSha256;actualNamedJob=$true;processStopped=$true;oldPathsNotRewritten=$true;installedRuntimeApplied=$false;windowsOpened=$false;fullMain25=$false}|ConvertTo-Json -Compress -Depth 8))
}finally{
 if($null -ne $directoryPin){$directoryPin.Dispose()}
 if($null -ne $directoryChain){foreach($pin in $directoryChain.pins){$pin.Dispose()}}
 if($null -ne $locked){$locked.Dispose()}
 if($null -ne $child){if(-not $child.HasExited){$child.Kill()};[void]$child.WaitForExit(15000);$child.Dispose()}
 foreach($scope in $scopes){$scope.job.Dispose();Close-TestWorkerActivationRuntime $scope.reservation}
 foreach($job in $roleJobs){$job.Dispose()}
 $env:TEMP=$oldTemp;$env:TMP=$oldTmp
}
