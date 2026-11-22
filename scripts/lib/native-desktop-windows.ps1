# Win32 observation of one owned desktop PID. MainWindowHandle can select the
# visible, empty-client single-instance helper instead of the hidden Tauri window.
function Get-NativeDesktopWindows([int]$ProcessId) {
    if (-not ('WinBridge.NativeDesktopWindows' -as [type])) {
        Add-Type @'
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
namespace WinBridge {
 public static class NativeDesktopWindows {
  public delegate bool Visitor(IntPtr window, IntPtr parameter);
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
  [DllImport("user32.dll", SetLastError=true)] static extern bool EnumWindows(Visitor callback,IntPtr parameter);
  [DllImport("user32.dll", SetLastError=true)] static extern uint GetWindowThreadProcessId(IntPtr window,out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window,StringBuilder value,int count);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr window,StringBuilder value,int count);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool SetWindowText(IntPtr window,string title);
  [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr window,int command);
  [DllImport("user32.dll", SetLastError=true)] static extern bool GetWindowRect(IntPtr window,out Rect rect);
  [DllImport("user32.dll", SetLastError=true)] static extern bool GetClientRect(IntPtr window,out Rect rect);
  // Called only after the fixture has started and retained this exact PID.
  public static bool RevealTestWindow(uint wanted, long handle) {
   var window=new IntPtr(handle);
   uint pid;
   var cls=new StringBuilder(256);
   if (GetWindowThreadProcessId(window,out pid)==0 || pid!=wanted ||
       GetClassName(window,cls,cls.Capacity)==0 || cls.ToString()!="Tauri Window" ||
       IsWindowVisible(window)) return false;
   return SetWindowText(window,"WinBridge - TEST: idle CPU") && ShowWindowAsync(window,4);
  }
  public static object[] Read(uint wanted) {
   var rows=new List<object>(); Exception failed=null;
   bool enumerated=EnumWindows((window,parameter)=>{
    uint pid; GetWindowThreadProcessId(window,out pid); if(pid!=wanted)return true;
    var cls=new StringBuilder(512); Rect rect,client;
    if(GetClassName(window,cls,512)==0 || !GetWindowRect(window,out rect) || !GetClientRect(window,out client)) {
     failed=new InvalidOperationException("Owned desktop window observation failed"); return false;
    }
    var title=new StringBuilder(512);
    GetWindowText(window,title,title.Capacity);
    rows.Add(new { handle=window.ToInt64(),windowClass=cls.ToString(),visible=IsWindowVisible(window),
                   title=title.ToString(),
                   width=rect.Right-rect.Left,height=rect.Bottom-rect.Top,
                   clientWidth=client.Right-client.Left,clientHeight=client.Bottom-client.Top }); return true;
   },IntPtr.Zero);
   if(failed!=null)throw failed;
   if(!enumerated)throw new InvalidOperationException("Desktop window enumeration failed");
   return rows.ToArray();
  }
 }
}
'@
    }
    return [WinBridge.NativeDesktopWindows]::Read([uint32]$ProcessId)
}

function Assert-NativeDesktopHidden([object[]]$Windows) {
    # A successful enumeration with no application window cannot prove hidden UI.
    if (@($Windows | Where-Object windowClass -CEQ 'Tauri Window').Count -ne 1) {
        throw 'Expected one hidden Tauri main window'
    }
    foreach ($window in $Windows) {
        if (-not $window.visible) { continue }
        $helper = $window.windowClass -ceq 'Tao Thread Event Target' -or
                  $window.windowClass -cmatch '^local\.winbridge\.desktop\.[0-9a-f]{16}-sic$'
        if (-not $helper -or ($window.clientWidth -gt 0 -and $window.clientHeight -gt 0)) {
            throw 'Owned background desktop contains a visible application window'
        }
    }
}
