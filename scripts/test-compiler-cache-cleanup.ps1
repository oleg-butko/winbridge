<# Disposable native regression for cleanup admission. Does not clean actual caches. #>
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
$root=Join-Path 'K:\_proj-26\winbridge\cache' ('cleanup-state-test-'+[guid]::NewGuid().ToString('N'))
if(Test-Path -LiteralPath $root){throw 'Existing fixture preserved'}
$layout=Get-ValidationCompilerCacheLayout -Root $root -Initialize
$cleaner=Join-Path $PSScriptRoot 'clear-validation-compiler-cache.ps1'
function Invoke-Clean([switch]$Apply){
    $raw=& $cleaner -CacheRoot $root -Apply:$Apply
    return ($raw -join "`n")|ConvertFrom-Json
}
try {
    foreach($path in @($layout.testTarget,$layout.workspaceTarget,$layout.desktopTarget)){
        [IO.File]::WriteAllText((Join-Path $path 'fixture.obj'),'compiler fixture')
    }
    $source=Join-Path $root 'workspaces/retained-source.txt'
    [void][IO.Directory]::CreateDirectory((Split-Path $source -Parent))
    [IO.File]::WriteAllText($source,'source buffer')
    $state=Join-Path $layout.desktopTarget 'journal.sqlite'
    # Filename guard only: no real database, credentials or user data in this fixture.
    [IO.File]::WriteAllText($state,'owned fake state')
    $config=Join-Path $layout.desktopTarget 'winbridge-worker.local.json'
    [IO.File]::WriteAllText($config,'{}')
    $preview=Invoke-Clean
    if($preview.applied -or @($preview.targets|Where-Object {$_.stateFiles.Count -eq 2}).Count -ne 1){throw 'Preview omitted noncompiler state'}
    $denied=$false
    try {Invoke-Clean -Apply|Out-Null}catch{$denied=$_.Exception.Message -like 'State/config inside compiler target; no deletion:*'}
    if(!$denied){throw 'State-bearing cache was not refused'}
    foreach($path in @($layout.testTarget,$layout.workspaceTarget,$layout.desktopTarget)){
        if(!(Test-Path -LiteralPath (Join-Path $path 'fixture.obj'))){throw 'A target changed before all-state admission'}
    }
    if([IO.File]::ReadAllText($state) -cne 'owned fake state'){throw 'Fixture state changed'}
    [IO.File]::Delete($state);[IO.File]::Delete($config)
    $cleaned=Invoke-Clean -Apply
    if(!$cleaned.applied -or [IO.File]::ReadAllText($source) -cne 'source buffer'){throw 'Compiler-only cleanup changed source buffer'}
    foreach($path in @($layout.testTarget,$layout.workspaceTarget,$layout.desktopTarget)){
        if(@(Get-ChildItem -LiteralPath $path -Force).Count){throw 'Compiler-only target not empty'}
    }
    foreach($path in @($layout.testLock,$layout.candidateLock)){
        if(!(Test-Path -LiteralPath $path)){throw 'Cleanup deleted lease file'}
    }
    @{passed=$true;fixtureOnly=$true;realCachesChanged=$false;stateAndConfigPreserved=$true;allTargetsCheckedBeforeDeletion=$true;compilerOnlyCleanup=$true;sourceAndLeasesPreserved=$true}|ConvertTo-Json -Compress
}finally{
    # Entire directory was created by this invocation; it contains only fake fixtures.
    Remove-Item -LiteralPath $root -Recurse -Force
    Remove-Item -LiteralPath ($root+'.layout.lock') -Force -ErrorAction SilentlyContinue
}
