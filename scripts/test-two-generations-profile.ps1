param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
. (Join-Path $PSScriptRoot 'lib/test-two-generations-profile.ps1')
Assert-SessionDirectory $WorkDirectory
if(Test-Path -LiteralPath $WorkDirectory){throw 'Fresh Main33 metadata test directory required'}
if([IO.DriveInfo]::new([IO.Path]::GetPathRoot($WorkDirectory)).AvailableFreeSpace -lt 6GB){throw 'Less than 6 GiB; metadata fixture not started'}
[IO.Directory]::CreateDirectory($WorkDirectory)|Out-Null
$checks=[Collections.Generic.List[string]]::new()
function Refuses([string]$Name,[scriptblock]$Action){
  $rejected=$false;try{& $Action|Out-Null}catch{$rejected=$true}
  if(-not $rejected){throw "Main33 metadata policy accepted: $Name"}
  $checks.Add($Name)
}
foreach($name in @('test-update-health-actor.ps1','test-two-generations-profile.ps1','lib/test-two-generations-profile.ps1')){
  $tokens=$null;$parseErrors=$null
  [void][Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot $name),[ref]$tokens,[ref]$parseErrors)
  if($parseErrors.Count){throw ($name+': '+(($parseErrors|ForEach-Object {$_.Message}) -join '; '))}
}
$checks.Add('all-three-PowerShell-files-parse')
function New-SyntheticZip([string]$Name,$Manifest,[int]$Worker=19,[int]$Updater=25,[bool]$Bom=$false){
  $path=Join-Path $WorkDirectory $Name
  $raw=[Text.UTF8Encoding]::new($false).GetBytes(($Manifest|ConvertTo-Json -Depth 10))
  if($Bom){$raw=[byte[]](@(239,187,191)+@($raw))}
  $file=[IO.File]::Open($path,[IO.FileMode]::CreateNew)
  $archive=[IO.Compression.ZipArchive]::new($file,[IO.Compression.ZipArchiveMode]::Create)
  try{
    foreach($item in @(@{name='winbridge/winbridge-source-manifest.json';bytes=$raw},
      @{name='winbridge/apps/worker/src/store.rs';bytes=[Text.Encoding]::UTF8.GetBytes("pub const JOURNAL_SCHEMA_VERSION: u32 = $Worker;`n")},
      @{name='winbridge/apps/update/src/journal.rs';bytes=[Text.Encoding]::UTF8.GetBytes("pub const UPDATE_SCHEMA_VERSION: u32 = $Updater;`n")})){
      $entry=$archive.CreateEntry($item.name);$stream=$entry.Open()
      try{$stream.Write($item.bytes,0,$item.bytes.Length)}finally{$stream.Dispose()}
    }
  }finally{$archive.Dispose();$file.Dispose()}
  return @{path=$path;sha=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant();manifestSha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($raw)).ToLowerInvariant()}
}
$baseline=@{sourceCommit=('b'*40);manifestSha256=('b'*64);archiveName='winbridge-baseline.zip'}
$manifest=@{sourceCommit=('c'*40);dirty=$false;includesBuiltUi=$true;files=@()}
$good=New-SyntheticZip 'winbridge-good.zip' $manifest
$pin=Get-Main33SecondSourcePin $good.path $good.sha ('a'*40) $baseline
if($pin.manifestSha256 -cne $good.manifestSha -or $pin.sourceCommit -cne $manifest.sourceCommit){throw 'Positive third pin differs'}
$checks.Add('valid-third-pin')
$bom=New-SyntheticZip 'winbridge-bom.zip' $manifest 19 25 $true
$pin=Get-Main33SecondSourcePin $bom.path $bom.sha ('a'*40) $baseline
if($pin.manifestSha256 -cne $bom.manifestSha){throw 'Raw BOM manifest SHA was normalized'}
$checks.Add('raw-BOM-manifest-SHA-preserved')
Refuses 'changed-archive-sha' {Get-Main33SecondSourcePin $good.path ('0'*64) ('a'*40) $baseline}
Refuses 'producer-reused' {Get-Main33SecondSourcePin $good.path $good.sha ('c'*40) $baseline}
Refuses 'baseline-reused' {Get-Main33SecondSourcePin $good.path $good.sha ('a'*40) @{sourceCommit=('c'*40);manifestSha256=('b'*64);archiveName='winbridge-baseline.zip'}}
Refuses 'archive-name-reused' {Get-Main33SecondSourcePin $good.path $good.sha ('a'*40) @{sourceCommit=('b'*40);manifestSha256=('b'*64);archiveName='winbridge-good.zip'}}
foreach($fault in @('worker18','updater24','dirty','dirty-string','without-ui','short-commit')){
  $value=$manifest.Clone();$worker=19;$updater=25
  switch($fault){'worker18'{$worker=18};'updater24'{$updater=24};'dirty'{$value.dirty=$true};'dirty-string'{$value.dirty='false'};'without-ui'{$value.includesBuiltUi=$false};'short-commit'{$value.sourceCommit='c'}}
  $zip=New-SyntheticZip ('winbridge-'+$fault+'.zip') $value $worker $updater
  Refuses $fault {Get-Main33SecondSourcePin $zip.path $zip.sha ('a'*40) $baseline}
}
$plain=New-SyntheticZip 'other.zip' $manifest
Refuses 'unsafe-archive-name' {Get-Main33SecondSourcePin $plain.path $plain.sha ('a'*40) $baseline}
function New-EvidenceMapping([string]$Name,[bool]$IncludeBuild){
  $root=Join-Path $WorkDirectory $Name;$case=Join-Path $root 'None';$runtime=Join-Path $root 'archive';$report=Join-Path $root 'report'
  foreach($dir in @($case,$runtime,$report)){[IO.Directory]::CreateDirectory($dir)|Out-Null}
  foreach($epoch in @(2,5)){
    $prefix=Join-Path $case ('parent-prefix-'+[guid]::NewGuid().ToString('D'))
    [IO.Directory]::CreateDirectory($prefix)|Out-Null
    foreach($name in @('snapshot.json','updates.sqlite')){Write-NewJson (Join-Path $prefix $name) @{synthetic=$true;ownerEpoch=$epoch}}
  }
  $id=[guid]::NewGuid().ToString('D');$attempt=[guid]::NewGuid().ToString('D');$gen=Join-Path $case ('generation-'+$id)
  [IO.Directory]::CreateDirectory($gen)|Out-Null
  Write-NewJson (Join-Path $case 'bootstrap-observed.json') @{supervisor=@{spec=@{updateId=$id}}}
  foreach($stage in @('01-baseline','02-preimages','03-source','04-build','05-artifacts','06-health','07-support','08-drain','09-shutdown')){
    foreach($suffix in @('.json','-intent.json','-sent.json')){
      if($stage -ceq '04-build' -and $suffix -ceq '.json'){
        if($IncludeBuild){Write-NewJson (Join-Path $gen ($stage+$suffix)) @{build=@{spec=@{attemptId=$attempt}}}}
      }else{Write-NewJson (Join-Path $gen ($stage+$suffix)) @{synthetic=$true}}
    }
  }
  foreach($name in @('sentinel-before-resume.json','sentinel-before-second-workflow.json','sentinel-after-previous-keeper-exit.json','sentinel-after-second-keeper.json','sentinel-after-main-guardian-cleanup.json','sentinel-retired.json','sentinel-stdout.log','sentinel-stderr.log')){Write-NewJson (Join-Path $case $name) @{synthetic=$true}}
  foreach($name in @('helper-preparation.json','helper-preparation-started.json','helper-preparation-spawned.json','helper-preparation-exited.json','helper-build-stdout.bin','helper-build-stderr.bin')){Write-NewJson (Join-Path $case $name) @{synthetic=$true}}
  foreach($name in @('bootstrap-fixture/runs.log','sentinel-fixture/runs.log')){Write-NewJson (Join-Path $case $name) @{synthetic=$true}}
  foreach($name in @('previous-retirement.json','queue-output-before-shutdown.json')){Write-NewJson (Join-Path $gen $name) @{synthetic=$true}}
  foreach($name in @('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json',('compiler/'+$attempt+'/stdout.bin'),('compiler/'+$attempt+'/stderr.bin'))){Write-NewJson (Join-Path $runtime ('update/'+$id+'/'+$name)) @{synthetic=$true}}
  foreach($name in @('plan.json','complete.json')){Write-NewJson (Join-Path $runtime $name) @{synthetic=$true}}
  Write-NewJson (Join-Path $root 'runtime-retirement.json') @{synthetic=$true}
  return @{root=$root;case=$case;runtime=$runtime;report=$report}
}
$mapping=New-EvidenceMapping 'export-complete' $true
Export-Main33PublicEvidence $mapping.case $mapping.runtime $mapping.report
if(@(Get-ChildItem -LiteralPath $mapping.report -File).Count -ne 57){throw 'Main33 export mapping missed evidence'}
$checks.Add('all-57-export-mappings')
$prefixMissing=New-EvidenceMapping 'export-prefix-incomplete' $true
$prefixFile=Get-ChildItem -LiteralPath $prefixMissing.case -Directory -Filter 'parent-prefix-*'|Select-Object -First 1
# Test-owned synthetic fixture only; no real Windows validation data.
Remove-Item -LiteralPath (Join-Path $prefixFile.FullName 'updates.sqlite')
Refuses 'missing-required-parent-snapshot' {Export-Main33PublicEvidence $prefixMissing.case $prefixMissing.runtime $prefixMissing.report}
$extraPrefix=New-EvidenceMapping 'export-prefix-extra' $true
[IO.Directory]::CreateDirectory((Join-Path $extraPrefix.case ('parent-prefix-'+[guid]::NewGuid().ToString('D'))))|Out-Null
Refuses 'extra-parent-prefix-directory' {Export-Main33PublicEvidence $extraPrefix.case $extraPrefix.runtime $extraPrefix.report}
$missing=New-EvidenceMapping 'export-incomplete' $false
Refuses 'missing-required-build-trace' {Export-Main33PublicEvidence $missing.case $missing.runtime $missing.report}
Refuses 'export-never-overwrites' {Copy-Main33PublicEvidence (Join-Path $mapping.root 'runtime-retirement.json') $mapping.report 'main33-runtime-retirement.json'}
Refuses 'export-never-traverses' {Copy-Main33PublicEvidence (Join-Path $mapping.root 'runtime-retirement.json') $mapping.report '../foreign.json'}
Refuses 'export-size-limit' {Copy-Main33PublicEvidence (Join-Path $mapping.root 'runtime-retirement.json') $mapping.report 'oversized.json' 1}
# Failed-run export is explicitly diagnostic-only; default success stays strict.
$diagnostic=Join-Path $prefixMissing.root 'diagnostic-report';[IO.Directory]::CreateDirectory($diagnostic)|Out-Null
Export-Main33PublicEvidence $prefixMissing.case $prefixMissing.runtime $diagnostic -AllowIncomplete
$status=Get-Content -Raw -LiteralPath (Join-Path $diagnostic 'main33-public-export-status.json')|ConvertFrom-Json
if(-not $status.diagnosticOnly -or $status.complete -or $status.nativeWorkflowPassed -or
   $status.runtimeApplied -or -not $status.errors.Count -or -not (Test-Path -LiteralPath (Join-Path $diagnostic 'None-helper-preparation.json'))){throw 'Failed diagnostic export hid missing files or lost available evidence'}
