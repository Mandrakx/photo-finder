# Diagnostic de création LPAC. Le processus reste suspendu jusqu'à sa fermeture.
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $PythonPath
)

$ErrorActionPreference = 'Stop'
$python = Get-Item -LiteralPath $PythonPath
if ($python.PSIsContainer -or $python.Name -ne 'python.exe') {
    throw 'Indiquer le python.exe de qualification.'
}
$source = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Sec006Probe {
    const int SecurityCapabilities = 0x20009;
    const int AllApplicationPackagesPolicy = 0x2000F;
    const int HandleList = 0x20002;
    const uint CreateSuspended = 0x00000004;
    const uint UnicodeEnvironment = 0x00000400;
    const uint ExtendedStartupInfo = 0x00080000;
    const uint NoWindow = 0x08000000;
    [StructLayout(LayoutKind.Sequential)] struct SecurityCaps { public IntPtr Sid, Capabilities; public uint Count, Reserved; }
    [StructLayout(LayoutKind.Sequential)] struct SecurityAttrs { public int Length; public IntPtr Descriptor; public int Inherit; }
    [StructLayout(LayoutKind.Sequential)] struct Startup {
        public int Size;
        public IntPtr Reserved, Desktop, Title;
        public int X, Y, XSize, YSize, XCount, YCount, Fill, Flags;
        public short Show, InfoSize;
        public IntPtr Info, In, Out, Error, Attributes;
    }
    [StructLayout(LayoutKind.Sequential)] struct ProcessInfo { public IntPtr Process, Thread; public uint Pid, Tid; }
    [DllImport("userenv.dll", CharSet=CharSet.Unicode)] static extern int DeriveAppContainerSidFromAppContainerName(String name, out IntPtr sid);
    [DllImport("advapi32.dll")] static extern IntPtr FreeSid(IntPtr sid);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, int flags, ref IntPtr size);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool UpdateProcThreadAttribute(IntPtr list, int flags, IntPtr attr, IntPtr value, IntPtr size, IntPtr prior, IntPtr returned);
    [DllImport("kernel32.dll")] static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool CreatePipe(out IntPtr read, out IntPtr write, ref SecurityAttrs sa, int size);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetHandleInformation(IntPtr handle, int mask, int flags);
    [DllImport("kernel32.dll", EntryPoint="CreateProcessW", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool CreateProcess(string app, StringBuilder cmd, IntPtr proc, IntPtr thread, bool inherit, uint flags, IntPtr env, string cwd, ref Startup startup, out ProcessInfo pi);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr process, uint code);
    static void Check(bool success, string stage) {
        if (!success) throw new InvalidOperationException(stage + " Win32=" + Marshal.GetLastWin32Error());
    }
    public static void Run(string app, string cwd, string systemRoot, bool inherit) {
        IntPtr sid = IntPtr.Zero, size = IntPtr.Zero;
        int hr = DeriveAppContainerSidFromAppContainerName("PhotoFinderSec006" + Guid.NewGuid().ToString("N"), out sid);
        if (hr < 0) throw new InvalidOperationException("Derive SID HRESULT=" + hr);
        InitializeProcThreadAttributeList(IntPtr.Zero, inherit ? 3 : 2, 0, ref size);
        var list = Marshal.AllocHGlobal(size);
        var caps = Marshal.AllocHGlobal(Marshal.SizeOf<SecurityCaps>());
        var policy = Marshal.AllocHGlobal(4);
        var allow = Marshal.AllocHGlobal(3 * IntPtr.Size);
        var env = Marshal.StringToHGlobalUni("SystemRoot=" + systemRoot + "\0\0");
        var handles = new IntPtr[6];
        bool initialized = false;
        try {
            Check(InitializeProcThreadAttributeList(list, inherit ? 3 : 2, 0, ref size), "Initialize attributes");
            initialized = true;
            Marshal.StructureToPtr(new SecurityCaps{Sid=sid}, caps, false);
            Check(UpdateProcThreadAttribute(list, 0, (IntPtr)SecurityCapabilities, caps, (IntPtr)Marshal.SizeOf<SecurityCaps>(), IntPtr.Zero, IntPtr.Zero), "Set security capabilities");
            Marshal.WriteInt32(policy, 1);
            Check(UpdateProcThreadAttribute(list, 0, (IntPtr)AllApplicationPackagesPolicy, policy, (IntPtr)4, IntPtr.Zero, IntPtr.Zero), "Set LPAC");
            var si = new Startup{Size=Marshal.SizeOf<Startup>(), Attributes=list};
            if (inherit) {
                var security = new SecurityAttrs{Length=Marshal.SizeOf<SecurityAttrs>(), Inherit=1};
                for(int pair=0; pair<3; pair++)
                    Check(CreatePipe(out handles[2*pair], out handles[2*pair+1], ref security, 0), "Create pipe");
                foreach (var parent in new[] {handles[1], handles[2], handles[4]})
                    Check(SetHandleInformation(parent, 1, 0), "Make parent handle private");
                si.Flags = 0x100;
                si.In = handles[0]; si.Out = handles[3]; si.Error = handles[5];
                Marshal.Copy(new[] {si.In,si.Out,si.Error}, 0, allow, 3);
                Check(UpdateProcThreadAttribute(list, 0, (IntPtr)HandleList, allow, (IntPtr)(3*IntPtr.Size), IntPtr.Zero, IntPtr.Zero), "Set handle list");
            }
            ProcessInfo pi;
            var cmd = new StringBuilder("\"" + app + "\" -I -B -S -c pass");
            uint flags = CreateSuspended | UnicodeEnvironment | ExtendedStartupInfo | NoWindow;
            Check(CreateProcess(app, cmd, IntPtr.Zero, IntPtr.Zero, inherit, flags, env, cwd, ref si, out pi),
                "CreateProcessW LPAC inherit=" + inherit);
            try {
                Check(TerminateProcess(pi.Process, 1), "Terminate suspended process");
            } finally {
                CloseHandle(pi.Thread);
                CloseHandle(pi.Process);
            }
            Console.WriteLine("Created and terminated suspended process: inherit=" + inherit);
        } finally {
            foreach (var handle in handles) if (handle != IntPtr.Zero) CloseHandle(handle);
            if(initialized) DeleteProcThreadAttributeList(list);
            foreach(var ptr in new[]{list,caps,policy,allow,env}) Marshal.FreeHGlobal(ptr);
            FreeSid(sid);
        }
    }
}
'@

Add-Type -TypeDefinition $source
foreach ($inherit in $true, $false) {
    try {
        [Sec006Probe]::Run($python.FullName, $PSScriptRoot, $env:SystemRoot, $inherit)
    } catch {
        if ($_.Exception.InnerException) {
            Write-Output $_.Exception.InnerException.Message
        } else {
            throw
        }
    }
}
