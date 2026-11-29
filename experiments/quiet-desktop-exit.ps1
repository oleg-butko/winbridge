# Experiment: invoke the existing save-and-quit UI action. No kill/fallback.
param([int]$DesktopProcessId,[string]$ExpectedBirth,[switch]$Close,[switch]$ShowMinimized)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class WBQuietWindow {
 public delegate bool Callback(IntPtr h,IntPtr p);
 [DllImport("user32.dll")]public static extern bool EnumWindows(Callback cb,IntPtr p);
 [DllImport("user32.dll")]public static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")]public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")]public static extern bool IsIconic(IntPtr h);
 [DllImport("user32.dll")]public static extern bool ShowWindowAsync(IntPtr h,int mode);
 [DllImport("user32.dll")]public static extern IntPtr GetForegroundWindow();
 public struct Rect {public int left,top,right,bottom;}
 public static IntPtr[] MainWindows(uint id) {
  var list=new List<IntPtr>();EnumWindows((h,p)=>{uint owner;GetWindowThreadProcessId(h,out owner);if(owner==id){var t=new StringBuilder(256);GetWindowText(h,t,256);if(t.ToString()=="WinBridge")list.Add(h);}return true;},IntPtr.Zero);return list.ToArray();
 }
}
'@
$process=Get-Process -Id $DesktopProcessId
try {
 if($process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $ExpectedBirth -or $process.Path -ine 'K:\_proj-26\winbridge\runtime\winbridge-desktop.exe'){throw 'Exact installed Desktop differs'}
 $foreground=[WBQuietWindow]::GetForegroundWindow().ToInt64()
 $windows=@([WBQuietWindow]::MainWindows($DesktopProcessId));$rows=@();$candidates=@()
 foreach($handle in $windows){
  $rect=New-Object WBQuietWindow+Rect;[void][WBQuietWindow]::GetWindowRect($handle,[ref]$rect)
  if(($rect.right-$rect.left) -lt 200 -or ($rect.bottom-$rect.top) -lt 150){continue}
  if($ShowMinimized){[void][WBQuietWindow]::ShowWindowAsync($handle,7);Start-Sleep -Milliseconds 500}
  $root=[System.Windows.Automation.AutomationElement]::FromHandle($handle)
  $condition=New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ControlTypeProperty,[System.Windows.Automation.ControlType]::Button)
  $buttons=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,$condition)
  $matches=@();foreach($button in $buttons){if($button.Current.Name -ceq 'Завершить интерфейс'){$matches+=@($button);$candidates+=@($button)}}
  $rows+=@(@{handle=$handle.ToInt64();visible=[WBQuietWindow]::IsWindowVisible($handle);minimized=[WBQuietWindow]::IsIconic($handle);buttons=$buttons.Count;quitButtons=$matches.Count})
 }
 $invoked=$false;$exitCode=$null
 if($Close){
  if($candidates.Count -ne 1 -or -not $candidates[0].Current.IsEnabled){throw 'A unique enabled normal save-and-quit action was not found; Desktop preserved'}
  $pattern=$candidates[0].GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
  $pattern.Invoke();$invoked=$true
  if(-not $process.WaitForExit(30000)){throw 'Normal quit outcome unknown; preserve the same process, never force kill'}
  $exitCode=$process.ExitCode;if($exitCode -ne 0){throw 'Desktop exited with an error'}
 }
 @{experiment='quiet-desktop-save-quit';processId=$DesktopProcessId;birth=$ExpectedBirth;windows=$rows;quitCandidates=$candidates.Count;invoked=$invoked;exitCode=$exitCode;foregroundBefore=$foreground;foregroundAfter=[WBQuietWindow]::GetForegroundWindow().ToInt64();forceKill=$false}|ConvertTo-Json -Depth 8
}finally{$process.Dispose()}
