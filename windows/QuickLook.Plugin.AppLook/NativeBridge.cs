using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.Serialization.Json;
using System.Text;
using AppLook.Shared;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 通过 P/Invoke 调用共享 Rust 核心库 applook_core.dll，复用 AppLook.Shared.NativeCoreLoader 自动按架构加载 x64 / arm64
    /// </summary>
    internal static class NativeBridge
    {
        private const string DllName = NativeCoreLoader.DllName;
        private static bool _loaded;
        private static readonly object LoadLock = new object();

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_inspect_json(byte[] pathUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern int applook_is_supported_path(byte[] pathUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern void applook_free_string(IntPtr ptr);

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
                var archFolder = NativeCoreLoader.CurrentArchFolder();

                var candidates = new[]
                {
                    Path.Combine(asmDir, "native", archFolder, DllName),
                    Path.Combine(asmDir, DllName)
                };

                NativeCoreLoader.TryLoadFromCandidates(candidates, out _, out _);
                _loaded = true;
            }
        }

        public static bool IsSupportedPath(string path)
        {
            try
            {
                EnsureLoaded();
                return applook_is_supported_path(NativeCoreLoader.ToNullTerminatedUtf8(path)) == 1;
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
            var ptr = applook_inspect_json(NativeCoreLoader.ToNullTerminatedUtf8(path));
            if (ptr == IntPtr.Zero)
                return null;

            try
            {
                var json = NativeCoreLoader.PtrToUtf8String(ptr);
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
    }
}
