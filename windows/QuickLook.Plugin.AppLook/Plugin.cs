using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Threading;
using QuickLook.Common.Helpers;
using QuickLook.Common.Plugin;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// QL-Win/QuickLook 插件入口（完美对接 RustyFiles 的 "Space opens QuickLook" 功能）
    /// </summary>
    public sealed class Plugin : IViewer
    {
        private ViewerPanel _panel;

        /// <summary>
        /// 优先级高于 QuickLook 内置默认 AppViewer (0)，确保统一使用 AppLook 引擎预览全格式包
        /// </summary>
        public int Priority => 10;

        public void Init()
        {
            NativeBridge.EnsureLoaded();
            UpdateManager.CheckInBackground(manual: false);
        }

        public bool CanHandle(string path)
        {
            if (string.IsNullOrWhiteSpace(path))
                return false;

            var lower = Path.GetFileName(path).ToLowerInvariant();
            if (Directory.Exists(path))
            {
                if (lower.EndsWith(".xcarchive") || lower.EndsWith(".appex"))
                    return true;
                // 解包主机游戏目录快速探测（PS5 App / PS3 / Wii U NUS / Xbox 360 GOD）
                return File.Exists(Path.Combine(path, "sce_sys", "param.json"))
                    || File.Exists(Path.Combine(path, "PS3_GAME", "PARAM.SFO"))
                    || File.Exists(Path.Combine(path, "title.tmd"))
                    || Directory.Exists(Path.Combine(path, "00007000"));
            }

            if (lower.EndsWith(".apk.1") || lower.EndsWith(".hap.1"))
                return true;

            var ext = Path.GetExtension(lower);
            if (ext is ".apk" or ".aab" or ".apkm" or ".apks" or ".xapk" or ".aar"
                or ".ipa" or ".tipa" or ".xcarchive" or ".appex"
                or ".mobileprovision" or ".provisionprofile"
                or ".hap" or ".hsp" or ".app"
                or ".deb" or ".pkg"
                or ".nsp" or ".xci" or ".exfat" or ".ffpfsc" or ".xex"
                or ".msix" or ".appx" or ".msixbundle" or ".appxbundle"
                or ".nupkg" or ".snupkg")
                return true;

            // 对 .iso 仅放行通过核心魔数确认的 PS2 / PS3 / Xbox 360 游戏镜像，绝不劫持常规系统 ISO
            if (ext == ".iso" && File.Exists(path))
                return NativeBridge.IsSupportedPath(path);

            // 无扩展名文件快速嗅探 Xbox 360 STFS (CON / LIVE / PIRS)
            if (string.IsNullOrEmpty(ext) && File.Exists(path))
            {
                try
                {
                    using var fs = File.OpenRead(path);
                    var head = new byte[4];
                    if (fs.Read(head, 0, 4) == 4)
                    {
                        var m = System.Text.Encoding.ASCII.GetString(head);
                        return m == "CON " || m == "LIVE" || m == "PIRS";
                    }
                }
                catch { }
            }
            return false;
        }

        public void Prepare(string path, ContextObject context)
        {
            context.Title = Path.GetFileName(path);
            var ext = Path.GetExtension(path ?? "").ToLowerInvariant();
            var isGameDir = !string.IsNullOrEmpty(path) && Directory.Exists(path)
                && !path.EndsWith(".xcarchive", StringComparison.OrdinalIgnoreCase)
                && !path.EndsWith(".appex", StringComparison.OrdinalIgnoreCase);
            var isGameExt = isGameDir || ext is ".pkg" or ".nsp" or ".xci" or ".exfat" or ".ffpfsc" or ".iso" or ".xex" or "";
            context.PreferredSize = isGameExt ? new Size(980, 660) : new Size(820, 600);
        }

        public void View(string path, ContextObject context)
        {
            var isDark = context.Theme == Themes.Dark;
            _panel = new ViewerPanel(isDark);
            context.ViewerContent = _panel;

            Task.Run(() =>
            {
                try
                {
                    var info = NativeBridge.Inspect(path);
                    if (info != null)
                    {
                        if (string.IsNullOrWhiteSpace(info.FilePath))
                            info.FilePath = path;
                        if (info.Game != null)
                            PsPkgHelper.EnrichIfNeeded(path, info);
                    }
                    _panel.Dispatcher.Invoke(() =>
                    {
                        if (info != null)
                            _panel.Render(info);
                        else
                            _panel.RenderError($"AppLook 无法解析包内容：{Path.GetFileName(path)}");
                        context.IsBusy = false;
                    }, DispatcherPriority.Loaded);
                }
                catch (Exception ex)
                {
                    ProcessHelper.WriteLog($"[AppLook] {path}\r\n{ex}");
                    _panel.Dispatcher.Invoke(() =>
                    {
                        _panel.RenderError($"解析异常：{ex.Message}");
                        context.IsBusy = false;
                    }, DispatcherPriority.Loaded);
                }
            });
        }

        public void Cleanup()
        {
            _panel = null;
        }
    }
}
