using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;

namespace AppLook.App
{
    /// <summary>
    /// Windows 独立桌面端对共享 Rust 核心库 applook_core.dll 的 P/Invoke 封装
    /// </summary>
    internal static class CoreBridge
    {
        private const string DllName = "applook_core.dll";
        private static bool _loaded;
        private static string _loadedPath;
        private static string _loadError;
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
        private static extern IntPtr applook_render_html_with_lang(byte[] pathUtf8, byte[] customCssUtf8, byte[] langUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_diff_html_with_lang(byte[] oldPathUtf8, byte[] newPathUtf8, byte[] customCssUtf8, byte[] langUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_render_markdown_with_lang(byte[] pathUtf8, byte[] langUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_extract_icon_png(byte[] pathUtf8, uint maxSize, out UIntPtr outLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern int applook_is_supported_path(byte[] pathUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern int applook_export_trophy_icons(byte[] pathUtf8, byte[] outDirUtf8);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr applook_extract_game_entry(byte[] pathUtf8, byte[] entryPathUtf8, out UIntPtr outLen);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern void applook_free_string(IntPtr ptr);

        [DllImport(DllName, CallingConvention = CallingConvention.Cdecl)]
        private static extern void applook_free_bytes(IntPtr ptr, UIntPtr len);

        public static string LoadedDllPath => _loadedPath;
        public static string LastLoadError => _loadError;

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

        public static bool EnsureLoaded()
        {
            if (_loaded) return true;
            lock (LoadLock)
            {
                if (_loaded) return true;
                var arch = CurrentArchFolder();
                var exeDir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location)
                             ?? AppDomain.CurrentDomain.BaseDirectory;

                var candidates = new List<string>
                {
                    Path.Combine(exeDir, "native", arch, DllName),
                    Path.Combine(exeDir, DllName)
                };

                // 兼容已安装的 QuickLook 插件目录（桌面版与 Microsoft Store 版）
                var appData = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
                if (!string.IsNullOrEmpty(appData))
                {
                    candidates.Add(Path.Combine(
                        appData, "pooi.moe", "QuickLook", "QuickLook.Plugin",
                        "QuickLook.Plugin.AppLook", "native", arch, DllName));
                }

                var localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                if (!string.IsNullOrEmpty(localAppData))
                {
                    var pkgRoot = Path.Combine(localAppData, "Packages");
                    if (Directory.Exists(pkgRoot))
                    {
                        try
                        {
                            foreach (var dir in Directory.GetDirectories(pkgRoot, "21090PaddyXu.QuickLook_*"))
                            {
                                candidates.Add(Path.Combine(
                                    dir, "LocalCache", "Roaming", "pooi.moe", "QuickLook",
                                    "QuickLook.Plugin", "QuickLook.Plugin.AppLook", "native", arch, DllName));
                            }
                        }
                        catch { }
                    }
                }

                // 兼容源码仓库内开发调试
                candidates.Add(Path.GetFullPath(Path.Combine(exeDir, "..", "..", "QuickLook.Plugin.AppLook", "native", arch, DllName)));

                int lastWin32Err = 0;
                foreach (var dllPath in candidates)
                {
                    if (!File.Exists(dllPath))
                        continue;
                    if (LoadLibrary(dllPath) != IntPtr.Zero)
                    {
                        _loaded = true;
                        _loadedPath = dllPath;
                        _loadError = null;
                        return true;
                    }
                    lastWin32Err = Marshal.GetLastWin32Error();
                }

                _loadError = lastWin32Err != 0
                    ? $"Failed to load {DllName} ({arch}), Win32 error {lastWin32Err}."
                    : $"{DllName} ({arch}) not found next to AppLook.exe.";
                return false;
            }
        }

        public static string CustomCssDirectory =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "AppLook");

        public static string CustomCssPath => Path.Combine(CustomCssDirectory, "custom.css");

        public static string LoadCustomCss()
        {
            try
            {
                if (File.Exists(CustomCssPath))
                    return File.ReadAllText(CustomCssPath, Encoding.UTF8);
            }
            catch { }
            return null;
        }

        public static string RenderHtml(string path, string customCss = null, string locale = null)
        {
            if (!EnsureLoaded()) return null;
            var ptr = applook_render_html_with_lang(
                ToNullTerminatedUtf8(path),
                string.IsNullOrEmpty(customCss) ? null : ToNullTerminatedUtf8(customCss),
                string.IsNullOrEmpty(locale) ? null : ToNullTerminatedUtf8(locale));
            return ConsumeUtf8String(ptr);
        }

        public static string DiffHtml(string oldPath, string newPath, string customCss = null, string locale = null)
        {
            if (!EnsureLoaded()) return null;
            var ptr = applook_diff_html_with_lang(
                ToNullTerminatedUtf8(oldPath),
                ToNullTerminatedUtf8(newPath),
                string.IsNullOrEmpty(customCss) ? null : ToNullTerminatedUtf8(customCss),
                string.IsNullOrEmpty(locale) ? null : ToNullTerminatedUtf8(locale));
            return ConsumeUtf8String(ptr);
        }

        public static string RenderMarkdown(string path, string locale = null)
        {
            if (!EnsureLoaded()) return null;
            var ptr = applook_render_markdown_with_lang(
                ToNullTerminatedUtf8(path),
                string.IsNullOrEmpty(locale) ? null : ToNullTerminatedUtf8(locale));
            return ConsumeUtf8String(ptr);
        }

        public static string InspectJson(string path)
        {
            if (!EnsureLoaded()) return null;
            var ptr = applook_inspect_json(ToNullTerminatedUtf8(path));
            return ConsumeUtf8String(ptr);
        }

        public static byte[] ExtractIconPng(string path, uint maxSize = 512)
        {
            if (!EnsureLoaded()) return null;
            var ptr = applook_extract_icon_png(ToNullTerminatedUtf8(path), maxSize, out var outLen);
            if (ptr == IntPtr.Zero) return null;
            var len = (long)outLen.ToUInt64();
            if (len <= 0 || len > int.MaxValue)
            {
                applook_free_bytes(ptr, outLen);
                return null;
            }
            try
            {
                var buf = new byte[(int)len];
                Marshal.Copy(ptr, buf, 0, (int)len);
                return buf;
            }
            finally
            {
                applook_free_bytes(ptr, outLen);
            }
        }

        public static bool IsSupportedPath(string path)
        {
            if (!EnsureLoaded()) return false;
            try
            {
                return applook_is_supported_path(ToNullTerminatedUtf8(path)) == 1;
            }
            catch
            {
                return false;
            }
        }

        public static int ExportTrophyIcons(string path, string outDir)
        {
            if (!EnsureLoaded() || string.IsNullOrWhiteSpace(path) || string.IsNullOrWhiteSpace(outDir))
                return -1;
            try
            {
                return applook_export_trophy_icons(ToNullTerminatedUtf8(path), ToNullTerminatedUtf8(outDir));
            }
            catch (EntryPointNotFoundException)
            {
                return -1;
            }
            catch
            {
                return -1;
            }
        }

        /// <summary>
        /// 从 PS4/PS5 PKG 等游戏包中按条目路径提取原始字节（供独立端单文件预览与提取）
        /// </summary>
        public static byte[] ExtractGameEntry(string path, string entryPath)
        {
            if (!EnsureLoaded() || string.IsNullOrWhiteSpace(path) || string.IsNullOrWhiteSpace(entryPath))
                return null;
            try
            {
                var ptr = applook_extract_game_entry(
                    ToNullTerminatedUtf8(path),
                    ToNullTerminatedUtf8(entryPath),
                    out UIntPtr len);
                if (ptr == IntPtr.Zero) return null;
                try
                {
                    ulong count = len.ToUInt64();
                    if (count == 0 || count > 64UL * 1024UL * 1024UL) return null;
                    var buf = new byte[(int)count];
                    Marshal.Copy(ptr, buf, 0, (int)count);
                    return buf;
                }
                finally
                {
                    applook_free_bytes(ptr, len);
                }
            }
            catch (EntryPointNotFoundException)
            {
                return null;
            }
            catch
            {
                return null;
            }
        }

        private static string ConsumeUtf8String(IntPtr ptr)
        {
            if (ptr == IntPtr.Zero) return null;
            try
            {
                return PtrToUtf8String(ptr);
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
