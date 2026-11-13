using System;
using System.IO;
using System.Runtime.InteropServices;
using System.ComponentModel;
using Microsoft.Win32.SafeHandles;

public static class WinBridgeCompilerSourcePinsV1 {
    // Thousands of PowerShell Get-Item/Test-Path calls dominated mirror setup.
    // Keep every ancestor check, using the same native filesystem metadata
    // through .NET without a cmdlet pipeline per component.
    public static void CheckPath(string path) {
        path=Path.GetFullPath(path);
        while(!String.IsNullOrEmpty(path)) {
            try {
                var attributes=System.IO.File.GetAttributes(path);
                if((attributes&FileAttributes.ReparsePoint)!=0)
                    throw new IOException("Refusing linked build cache");
            } catch(FileNotFoundException) {
            } catch(DirectoryNotFoundException) {
            }
            path=Path.GetDirectoryName(path);
        }
    }
    [StructLayout(LayoutKind.Sequential)] struct Info {
        public uint Attributes, CreationLow, CreationHigh, AccessLow, AccessHigh,
            WriteLow, WriteHigh, Volume, SizeHigh, SizeLow, Links, IndexHigh, IndexLow;
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]
    static extern SafeFileHandle CreateFileW(string path,uint access,uint share,IntPtr security,uint creation,uint flags,IntPtr template);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool GetFileInformationByHandle(SafeFileHandle handle,out Info info);
    static SafeFileHandle Open(string path,bool directory) {
        path=Path.GetFullPath(path);
        if(!path.StartsWith(@"\\?\",StringComparison.Ordinal)) path=@"\\?\"+path;
        // LIST_DIRECTORY participates in sharing; attributes-only (0x80)
        // cannot retain the directory name against a concurrent DELETE open.
        var handle=CreateFileW(path,directory?0x81u:0x80000000u,directory?3u:1u,IntPtr.Zero,3,0x00200000u|(directory?0x02000000u:0u),IntPtr.Zero);
        try {
            if(handle.IsInvalid) throw new Win32Exception();
            Info info;
            if(!GetFileInformationByHandle(handle,out info)) throw new Win32Exception();
            if((info.Attributes&0x400)!=0 || ((info.Attributes&0x10)!=0)!=directory || (!directory && info.Links!=1)) throw new IOException("Linked or changed compiler source refused");
            return handle;
        } catch {handle.Dispose();throw;}
    }
    public static IDisposable Directory(string path) {return Open(path,true);}
    public static FileStream File(string path) {
        var handle=Open(path,false);
        try {return new FileStream(handle,FileAccess.Read);}catch{handle.Dispose();throw;}
    }
}
