// Disposable PE probe only. Every admitted process stays suspended, is created
// atomically in its original Job and is retired before another attempt starts.
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class WinBridgeImageSharingProbeV1 {
    [StructLayout(LayoutKind.Sequential)] struct FileInfo {
        public uint Attributes, CreationLow, CreationHigh, AccessLow, AccessHigh,
            WriteLow, WriteHigh, Volume, SizeHigh, SizeLow, Links, IndexHigh, IndexLow;
    }
    [StructLayout(LayoutKind.Sequential)] struct Accounting {
        public long User, Kernel, PeriodUser, PeriodKernel;
        public uint Faults, Total, Active, Terminated;
    }
    [StructLayout(LayoutKind.Sequential)] struct Startup {
        public uint Size;
        public IntPtr Reserved, Desktop, Title;
        public uint X, Y, XSize, YSize, XChars, YChars, Fill, Flags;
        public ushort Show, ReservedSize;
        public IntPtr ReservedBytes, Input, Output, Error;
    }
    [StructLayout(LayoutKind.Sequential)] struct ExtendedStartup {
        public Startup Startup;
        public IntPtr Attributes;
    }
    [StructLayout(LayoutKind.Sequential)] struct ProcessInfo {
        public IntPtr Process, Thread;
        public uint ProcessId, ThreadId;
    }
    [StructLayout(LayoutKind.Sequential)] struct FileTime { public uint Low, High; }
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetFileInformationByHandle(SafeFileHandle file, out FileInfo info);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern SafeFileHandle CreateFileW(string path, uint access, uint share, IntPtr security, uint creation, uint flags, IntPtr template);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern IntPtr CreateJobObjectW(IntPtr security, string name);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool SetInformationJobObject(IntPtr job, int kind, IntPtr info, uint bytes);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool QueryInformationJobObject(IntPtr job, int kind, out Accounting info, uint bytes, IntPtr returned);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, uint flags, ref IntPtr bytes);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool UpdateProcThreadAttribute(IntPtr list, uint flags, UIntPtr attribute, IntPtr value, IntPtr bytes, IntPtr previous, IntPtr returned);
    [DllImport("kernel32.dll")]
    static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern bool CreateProcessW(string image, StringBuilder command, IntPtr processSecurity,
        IntPtr threadSecurity, bool inherit, uint flags, IntPtr environment, string cwd,
        ref ExtendedStartup startup, out ProcessInfo process);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetProcessTimes(IntPtr process, out FileTime creation, out FileTime exit, out FileTime kernel, out FileTime user);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool TerminateJobObject(IntPtr job, uint exitCode);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetExitCodeProcess(IntPtr process, out uint code);
    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr handle);

    public static string Identity(SafeFileHandle file) {
        FileInfo info;
        if (!GetFileInformationByHandle(file, out info)) throw new Win32Exception();
        if ((info.Attributes & 0x410)!=0 || info.Links!=1) throw new InvalidOperationException("Regular single-link image required");
        return info.Volume+":"+info.IndexHigh+":"+info.IndexLow;
    }
    public static string IdentityAtPath(string path) {
        using (var file=CreateFileW(path,0x80,7,IntPtr.Zero,3,0x00200000,IntPtr.Zero)) {
            if (file.IsInvalid) throw new Win32Exception();
            return Identity(file);
        }
    }

    public sealed class Attempt {
        IntPtr job, process, thread;
        bool stopRequested;
        public string JobName { get; private set; }
        public bool ProcessCreated { get; private set; }
        public bool NoProcessCreated { get { return !ProcessCreated; } }
        public int CreateError { get; private set; }
        public uint ProcessId { get; private set; }
        public string Birth { get; private set; }
        public bool AtomicJobMembership { get; private set; }
        public bool CodeResumed { get { return false; } }
        public bool Retired { get; private set; }
        public uint? ExitCode { get; private set; }
        public string Diagnostic { get; private set; }
        public Attempt(string image, string cwd, string jobName) {
            if (IntPtr.Size!=8) throw new InvalidOperationException("64-bit probe required");
            JobName=jobName;
            job=CreateJobObjectW(IntPtr.Zero,jobName);
            if (job==IntPtr.Zero) throw new Win32Exception();
            int createdError=Marshal.GetLastWin32Error();
            if (createdError==183) { CloseHandle(job); job=IntPtr.Zero; throw new InvalidOperationException("Existing Job preserved"); }
            var limits=Marshal.AllocHGlobal(144);
            IntPtr attributes=IntPtr.Zero, values=IntPtr.Zero;
            bool initialized=false;
            try {
                Marshal.Copy(new byte[144],0,limits,144);
                Marshal.WriteInt32(limits,16,0x2000);
                if (!SetInformationJobObject(job,9,limits,144)) throw new Win32Exception();
                IntPtr bytes=IntPtr.Zero;
                InitializeProcThreadAttributeList(IntPtr.Zero,1,0,ref bytes);
                if (bytes.ToInt64()<=0 || bytes.ToInt64()>65536) throw new InvalidOperationException("Invalid attributes size");
                attributes=Marshal.AllocHGlobal(bytes);
                if (!InitializeProcThreadAttributeList(attributes,1,0,ref bytes)) throw new Win32Exception();
                initialized=true;
                values=Marshal.AllocHGlobal(IntPtr.Size);
                Marshal.WriteIntPtr(values,job);
                if (!UpdateProcThreadAttribute(attributes,0,new UIntPtr(0x2000d),values,new IntPtr(IntPtr.Size),IntPtr.Zero,IntPtr.Zero)) throw new Win32Exception();
                var startup=new ExtendedStartup();
                startup.Startup.Size=(uint)Marshal.SizeOf<ExtendedStartup>();
                startup.Attributes=attributes;
                ProcessInfo info;
                // Never ResumeThread. No fixture code, UI, network or state can run.
                ProcessCreated=CreateProcessW(image,new StringBuilder("\""+image+"\" --artifact-info"),
                    IntPtr.Zero,IntPtr.Zero,false,0x08080004,IntPtr.Zero,cwd,ref startup,out info);
                CreateError=ProcessCreated ? 0 : Marshal.GetLastWin32Error();
                if (!ProcessCreated) return;
                process=info.Process; thread=info.Thread; ProcessId=info.ProcessId;
                FileTime creation,exit,kernel,user;
                if (GetProcessTimes(process,out creation,out exit,out kernel,out user))
                    Birth=(((ulong)creation.High<<32)|creation.Low).ToString(System.Globalization.CultureInfo.InvariantCulture);
                else Diagnostic="GetProcessTimes: "+Marshal.GetLastWin32Error();
                bool member;
                AtomicJobMembership=IsProcessInJob(process,job,out member) && member;
                if (!AtomicJobMembership) Diagnostic="Atomic Job membership unconfirmed";
            } catch (Exception error) {
                // Setup errors precede CreateProcess. After a created process,
                // return the original owner; never lose its cleanup handles.
                if (!ProcessCreated) { CloseHandle(job); job=IntPtr.Zero; throw; }
                Diagnostic="Created attempt retained: "+error.Message;
            } finally {
                if (initialized) DeleteProcThreadAttributeList(attributes);
                if (attributes!=IntPtr.Zero) Marshal.FreeHGlobal(attributes);
                if (values!=IntPtr.Zero) Marshal.FreeHGlobal(values);
                Marshal.FreeHGlobal(limits);
            }
        }
        public void RequestStop() {
            if (stopRequested) throw new InvalidOperationException("Termination already requested; observe the original attempt");
            stopRequested=true;
            if (ProcessCreated && !TerminateJobObject(job,77)) Diagnostic="TerminateJob: "+Marshal.GetLastWin32Error();
        }
        public bool ObserveRetirement() {
            Accounting accounting;
            if (!QueryInformationJobObject(job,1,out accounting,(uint)Marshal.SizeOf<Accounting>(),IntPtr.Zero)) return false;
            if (accounting.Active!=0) return false;
            if (ProcessCreated) {
                if (WaitForSingleObject(process,0)!=0) return false;
                uint code;
                if (!GetExitCodeProcess(process,out code) || code==259) return false;
                ExitCode=code;
            }
            Retired=true;
            return true;
        }
        public void CloseRetired() {
            if (!Retired) throw new InvalidOperationException("Original process/Job exit unconfirmed; handles retained");
            if (thread!=IntPtr.Zero) { CloseHandle(thread); thread=IntPtr.Zero; }
            if (process!=IntPtr.Zero) { CloseHandle(process); process=IntPtr.Zero; }
            if (job!=IntPtr.Zero) { CloseHandle(job); job=IntPtr.Zero; }
        }
    }
}
