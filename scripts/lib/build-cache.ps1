# Cache selection is separate from source/test state. A removed compiler cache
# causes a fresh build; linked paths and non-directory replacements fail closed.
function Assert-WorkflowCachePath {
    param([Parameter(Mandatory)][string]$Path)
    if(-not ('WinBridgeCompilerSourcePinsV1' -as [type])) {
        Add-Type -Path (Join-Path $PSScriptRoot 'build-cache-source-native.cs')
    }
    [WinBridgeCompilerSourcePinsV1]::CheckPath($Path)
}

function Get-WorkflowBuildCacheSelection {
    param(
        [Parameter(Mandatory)][string]$DefaultPath,
        [string]$PreviousPath = ''
    )
    Assert-WorkflowCachePath $DefaultPath
    if ($PreviousPath) {
        Assert-WorkflowCachePath $PreviousPath
        if (Test-Path -LiteralPath $PreviousPath) {
            if (-not (Test-Path -LiteralPath $PreviousPath -PathType Container)) {
                throw 'Prior build cache is not a directory'
            }
            return [ordered]@{ directory = [IO.Path]::GetFullPath($PreviousPath); reused = $true; skipped = $null }
        }
        return [ordered]@{ directory = [IO.Path]::GetFullPath($DefaultPath); reused = $false; skipped = 'cache_missing' }
    }
    return [ordered]@{ directory = [IO.Path]::GetFullPath($DefaultPath); reused = $false; skipped = $null }
}

# Versioned compiler-only layout. Locks live outside disposable targets.
function Get-ValidationCompilerCacheLayout {
    param([Parameter(Mandatory)][string]$Root,[switch]$Initialize,[switch]$AllowMissingTargets,[switch]$RuntimeCache)
    $rootPath=[IO.Path]::GetFullPath($Root)
    Assert-WorkflowCachePath $rootPath
    $marker=Join-Path $rootPath 'cache.json'
    $isNew=$RuntimeCache -or $rootPath.StartsWith('K:\_proj-26\winbridge\cache\',[StringComparison]::OrdinalIgnoreCase)
    $initializationLease=$null
    try {
    if($Initialize -and $isNew){
        [void][IO.Directory]::CreateDirectory((Split-Path $rootPath -Parent))
        $initPath=$rootPath+'.layout.lock';Assert-WorkflowCachePath $initPath
        $initializationLease=[IO.File]::Open($initPath,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    }
    if ($isNew) {
        if ([IO.DriveInfo]::new([IO.Path]::GetPathRoot($rootPath)).DriveType -ne [IO.DriveType]::Fixed) {throw 'Compiler cache must be on a local fixed disk'}
        if (-not (Test-Path -LiteralPath $marker)) {
            if (-not $Initialize) {throw 'Compiler cache marker missing'}
            if ((Test-Path -LiteralPath $rootPath) -and @(Get-ChildItem -LiteralPath $rootPath -Force).Count) {throw 'Refusing to adopt nonempty unmarked cache'}
            [void][IO.Directory]::CreateDirectory($rootPath)
            Assert-WorkflowCachePath $marker
            $kind=if($RuntimeCache){'winbridge_runtime_compiler_cache'}else{'winbridge_validation_compiler_cache'}
            $bytes=[Text.Encoding]::UTF8.GetBytes(('{"schemaVersion":1,"kind":"'+$kind+'"}'))
            $file=[IO.File]::Open($marker,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
            try {$file.Write($bytes,0,$bytes.Length);$file.Flush($true)} finally {$file.Dispose()}
        }
        Assert-WorkflowCachePath $marker
        if ((Get-Item -LiteralPath $marker).Length -gt 4096) {throw 'Oversized compiler cache marker'}
        $value=Get-Content -LiteralPath $marker -Raw|ConvertFrom-Json
        if ($value.schemaVersion -ne 1 -or @('winbridge_validation_compiler_cache','winbridge_runtime_compiler_cache') -cnotcontains $value.kind -or
            (@($value.PSObject.Properties.Name|Sort-Object) -join '|') -cne 'kind|schemaVersion') {throw 'Unsupported compiler cache marker'}
        $layout=[ordered]@{version=1;root=$rootPath;testTarget=(Join-Path $rootPath 'targets/tests');workspaceTarget=(Join-Path $rootPath 'targets/runtime');desktopTarget=(Join-Path $rootPath 'targets/desktop');testLock=(Join-Path $rootPath 'locks/tests.lock');candidateLock=(Join-Path $rootPath 'locks/runtime.lock')}
    } else {
        # Frozen historical cache owners keep their paths; no rename/adoption.
        if (-not (Test-Path -LiteralPath $rootPath -PathType Container)) {throw 'Legacy compiler cache owner missing'}
        if (Test-Path -LiteralPath $marker) {throw 'New compiler cache must use the explicit cache namespace'}
        $layout=[ordered]@{version=0;root=$rootPath;testTarget=(Join-Path $rootPath 'test-build-cache');workspaceTarget=(Join-Path $rootPath 'winbridge/target');desktopTarget=(Join-Path $rootPath 'winbridge/apps/desktop/src-tauri/target');testLock=(Join-Path $rootPath 'test-build-cache/.winbridge-build-cache.lock');candidateLock=(Join-Path $rootPath 'update-candidate-cache.lock')}
    }
    foreach ($key in @('testTarget','workspaceTarget','desktopTarget')) {
        $path=$layout[$key];Assert-WorkflowCachePath $path
        if ($Initialize) {[void][IO.Directory]::CreateDirectory($path)}
        if ((Test-Path -LiteralPath $path) -and -not (Test-Path -LiteralPath $path -PathType Container)) {throw 'Compiler cache target is not a directory'}
        if (-not $AllowMissingTargets -and -not (Test-Path -LiteralPath $path -PathType Container)) {throw 'Compiler cache target missing; initialize it before building'}
    }
    foreach ($key in @('testLock','candidateLock')) {
        $path=$layout[$key];Assert-WorkflowCachePath $path
        if ($Initialize) {[void][IO.Directory]::CreateDirectory((Split-Path $path -Parent))}
    }
    return [pscustomobject]$layout
    } finally {if($null -ne $initializationLease){$initializationLease.Dispose()}}
}

. (Join-Path $PSScriptRoot 'build-cache-source.ps1')
