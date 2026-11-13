<# Real private directory/handle tests only. No Cargo/process/network/runtime/UI.
   Every Windows context is retained, including failures. #>
param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
Add-Type -Path (Join-Path $PSScriptRoot 'lib/build-cache-source-native.cs')
Add-Type -Path (Join-Path $PSScriptRoot 'lib/test-activation-archive-native.cs')
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
public static class WinBridgeCompilerDirectoryProbe {
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
 static extern SafeFileHandle CreateFileW(string path,uint access,uint share,IntPtr security,uint creation,uint flags,IntPtr template);
 public static SafeFileHandle DeleteHandle(string path) {
  var h=CreateFileW(path,0x10000,7,IntPtr.Zero,3,0x02000000,IntPtr.Zero);
  if(h.IsInvalid){int e=Marshal.GetLastWin32Error();h.Dispose();throw new Win32Exception(e);}
  return h;
 }
}
'@
$work=[IO.Path]::GetFullPath($WorkDirectory)
$cwd=[IO.Path]::GetFullPath((Get-Location).Path).TrimEnd('\')+'\'
if(-not $work.StartsWith($cwd,[StringComparison]::OrdinalIgnoreCase)){throw 'Private context must stay inside the registered project cwd'}
[WinBridgeCompilerSourcePinsV1]::CheckPath($work)
if(Test-Path -LiteralPath $work){throw 'Fresh compiler pin context required; preserve previous attempt'}
[void][IO.Directory]::CreateDirectory($work)
$pins=[Collections.Generic.List[IDisposable]]::new();$delete=$null
$report=[ordered]@{schemaVersion=1;kind='compiler_directory_pins';passed=$false;checks=@();checksPassed=0;contextDirectory=$work;runtimeApplied=$false;networkStarted=$false;windowsOpened=$false;error=$null}
function Refuses([scriptblock]$Action){
 $refused=$false;try{& $Action|Out-Null}catch{$refused=$true}
 if(-not $refused){throw 'Directory operation unexpectedly succeeded under the original pin'}
}
try {
 $path=Join-Path $work 'empty';$moved=Join-Path $work 'released-empty'
 [void][IO.Directory]::CreateDirectory($path)
 $pin=[WinBridgeCompilerSourcePinsV1]::Directory($path);$pins.Add($pin)
 $id=[WinBridgeTestArchiveV1]::Identity($pin)
 Refuses {[IO.Directory]::Move($path,$moved)}
 if(-not [IO.Directory]::Exists($path) -or [IO.Directory]::Exists($moved)){throw 'Pinned original name changed'}
 $pin.Dispose();$pins.Clear()
 [IO.Directory]::Move($path,$moved)
 $pin=[WinBridgeCompilerSourcePinsV1]::Directory($moved);$pins.Add($pin)
 if([WinBridgeTestArchiveV1]::Identity($pin) -cne $id){throw 'Released directory changed File ID'}
 $pin.Dispose();$pins.Clear()
 $report.checks+= 'empty-directory-rename-denied-until-release-same-file-id'

 $parent=Join-Path $work 'parent';$leaf=Join-Path $parent 'leaf';$parentMoved=Join-Path $work 'released-parent'
 [void][IO.Directory]::CreateDirectory($leaf)
 foreach($path in @($parent,$leaf)){$pins.Add([WinBridgeCompilerSourcePinsV1]::Directory($path))}
 Refuses {[IO.Directory]::Move($parent,$parentMoved)}
 Refuses {[IO.Directory]::Move($leaf,(Join-Path $work 'displaced-leaf'))}
 [IO.File]::WriteAllText((Join-Path $leaf 'live.txt'),'preserve compiler child bytes')
 foreach($pin in $pins){$pin.Dispose()};$pins.Clear()
 [IO.Directory]::Move($parent,$parentMoved)
 if([IO.File]::ReadAllText((Join-Path $parentMoved 'leaf/live.txt')) -cne 'preserve compiler child bytes'){throw 'Child bytes changed'}
 $report.checks+='ancestor-names-retained-child-writes-allowed'

 $path=Join-Path $work 'foreign-delete';[void][IO.Directory]::CreateDirectory($path)
 $delete=[WinBridgeCompilerDirectoryProbe]::DeleteHandle($path)
 Refuses {$unexpected=[WinBridgeCompilerSourcePinsV1]::Directory($path);$unexpected.Dispose()}
 $delete.Dispose();$delete=$null
 $pin=[WinBridgeCompilerSourcePinsV1]::Directory($path);$pins.Add($pin)
 $report.checks+='preexisting-delete-handle-refuses-false-pin'
 $report.checksPassed=$report.checks.Count;$report.passed=$true
}catch{$report.error=$_.Exception.Message}
finally {
 foreach($pin in $pins){$pin.Dispose()};if($null -ne $delete){$delete.Dispose()}
 $json=$report|ConvertTo-Json -Depth 5 -Compress
 $stream=[IO.File]::Open((Join-Path $work 'report.json'),[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
 try{$bytes=[Text.UTF8Encoding]::new($false).GetBytes($json);$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}finally{$stream.Dispose()}
 Write-Output ('COMPILER_DIRECTORY_PINS '+$json)
}
if(-not $report.passed){exit 1}
