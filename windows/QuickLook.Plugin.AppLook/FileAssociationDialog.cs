using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using Microsoft.Win32;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// Windows 当前用户级 (HKCU) 文件格式关联管理弹窗（无需管理员权限，自动备份并可随时恢复原关联）
    /// 勾选后双击对应应用包文件将直接通过 QuickLook + AppLook 预览打开
    /// </summary>
    internal sealed class FileAssociationDialog : Window
    {
        private const string ProgIdPrefix = "AppLook.Package";
        private const string BackupKeyPath = @"Software\AppLook\PreviousAssociations";

        private sealed class FormatEntry
        {
            public string Ext { get; set; }
            public string Group { get; set; }
            public string Label { get; set; }
            public bool MobileDefault { get; set; }
        }

        private sealed class FormatCheckItem
        {
            public string Ext { get; set; }
            public bool MobileDefault { get; set; }
            public CheckBox Box { get; set; }
        }

        private static readonly FormatEntry[] Formats =
        {
            new() { Ext = ".apk", Group = "Android", Label = ".apk (Android 安装包)", MobileDefault = true },
            new() { Ext = ".aab", Group = "Android", Label = ".aab (Android App Bundle)", MobileDefault = true },
            new() { Ext = ".apkm", Group = "Android", Label = ".apkm (APKMirror 分包)", MobileDefault = true },
            new() { Ext = ".apks", Group = "Android", Label = ".apks (Split APKs)", MobileDefault = true },
            new() { Ext = ".xapk", Group = "Android", Label = ".xapk (XAPK 整合包)", MobileDefault = true },
            new() { Ext = ".aar", Group = "Android", Label = ".aar (Android Library 归档)", MobileDefault = false },
            new() { Ext = ".ipa", Group = "Apple", Label = ".ipa (iOS 安装包)", MobileDefault = true },
            new() { Ext = ".tipa", Group = "Apple", Label = ".tipa (TrollStore iOS 包)", MobileDefault = true },
            new() { Ext = ".mobileprovision", Group = "Apple", Label = ".mobileprovision (描述文件)", MobileDefault = false },
            new() { Ext = ".hap", Group = "HarmonyOS", Label = ".hap (鸿蒙应用包)", MobileDefault = true },
            new() { Ext = ".hsp", Group = "HarmonyOS", Label = ".hsp (鸿蒙动态共享包)", MobileDefault = false },
            new() { Ext = ".deb", Group = "Developer / Installer", Label = ".deb (Debian / iOS Tweak 包)", MobileDefault = false },
            new() { Ext = ".pkg", Group = "Developer / Installer", Label = ".pkg (macOS / PS3·PS4·PS5 游戏包)", MobileDefault = false },
            new() { Ext = ".nsp", Group = "Console Games", Label = ".nsp (Nintendo Switch 安装包)", MobileDefault = false },
            new() { Ext = ".xci", Group = "Console Games", Label = ".xci (Nintendo Switch 卡带镜像)", MobileDefault = false },
            new() { Ext = ".exfat", Group = "Console Games", Label = ".exfat (PS5 exFAT 游戏镜像)", MobileDefault = false },
            new() { Ext = ".ffpfsc", Group = "Console Games", Label = ".ffpfsc (PS5 压缩游戏镜像)", MobileDefault = false },
            new() { Ext = ".xex", Group = "Console Games", Label = ".xex (Xbox 360 可执行文件)", MobileDefault = false },
            new() { Ext = ".msix", Group = "Windows / 包", Label = ".msix (Windows 应用包)", MobileDefault = false },
            new() { Ext = ".appx", Group = "Windows / 包", Label = ".appx (Windows 应用包)", MobileDefault = false },
            new() { Ext = ".nupkg", Group = "Windows / 包", Label = ".nupkg (NuGet 包)", MobileDefault = false },
        };

        private readonly List<FormatCheckItem> _items = new();
        private readonly TextBlock _status = new() { Margin = new Thickness(0, 0, 0, 8), TextWrapping = TextWrapping.Wrap };

        [DllImport("shell32.dll")]
        private static extern void SHChangeNotify(uint wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);

        public FileAssociationDialog()
        {
            var s = L10n.Current;
            Title = s.AssocTitle;
            Width = 460;
            Height = 520;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;

            var root = new DockPanel { Margin = new Thickness(16) };

            _status.Text = s.AssocHint;
            DockPanel.SetDock(_status, Dock.Top);
            root.Children.Add(_status);

            var quickBar = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 10) };
            var btnMobile = new Button { Content = s.AssocMobileOnly, Padding = new Thickness(10, 4, 10, 4), Margin = new Thickness(0, 0, 8, 0) };
            btnMobile.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = it.MobileDefault; };
            var btnAll = new Button { Content = s.AssocSelectAll, Padding = new Thickness(10, 4, 10, 4), Margin = new Thickness(0, 0, 8, 0) };
            btnAll.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = true; };
            var btnNone = new Button { Content = s.AssocSelectNone, Padding = new Thickness(10, 4, 10, 4) };
            btnNone.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = false; };
            quickBar.Children.Add(btnMobile);
            quickBar.Children.Add(btnAll);
            quickBar.Children.Add(btnNone);
            DockPanel.SetDock(quickBar, Dock.Top);
            root.Children.Add(quickBar);

            var bottom = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 12, 0, 0) };
            var btnApply = new Button { Content = s.AssocApply, Padding = new Thickness(14, 6, 14, 6), IsDefault = true };
            btnApply.Click += (_, _) => ApplyChanges();
            var btnClose = new Button { Content = s.Close, Padding = new Thickness(14, 6, 14, 6), Margin = new Thickness(8, 0, 0, 0), IsCancel = true };
            bottom.Children.Add(btnApply);
            bottom.Children.Add(btnClose);
            DockPanel.SetDock(bottom, Dock.Bottom);
            root.Children.Add(bottom);

            var listStack = new StackPanel();
            string lastGroup = null;
            foreach (var f in Formats)
            {
                if (f.Group != lastGroup)
                {
                    lastGroup = f.Group;
                    listStack.Children.Add(new TextBlock
                    {
                        Text = f.Group,
                        FontWeight = FontWeights.Bold,
                        Margin = new Thickness(0, listStack.Children.Count == 0 ? 0 : 10, 0, 4)
                    });
                }
                var cb = new CheckBox
                {
                    Content = f.Label,
                    IsChecked = IsAssociatedWithAppLook(f.Ext),
                    Margin = new Thickness(6, 3, 0, 3)
                };
                listStack.Children.Add(cb);
                _items.Add(new FormatCheckItem { Ext = f.Ext, MobileDefault = f.MobileDefault, Box = cb });
            }

            root.Children.Add(new ScrollViewer { Content = listStack, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });
            Content = root;
        }

        private static bool IsAssociatedWithAppLook(string ext)
        {
            using var key = Registry.CurrentUser.OpenSubKey($@"Software\Classes\{ext}");
            return string.Equals(key?.GetValue(null) as string, ProgIdPrefix, StringComparison.OrdinalIgnoreCase);
        }

        private void ApplyChanges()
        {
            var s = L10n.Current;
            // 若已安装独立桌面版 AppLook.exe，则优先关联到 AppLook.exe；否则回退到当前 QuickLook.exe
            var standaloneExe = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "AppLook", "App", "AppLook.exe");
            var targetExe = File.Exists(standaloneExe)
                ? standaloneExe
                : Process.GetCurrentProcess().MainModule?.FileName;
            if (string.IsNullOrWhiteSpace(targetExe) || !File.Exists(targetExe))
            {
                _status.Text = s.AssocNoExe;
                return;
            }

            try
            {
                // 注册共享 ProgID：双击调用 AppLook.exe 或 QuickLook.exe "%1" 直接拉起预览，并同步缩略图配置
                const string ThumbClsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}";
                const string ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}";
                using (var progKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgIdPrefix}"))
                {
                    progKey?.SetValue(null, s.AssocProgDesc);
                    progKey?.SetValue("Treatment", 0, RegistryValueKind.DWord);
                    progKey?.SetValue("ThumbnailCutoff", 1, RegistryValueKind.DWord);
                }
                using (var clsidCheck = Registry.CurrentUser.OpenSubKey($@"Software\Classes\CLSID\{ThumbClsid}"))
                {
                    if (clsidCheck != null)
                    {
                        using var thumbKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgIdPrefix}\ShellEx\{ThumbIid}");
                        thumbKey?.SetValue(null, ThumbClsid);
                    }
                }
                using (var cmdKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgIdPrefix}\shell\open\command"))
                {
                    cmdKey?.SetValue(null, $"\"{targetExe}\" \"%1\"");
                }

                using var backupKey = Registry.CurrentUser.CreateSubKey(BackupKeyPath);
                foreach (var it in _items)
                {
                    var extKeyPath = $@"Software\Classes\{it.Ext}";
                    if (it.Box.IsChecked == true)
                    {
                        using var cur = Registry.CurrentUser.OpenSubKey(extKeyPath);
                        var prev = cur?.GetValue(null) as string;
                        if (!string.IsNullOrEmpty(prev) && !string.Equals(prev, ProgIdPrefix, StringComparison.OrdinalIgnoreCase))
                            backupKey?.SetValue(it.Ext, prev);

                        using var extKey = Registry.CurrentUser.CreateSubKey(extKeyPath);
                        extKey?.SetValue(null, ProgIdPrefix);
                    }
                    else if (IsAssociatedWithAppLook(it.Ext))
                    {
                        var prev = backupKey?.GetValue(it.Ext) as string;
                        using var extKey = Registry.CurrentUser.OpenSubKey(extKeyPath, writable: true);
                        if (extKey != null)
                        {
                            if (!string.IsNullOrEmpty(prev))
                                extKey.SetValue(null, prev);
                            else
                                extKey.DeleteValue(string.Empty, throwOnMissingValue: false);
                        }
                    }
                }

                // 通知 Windows Shell 刷新文件关联缓存 (SHCNE_ASSOCCHANGED)
                SHChangeNotify(0x08000000, 0x0000, IntPtr.Zero, IntPtr.Zero);
                _status.Text = s.AssocUpdatedOk;
            }
            catch (Exception ex)
            {
                _status.Text = s.AssocUpdateFailedPrefix + ex.Message;
            }
        }
    }
}
