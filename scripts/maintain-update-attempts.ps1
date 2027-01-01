<# Preview by default. Only release obsolete workspaces in the selected update directory. #>
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('runtime-test-205','runtime-test-204','runtime-test','runtime')][string]$Slot,
 [guid]$PreserveUpdateId=[guid]::Empty,
 [switch]$Apply
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\session-runtime.ps1"
if(-not ('WinBridgeTestArchiveV1' -as [type])){
 Add-Type -LiteralPath "$PSScriptRoot\lib\test-activation-archive-native.cs"
}
$root='K:\_proj-26\winbridge'
$runtime="$root\$Slot"
$guard=$env:WINBRIDGE_ATTEMPTS_GUARDED
$pins=@()
try {
 foreach($directory in @('K:\','K:\_proj-26',$root,$runtime,"$runtime\update","$runtime\update-state","$runtime\state")){
  Assert-SessionDirectory $directory
  $pins += [WinBridgeTestArchiveV1]::PinDirectory($directory)
 }
 $lock="$runtime\update-state\owner.lock"
 Assert-SessionFile $lock
 $pins += [IO.File]::Open($lock,'Open','ReadWrite','None')
 $protected=[Collections.Generic.HashSet[string]]::new()
 if($PreserveUpdateId -ne [guid]::Empty){[void]$protected.Add($PreserveUpdateId.ToString())}
 function Protect-References([string]$Text){
  foreach($id in [regex]::Matches($Text,'(?i)[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}')){
   [void]$protected.Add($id.Value.ToLowerInvariant())
  }
 }
 foreach($process in Get-CimInstance Win32_Process){
  if(!$process.ExecutablePath -and $process.Name -like 'winbridge-*.exe'){
   $live=Get-Process -Id $process.ProcessId -ErrorAction SilentlyContinue
   if(!$live){continue}
   if(!$live.Path){throw "Unidentified WinBridge process $($process.Name) $($process.ProcessId)"}
   Protect-References $live.Path
  }
  Protect-References ([string]$process.ExecutablePath)
  Protect-References ([string]$process.CommandLine)
 }
 foreach($dir in @('runtime','runtime-test','runtime-test-204','runtime-test-205')){
  $path="$root\$dir"
  Assert-SessionDirectory $path
  if(!(Test-Path -LiteralPath $path)){continue}
  foreach($config in Get-ChildItem -LiteralPath $path -Force -File -Filter '*.json'){
   Assert-SessionFile $config.FullName
   Protect-References ([IO.File]::ReadAllText($config.FullName))
  }
 }
 foreach($path in @("$runtime\state","$runtime\update-state","$root\.winbridge\updater\test-launcher-205","$root\.winbridge\updater\test-launcher-204")){
  Assert-SessionDirectory $path
  if(!(Test-Path -LiteralPath $path)){continue}
  foreach($file in Get-ChildItem -LiteralPath $path -Force -File -Filter '*.json'){
   # The worker moves its live guard to a historical receipt after completion/rollback.
   # Preserve the receipt itself without pinning a disposable payload indefinitely.
   if($path -eq "$runtime\state" -and
      $file.Name -match '^worker-update-guard\.(completed|rollback)-[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}\.json$'){continue}
   Assert-SessionFile $file.FullName
   Protect-References ([IO.File]::ReadAllText($file.FullName))
  }
 }
 $env:WINBRIDGE_ATTEMPTS_GUARDED=$runtime
 $arguments=@('-I','-S','-X','utf8',"$PSScriptRoot\update_attempt_retention.py",$runtime)
 if($Apply){$arguments+='--apply'}
 $ids=ConvertTo-Json -InputObject @($protected) -Compress
 $ids | & C:\Python311\python.exe @arguments
 if($LASTEXITCODE){throw 'Attempt maintenance failed. Inspect output before continuing.'}
}finally{
 $env:WINBRIDGE_ATTEMPTS_GUARDED=$guard
 foreach($pin in $pins){$pin.Dispose()}
}
