using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

namespace AppLook.Shared
{
    /// <summary>
    /// Windows 双端（AppLook.App 与 QuickLook.Plugin.AppLook）共享的 applook_core.dll 架构探测、加载与 UTF-8 指针编解码器
    /// </summary>
    internal static class NativeCoreLoader
    {
        public const string DllName = "applook_core.dll";

        [StructLayout(LayoutKind.Sequential)]
        private struct SYSTEM_INFO
        {
            public ushort wProcessorArchitecture;
            public ushort wReserved;
            public uint dwPageSize;
            public IntPtr lpMinimumApplicationAddress;
            public IntPtr lpMaximumApplicationAddress;
            public IntPtr dwActiveProcessorMask;
            public uint dwNumberOfProcessors;
            public uint dwProcessorType;
            public uint dwAllocationGranularity;
            public ushort wProcessorLevel;
            public ushort wProcessorRevision;
        }

        [DllImport("kernel32.dll")]
        private static extern void GetSystemInfo(out SYSTEM_INFO lpSystemInfo);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        private static extern IntPtr LoadLibrary(string lpFileName);

        /// <summary>
        /// 获取当前进程指令集对应的 native 子目录名（兼容 .NET Framework 4.6.2，无 RuntimeInformation 依赖）
        /// </summary>
        public static string CurrentArchFolder()
        {
            GetSystemInfo(out var si);
            // PROCESSOR_ARCHITECTURE_ARM64 = 12, PROCESSOR_ARCHITECTURE_AMD64 = 9
            return si.wProcessorArchitecture switch
            {
                12 => "arm64",
                9 => "x64",
                _ => IntPtr.Size == 8 ? "x64" : "x86"
            };
        }

        /// <summary>
        /// 按候选路径顺序加载 applook_core.dll，并返回实际命中路径与最后一次 Win32 错误码
        /// </summary>
        public static bool TryLoadFromCandidates(
            IEnumerable<string> candidates,
            out string loadedPath,
            out int lastWin32Error)
        {
            loadedPath = null;
            lastWin32Error = 0;
            if (candidates == null) return false;

            foreach (var dllPath in candidates)
            {
                if (string.IsNullOrWhiteSpace(dllPath) || !File.Exists(dllPath))
                    continue;
                if (LoadLibrary(dllPath) != IntPtr.Zero)
                {
                    loadedPath = dllPath;
                    lastWin32Error = 0;
                    return true;
                }
                lastWin32Error = Marshal.GetLastWin32Error();
            }
            return false;
        }

        public static byte[] ToNullTerminatedUtf8(string s)
        {
            var raw = Encoding.UTF8.GetBytes(s ?? string.Empty);
            var buf = new byte[raw.Length + 1];
            Buffer.BlockCopy(raw, 0, buf, 0, raw.Length);
            buf[raw.Length] = 0;
            return buf;
        }

        public static string PtrToUtf8String(IntPtr ptr)
        {
            if (ptr == IntPtr.Zero) return null;
            int len = 0;
            while (Marshal.ReadByte(ptr, len) != 0)
                len++;
            if (len == 0) return string.Empty;
            var bytes = new byte[len];
            Marshal.Copy(ptr, bytes, 0, len);
            return Encoding.UTF8.GetString(bytes);
        }
    }
}
