# Main33 only: pinned third source and bounded public evidence export.
# Dot-source after session-runtime.ps1. No process control or runtime grants.
function Read-Main33ArchiveText {
  param($Archive,[string]$EntryName,[int]$Limit=8388608)
  $entry=$Archive.GetEntry($EntryName)
  if(-not $entry -or $entry.Length -gt $Limit){throw "Missing/bounded Main33 entry: $EntryName"}
  $reader=[IO.StreamReader]::new($entry.Open())
  try {
    $builder=[Text.StringBuilder]::new();$buffer=[char[]]::new(4096)
    while(($count=$reader.Read($buffer,0,$buffer.Length)) -gt 0){
      if($builder.Length+$count -gt $Limit){throw "Oversized Main33 entry: $EntryName"}
      [void]$builder.Append($buffer,0,$count)
    }
    return $builder.ToString()
  }finally{$reader.Dispose()}
}

function Get-Main33SecondSourcePin {
  param([string]$ArchivePath,[string]$ArchiveSha256,[string]$ProducerCommit,$BaselinePin)
  Assert-SessionDirectory (Split-Path $ArchivePath -Parent)
  Assert-SessionFile $ArchivePath
  if($ArchiveSha256 -cnotmatch '^[0-9a-f]{64}$' -or (Get-Item -LiteralPath $ArchivePath).Length -gt 512MB -or
    (Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ArchiveSha256){throw 'Main33 third ZIP SHA/size mismatch'}
  $name=[IO.Path]::GetFileName($ArchivePath)
  if($name -cnotmatch '^winbridge-[A-Za-z0-9._-]+\.zip$' -or $name -ceq $BaselinePin.archiveName){throw 'Distinct safe Main33 third archive name required'}
  $zip=[IO.Compression.ZipFile]::OpenRead($ArchivePath)
  try {
    $raw=Read-Main33ArchiveText $zip 'winbridge/winbridge-source-manifest.json' 4194304
    $manifest=$raw|ConvertFrom-Json
    if($manifest.dirty -isnot [bool] -or $manifest.dirty -or $manifest.includesBuiltUi -isnot [bool] -or -not $manifest.includesBuiltUi -or
       $manifest.sourceCommit -cnotmatch '^[0-9a-f]{40}$' -or $manifest.sourceCommit -ceq $ProducerCommit -or $manifest.sourceCommit -ceq $BaselinePin.sourceCommit){throw 'Distinct clean Main33 third source with built UI required'}
    foreach($check in @(@{path='apps/worker/src/store.rs';name='JOURNAL_SCHEMA_VERSION';version=19},@{path='apps/update/src/journal.rs';name='UPDATE_SCHEMA_VERSION';version=25})){
      $text=Read-Main33ArchiveText $zip ('winbridge/'+$check.path)
      $sdkMatches=[regex]::Matches($text,('(?m)^pub const '+$check.name+': u32 = ([0-9]+);\r?$'))
      if($sdkMatches.Count -ne 1 -or [int]$sdkMatches[0].Groups[1].Value -ne $check.version){throw 'Main33 third ZIP must use exact worker19/updater25 before build'}
    }
  }finally{$zip.Dispose()}
  # Hash the original UTF-8 manifest bytes, including a possible BOM. Text
  # decoding/re-encoding would silently change the pin accepted by Rust.
  $zip=[IO.Compression.ZipFile]::OpenRead($ArchivePath)
  try {
    $entry=$zip.GetEntry('winbridge/winbridge-source-manifest.json')
    if(-not $entry -or $entry.Length -gt 4MB){throw 'Main33 bounded manifest changed'}
    $stream=$entry.Open();$memory=[IO.MemoryStream]::new()
    try{$stream.CopyTo($memory);$manifestBytes=$memory.ToArray()}finally{$stream.Dispose();$memory.Dispose()}
  }finally{$zip.Dispose()}
  if((Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant() -cne $ArchiveSha256){throw 'Main33 third ZIP changed during inspection'}
  $manifestSha=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($manifestBytes)).ToLowerInvariant()
  if($manifestSha -ceq $BaselinePin.manifestSha256){throw 'Main33 B/C manifest pins must differ'}
  return @{archiveName=$name;archiveSha256=$ArchiveSha256;manifestSha256=$manifestSha;sourceCommit=$manifest.sourceCommit}
}

function Copy-Main33PublicEvidence {
  param([string]$Path,[string]$ReportDirectory,[string]$Name,[long]$Limit=8388608)
  if($Name -cnotmatch '^[A-Za-z0-9][A-Za-z0-9._-]*$'){throw 'Invalid Main33 export filename'}
  Assert-SessionFile $Path
  Assert-SessionDirectory (Split-Path $Path -Parent)
  Assert-SessionDirectory $ReportDirectory
  $item=Get-Item -LiteralPath $Path -ErrorAction Stop
  if($item.PSIsContainer -or $item.Length -gt $Limit){throw "Oversized/non-file Main33 evidence: $Name"}
  [IO.File]::Copy($item.FullName,(Join-Path $ReportDirectory $Name),$false)
}

function Export-Main33PublicEvidence {
  param([string]$CaseDirectory,[string]$DiagnosticRuntime,[string]$ReportDirectory,[switch]$AllowIncomplete)
  Assert-SessionDirectory $CaseDirectory
  Assert-SessionDirectory $DiagnosticRuntime
  Assert-SessionDirectory $ReportDirectory
  $errors=[Collections.Generic.List[string]]::new()
  $items=[Collections.Generic.List[object]]::new()
  # New genuine25 producer: preserve complete prefixes BEFORE owner2/5 is
  # advanced by the existing diagnostic claim. Inputs stay inside this case.
  $prefixes=@(Get-ChildItem -LiteralPath $CaseDirectory -Directory -Filter 'parent-prefix-*')
  if($prefixes.Count -gt 2 -or (-not $AllowIncomplete -and $prefixes.Count -ne 2)){throw 'Main33 requires both complete pre-claim SDK25 snapshots'}
  if($prefixes.Count -ne 2){$errors.Add('Only '+$prefixes.Count+' of 2 pre-claim SDK25 snapshots exist; failed-run diagnostics only')}
  foreach($prefix in $prefixes){
    Assert-SessionDirectory $prefix.FullName
    $launch=$prefix.Name.Substring('parent-prefix-'.Length)
    if($launch -cnotmatch '^[0-9a-f-]{36}$' -or [guid]::Parse($launch).ToString() -cne $launch){throw 'Invalid parent-prefix launch identity'}
    foreach($entry in @(@{file='snapshot.json';suffix='.json';limit=8MB},@{file='updates.sqlite';suffix='.sqlite';limit=64MB})){
      $items.Add(@{path=(Join-Path $prefix.FullName $entry.file);name=('main33-parent-prefix-'+$launch+$entry.suffix);limit=$entry.limit})
    }
  }
  foreach($name in @('helper-preparation.json','helper-preparation-started.json','helper-preparation-spawned.json','helper-preparation-exited.json','helper-build-stdout.bin','helper-build-stderr.bin')){
    $items.Add(@{path=(Join-Path $CaseDirectory $name);name=('None-'+$name);limit=8MB})
  }
  foreach($name in @('sentinel-before-resume.json','sentinel-before-second-workflow.json','sentinel-after-previous-keeper-exit.json','sentinel-after-second-keeper.json','sentinel-after-main-guardian-cleanup.json','sentinel-retired.json','sentinel-stdout.log','sentinel-stderr.log')){
    $items.Add(@{path=(Join-Path $CaseDirectory $name);name=('None-'+$name);limit=8MB})
  }
  $items.Add(@{path=(Join-Path $CaseDirectory 'bootstrap-fixture/runs.log');name='None-main33-queue-runs.log';limit=8MB})
  $items.Add(@{path=(Join-Path $CaseDirectory 'sentinel-fixture/runs.log');name='None-main33-sentinel-runs.log';limit=8MB})
  $items.Add(@{path=(Join-Path (Split-Path $CaseDirectory -Parent) 'runtime-retirement.json');name='main33-runtime-retirement.json';limit=8MB})
  foreach($name in @('plan.json','complete.json')){
    $items.Add(@{path=(Join-Path $DiagnosticRuntime $name);name=('main33-runtime-archive-'+$name);limit=8MB})
  }
  try {
    $boot=Get-Content -LiteralPath (Join-Path $CaseDirectory 'bootstrap-observed.json') -Raw|ConvertFrom-Json
    $id=$boot.supervisor.spec.updateId
    if($id -cnotmatch '^[0-9a-f-]{36}$' -or [guid]::Parse($id).ToString() -cne $id){throw 'Canonical second update ID required for Main33 exports'}
    $prefix='None-generation-'+$id+'-';$generation=Join-Path $CaseDirectory ('generation-'+$id)
    foreach($stage in @('01-baseline','02-preimages','03-source','04-build','05-artifacts','06-health','07-support','08-drain','09-shutdown')){
      foreach($suffix in @('.json','-intent.json','-sent.json')){
        $items.Add(@{path=(Join-Path $generation ($stage+$suffix));name=($prefix+$stage+$suffix);limit=8MB})
      }
    }
    $items.Add(@{path=(Join-Path $generation 'previous-retirement.json');name=($prefix+'previous-retirement.json');limit=8MB})
    $items.Add(@{path=(Join-Path $generation 'queue-output-before-shutdown.json');name=($prefix+'queue-output-before-shutdown.json');limit=8MB})
    foreach($name in @('activation-state-before_release.json','activation-state-after_release.json','activation-writer-before-send.json')){
      $items.Add(@{path=(Join-Path $DiagnosticRuntime ('update/'+$id+'/'+$name));name=($prefix+$name);limit=8MB})
    }
    $build=Get-Content -LiteralPath (Join-Path $generation '04-build.json') -Raw|ConvertFrom-Json
    $attempt=$build.build.spec.attemptId
    if($attempt -cnotmatch '^[0-9a-f-]{36}$' -or [guid]::Parse($attempt).ToString() -cne $attempt){throw 'Canonical second compiler attempt required for export'}
    foreach($stream in @('stdout','stderr')){
      $items.Add(@{path=(Join-Path $DiagnosticRuntime ('update/'+$id+'/compiler/'+$attempt+'/'+$stream+'.bin'));name=('None-main33-build-'+$stream+'.bin');limit=16MB})
    }
  }catch{$errors.Add($_.Exception.Message)}
  foreach($item in $items){
    try{Copy-Main33PublicEvidence -Path $item.path -ReportDirectory $ReportDirectory -Name $item.name -Limit $item.limit}
    catch{$errors.Add($_.Exception.Message)}
  }
  if($AllowIncomplete){
    # Only failed-run diagnostics: missing later stages do not prevent earlier
    # evidence from being conserved. This marker cannot claim native success.
    Write-NewJson (Join-Path $ReportDirectory 'main33-public-export-status.json') @{
      schemaVersion=1;kind='main33_failed_run_diagnostics';diagnosticOnly=$true
      complete=($errors.Count -eq 0);prefixesFound=$prefixes.Count;prefixesRequiredForSuccess=2
      errors=@($errors);nativeWorkflowPassed=$false;runtimeApplied=$false
    }
  }elseif($errors.Count){throw ('Required Main33 exports incomplete: '+($errors -join '; '))}
}
