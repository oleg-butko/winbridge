<# Preview by default. -Apply publishes verified replacements before rotating archives.
   Worker stays running. No services, firewall, installed runtime or live DB are changed. #>
[CmdletBinding()]
param(
    [string]$InstallationRoot='K:\_proj-26\winbridge',
    [string]$PythonExecutable='C:\Python311\python.exe',
    [switch]$Apply
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'session-runtime.ps1')
if(-not ('WinBridgeTestArchiveV1' -as [type])){Add-Type -LiteralPath (Join-Path $PSScriptRoot 'lib/test-activation-archive-native.cs')}
$root=[IO.Path]::GetFullPath($InstallationRoot).TrimEnd('\')
$archives=Join-Path $root '.winbridge/updater/archives'
$runtime=Join-Path $root 'runtime'
foreach($path in @($root,$archives,$runtime)){Assert-SessionDirectory $path}
if(!(Test-Path -LiteralPath $archives -PathType Container)){throw 'Expected existing updater archive root'}
$locks=@();$pins=@();$guardFile=$null
$oldGuard=$env:WINBRIDGE_ARCHIVES_GUARDED
function Read-JsonCommand([string]$Image,[string[]]$Arguments){
    $raw=& $Image @Arguments
    if($LASTEXITCODE -ne 0){throw ('Readonly verification failed: '+$Arguments[-1])}
    return ($raw -join "`n")|ConvertFrom-Json
}
try{
    # Archive writers/maintenance must honor this lock. The updater owner lock
    # prevents a concurrent installation while its coherent recovery kit is read.
    $locks += [IO.File]::Open(($archives+'.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $locks += [IO.File]::Open((Join-Path $runtime 'update-state/owner.lock'),[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    $chain=[Collections.Generic.List[string]]::new();$node=$archives
    while($node){$chain.Add($node);$node=[IO.Path]::GetDirectoryName($node)}
    for($i=$chain.Count-1;$i -ge 0;$i--){$pins += [WinBridgeTestArchiveV1]::PinDirectory($chain[$i])}
    $pins += [WinBridgeTestArchiveV1]::PinDirectory($runtime)
    foreach($name in @('winbridge-worker.exe','winbridge-fixture.exe','winbridge-desktop.exe','winbridge-update.exe','winbridge-installed-set.json','winbridge-worker.local.json','winbridge-update.local.json','winbridge-desktop.local.json')){
        $path=Join-Path $runtime $name;Assert-SessionFile $path
        if(Test-Path -LiteralPath $path){
            $share=if($name.EndsWith('.exe')){[IO.FileShare]::Read -bor [IO.FileShare]::Delete}else{[IO.FileShare]::Read}
            $pins += [IO.File]::Open($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,$share)
        }
    }
    $worker=Join-Path $runtime 'winbridge-worker.exe';$config=Join-Path $runtime 'winbridge-worker.local.json'
    $verified=Read-JsonCommand $worker @('--config',$config,'verify-runtime')
    $connected=Read-JsonCommand $worker @('--config',$config,'info')
    if($verified.kind -cne 'worker_runtime_verification' -or -not $verified.readOnly -or
       $connected.kind -cne 'info' -or $connected.info.build.buildId -cne $verified.identity.descriptor.build.buildId){throw 'Live worker differs from verified installed set'}
    foreach($field in @('maintenanceError','journalRecoveryRequired','resourceRecovery')){
        $property=$connected.info.PSObject.Properties[$field]
        if($property -and $null -ne $property.Value){throw ('Live worker requires recovery: '+$field)}
    }
    $children=@(Get-ChildItem -LiteralPath $archives -Force)
    $protected=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    foreach($process in @(Get-CimInstance Win32_Process)){
        if(-not $process.ExecutablePath -and $process.Name -in @('winbridge-worker.exe','winbridge-update.exe','winbridge-desktop.exe','winbridge-test-launcher.exe')){throw 'A WinBridge process cannot be identified; preserve archives'}
        foreach($entry in $children){
            $prefix=$entry.FullName.Replace('/','\')
            $image=([string]$process.ExecutablePath).Replace('\\?\','').Replace('/','\')
            $command=([string]$process.CommandLine).Replace('\\?\','').Replace('/','\')
            if($image.Equals($prefix,[StringComparison]::OrdinalIgnoreCase) -or
               $image.StartsWith($prefix+'\',[StringComparison]::OrdinalIgnoreCase) -or
               ($command -match ([regex]::Escape($prefix)+'(?:[\\"\s]|$)'))){[void]$protected.Add($entry.Name)}
        }
    }
    # Also retain paths referenced by the current TEST configs, even while stopped.
    foreach($directory in @('runtime','runtime-test','runtime-test-204','runtime-test-205')){
        foreach($name in @('winbridge-worker.local.json','winbridge-update.local.json','winbridge-desktop.local.json')){
            $path=Join-Path (Join-Path $root $directory) $name
            if(!(Test-Path -LiteralPath $path)){continue}
            Assert-SessionFile $path
            $text=[IO.File]::ReadAllText($path).Replace('\\','\').Replace('/','\')
            foreach($entry in $children){if($text.IndexOf($entry.FullName,[StringComparison]::OrdinalIgnoreCase) -ge 0){[void]$protected.Add($entry.Name)}}
        }
    }
    $guardFile=Join-Path (Split-Path $archives -Parent) ('retention-guard-'+[guid]::NewGuid().ToString('N')+'.json')
    [IO.File]::WriteAllText($guardFile,(ConvertTo-Json -InputObject @($protected.GetEnumerator() | ForEach-Object { $_ }) -Compress))
    $env:WINBRIDGE_ARCHIVES_GUARDED='1'
    $arguments=@('-I','-S','-X','utf8',(Join-Path $PSScriptRoot 'updater_archive_retention.py'),'--installation-root',$root,'--protected-json',$guardFile)
    if($Apply){$arguments+='--apply'}
    & $PythonExecutable @arguments
    if($LASTEXITCODE -ne 0){throw 'Archive maintenance stopped; inspect retention.json and same accepted task before retrying'}
}finally{
    $env:WINBRIDGE_ARCHIVES_GUARDED=$oldGuard
    if($guardFile -and (Test-Path -LiteralPath $guardFile)){[IO.File]::Delete($guardFile)}
    foreach($pin in $pins){$pin.Dispose()};foreach($lock in $locks){$lock.Dispose()}
}
