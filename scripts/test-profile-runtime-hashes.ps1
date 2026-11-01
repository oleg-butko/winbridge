<# Frozen local A/B binaries; readonly archive hashing, no Cargo/network/UI. #>
param(
  [Parameter(Mandatory)][string]$PilotDirectory,
  [Parameter(Mandatory)][string]$PilotReportSha256,
  [Parameter(Mandatory)][string]$SessionHelper,
  [Parameter(Mandatory)][string]$SessionHelperSha256,
  [Parameter(Mandatory)][string]$ReferenceFile,
  [Parameter(Mandatory)][string]$ReferenceSha256,
  [Parameter(Mandatory)][string]$WorkDirectory,
  [Parameter(Mandatory)][string]$ReportDirectory
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
foreach($sha in @($PilotReportSha256,$SessionHelperSha256,$ReferenceSha256)){if($sha -cnotmatch '^[0-9a-f]{64}$'){throw 'Exact input SHA required'}}
if($SessionHelper -notmatch '^[A-Za-z]:[\\/]' -or $SessionHelper -match '(^|[\\/])\.\.([\\/]|$)'){throw 'Absolute local helper without traversal required'}
$helperPin=[IO.File]::Open($SessionHelper,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try{
  if((Get-FileHash -LiteralPath $SessionHelper -Algorithm SHA256).Hash.ToLowerInvariant() -cne $SessionHelperSha256){throw 'Session helper changed'}
  . $SessionHelper
  foreach($path in @($PilotDirectory,$WorkDirectory,$ReportDirectory)){Assert-SessionDirectory $path}
  $pilot=[IO.Path]::GetFullPath($PilotDirectory);$work=[IO.Path]::GetFullPath($WorkDirectory);$output=[IO.Path]::GetFullPath($ReportDirectory)
  if((Split-Path $pilot -Leaf) -cnotmatch '^profile-v1-\d{8}-\d{6}-[0-9a-f]{8}$' -or (Split-Path $work -Leaf) -cnotmatch '^\d{8}-\d{6}-[0-9a-f]{8}$' -or (Split-Path $work -Parent) -ine (Split-Path (Split-Path $pilot -Parent) -Parent) -or $output -notmatch '^K:\\VMs\\shared\\WinBridge\\run-speed\\\d{8}-\d{6}-[0-9a-f]{8}$'){throw 'New owned local work and shared report required'}
  if((Test-Path -LiteralPath $work) -or (Test-Path -LiteralPath $output)){throw 'Existing comparison preserved'}
  if($env:OS -cne 'Windows_NT' -or [IO.DriveInfo]::new('K:\').AvailableFreeSpace -lt 6GB){throw 'Windows and 6 GiB free required'}
  if(@(Get-Process cargo -ErrorAction SilentlyContinue).Count){throw 'Cargo active; no competing measurement'}
  $pilotPath=Join-Path $pilot 'report.json';Assert-SessionFile $pilotPath
  if((Get-FileHash -LiteralPath $pilotPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PilotReportSha256){throw 'Pilot report changed'}
  $previous=Get-Content -LiteralPath $pilotPath -Raw|ConvertFrom-Json
  if($previous.kind -cne 'update_profile_pilot' -or -not $previous.passed -or $previous.installedRuntimeChanged -or $previous.binaries.Count -ne 2){throw 'Passed frozen pilot required'}
  Assert-SessionFile $ReferenceFile
  if((Get-FileHash -LiteralPath $ReferenceFile -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ReferenceSha256){throw 'Reference changed'}
  $reference=Get-Content -LiteralPath $ReferenceFile -Raw|ConvertFrom-Json
  Assert-SessionDirectory $reference.archiveDirectory
  New-Item -ItemType Directory -Path $work|Out-Null
  New-Item -ItemType Directory -Path $output|Out-Null
  $report=[ordered]@{schemaVersion=1;kind='update_profile_runtime_hashes';platform='windows';passed=$false;error=$null;sourceCommit=$previous.sourceCommit;sourceManifestSha256=$previous.sourceManifestSha256;pilotReportSha256=$PilotReportSha256;referenceSha256=$ReferenceSha256;runtimeApplied=$false;installedRuntimeApplied=$false;windowsOpened=$false;networkStarted=$false;binaryPins=@();commands=@();storageBefore=[IO.DriveInfo]::new('K:\').AvailableFreeSpace}
  $pins=@();$location=Get-Location;$oldTemp=$env:TEMP;$oldTmp=$env:TMP;$oldInput=$env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT
  $oldEncoding=[Console]::OutputEncoding;$oldPipelineEncoding=$OutputEncoding
  try{
    [IO.File]::Copy($pilotPath,(Join-Path $output 'pilot-report.json'),$false)
    [IO.File]::Copy($ReferenceFile,(Join-Path $output 'reference.json'),$false)
    foreach($entry in @(@{file='plan.json';copy='archive-plan.json';sha=$reference.archivePlanSha256},@{file='winbridge-installed-set.json';copy='runtime-manifest.json';sha=$reference.manifestSha256})){
      $path=Join-Path $reference.archiveDirectory $entry.file;Assert-SessionFile $path
      [IO.File]::Copy($path,(Join-Path $output $entry.copy),$false)
      if((Get-FileHash -LiteralPath (Join-Path $output $entry.copy) -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha){throw 'Archive metadata changed'}
    }
    foreach($variant in @('A','B')){
      $binary=@($previous.binaries|Where-Object {$_.variant -ceq $variant})
      if($binary.Count -ne 1 -or $binary[0].file -cne ('tests-'+$variant+'.exe')){throw 'Missing or foreign frozen binary'}
      $binary=$binary[0];$path=Join-Path $pilot $binary.file;Assert-SessionFile $path
      $pins+=[IO.File]::Open($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
      $hash=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
      if($hash -cne $binary.sha256 -or (Get-Item -LiteralPath $path).Length -ne $binary.bytes){throw 'Frozen binary changed'}
      $report.binaryPins+=@{variant=$variant;path=$path;bytes=$binary.bytes;beforeSha256=$hash;afterSha256=$null}
    }
    $env:TEMP=Join-Path $work 'test-temp';$env:TMP=$env:TEMP;New-Item -ItemType Directory -Path $env:TEMP|Out-Null
    [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);$OutputEncoding=[Text.UTF8Encoding]::new($false)
    $source=Join-Path (Split-Path $pilot -Parent) 'winbridge/apps/update';Assert-SessionDirectory $source;Set-Location -LiteralPath $source
    foreach($stage in @('warmup','sample')){
      $order=if($stage -ceq 'warmup'){@('A','B')}else{@('A','B','B','A','B','A','A','B')}
      for($index=0;$index -lt $order.Count;$index++){
        $variant=$order[$index];$name=$stage+'-'+$index+'-'+$variant;$binary=Join-Path $pilot ('tests-'+$variant+'.exe')
        $proof=Join-Path $output ($name+'.json');$inputFile=Join-Path $work ($name+'-input.json')
        Write-NewJson $inputFile @{schemaVersion=1;reference=$reference;proof=$proof};$env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT=$inputFile
        $arguments=@('installed_set::native_revalidation::archived_runtime_serial_and_parallel_keep_identical_full_content_checks','--exact','--ignored','--test-threads=1','--nocapture','--color=never')
        Write-Output ('WinBridge profile full-hash comparison: '+$name)
        $watch=[Diagnostics.Stopwatch]::StartNew()
        & $binary @arguments 2>&1|Tee-Object -FilePath (Join-Path $output ($name+'.log'))|Out-Host
        $code=$LASTEXITCODE;$watch.Stop()
        $report.commands+=@{name=$name;variant=$variant;executable=$binary;arguments=$arguments;exitCode=$code;elapsedMs=$watch.ElapsedMilliseconds;log=$name+'.log';proof=$name+'.json'}
        $log=Get-Content -LiteralPath (Join-Path $output ($name+'.log')) -Raw
        if($code -ne 0 -or $log -notmatch 'test result: ok\. 1 passed; 0 failed; 0 ignored;'){throw 'Frozen exact test failed or skipped'}
        Assert-SessionFile $proof
      }
    }
    foreach($pin in $report.binaryPins){$pin.afterSha256=(Get-FileHash -LiteralPath $pin.path -Algorithm SHA256).Hash.ToLowerInvariant();if($pin.afterSha256 -cne $pin.beforeSha256){throw 'Frozen executable changed during comparison'}}
    if((Get-FileHash -LiteralPath $pilotPath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PilotReportSha256 -or (Get-FileHash -LiteralPath (Join-Path $output 'pilot-report.json') -Algorithm SHA256).Hash.ToLowerInvariant() -cne $PilotReportSha256 -or (Get-FileHash -LiteralPath (Join-Path $output 'reference.json') -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ReferenceSha256){throw 'Pilot/reference changed during comparison'}
    $report.passed=$true
  }catch{$report.error=$_.Exception.Message;throw}
  finally{
    Set-Location -LiteralPath $location;$env:TEMP=$oldTemp;$env:TMP=$oldTmp;$env:WINBRIDGE_RUNTIME_REVALIDATION_INPUT=$oldInput
    [Console]::OutputEncoding=$oldEncoding;$OutputEncoding=$oldPipelineEncoding
    foreach($pin in $pins){$pin.Dispose()}
    $report.storageAfter=[IO.DriveInfo]::new('K:\').AvailableFreeSpace
    Write-NewJson (Join-Path $output 'report.json') $report
    $files=@(Get-ChildItem -LiteralPath $output -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    Write-NewJson (Join-Path $output 'report.ready.json') @{schemaVersion=1;files=$files}
  }
}finally{$helperPin.Dispose()}
