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
        }

        public bool CanHandle(string path)
        {
            if (string.IsNullOrWhiteSpace(path))
                return false;

            var lower = Path.GetFileName(path).ToLowerInvariant();
            if (Directory.Exists(path))
            {
                return lower.EndsWith(".xcarchive") || lower.EndsWith(".appex");
            }

            if (lower.EndsWith(".apk.1") || lower.EndsWith(".hap.1"))
                return true;

            var ext = Path.GetExtension(lower);
            return ext is ".apk" or ".aab" or ".apkm" or ".apks" or ".xapk" or ".aar"
                or ".ipa" or ".tipa" or ".xcarchive" or ".appex"
                or ".mobileprovision" or ".provisionprofile"
                or ".hap" or ".hsp" or ".app"
                or ".deb" or ".pkg"
                or ".msix" or ".appx" or ".msixbundle" or ".appxbundle"
                or ".nupkg" or ".snupkg";
        }

        public void Prepare(string path, ContextObject context)
        {
            context.Title = Path.GetFileName(path);
            context.PreferredSize = new Size(760, 620);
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
