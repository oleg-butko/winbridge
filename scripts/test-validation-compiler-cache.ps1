# Small filesystem/lease tests only. No Cargo, network, runtime or desktop.
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
$root=Join-Path 'K:\_proj-26\winbridge\cache' ('fixture-'+[guid]::NewGuid().ToString('N'))
$lease=$null;$pins=@()
try {
    $layout=Get-ValidationCompilerCacheLayout -Root $root -Initialize
    if($layout.version -ne 1 -or $layout.testTarget -cne (Join-Path $root 'targets/tests') -or $layout.testLock.StartsWith($layout.testTarget)){throw 'Compiler layout differs'}
    $lease=[IO.File]::Open($layout.testLock,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $busy=$false;try{$another=[IO.File]::Open($layout.testLock,[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None);$another.Dispose()}catch{$busy=$true};if(-not $busy){throw 'Busy lease accepted'}
    $source=Join-Path $root 'fixture-input';[void][IO.Directory]::CreateDirectory($source)
    function Publish-Input([string]$Body) {
        $file=Join-Path $source 'Cargo.toml';[IO.File]::WriteAllText($file,$Body,[Text.UTF8Encoding]::new($false))
        [IO.File]::SetLastWriteTimeUtc($file,[DateTime]::new(2000,1,1,0,0,0,[DateTimeKind]::Utc))
        $manifest=@{schemaVersion=1;sourceCommit=('a'*40);dirty=$false;createdAt='2026-11-03T00:00:00Z';includesBuiltUi=$true;files=@(@{path='Cargo.toml';bytes=(Get-Item -LiteralPath $file).Length;sha256=(Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()})}
        [IO.File]::WriteAllText((Join-Path $source 'winbridge-source-manifest.json'),($manifest|ConvertTo-Json -Depth 5),[Text.UTF8Encoding]::new($false))
    }
    Publish-Input 'original'
    $first=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease -PinnedFiles ([ref]$pins)
    $file=Join-Path $first.source 'Cargo.toml';$before=(Get-Item -LiteralPath $file).LastWriteTimeUtc
    $refused=$false;try{[IO.File]::WriteAllText($file,'tampered')}catch{$refused=$true};if(-not $refused){throw 'Pinned compiler input was writable'}
    foreach($pin in $pins){$pin.Dispose()};$pins=@()
    $second=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease
    if($first.copiedFiles -ne 2 -or $second.copiedFiles -ne 0 -or $second.reusedFiles -ne 2 -or (Get-Item -LiteralPath $file).LastWriteTimeUtc -ne $before){throw 'Unchanged compiler input was rewritten'}
    Publish-Input 'changed'
    $third=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease
    if([IO.File]::ReadAllText($file) -cne 'changed' -or $third.copiedFiles -ne 2 -or (Get-Item -LiteralPath $file).LastWriteTimeUtc -le $before){throw 'Changed compiler input not updated'}
    $owner=Join-Path $root 'workspaces/tests/workspace.json'
    $saved=Get-Content -LiteralPath $owner -Raw|ConvertFrom-Json;$saved.schemaVersion=1
    [IO.File]::WriteAllText($owner,($saved|ConvertTo-Json -Depth 6))
    $repair=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease
    if($repair.copiedFiles -ne 2 -or (Get-Content -LiteralPath $owner -Raw|ConvertFrom-Json).schemaVersion -ne 2){throw 'Old timestamp policy was not repaired'}
    # Tauri-generated schemas are outputs, not source inputs or user data.
    [void][IO.Directory]::CreateDirectory((Join-Path $first.source 'apps/desktop/src-tauri/gen'))
    [IO.File]::WriteAllText((Join-Path $first.source 'apps/desktop/src-tauri/gen/schema.json'),'{}')
    [void](Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease)
    $unknown=Join-Path $first.source 'manual.json';[IO.File]::WriteAllText($unknown,'preserve')
    $refused=$false;try{Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $source -Lease $lease|Out-Null}catch{$refused=$_.Exception.Message -like '*Unknown*'}
    if(-not $refused -or [IO.File]::ReadAllText($unknown) -cne 'preserve'){throw 'Unknown data was not preserved'}
    [IO.File]::Delete($unknown)
    # Unowned directory and unsupported marker must not be silently adopted.
    $unowned=Join-Path $root 'workspaces/runtime';[void][IO.Directory]::CreateDirectory($unowned);[IO.File]::WriteAllText((Join-Path $unowned 'manual.txt'),'preserve')
    $refused=$false;try{Sync-ValidationBuildSource -Layout $layout -Role runtime -SourceDirectory $source -Lease $lease|Out-Null}catch{$refused=$true};if(-not $refused){throw 'Wrong lease accepted'}
    $target=Join-Path $root 'targets/desktop';[IO.Directory]::Delete($target,$false)
    New-Item -ItemType Junction -Path $target -Target $source|Out-Null
    try{$refused=$false;try{Get-ValidationCompilerCacheLayout -Root $root -Initialize|Out-Null}catch{$refused=$_.Exception.Message -like '*linked*'};if(-not $refused){throw 'Cache junction accepted'}}finally{[IO.Directory]::Delete($target)}
    $marker=Join-Path $root 'cache.json';$valid=[IO.File]::ReadAllText($marker)
    [IO.File]::WriteAllText($marker,'{"schemaVersion":2,"kind":"winbridge_validation_compiler_cache"}')
    try{$refused=$false;try{Get-ValidationCompilerCacheLayout -Root $root|Out-Null}catch{$refused=$true};if(-not $refused){throw 'Unsupported cache marker accepted'}}finally{[IO.File]::WriteAllText($marker,$valid)}
    Write-Output 'Compiler cache tests passed: empty initialization, separate busy lease, unchanged timestamps, changed bytes, input pins, generated schema reuse, unknown data preserved, wrong lease and junction refused.'
} finally {
    foreach($pin in $pins){$pin.Dispose()};if($null -ne $lease){$lease.Dispose()}
    # Only this newly-created, compiler-owned fixture. No historical run cleanup.
    if(Test-Path -LiteralPath $root){Remove-Item -LiteralPath $root -Recurse -Force}
    if(Test-Path -LiteralPath ($root+'.layout.lock')){[IO.File]::Delete($root+'.layout.lock')}
}
