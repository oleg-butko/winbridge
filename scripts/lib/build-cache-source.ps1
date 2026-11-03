# Content-preserving source mirror. Only compiler-owned source buffers may change.
# The caller holds the corresponding cache lease through sync, build and verification.
function Sync-ValidationBuildSource {
    param([Parameter(Mandatory)]$Layout,[Parameter(Mandatory)][ValidateSet('tests','runtime')][string]$Role,
          [Parameter(Mandatory)][string]$SourceDirectory,[Parameter(Mandatory)][IO.FileStream]$Lease,[ref]$PinnedFiles)
    if ($Layout.version -eq 0) {return [pscustomobject]@{source=[IO.Path]::GetFullPath($SourceDirectory);copiedFiles=0;reusedFiles=0;legacy=$true}}
    $mirrorTimer=[Diagnostics.Stopwatch]::StartNew()
    Write-Host ('WinBridge compiler mirror: verifying '+$Role+' source inputs')
    $expectedLock=if($Role -eq 'tests'){$Layout.testLock}else{$Layout.candidateLock}
    if ($Lease.SafeFileHandle.IsClosed -or $Lease.SafeFileHandle.IsInvalid -or
        [IO.Path]::GetFullPath($Lease.Name) -ine [IO.Path]::GetFullPath($expectedLock)) {throw 'Original compiler cache lease required for source mirror'}
    $workspace=Join-Path $Layout.root ('workspaces/'+$Role)
    $destination=Join-Path $workspace 'source';$owner=Join-Path $workspace 'workspace.json'
    $source=[IO.Path]::GetFullPath($SourceDirectory);Assert-WorkflowCachePath $source
    $sourcePrefix=$source.TrimEnd('\')+'\';$destinationPrefix=[IO.Path]::GetFullPath($destination).TrimEnd('\')+'\'
    if($sourcePrefix.StartsWith($destinationPrefix,[StringComparison]::OrdinalIgnoreCase) -or $destinationPrefix.StartsWith($sourcePrefix,[StringComparison]::OrdinalIgnoreCase)){throw 'Source and compiler mirror must not overlap'}
    $manifestPath=Join-Path $source 'winbridge-source-manifest.json';Assert-WorkflowCachePath $manifestPath
    if ((Get-Item -LiteralPath $manifestPath).Length -gt 4MB) {throw 'Oversized mirror manifest'}
    $manifest=Get-Content -LiteralPath $manifestPath -Raw|ConvertFrom-Json
    if($manifest.schemaVersion -ne 1 -or $manifest.dirty -or @($manifest.files).Count -gt 16384) {throw 'Clean bounded source manifest required'}
    function Relative-CacheSourcePath([string]$Name) {
        if(-not $Name -or $Name.Contains('\') -or $Name -match '[<>:"|?*\x00-\x1f]' -or [IO.Path]::IsPathRooted($Name)) {throw 'Unsafe compiler source path'}
        foreach($part in $Name.Split('/')) {
            if($part -in @('','.','..') -or $part.EndsWith('.') -or $part.EndsWith(' ') -or $part -match '^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(\.|$)') {throw 'Unsafe compiler source component'}
        }
        return $Name
    }
    $desired=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $entries=@($manifest.files)+@([pscustomobject]@{path='winbridge-source-manifest.json';bytes=(Get-Item -LiteralPath $manifestPath).Length;sha256=(Get-FileHash -LiteralPath $manifestPath -Algorithm SHA256).Hash.ToLowerInvariant()})
    foreach($entry in $entries) {
        $name=Relative-CacheSourcePath $entry.path
        if(-not $desired.Add($name) -or $entry.sha256 -cnotmatch '^[0-9a-f]{64}$' -or $entry.bytes -lt 0 -or $entry.bytes -gt 128MB) {throw 'Conflicting compiler source manifest'}
        $path=Join-Path $source $name;Assert-WorkflowCachePath $path
        if((Get-Item -LiteralPath $path).Length -ne $entry.bytes -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256) {throw 'Source changed before compiler mirror'}
    }
    $sourceVerifyMs=$mirrorTimer.ElapsedMilliseconds
    Write-Host ('WinBridge compiler mirror: source verified in '+$sourceVerifyMs+'ms; checking owned workspace')
    Assert-WorkflowCachePath $workspace
    $refreshTimestamps=$false
    if(-not (Test-Path -LiteralPath $owner)) {
        if((Test-Path -LiteralPath $workspace) -and @(Get-ChildItem -LiteralPath $workspace -Force).Count) {throw 'Unowned compiler workspace preserved'}
        [void][IO.Directory]::CreateDirectory($workspace)
        $old=@()
    } else {
        Assert-WorkflowCachePath $owner
        if((Get-Item -LiteralPath $owner).Length -gt 4MB) {throw 'Oversized compiler workspace marker'}
        $saved=Get-Content -LiteralPath $owner -Raw|ConvertFrom-Json
        if($saved.schemaVersion -notin @(1,2) -or $saved.kind -cne 'winbridge_compiler_source_mirror' -or $saved.role -cne $Role) {throw 'Compiler workspace owner differs'}
        $refreshTimestamps=$saved.schemaVersion -eq 1
        $old=@($saved.managedFiles|ForEach-Object {Relative-CacheSourcePath $_})
    }
    $known=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    foreach($name in @($old)+@($desired)) {[void]$known.Add($name)}
    # Preserve unknown data and refuse links before descending, including a crash
    # during an earlier sync. The union receipt owns every name before mutation.
    if(Test-Path -LiteralPath $destination) {
        Assert-WorkflowCachePath $destination
        $pending=[Collections.Generic.Stack[IO.FileSystemInfo]]::new();$pending.Push([IO.DirectoryInfo]::new($destination))
        while($pending.Count) {
            $node=$pending.Pop()
            if($node.Attributes -band [IO.FileAttributes]::ReparsePoint) {throw 'Linked compiler source mirror'}
            if($node -is [IO.DirectoryInfo]) {foreach($child in $node.EnumerateFileSystemInfos()) {$pending.Push($child)}}
            else {
                $relative=[IO.Path]::GetRelativePath($destination,$node.FullName).Replace('\','/')
                if(-not $known.Contains($relative) -and -not $relative.StartsWith('apps/desktop/src-tauri/gen/',[StringComparison]::OrdinalIgnoreCase)){throw 'Unknown compiler workspace file preserved'}
            }
        }
    }
    $receiptVersion=if($refreshTimestamps){1}else{2}
    $receipt=@{schemaVersion=$receiptVersion;kind='winbridge_compiler_source_mirror';role=$Role;managedFiles=@($known|Sort-Object)}|ConvertTo-Json -Depth 5
    $receiptTemp=Join-Path $workspace ('state-'+[guid]::NewGuid().ToString('N')+'.pending')
    [IO.File]::WriteAllText($receiptTemp,$receipt,[Text.UTF8Encoding]::new($false));[IO.File]::Move($receiptTemp,$owner,$true)
    [void][IO.Directory]::CreateDirectory($destination)
    foreach($name in $old) {
        if(-not $desired.Contains($name)) {$path=Join-Path $destination $name;Assert-WorkflowCachePath $path;if(Test-Path -LiteralPath $path -PathType Leaf) {[IO.File]::Delete($path)}}
    }
    $copied=0;$reused=0
    foreach($entry in $entries) {
        $from=Join-Path $source $entry.path;$to=Join-Path $destination $entry.path
        Assert-WorkflowCachePath $to
        if(-not $refreshTimestamps -and (Test-Path -LiteralPath $to -PathType Leaf) -and (Get-Item -LiteralPath $to).Length -eq $entry.bytes -and
           (Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash.ToLowerInvariant() -ceq $entry.sha256) {$reused++;continue}
        if(Test-Path -LiteralPath $to -PathType Container) {[IO.Directory]::Delete($to,$false)}
        [void][IO.Directory]::CreateDirectory((Split-Path $to -Parent));Assert-WorkflowCachePath $to
        $temporary=Join-Path $workspace ('copy-'+[guid]::NewGuid().ToString('N')+'.pending')
        [IO.File]::Copy($from,$temporary,$false)
        if((Get-Item -LiteralPath $temporary).Length -ne $entry.bytes -or (Get-FileHash -LiteralPath $temporary -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256) {throw 'Source changed during compiler mirror copy'}
        # Copy preserves ZIP's old/timezone-naive mtime. Changed bytes must be
        # newer than the preceding compiler invocation, never inherit that mtime.
        [IO.File]::SetLastWriteTimeUtc($temporary,[DateTime]::UtcNow)
        [IO.File]::Move($temporary,$to,$true);$copied++
    }
    $synchronizedMs=$mirrorTimer.ElapsedMilliseconds
    Write-Host ('WinBridge compiler mirror: copied='+$copied+' reused='+$reused+'; final verification/pins')
    # Verify complete bytes after synchronization; timestamp reuse is an
    # optimization, never a substitute for content verification.
    foreach($entry in $entries) {$path=Join-Path $destination $entry.path;Assert-WorkflowCachePath $path;if((Get-Item -LiteralPath $path).Length -ne $entry.bytes -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256) {throw 'Compiler mirror differs after synchronization'}}
    if ($null -ne $PinnedFiles) {
        if(-not ('WinBridgeCompilerSourcePinsV1' -as [type])) {Add-Type -Path (Join-Path $PSScriptRoot 'build-cache-source-native.cs')}
        $pins=[Collections.Generic.List[IDisposable]]::new()
        try {
            $chain=[Collections.Generic.List[string]]::new();$node=$destination
            while($node){$chain.Add($node);$node=[IO.Path]::GetDirectoryName($node)}
            for($i=$chain.Count-1;$i -ge 0;$i--){$pins.Add([WinBridgeCompilerSourcePinsV1]::Directory($chain[$i]))}
            foreach($entry in $entries){$pins.Add([WinBridgeCompilerSourcePinsV1]::File((Join-Path $destination $entry.path)))}
            foreach($entry in $entries){if((Get-FileHash -LiteralPath (Join-Path $destination $entry.path) -Algorithm SHA256).Hash.ToLowerInvariant() -cne $entry.sha256){throw 'Compiler source changed while pinning'}}
            $PinnedFiles.Value=$pins
        } catch {foreach($pin in $pins){$pin.Dispose()};throw}
    }
    if($refreshTimestamps){
        # Publish v2 only after complete repair; an interrupted repair stays v1.
        $receipt=@{schemaVersion=2;kind='winbridge_compiler_source_mirror';role=$Role;managedFiles=@($known|Sort-Object)}|ConvertTo-Json -Depth 5
        $receiptTemp=Join-Path $workspace ('state-'+[guid]::NewGuid().ToString('N')+'.pending')
        [IO.File]::WriteAllText($receiptTemp,$receipt,[Text.UTF8Encoding]::new($false));[IO.File]::Move($receiptTemp,$owner,$true)
    }
    $mirrorTimer.Stop()
    return [pscustomobject]@{source=$destination;copiedFiles=$copied;reusedFiles=$reused;legacy=$false;elapsedMs=$mirrorTimer.ElapsedMilliseconds;sourceVerifyMs=$sourceVerifyMs;workspaceSyncMs=($synchronizedMs-$sourceVerifyMs);finalVerificationAndPinsMs=($mirrorTimer.ElapsedMilliseconds-$synchronizedMs)}
}
