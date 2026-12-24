using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.Serialization.Json;
using System.Text;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 通过 P/Invoke 调用共享 Rust 核心库 applook_core.dll，自动按 CPU 架构加载 x64 / arm64
    /// </summary>
    internal static class NativeBridge
    {
        private const string DllName = "applook_core.dll";
        private static bool _loaded;
        private static readonly object LoadLock = new object();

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

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_inspect_json(byte[] pathUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern int applook_is_supported_path(byte[] pathUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern void applook_free_string(IntPtr ptr);

        /// <summary>
        /// 获取当前进程指令集对应的 native 子目录名（兼容 .NET Framework 4.6.2，无 RuntimeInformation 依赖）
        /// </summary>
        private static string CurrentArchFolder()
        {
            GetSystemInfo(out var si);
            // PROCESSOR_ARCHITECTURE_ARM64 = 12, PROCESSOR_ARCHITECTURE_AMD64 = 9, INTEL = 0
            return si.wProcessorArchitecture switch
            {
                12 => "arm64",
                9 => "x64",
                _ => IntPtr.Size == 8 ? "x64" : "x86"
            };
        }

        /// <summary>
        /// 按当前进程架构预加载 native/x64 或 native/arm64 下的 applook_core.dll
        /// </summary>
        public static void EnsureLoaded()
        {
            if (_loaded) return;
            lock (LoadLock)
            {
                if (_loaded) return;
                var asmDir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location) ?? AppDomain.CurrentDomain.BaseDirectory;
                var archFolder = CurrentArchFolder();

                var candidates = new[]
                {
                    Path.Combine(asmDir, "native", archFolder, DllName),
                    Path.Combine(asmDir, DllName)
                };

                foreach (var dllPath in candidates)
                {
                    if (File.Exists(dllPath) && LoadLibrary(dllPath) != IntPtr.Zero)
                    {
                        _loaded = true;
                        return;
                    }
                }
                _loaded = true;
            }
        }

        public static bool IsSupportedPath(string path)
        {
            try
            {
                EnsureLoaded();
                return applook_is_supported_path(ToNullTerminatedUtf8(path)) == 1;
            }
            catch
            {
                return false;
            }
        }

        /// <summary>
        /// 解析应用包并反序列化为强类型 PackageInfo
        /// </summary>
        public static PackageInfo Inspect(string path)
        {
            EnsureLoaded();
            var ptr = applook_inspect_json(ToNullTerminatedUtf8(path));
            if (ptr == IntPtr.Zero)
                return null;

            try
            {
                var json = PtrToUtf8String(ptr);
                if (string.IsNullOrWhiteSpace(json))
                    return null;

                var settings = new DataContractJsonSerializerSettings
                {
                    UseSimpleDictionaryFormat = true
                };
                var serializer = new DataContractJsonSerializer(typeof(PackageInfo), settings);
                using var ms = new MemoryStream(Encoding.UTF8.GetBytes(json));
                return serializer.ReadObject(ms) as PackageInfo;
            }
            finally
            {
                applook_free_string(ptr);
            }
        }

        private static byte[] ToNullTerminatedUtf8(string s)
        {
            var raw = Encoding.UTF8.GetBytes(s ?? string.Empty);
            var buf = new byte[raw.Length + 1];
            Buffer.BlockCopy(raw, 0, buf, 0, raw.Length);
            buf[raw.Length] = 0;
            return buf;
        }

        private static string PtrToUtf8String(IntPtr ptr)
        {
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
