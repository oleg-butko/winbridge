$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
. 'K:/_proj-26/winbridge/.winbridge/updater/staging/main15-gui-fixture-204-20261126/winbridge/scripts/session-runtime.ps1'
$owned=@();$missing=@()
foreach($entry in @(@{role='worker';id=8300},@{role='keeper';id=18572},@{role='desktop';id=17736})){
 try{$p=Get-Process -Id $entry.id;$threads=@{};foreach($t in $p.Threads){try{$threads["$($t.Id)"]=$t.TotalProcessorTime.TotalMilliseconds}catch{}}
 $owned+=@{role=$entry.role;process=$p;handle=$p.Handle;birth=$p.StartTime.ToUniversalTime().ToFileTimeUtc().ToString();image=$p.Path;cpu=$p.TotalProcessorTime.TotalMilliseconds;threads=$threads}}
 catch{$missing+=@{role=$entry.role;pid=$entry.id;error=$_.Exception.Message}}
}
$watch=[Diagnostics.Stopwatch]::StartNew();Start-Sleep -Seconds 30;$wall=$watch.Elapsed.TotalMilliseconds;$rows=@()
foreach($entry in $owned){try{$p=$entry.process;$p.Refresh();if($p.HasExited -or $p.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $entry.birth){throw 'Original process no longer alive'};$delta=$p.TotalProcessorTime.TotalMilliseconds-$entry.cpu;$threads=@(foreach($t in $p.Threads){if($entry.threads.ContainsKey("$($t.Id)")){try{@{id=$t.Id;cpuMs=$t.TotalProcessorTime.TotalMilliseconds-$entry.threads["$($t.Id)"];state="$($t.ThreadState)"}}catch{}}})
$rows+=@{role=$entry.role;processId=$p.Id;birth=$entry.birth;image=$entry.image;cpuMs=$delta;oneCorePercent=100*$delta/$wall;topThreads=@($threads|Sort-Object cpuMs -Descending|Select-Object -First 8);workingSet=$p.WorkingSet64;privateBytes=$p.PrivateMemorySize64;handles=$p.HandleCount}}
catch{$missing+=@{role=$entry.role;error=$_.Exception.Message}}finally{$entry.process.Dispose()}}
$v=@{schemaVersion=1;sourceCommit='de57aa4ec490290a5d0cd3864e4e4140200e0e06';wallMs=$wall;processes=$rows;missing=$missing;testUpdateRunningInParallel=$true;workerHandlesOneDiagnosticTask=$true;childrenExcluded=$true;systemChanged=$false}
Write-NewJson 'K:/VMs/shared/WinBridge/desktop-restart-binding-204-20261126/main15-production-cpu-sample.json' $v;$v|ConvertTo-Json -Depth 10
