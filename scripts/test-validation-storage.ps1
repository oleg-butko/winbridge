$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/validation-storage.ps1')
$root=Join-Path ([IO.Path]::GetTempPath()) ('winbridge-storage-fixture-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root|Out-Null
try {
    $fresh=Join-Path $root 'fresh'
    New-Item -ItemType Directory -Path $fresh|Out-Null
    if ((Get-WorkflowTemporaryDirectory $fresh) -cne (Join-Path $fresh 'tmp-test-temp')) {throw 'New temporary name missing'}
    if (Test-Path -LiteralPath (Join-Path $fresh 'tmp-test-temp')) {throw 'Selection must not create directories'}
    $old=Join-Path $root 'old'
    New-Item -ItemType Directory -Path (Join-Path $old 'test-temp') -Force|Out-Null
    if ((Get-WorkflowTemporaryDirectory $old) -cne (Join-Path $old 'test-temp')) {throw 'Legacy path changed'}
    Write-WorkflowStorageGuide $fresh
    $guide=Join-Path $fresh 'README.storage.txt'
    if (-not (Test-Path -LiteralPath $guide) -or [IO.File]::ReadAllText($guide) -notmatch 'shutdown-main-cases') {throw 'Guide missing reference warning'}
    [IO.File]::WriteAllText($guide,'manual annotation')
    Write-WorkflowStorageGuide $fresh
    if ([IO.File]::ReadAllText($guide) -cne 'manual annotation') {throw 'Manual annotation overwritten'}
    [IO.File]::WriteAllText((Join-Path $fresh 'tmp-test-temp'),'not a directory')
    $denied=$false
    try {Get-WorkflowTemporaryDirectory $fresh|Out-Null} catch {$denied=$_.Exception.Message -like '*not a directory*'}
    if (-not $denied) {throw 'File accepted as temporary directory'}
    $inventoryRoot=Join-Path $root 'workflow-validation'
    $run=Join-Path $inventoryRoot 'test-run'
    foreach ($name in @('test-build-cache','tmp-test-temp','shutdown-main-cases','unknown')) {New-Item -ItemType Directory -Path (Join-Path $run $name) -Force|Out-Null}
    foreach ($item in @(@('test-build-cache',2000),@('tmp-test-temp',3000),@('shutdown-main-cases',4000),@('unknown',5))) {
        [IO.File]::WriteAllBytes((Join-Path $run ($item[0]+'/fixture.bin')),[byte[]]::new($item[1]))
    }
    $inventory=& (Join-Path $PSScriptRoot 'inspect-windows-validation-storage.ps1') -Root $inventoryRoot|ConvertFrom-Json
    if ($inventory.logicalBytes -ne 9005 -or -not $inventory.readOnly -or $inventory.deletionAuthorized -or $inventory.runs.Count -ne 1) {throw 'Incorrect readonly inventory'}
    $unknown=@($inventory.runs[0].groups|Where-Object {$_.name -eq 'unknown'})
    if ($unknown.Count -ne 1 -or $unknown[0].role -cne 'unclassified-preserve') {throw 'Unknown data was not protected'}
    if ($IsWindows) {
        $cacheRoot=Join-Path $root 'cache/validation-v1'
        $locks=Join-Path $cacheRoot 'locks'
        [void][IO.Directory]::CreateDirectory($locks)
        [IO.File]::WriteAllText((Join-Path $cacheRoot 'cache.json'),'{}')
        $testLock=Join-Path $locks 'tests.lock'
        $lease=[IO.File]::Open($testLock,'CreateNew','ReadWrite','None')
        try {
            $withInstallation=& (Join-Path $PSScriptRoot 'inspect-windows-validation-storage.ps1') `
                -Root $inventoryRoot -InstallationRoot $root -IncludeUpdateStatus | ConvertFrom-Json
            $areas=$withInstallation.installationAreas
            if ($withInstallation.logicalBytes -ne 9005 -or $areas.Count -ne 4 -or
                @($areas | Where-Object {$_.status -eq 'missing'}).Count -ne 3 -or
                $withInstallation.updateJournal.status -ne 'unavailable') { throw 'Installation inventory scope differs' }
            $observations=$withInstallation.compilerLeaseObservations
            $busy=@($observations | Where-Object {$_.state -eq 'busy'})
            if ($observations.Count -ne 3 -or $busy.Count -ne 1 -or $busy[0].path -cne $testLock -or
                (Test-Path -LiteralPath (Join-Path $locks 'runtime.lock'))) { throw 'Lease observation changed or missed a lock' }
        } finally {$lease.Dispose()}
    }
    $query = Join-Path $fresh 'artifact-query'
    New-Item -ItemType Directory -Path $query | Out-Null
    $copy = Join-Path $query 'worker.exe'
    $trap = Join-Path $query 'winbridge-desktop.local.json'
    [IO.File]::WriteAllBytes($copy, [byte[]](1, 2, 3))
    [IO.File]::WriteAllBytes($trap, [byte[]](4, 5))
    $expected = @{
        'worker.exe' = (Get-FileHash -LiteralPath $copy).Hash
        'winbridge-desktop.local.json' = (Get-FileHash -LiteralPath $trap).Hash
    }
    [IO.File]::WriteAllBytes($copy, [byte[]](1, 2, 4))
    $denied = $false
    try { Remove-CompilerQueryCopies $query $expected | Out-Null } catch {
        $denied = $_.Exception.Message -like '*Changed or linked compiler query copy*'
    }
    if (-not $denied -or -not (Test-Path -LiteralPath $trap)) { throw 'Changed copy did not preserve the whole directory' }
    [IO.File]::WriteAllBytes($copy, [byte[]](1, 2, 3))
    $foreign = Join-Path $query 'foreign.exe'
    [IO.File]::WriteAllBytes($foreign, [byte[]](0))
    $denied = $false
    try { Remove-CompilerQueryCopies $query $expected | Out-Null } catch {
        $denied = $_.Exception.Message -like '*Unexpected entry*'
    }
    if (-not $denied -or @(Get-ChildItem -LiteralPath $query).Count -ne 3) { throw 'Foreign file did not prevent cleanup' }
    [IO.File]::Delete($foreign)
    if ($IsWindows) {
        $outsideCopy = Join-Path $root 'outside-worker.exe'
        [IO.File]::Move($copy, $outsideCopy)
        New-Item -ItemType HardLink -Path $copy -Target $outsideCopy | Out-Null
        try {
            $denied = $false
            try { Remove-CompilerQueryCopies $query $expected | Out-Null } catch {
                $denied = $_.Exception.Message -like '*Changed or linked compiler query copy*'
            }
            if (-not $denied -or -not (Test-Path -LiteralPath $trap)) { throw 'Hard-linked copy did not prevent cleanup' }
        } finally { [IO.File]::Delete($copy) }
        [IO.File]::Move($outsideCopy, $copy)
        $linked=Join-Path $root 'linked'
        New-Item -ItemType Junction -Path $linked -Target $old|Out-Null
        try {
            $denied=$false
            try {Get-WorkflowTemporaryDirectory $linked|Out-Null} catch {$denied=$_.Exception.Message -like '*linked*'}
            if (-not $denied) {throw 'Junction accepted'}
        } finally {[IO.Directory]::Delete($linked)}
        $outside=Join-Path $root 'outside'
        New-Item -ItemType Directory -Path $outside|Out-Null
        [IO.File]::WriteAllText((Join-Path $outside 'canary'),'preserve')
        $linked=Join-Path $run 'linked-outside'
        New-Item -ItemType Junction -Path $linked -Target $outside|Out-Null
        try {
            $inventory=& (Join-Path $PSScriptRoot 'inspect-windows-validation-storage.ps1') -Root $inventoryRoot|ConvertFrom-Json
            if ($inventory.logicalBytes -ne 9005 -or $inventory.runs[0].skippedLinks -ne 1 -or
                [IO.File]::ReadAllText((Join-Path $outside 'canary')) -cne 'preserve') {throw 'Inventory followed/changed junction target'}
        } finally {[IO.Directory]::Delete($linked)}
    }
    $removed = Remove-CompilerQueryCopies $query $expected
    if ($removed.files -ne 2 -or $removed.logicalBytes -ne 5 -or (Test-Path -LiteralPath $query) -or
        -not (Test-Path -LiteralPath $guide)) { throw 'Cleanup did not remove only the known files' }
    Write-Output 'Storage roles and query cleanup passed. Changed, unknown and linked entries were preserved.'
} finally {Remove-Item -LiteralPath $root -Recurse -Force}
