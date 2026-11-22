param(
    [Parameter(Mandatory)][int]$OwnedProcessId,
    [Parameter(Mandatory)][ValidateSet('hidden','visible','reveal')][string]$Action
)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
. (Join-Path $PSScriptRoot 'native-desktop-windows.ps1')
$windows=@(Get-NativeDesktopWindows $OwnedProcessId)
$main=@($windows | Where-Object windowClass -CEQ 'Tauri Window')
if($main.Count -ne 1){throw 'Expected one Tauri window for the owned Desktop'}
if($Action -cne 'visible'){
    Assert-NativeDesktopHidden -Windows $windows
    if($Action -ceq 'reveal' -and -not [WinBridge.NativeDesktopWindows]::RevealTestWindow(
        [uint32]$OwnedProcessId,[long]$main[0].handle)){
        throw 'The owned Desktop could not be marked and revealed'
    }
} elseif(!$main[0].visible -or $main[0].title -cne 'WinBridge - TEST: idle CPU'){
    throw 'Owned Desktop is missing its visible TEST title'
}
@{pid=$OwnedProcessId;handle=$main[0].handle;visible=$main[0].visible;title=$main[0].title} |
    ConvertTo-Json -Compress
