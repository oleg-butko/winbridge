<# Read-only logical sizes. Never follow junctions; names do not authorize deletion. #>
param([Parameter(Mandatory)][string]$Root,[string]$InstallationRoot,[switch]$IncludeUpdateStatus)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
$rootPath=[IO.Path]::GetFullPath($Root)
function Get-RealDirectory([string]$Path,[switch]$AllowMissing) {
    $directory=[IO.DirectoryInfo]::new($Path)
    $ancestors=[Collections.Generic.Stack[IO.DirectoryInfo]]::new()
    for ($ancestor=$directory; $null -ne $ancestor; $ancestor=$ancestor.Parent) { $ancestors.Push($ancestor) }
    foreach ($ancestor in $ancestors) {
        try { $attributes=[IO.File]::GetAttributes($ancestor.FullName) }
        catch [IO.FileNotFoundException],[IO.DirectoryNotFoundException] {
            if ($AllowMissing) { return }
            throw
        }
        if ($attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Linked directory ancestor: $($ancestor.FullName)"
        }
        if (-not ($attributes -band [IO.FileAttributes]::Directory)) {
            throw "Expected real directory: $($ancestor.FullName)"
        }
    }
    return $directory
}
$validation=Get-RealDirectory $rootPath
function Get-Size([IO.FileSystemInfo]$Item) {
    $pending=[Collections.Generic.Stack[IO.FileSystemInfo]]::new()
    $pending.Push($Item)
    [long]$bytes=0;[long]$files=0;[long]$links=0;[long]$errors=0
    $newest=$null
    while ($pending.Count) {
        $entry=$pending.Pop()
        try {
            $attributes=$entry.Attributes
            if ($attributes -eq -1) {$errors++;continue}
            if ($attributes -band [IO.FileAttributes]::ReparsePoint) {$links++;continue}
            if ($null -eq $newest -or $entry.LastWriteTimeUtc -gt $newest) { $newest=$entry.LastWriteTimeUtc }
            if ($entry -is [IO.DirectoryInfo]) {
                foreach ($child in $entry.EnumerateFileSystemInfos()) {$pending.Push($child)}
            } else {$bytes+=$entry.Length;$files++}
        } catch {$errors++}
    }
    return [ordered]@{bytes=$bytes;files=$files;skippedLinks=$links;errors=$errors;
        complete=($links -eq 0 -and $errors -eq 0);newestWriteUtc=$newest}
}
function Get-Role([string]$Name) {
    if ($Name -eq 'test-build-cache') {return 'compiler-cache'}
    if ($Name -eq 'winbridge') {return 'source-and-possible-sdk-cache'}
    if ($Name -in @('test-temp','tmp-test-temp')) {return 'temporary-test-files'}
    if ($Name -eq 'shutdown-main-cases') {return 'retained-updater-reference'}
    if ($Name -match '^tmp-') {return 'temporary-by-name-needs-terminal-and-reference-check'}
    return 'unclassified-preserve'
}
function Get-InstallationArea([string]$Path,[string]$Role) {
    try {
        $directory=Get-RealDirectory $Path -AllowMissing
        if (!$directory) { return [ordered]@{path=$Path;role=$Role;status='missing'} }
        $entries=@(foreach ($item in $directory.EnumerateFileSystemInfos()) {
            [ordered]@{name=$item.Name;measurement=(Get-Size $item)}
        })
        [long]$bytes=0;[long]$links=0;[long]$errors=0
        foreach ($entry in $entries) {
            $bytes+=$entry.measurement.bytes;$links+=$entry.measurement.skippedLinks;$errors+=$entry.measurement.errors
        }
        return [ordered]@{path=$Path;role=$Role;status='measured';bytes=$bytes;skippedLinks=$links;errors=$errors;
            entries=@($entries|Sort-Object {$_.measurement.bytes} -Descending)}
    } catch {
        return [ordered]@{path=$Path;role=$Role;status='unavailable';error=$_.Exception.Message}
    }
}
function Get-LeaseObservation([string]$Path) {
    $state='unavailable'
    try {
        $null=Get-RealDirectory ([IO.Path]::GetDirectoryName($Path))
        if (([IO.File]::GetAttributes($Path) -band [IO.FileAttributes]::ReparsePoint) -eq 0) {
            $file=[IO.File]::Open($Path,'Open','Read',([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
            $file.Dispose()
            $state='not-observed-busy'
        }
    } catch [IO.FileNotFoundException],[IO.DirectoryNotFoundException] { $state='missing' }
    catch { if (($_.Exception.GetBaseException().HResult -band 0xffff) -in 32,33) { $state='busy' } }
    [ordered]@{path=$Path;state=$state}
}
function Get-UpdateObservation([string]$Root) {
    try {
        $null=Get-RealDirectory (Join-Path $Root 'runtime')
        $exe=Join-Path $Root 'runtime/winbridge-update.exe'
        $config=Join-Path $Root 'runtime/winbridge-update.local.json'
        foreach ($path in @($exe,$config)) {
            if ([IO.File]::GetAttributes($path) -band ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint)) {
                throw 'Expected real installed updater and configuration files'
            }
        }
        $view=& $exe --config $config journal status | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0 -or $view.kind -cne 'update_journal' -or !$view.readOnly -or
            ($view.update -and $view.update.updateId -cne $view.info.activeUpdateId)) {throw 'Journal status unavailable'}
        [ordered]@{status='observed';activeUpdateId=$view.info.activeUpdateId;
            phase=$(if ($view.update) {$view.update.phase});revision=$(if ($view.update) {$view.update.revision})}
    } catch { [ordered]@{status='unavailable';error=$_.Exception.Message} }
}
$runs=@()
foreach ($run in $validation.EnumerateFileSystemInfos()) {
    $groups=@()
    if ($run -is [IO.DirectoryInfo] -and -not ($run.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        try {
            foreach ($item in $run.EnumerateFileSystemInfos()) {
                $size=Get-Size $item
                $groups+=@([ordered]@{name=$item.Name;role=(Get-Role $item.Name);measurement=$size})
            }
        } catch {$groups+=@([ordered]@{name='[enumeration-error]';role='unclassified-preserve';measurement=@{bytes=0;files=0;skippedLinks=0;errors=1;complete=$false}})}
    } else {
        $groups+=@([ordered]@{name=$run.Name;role='unclassified-preserve';measurement=(Get-Size $run)})
    }
    [long]$bytes=0;[long]$files=0;[long]$errors=0;[long]$links=0
    foreach ($group in $groups) {$bytes+=$group.measurement.bytes;$files+=$group.measurement.files;$errors+=$group.measurement.errors;$links+=$group.measurement.skippedLinks}
    $runs+=@([ordered]@{name=$run.Name;bytes=$bytes;files=$files;errors=$errors;skippedLinks=$links;groups=@($groups|Sort-Object {$_.measurement.bytes} -Descending)})
}
[long]$total=0
foreach ($run in $runs) {$total+=$run.bytes}
$report=[ordered]@{schemaVersion=1;root=$rootPath;measuredUtc=[DateTime]::UtcNow.ToString('o');
    logicalBytes=$total;readOnly=$true;deletionAuthorized=$false;
    caveat='Logical sizes; hard links counted per path. Files may change. Skipped links/errors mean incomplete measurement. Roles are hints, not a cleanup approval.';
    freeBytes=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($rootPath)).AvailableFreeSpace;
    runs=@($runs|Sort-Object {$_.bytes} -Descending)}
if ($InstallationRoot) {
    $installation=Get-RealDirectory ([IO.Path]::GetFullPath($InstallationRoot))
    $report.installationRoot=$installation.FullName
    $report.installationFreeBytes=[IO.DriveInfo]::new($installation.Root.FullName).AvailableFreeSpace
    $cache=Get-InstallationArea (Join-Path $installation.FullName 'cache') 'build-caches'
    $report.installationAreas=@(
        Get-InstallationArea (Join-Path $installation.FullName '.winbridge/updater/staging') 'staged-requests-and-sources'
        Get-InstallationArea (Join-Path $installation.FullName '.winbridge/updater/archives') 'recovery-archives'
        Get-InstallationArea (Join-Path $installation.FullName 'runtime/update') 'runtime-update-journals-and-files'
        $cache
    )
    $report.compilerLeaseObservations=@(if ($cache.status -eq 'measured') {
        foreach ($entry in $cache.entries) {
            $cacheRoot=Join-Path $cache.path $entry.name
            # Probe known lease names only under real directories with a versioned cache marker.
            try { $null=Get-RealDirectory $cacheRoot; $marker=[IO.File]::GetAttributes((Join-Path $cacheRoot 'cache.json')) }
            catch { continue }
            if ($marker -band ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint)) { continue }
            Get-LeaseObservation ($cacheRoot+'.layout.lock')
            Get-LeaseObservation (Join-Path $cacheRoot 'locks/tests.lock')
            Get-LeaseObservation (Join-Path $cacheRoot 'locks/runtime.lock')
        }
    })
    if ($IncludeUpdateStatus) { $report.updateJournal=Get-UpdateObservation $installation.FullName }
}
$report|ConvertTo-Json -Depth 9 -Compress
