$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
. 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge/scripts/session-runtime.ps1'
$root='K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-chain-results-204-20261126'
$dest='K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/gui17-completed'
$image='K:/_proj-26/winbridge/.winbridge/updater/test-launcher-204-service-main15/winbridge-test-launcher.exe'
$raw=& $image --slot 204 package-status 19772 35bed536-4fb7-4e1c-81b7-649cd6566807;if($LASTEXITCODE -ne 0){throw 'Package status unavailable'};$receipt=($raw -join "`n")|ConvertFrom-Json
$chain=Get-Content -LiteralPath (Join-Path $root 'chain-result.json') -Raw|ConvertFrom-Json
if($receipt.operation.phase -cne 'exited' -or $receipt.operation.exitCode -ne 0 -or $receipt.run.id -ne 17 -or $receipt.run.phase -cne 'stopped' -or @($receipt.trackedUpdates).Count -or -not $chain.passed -or $chain.cycles.Count -ne 2 -or $chain.phase -cne 'stopped'){throw 'Original chain/owned stop incomplete; preserve same attempt'}
if(Test-Path -LiteralPath $dest){throw 'Evidence export exists; inspect it'}
[void][IO.Directory]::CreateDirectory($dest)
Write-NewJson (Join-Path $dest 'package-receipt.json') $receipt
foreach($name in @('chain-result.json','targets.json')){[IO.File]::Copy((Join-Path $root $name),(Join-Path $dest $name),$false)}
for($i=0;$i -lt 2;$i++){$n='cycle-{0:D2}' -f ($i+1);$dir=Join-Path $root $n
 foreach($item in @(@{from='cycle-result.json';name='result.json'},@{from='installed-forms.json';name='forms-before.json'},@{from='installed-forms-restored.json';name='forms-after.json'},@{from='ordinary-update/result.json';name='ordinary-result.json'})){[IO.File]::Copy((Join-Path $dir $item.from),(Join-Path $dest ($n+'-'+$item.name)),$false)}
 $id=$chain.cycles[$i].updateId;$log='K:/_proj-26/winbridge/runtime-test-204/update/'+$id+'/supervisor/stderr.log'
 $f=[IO.File]::Open($log,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete));try{$r=[IO.StreamReader]::new($f);$text=$r.ReadToEnd()}finally{$r.Dispose();$f.Dispose()}
 $safe=@($text -split "`n"|Where-Object {$_ -match '^WinBridge (activation timing|updater coordinator|supervisor startup|keeper|Desktop save preparation|Desktop dispatch|desktop Save|desktop Exit) '})
 [IO.File]::WriteAllLines((Join-Path $dest ($n+'-timing.jsonl')),$safe,[Text.UTF8Encoding]::new($false))
}
$prefix=[IO.Path]::GetFullPath('K:/_proj-26/winbridge/runtime-test-204').TrimEnd('\')+'\'
$remaining=@(Get-CimInstance Win32_Process -Filter "Name LIKE 'winbridge%'"|Where-Object {$_.ExecutablePath -and $_.ExecutablePath.Replace('\\?\','').StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)}|Select-Object ProcessId,Name,ExecutablePath)
if($remaining.Count){throw 'TEST processes remain despite stop receipt'}
Write-NewJson (Join-Path $dest 'final-observation.json') @{testProcessesRemaining=$remaining;availableWindowsBytesAfter=[IO.DriveInfo]::new('K:/').AvailableFreeSpace;productionChanged=$false;launcherPid=19772;testRun=17}
$files=@(Get-ChildItem -LiteralPath $dest -File|Sort-Object Name|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
Write-NewJson (Join-Path $dest 'report.ready.json') @{schemaVersion=1;files=$files}
@{passed=$true;report=$dest;files=$files.Count;runStopped=$true}|ConvertTo-Json -Compress