$checks.Add('partial-export-preserves-evidence-without-success')
$early=New-EvidenceMapping 'early-failure' $true
$earlyPrefixes=@(Get-ChildItem -LiteralPath $early.case -Directory -Filter 'parent-prefix-*')
# Remove only this newly created synthetic fixture, never real validation data.
Remove-Item -LiteralPath $earlyPrefixes[1].FullName -Recurse
Refuses 'early-failure-still-rejected-by-default' {Export-Main33PublicEvidence $early.case $early.runtime $early.report}
Export-Main33PublicEvidence $early.case $early.runtime $early.report -AllowIncomplete
$status=Get-Content -Raw -LiteralPath (Join-Path $early.report 'main33-public-export-status.json')|ConvertFrom-Json
if($status.prefixesFound -ne 1 -or $status.complete -or -not $status.diagnosticOnly -or
   @(Get-ChildItem -LiteralPath $early.report -Filter 'main33-parent-prefix-*').Count -ne 2){throw 'Incomplete prefix was invented or discarded'}
$checks.Add('one-actual-prefix-remains-explicitly-incomplete')
Refuses 'extra-prefix-refused-even-for-diagnostics' {Export-Main33PublicEvidence $extraPrefix.case $extraPrefix.runtime $extraPrefix.report -AllowIncomplete}
$report=@{schemaVersion=1;kind='main33_metadata_profile_test';passed=$true;checks=@($checks);sourcePinSynthetic=$true;applicationProcessesLaunched=$false;runtimeApplied=$false;installedRuntimeApplied=$false}
Write-NewJson (Join-Path $WorkDirectory 'proof.json') $report
$report|ConvertTo-Json -Depth 10
