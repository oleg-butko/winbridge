<# Default: inventory only. Select -Target tests to leave the runtime and Desktop compiler caches warm. #>
param(
    [string]$CacheRoot='K:\_proj-26\winbridge\cache\validation-v1',
    [ValidateSet('tests','runtime','desktop')][string[]]$Target=@('tests','runtime','desktop'),
    [switch]$Apply
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
$layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -AllowMissingTargets
if($layout.version -ne 1){throw 'Cleanup supports only the explicit versioned compiler cache'}
$leases=[Collections.Generic.List[IDisposable]]::new()
try {
    foreach($lock in @(($layout.root+'.layout.lock'),$layout.testLock,$layout.candidateLock)) {
        Assert-WorkflowCachePath $lock
        $leases.Add([IO.File]::Open($lock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None))
    }
    # A manually started compiler may not honor our leases. Refuse all active
    # toolchain processes and every executable under this compiler cache.
    foreach($process in @(Get-CimInstance Win32_Process)) {
        if($process.Name -in @('cargo.exe','rustc.exe','link.exe','lld-link.exe')){throw 'A compiler is active; cache retained'}
        if($process.ExecutablePath -and ([string]$process.ExecutablePath).Replace('\\?\','').StartsWith($layout.root+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'An executable in the cache is active; cache retained'}
    }
    $paths=@{tests=$layout.testTarget;runtime=$layout.workspaceTarget;desktop=$layout.desktopTarget}
    $items=@()
    foreach($name in ($Target | Select-Object -Unique)) {
        $path=$paths[$name]
        Assert-WorkflowCachePath $path;$bytes=0L;$files=0L
        $stateFiles=[Collections.Generic.List[string]]::new()
        if(Test-Path -LiteralPath $path){
            $pending=[Collections.Generic.Stack[IO.FileSystemInfo]]::new();$pending.Push([IO.DirectoryInfo]::new($path))
            while($pending.Count){
                $node=$pending.Pop()
                if($node.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked cache entry; no deletion'}
                if($node -is [IO.DirectoryInfo]){
                    foreach($child in $node.EnumerateFileSystemInfos()){$pending.Push($child)}
                }else{
                    $bytes+=$node.Length;$files++
                    # A failed native fixture may survive inside a Cargo target.
                    # Its state is not authorization to erase a journal or config.
                    if($node.Name -like '*.sqlite*' -or $node.Name -like '*.local.json' -or
                       $node.Name -eq '.env' -or $node.Name -like '.env.*'){
                        $stateFiles.Add($node.FullName)
                    }
                }
            }
        }
        $items+=@{path=$path;bytes=$bytes;files=$files;stateFiles=$stateFiles.ToArray()}
    }
    if($Apply){
        $protected=@($items|ForEach-Object {$_.stateFiles})
        if($protected.Count){throw ('State/config inside compiler target; no deletion: '+($protected -join ', '))}
        foreach($item in $items){Assert-WorkflowCachePath $item.path;if(Test-Path -LiteralPath $item.path){Remove-Item -LiteralPath $item.path -Recurse -Force};[void][IO.Directory]::CreateDirectory($item.path)}
    }
    @{schemaVersion=1;kind='compiler_cache_cleanup';applied=[bool]$Apply;targets=$items;sourceBuffersRetained=$true;locksRetained=$true;runtimeChanged=$false}|ConvertTo-Json -Depth 6
} finally {foreach($lease in $leases){$lease.Dispose()}}
