<# Build/test cache measurements only. No serve, installation, network or GUI. #>
param(
    [Parameter(Mandatory)][string]$SourceDirectory,
    [Parameter(Mandatory)][string]$ReportDirectory,
    [string]$CacheRoot='K:\_proj-26\winbridge\cache\validation-v1',
    [switch]$Desktop,
    [switch]$KeepQueryCopies,
    [switch]$ParallelTests,
    [ValidateSet('runtime-replacement','supervisor-abort','journal-wal')][string]$FocusGroup='runtime-replacement',
    [Alias('Phase')][ValidateSet('updater-dev','full','build-cache-desktop','focus')][string]$Mode='updater-dev'
)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
$PSNativeCommandUseErrorActionPreference=$false
. (Join-Path $PSScriptRoot 'lib/build-cache.ps1')
. (Join-Path $PSScriptRoot 'lib/update-build-profile.ps1')
. (Join-Path $PSScriptRoot 'lib/validation-storage.ps1')
. (Join-Path $PSScriptRoot 'lib/measure-libtest.ps1')
. (Join-Path $PSScriptRoot 'lib/prebuilt-test-pair.ps1')
$profiles=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'updater-check-profiles.json') -Raw|ConvertFrom-Json
$profileMode=if($Mode -ceq 'build-cache-desktop'){'full'}elseif($Mode -ceq 'focus'){'updater-dev'}else{$Mode}
$profile=$profiles.modes.$profileMode
if($Mode -ceq 'updater-dev' -and $Desktop){throw 'Choose -Mode full for desktop validation'}
if($ParallelTests -and $Mode -cne 'updater-dev'){throw 'ParallelTests is only for updater-dev'}
if($Mode -ceq 'focus' -and ($Desktop -or $KeepQueryCopies)){throw 'Focus cannot run Desktop or retain query copies'}
$Desktop=[bool]$profile.desktop
Write-Output ('WinBridge validation mode: '+$Mode+'; no runtime installation; full Main33 not executed')
foreach($path in @($SourceDirectory,$ReportDirectory)){Assert-WorkflowCachePath $path}
if(Test-Path -LiteralPath $ReportDirectory){throw 'Fresh compiler experiment report directory required'}
[void][IO.Directory]::CreateDirectory($ReportDirectory)
$report=[ordered]@{schemaVersion=1;kind='compiler_cache_native_measurement';platform='windows';measurementPhase=$Mode;validationMode=$Mode;endToEndUpdateValidated=$false;components=$profile.components;passed=$false;runtimeApplied=$false;windowsOpened=$false;networkStarted=$false;commands=@();storage=@{availableBytesBefore=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($SourceDirectory)).AvailableFreeSpace};error=$null}
if($ParallelTests){$report.parallelTests=$true}
$queryDirectory = Join-Path (Split-Path ([IO.Path]::GetFullPath($ReportDirectory)) -Parent) 'artifact-query'
$queryHashes = @{}
$leases=@();$pins=@();$location=Get-Location
$oldIncremental=$env:CARGO_INCREMENTAL;$oldTarget=$env:CARGO_TARGET_DIR
function Measure-Cargo([string]$Name,[string[]]$CargoArguments) {
    $available=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($SourceDirectory)).AvailableFreeSpace
    if($available -lt 6GB){$report.blockedBefore=$Name;$report.availableBytesAtBlock=$available;throw ('Less than 6 GiB free before '+$Name+'; no next stage started')}
    Write-Output ('Compiler experiment: '+$Name+' starting')
    Write-Output ('cargo '+($CargoArguments -join ' '))
    $stdout=Join-Path $ReportDirectory ($Name+'.jsonl');$stderr=Join-Path $ReportDirectory ($Name+'.log')
    $started=[DateTime]::UtcNow.ToString('o');$timer=[Diagnostics.Stopwatch]::StartNew()
    $testArrival=$null
    if($Name -cin @('updater-unit-tests','worker-update-control')){
        $measured=Invoke-LoggedLibtest -Name $Name -Executable 'cargo.exe' -Arguments $CargoArguments -ReportDirectory $ReportDirectory
        $testArrival=$measured.testArrival;$code=$measured.exitCode
    } else {
        & cargo.exe @CargoArguments 1> $stdout 2> $stderr
        $code=$LASTEXITCODE
    }
    $timer.Stop();$rebuilt=@();$fresh=0
    foreach($line in [IO.File]::ReadLines($stdout)) {
        if(-not $line.StartsWith('{')){continue}
        try{$value=$line|ConvertFrom-Json}catch{continue}
        if($value.PSObject.Properties.Name -contains 'reason' -and $value.reason -ceq 'compiler-artifact'){
            if($value.fresh){$fresh++}else{$rebuilt+=@{package=$value.package_id;target=$value.target.name;kind=$value.target.kind}}
        }
    }
    $command=@{name=$Name;executable='cargo.exe';arguments=$CargoArguments;exitCode=$code;startedAt=$started;elapsedMs=$timer.ElapsedMilliseconds;availableBytesBefore=$available;availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($SourceDirectory)).AvailableFreeSpace;freshArtifacts=$fresh;rebuiltArtifacts=$rebuilt;stdout=([IO.Path]::GetFileName($stdout));stderr=([IO.Path]::GetFileName($stderr))}
    if($null -ne $testArrival){$command.testArrival=$testArrival}
    $report.commands+= $command
    Write-Output ('Compiler experiment: '+$Name+' elapsedMs='+$timer.ElapsedMilliseconds+' rebuilt='+$rebuilt.Count+' exit='+$code)
    if($code -eq 0 -and $CargoArguments[0] -ceq 'test' -and $CargoArguments -cnotcontains '--no-run'){
        $summary=[regex]::Matches([IO.File]::ReadAllText($stdout),'test result: ok\. ([0-9]+) passed; 0 failed;')
        if($summary.Count -ne 1 -or [int]$summary[0].Groups[1].Value -eq 0){throw ('No positive exact test summary: '+$Name)}
    }
    if($code -ne 0){Get-Content -LiteralPath $stderr -Tail 35|Write-Output;Get-Content -LiteralPath $stdout -Tail 8|Write-Output;throw ('Compiler experiment failed: '+$Name)}
    if($Name -ceq 'warm-workspace-build' -and $rebuilt.Count){throw 'Unchanged source unexpectedly rebuilt'}
}
function Get-DesktopQuerySnapshot([string]$Directory) {
    $rows=@();$pending=[Collections.Generic.Stack[string]]::new();$pending.Push($Directory)
    while($pending.Count){
        $queryPart=$pending.Pop()
        foreach($item in Get-ChildItem -LiteralPath $queryPart -Force){
            if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked query effect preserved'}
            $row=[ordered]@{path=[IO.Path]::GetRelativePath($Directory,$item.FullName);kind='file';bytes=0;sha256=$null}
            if($item.PSIsContainer){$row.kind='directory';$pending.Push($item.FullName)}
            else{$row.bytes=$item.Length;$row.sha256=(Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
            $rows+=,$row
        }
    }
    return @($rows|Sort-Object -Property path)
}
function Query-CompilerImage([string]$Role,[string]$Image) {
    $name = $Role + '.exe'
    $copy = Join-Path $queryDirectory $name
    $expected=(Get-FileHash -LiteralPath $Image -Algorithm SHA256).Hash.ToLowerInvariant()
    # Cargo outputs may be hardlinks. Query an independent create-only copy,
    # using the existing bounded Job/pipe reader for GUI and console images.
    [IO.File]::Copy($Image,$copy,$false)
    if((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant() -cne $expected){throw 'Compiler image changed during query copy'}
    $helper=Join-Path $layout.testTarget 'debug/winbridge-update.exe'
    $text=& $helper artifact-query $copy $Role
    if($LASTEXITCODE -ne 0){throw ('Artifact query failed: '+$Role)}
    $query=($text -join "`n")|ConvertFrom-Json
    if($query.cleanupVerified -ne $true -or $query.readOnly -ne $true -or $query.image.sha256 -cne $expected){throw 'Incomplete compiler image query/cleanup'}
    $queryHashes.Add($name, $expected)
    return $query
}
try {
    if($env:OS -cne 'Windows_NT' -or $report.storage.availableBytesBefore -lt 6GB){throw 'Windows and 6 GiB free required'}
    $layout=Get-ValidationCompilerCacheLayout -Root $CacheRoot -Initialize
    foreach($path in @($layout.testLock,$layout.candidateLock)){$leases+=,[IO.File]::Open($path,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)}
    $report.cacheRoot=$layout.root
    $report.compilerSourceMirror=Sync-ValidationBuildSource -Layout $layout -Role tests -SourceDirectory $SourceDirectory -Lease $leases[0] -PinnedFiles ([ref]$pins)
    Set-Location -LiteralPath $report.compilerSourceMirror.source
    $env:CARGO_INCREMENTAL='0';$env:CARGO_TARGET_DIR=$layout.testTarget
    if($Mode -ceq 'focus'){
        $report.components=@('updater')
        $report.releaseValidated=$false
        $catalogPath=Join-Path $report.compilerSourceMirror.source 'scripts/updater-focus-catalog.json'
        $report.catalogSha256=(Get-FileHash -LiteralPath $catalogPath -Algorithm SHA256).Hash.ToLowerInvariant()
        $report.manifestSha256=(Get-FileHash -LiteralPath (Join-Path $SourceDirectory 'winbridge-source-manifest.json') -Algorithm SHA256).Hash.ToLowerInvariant()
        $catalog=Get-Content -LiteralPath $catalogPath -Raw | ConvertFrom-Json
        $group=$catalog.groups.$FocusGroup
        $tests=@($group.common)+@($group.windows)
        $suite=@($profile.tests | Where-Object { $_.name -ceq 'updater-unit-tests' })
        if($catalog.schemaVersion -ne 1 -or $group.suite -cne 'updater-unit-tests' -or
           $group.requires.Count -ne 0 -or $suite.Count -ne 1 -or $tests.Count -eq 0 -or
           @($tests | Where-Object { $_ -cnotmatch '^\w+(?:::\w+)+$' }).Count){
            throw 'Unsupported focus catalog'
        }
        $arguments=@($suite[0].arguments)+@('--message-format=json','--','--exact','--format=pretty','--test-threads=1')+$tests
        Measure-Cargo $FocusGroup $arguments
        $passes=@(Get-Content -LiteralPath (Join-Path $ReportDirectory "$FocusGroup.jsonl") |
            Where-Object { $_.StartsWith('test ') -and -not $_.StartsWith('test result:') })
        if($passes.Count -ne $tests.Count){throw 'Wrong focus test count'}
        foreach($name in $tests){
            if(@($passes -ceq "test $name ... ok").Count -ne 1){throw "Missing or duplicate focus pass: $name"}
        }
        $report.passed=$true
        return
    }
    $build=@($profile.build)+@('--message-format=json')
    $buildName=if($Mode -ceq 'updater-dev'){'component-build'}else{'initial-workspace-build'}
    Measure-Cargo $buildName $build
    if($Mode -cne 'updater-dev'){Measure-Cargo 'warm-workspace-build' $build}
    Assert-WorkflowCachePath $queryDirectory
    New-Item -ItemType Directory -Path $queryDirectory | Out-Null
    $report.artifactQueryCopies = @{ status = 'retained'; reason = 'validation-incomplete' }
    $report.artifacts=@()
    foreach($role in @('worker','updater','fixture')){
        $name=if($role -ceq 'worker'){'winbridge-worker.exe'}elseif($role -ceq 'fixture'){'winbridge-fixture.exe'}else{'winbridge-update.exe'}
        $image=Join-Path $layout.testTarget ('debug/'+$name)
        $query=Query-CompilerImage $role $image
        $descriptor=$query.descriptor
        $manifestHash=(Get-FileHash -LiteralPath (Join-Path $SourceDirectory 'winbridge-source-manifest.json') -Algorithm SHA256).Hash.ToLowerInvariant()
        $report.artifacts+=@{image=$image;descriptor=$descriptor;query=$query;sha256=(Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()}
        if($descriptor.role -cne $role -or $descriptor.build.sourceDirty -or $descriptor.build.sourceManifestSha256 -cne $manifestHash){throw 'Executable source identity differs'}
    }
    if($Mode -ceq 'build-cache-desktop'){
      Measure-Cargo 'updater-cache-guards' @('test','-p','winbridge-update','--features','bundled-sqlite','--lib','build_cache::tests','--locked','--offline','--message-format=json','--','--test-threads=1','--nocapture')
    } else {
      $pairDone=$false
      foreach($test in $profile.tests){
        if($ParallelTests -and $test.name -cin @('updater-unit-tests','worker-update-control')){
          if(-not $pairDone){Measure-PrebuiltTestPair;$pairDone=$true}
          continue
        }
        if(($test.PSObject.Properties.Name -ccontains 'platforms') -and $test.platforms -cnotcontains 'windows'){continue}
        $arguments=@($test.arguments)+@('--message-format=json')
        if($arguments -cnotcontains '--no-run'){$arguments+=@('--','--test-threads=1')}
        Measure-Cargo $test.name $arguments
      }
    }
    if($Desktop){
        $arguments=@(Get-UpdateDesktopBuildArguments -TargetDirectory $layout.desktopTarget -NativeValidation)+@('--message-format=json')
        Measure-Cargo 'desktop-build' $arguments
        Measure-Cargo 'desktop-warm-build' $arguments
        $image=Join-Path $layout.desktopTarget 'release/winbridge-desktop.exe'
        $query=Query-CompilerImage 'desktop' $image
        $descriptor=$query.descriptor
        if($descriptor.role -cne 'desktop' -or $descriptor.build.sourceDirty -or $descriptor.build.sourceManifestSha256 -cne $manifestHash){throw 'Desktop source identity differs'}
        $report.artifacts+=@{image=$image;descriptor=$descriptor;query=$query;sha256=(Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash.ToLowerInvariant()}
        if ($profile.PSObject.Properties.Name -ccontains 'desktopLifecycleSupport') {
            $copy=Join-Path $queryDirectory 'desktop.exe'
            $helper=Join-Path $layout.testTarget 'debug/winbridge-update.exe'
            $trap=[Text.UTF8Encoding]::new($false).GetBytes('{invalid WinBridge readonly-query trap}')
            $trapHash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($trap))
            foreach($name in @('winbridge-desktop.local.json','winbridge-worker.local.json','winbridge-desktop-state.local.json')){
                $file=[IO.File]::Open((Join-Path $queryDirectory $name),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
                try{$file.Write($trap,0,$trap.Length);$file.Flush($true)}finally{$file.Dispose()}
                $queryHashes.Add($name, $trapHash)
            }
            $before=@(Get-DesktopQuerySnapshot $queryDirectory)
            if ($profile.PSObject.Properties.Name -ccontains 'desktopBackgroundSupport') {
                $background=& $helper desktop-background-support $copy
                if($LASTEXITCODE -ne 0 -or ($background -join "`n") -cne 'true'){
                    throw 'Compiled Desktop does not advertise background startup'
                }
                $report.desktopBackgroundSupport=$true
            }
            $text=& $helper desktop-support $copy
            if($LASTEXITCODE -ne 0){throw 'Desktop support inspection failed'}
            $support=($text -join "`n")|ConvertFrom-Json
            if($null -eq $support -or $support.readOnly -ne $true -or $support.cleanupVerified -ne $true -or
                $support.journalBound -ne $false -or $support.image.sha256 -cne $query.image.sha256 -or
                $support.support.descriptor.build.buildId -cne $descriptor.build.buildId -or
                $support.support.queryContract -ne $profile.desktopLifecycleSupport.queryContract -or
                $support.support.launchLeaseContract -ne $profile.desktopLifecycleSupport.launchLeaseContract -or
                $support.support.prepareExitContract -ne $profile.desktopLifecycleSupport.prepareExitContract){
                throw 'Desktop support source/contracts/cleanup differs'
            }
            $after=@(Get-DesktopQuerySnapshot $queryDirectory)
            $effects=@{schemaVersion=1;before=$before;after=$after}
            $effectsJson=$effects|ConvertTo-Json -Depth 12 -Compress
            [IO.File]::WriteAllText((Join-Path $ReportDirectory 'desktop-lifecycle-support-effects.json'),$effectsJson,[Text.UTF8Encoding]::new($false))
            if(($before|ConvertTo-Json -Depth 10 -Compress) -cne ($after|ConvertTo-Json -Depth 10 -Compress)){
                throw 'Desktop support query modified its image/config/state directory; evidence preserved'
            }
            $report.desktopLifecycleSupportEffects=$effects
            $report.desktopLifecycleSupport=$support
            [IO.File]::WriteAllText((Join-Path $ReportDirectory 'desktop-lifecycle-support.json'),
                ($text -join "`n"),[Text.UTF8Encoding]::new($false))
        }
    }
    $report.passed=$true
    if ($KeepQueryCopies) {
        $report.artifactQueryCopies = @{ status = 'retained'; reason = 'requested' }
    } else {
        try {
            $removed = Remove-CompilerQueryCopies -Directory $queryDirectory -ExpectedHashes $queryHashes
            $report.artifactQueryCopies = @{ status = 'removed'; files = $removed.files; logicalBytes = $removed.logicalBytes }
        } catch {
            $report.artifactQueryCopies = @{ status = 'incomplete'; error = $_.Exception.Message }
            Write-Warning "Query copy cleanup incomplete. $($_.Exception.Message)"
        }
    }
} catch {$report.error=$_.Exception.Message;Write-Output $report.error}
finally {
    Set-Location -LiteralPath $location
    foreach($pin in $pins){$pin.Dispose()};foreach($lease in $leases){$lease.Dispose()}
    $env:CARGO_INCREMENTAL=$oldIncremental;$env:CARGO_TARGET_DIR=$oldTarget
    $report.storage.availableBytesAfter=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($SourceDirectory)).AvailableFreeSpace
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.json'),($report|ConvertTo-Json -Depth 30),[Text.UTF8Encoding]::new($false))
    $files=@(Get-ChildItem -LiteralPath $ReportDirectory -File|ForEach-Object {@{path=$_.Name;bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    [IO.File]::WriteAllText((Join-Path $ReportDirectory 'report.ready.json'),(@{schemaVersion=1;files=$files}|ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false))
}
if(-not $report.passed){exit 1}
