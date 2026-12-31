using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Microsoft.Win32;

namespace AppLook.App
{
    /// <summary>
    /// Windows 当前用户级 (HKCU) 文件格式关联管理窗口（免管理员权限，自动备份并保留缩略图 ShellEx 注册）
    /// </summary>
    internal sealed class FileAssociationWindow : Window
    {
        private const string ProgId = "AppLook.Package";
        private const string BackupKeyPath = @"Software\AppLook\PreviousAssociations";
        private const string ThumbClsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}";
        private const string ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}";

        private sealed class FormatEntry
        {
            public string Ext { get; set; }
            public string Group { get; set; }
            public string Label { get; set; }
            public bool MobileDefault { get; set; }
        }

        private sealed class FormatCheckItem
        {
            public FormatEntry Entry { get; set; }
            public CheckBox Box { get; set; }
            public TextBlock CurrentLabel { get; set; }
        }

        private static readonly FormatEntry[] Formats =
        {
            new() { Ext = ".apk", Group = "Android", Label = ".apk (Android Package)", MobileDefault = true },
            new() { Ext = ".aab", Group = "Android", Label = ".aab (Android App Bundle)", MobileDefault = true },
            new() { Ext = ".apkm", Group = "Android", Label = ".apkm (APKMirror Bundle)", MobileDefault = true },
            new() { Ext = ".apks", Group = "Android", Label = ".apks (Split APKs)", MobileDefault = true },
            new() { Ext = ".xapk", Group = "Android", Label = ".xapk (XAPK Bundle)", MobileDefault = true },
            new() { Ext = ".aar", Group = "Android", Label = ".aar (Android Library Archive)", MobileDefault = false },
            new() { Ext = ".ipa", Group = "Apple", Label = ".ipa (iOS App Package)", MobileDefault = true },
            new() { Ext = ".tipa", Group = "Apple", Label = ".tipa (TrollStore iOS Package)", MobileDefault = true },
            new() { Ext = ".mobileprovision", Group = "Apple", Label = ".mobileprovision (Provisioning Profile)", MobileDefault = false },
            new() { Ext = ".provisionprofile", Group = "Apple", Label = ".provisionprofile (macOS Profile)", MobileDefault = false },
            new() { Ext = ".hap", Group = "HarmonyOS", Label = ".hap (HarmonyOS Ability Package)", MobileDefault = true },
            new() { Ext = ".hsp", Group = "HarmonyOS", Label = ".hsp (HarmonyOS Shared Package)", MobileDefault = false },
            new() { Ext = ".deb", Group = "Developer / Installer", Label = ".deb (Debian / iOS Tweak)", MobileDefault = false },
            new() { Ext = ".pkg", Group = "Developer / Installer", Label = ".pkg (macOS / PS3·PS4·PS5 Package)", MobileDefault = false },
            new() { Ext = ".nsp", Group = "Console Games", Label = ".nsp (Nintendo Switch Package)", MobileDefault = false },
            new() { Ext = ".xci", Group = "Console Games", Label = ".xci (Nintendo Switch Gamecard)", MobileDefault = false },
            new() { Ext = ".exfat", Group = "Console Games", Label = ".exfat (PS5 exFAT Game Image)", MobileDefault = false },
            new() { Ext = ".ffpfsc", Group = "Console Games", Label = ".ffpfsc (PS5 Compressed Image)", MobileDefault = false },
            new() { Ext = ".xex", Group = "Console Games", Label = ".xex (Xbox 360 Executable)", MobileDefault = false },
            new() { Ext = ".msix", Group = "Windows / Packages", Label = ".msix (Windows App Package)", MobileDefault = false },
            new() { Ext = ".appx", Group = "Windows / Packages", Label = ".appx (Windows App Package)", MobileDefault = false },
            new() { Ext = ".msixbundle", Group = "Windows / Packages", Label = ".msixbundle (Windows App Bundle)", MobileDefault = false },
            new() { Ext = ".appxbundle", Group = "Windows / Packages", Label = ".appxbundle (Windows App Bundle)", MobileDefault = false },
            new() { Ext = ".nupkg", Group = "Windows / Packages", Label = ".nupkg (NuGet Package)", MobileDefault = false },
        };

        private readonly bool _isDark;
        private readonly List<FormatCheckItem> _items = new();
        private readonly TextBlock _status = new() { Margin = new Thickness(0, 0, 0, 10), TextWrapping = TextWrapping.Wrap, FontSize = 12.5 };

        [DllImport("shell32.dll")]
        private static extern void SHChangeNotify(uint wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);

        public FileAssociationWindow(bool isDark)
        {
            _isDark = isDark;
            ThemeHelper.ApplyTitleBarTheme(this, isDark);

            var s = L10n.Current;
            Title = s.AssocTitle;
            Width = 540;
            Height = 580;
            MinWidth = 460;
            MinHeight = 440;
            WindowStartupLocation = WindowStartupLocation.CenterOwner;

            var bg = ThemeHelper.BrushFromHex(isDark ? "#1C1D21" : "#F4F5F7");
            var cardBg = ThemeHelper.BrushFromHex(isDark ? "#26282E" : "#FFFFFF");
            var border = ThemeHelper.BrushFromHex(isDark ? "#383B44" : "#E2E5EA");
            var text = ThemeHelper.BrushFromHex(isDark ? "#EEF0F4" : "#181A1F");
            var muted = ThemeHelper.BrushFromHex(isDark ? "#9DA4B2" : "#606774");
            var btnBg = ThemeHelper.BrushFromHex(isDark ? "#2F323A" : "#F3F4F6");
            var btnHover = ThemeHelper.BrushFromHex(isDark ? "#3B3F4A" : "#E5E7EB");
            var accent = ThemeHelper.BrushFromHex("#2563EB");

            Background = bg;
            Foreground = text;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");

            var btnStyle = MainWindow.CreateRoundedButtonStyle(btnBg, btnHover, border, text);
            var primaryStyle = MainWindow.CreateRoundedButtonStyle(accent, ThemeHelper.BrushFromHex("#1D4ED8"), accent, Brushes.White);

            var root = new DockPanel { Margin = new Thickness(16) };

            _status.Text = s.AssocHint;
            _status.Foreground = muted;
            DockPanel.SetDock(_status, Dock.Top);
            root.Children.Add(_status);

            var quickBar = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 0, 0, 10) };
            var btnMobile = new Button { Content = s.AssocMobileOnly, Style = btnStyle, Padding = new Thickness(10, 4, 10, 4), Margin = new Thickness(0, 0, 8, 0), Cursor = System.Windows.Input.Cursors.Hand };
            btnMobile.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = it.Entry.MobileDefault; };
            var btnAll = new Button { Content = s.AssocSelectAll, Style = btnStyle, Padding = new Thickness(10, 4, 10, 4), Margin = new Thickness(0, 0, 8, 0), Cursor = System.Windows.Input.Cursors.Hand };
            btnAll.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = true; };
            var btnNone = new Button { Content = s.AssocSelectNone, Style = btnStyle, Padding = new Thickness(10, 4, 10, 4), Cursor = System.Windows.Input.Cursors.Hand };
            btnNone.Click += (_, _) => { foreach (var it in _items) it.Box.IsChecked = false; };
            quickBar.Children.Add(btnMobile);
            quickBar.Children.Add(btnAll);
            quickBar.Children.Add(btnNone);
            DockPanel.SetDock(quickBar, Dock.Top);
            root.Children.Add(quickBar);

            var bottom = new DockPanel { Margin = new Thickness(0, 12, 0, 0) };
            var btnRefresh = new Button { Content = s.AssocRefresh, Style = btnStyle, Padding = new Thickness(12, 6, 12, 6), Cursor = System.Windows.Input.Cursors.Hand };
            btnRefresh.Click += (_, _) => RefreshStates();
            DockPanel.SetDock(btnRefresh, Dock.Left);
            bottom.Children.Add(btnRefresh);

            var rightBtns = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
            var btnApply = new Button { Content = s.AssocApply, Style = primaryStyle, Padding = new Thickness(14, 6, 14, 6), IsDefault = true, Cursor = System.Windows.Input.Cursors.Hand };
            btnApply.Click += (_, _) => ApplyChanges();
            var btnClose = new Button { Content = s.AssocClose, Style = btnStyle, Padding = new Thickness(14, 6, 14, 6), Margin = new Thickness(8, 0, 0, 0), IsCancel = true, Cursor = System.Windows.Input.Cursors.Hand };
            rightBtns.Children.Add(btnApply);
            rightBtns.Children.Add(btnClose);
            bottom.Children.Add(rightBtns);
            DockPanel.SetDock(bottom, Dock.Bottom);
            root.Children.Add(bottom);

            var listBorder = new Border
            {
                Background = cardBg,
                BorderBrush = border,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(12, 8, 12, 8)
            };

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
                        FontSize = 11.5,
                        Foreground = muted,
                        Margin = new Thickness(0, listStack.Children.Count == 0 ? 2 : 10, 0, 4)
                    });
                }

                var row = new DockPanel { Margin = new Thickness(4, 3, 4, 3) };
                var curLbl = new TextBlock
                {
                    FontSize = 11.5,
                    VerticalAlignment = VerticalAlignment.Center,
                    HorizontalAlignment = HorizontalAlignment.Right,
                    Margin = new Thickness(8, 0, 0, 0)
                };
                DockPanel.SetDock(curLbl, Dock.Right);
                row.Children.Add(curLbl);

                var cb = new CheckBox
                {
                    Content = f.Label,
                    Foreground = text,
                    VerticalAlignment = VerticalAlignment.Center
                };
                row.Children.Add(cb);
                listStack.Children.Add(row);

                _items.Add(new FormatCheckItem { Entry = f, Box = cb, CurrentLabel = curLbl });
            }

            listBorder.Child = new ScrollViewer
            {
                Content = listStack,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto
            };
            root.Children.Add(listBorder);
            Content = root;

            RefreshStates();
        }

        private void RefreshStates()
        {
            var s = L10n.Current;
            var okBrush = ThemeHelper.BrushFromHex(_isDark ? "#4ADE80" : "#157F3D");
            var muted = ThemeHelper.BrushFromHex(_isDark ? "#9DA4B2" : "#606774");

            foreach (var it in _items)
            {
                var curProg = ReadCurrentProgId(it.Entry.Ext);
                var isSelf = string.Equals(curProg, ProgId, StringComparison.OrdinalIgnoreCase);
                it.Box.IsChecked = isSelf;
                if (isSelf)
                {
                    it.CurrentLabel.Text = "✓ AppLook";
                    it.CurrentLabel.Foreground = okBrush;
                }
                else if (!string.IsNullOrWhiteSpace(curProg))
                {
                    it.CurrentLabel.Text = s.AssocCurrentPrefix + curProg;
                    it.CurrentLabel.Foreground = muted;
                }
                else
                {
                    it.CurrentLabel.Text = s.AssocNotLinked;
                    it.CurrentLabel.Foreground = muted;
                }
            }
        }

        private static string ReadCurrentProgId(string ext)
        {
            try
            {
                using var hkcu = Registry.CurrentUser.OpenSubKey($@"Software\Classes\{ext}");
                var v = hkcu?.GetValue(null) as string;
                if (!string.IsNullOrWhiteSpace(v)) return v;
                using var hkcr = Registry.ClassesRoot.OpenSubKey(ext);
                return hkcr?.GetValue(null) as string;
            }
            catch
            {
                return null;
            }
        }

        private static bool IsAssociatedWithAppLook(string ext)
        {
            using var key = Registry.CurrentUser.OpenSubKey($@"Software\Classes\{ext}");
            return string.Equals(key?.GetValue(null) as string, ProgId, StringComparison.OrdinalIgnoreCase);
        }

        private void ApplyChanges()
        {
            var s = L10n.Current;
            var appExe = Process.GetCurrentProcess().MainModule?.FileName;
            if (string.IsNullOrWhiteSpace(appExe) || !File.Exists(appExe))
            {
                _status.Text = s.AssocNoExe;
                return;
            }

            try
            {
                // 注册共享 ProgID：双击调用 AppLook.exe "%1"
                using (var progKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgId}"))
                {
                    progKey?.SetValue(null, s.AssocProgDesc);
                    progKey?.SetValue("Treatment", 0, RegistryValueKind.DWord);
                    progKey?.SetValue("ThumbnailCutoff", 1, RegistryValueKind.DWord);
                }
                using (var iconKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgId}\DefaultIcon"))
                {
                    iconKey?.SetValue(null, $"\"{appExe}\",0");
                }
                using (var cmdKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgId}\shell\open\command"))
                {
                    cmdKey?.SetValue(null, $"\"{appExe}\" \"%1\"");
                }
                // 保持 AppLook 缩略图提供程序与 ProgID 同步（如果已注册缩略图 CLSID）
                using (var clsidCheck = Registry.CurrentUser.OpenSubKey($@"Software\Classes\CLSID\{ThumbClsid}"))
                {
                    if (clsidCheck != null)
                    {
                        using var thumbKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ProgId}\ShellEx\{ThumbIid}");
                        thumbKey?.SetValue(null, ThumbClsid);
                    }
                }

                // 注册 "打开方式 -> AppLook"
                using (var appKey = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Applications\AppLook.exe"))
                {
                    appKey?.SetValue("FriendlyAppName", "AppLook");
                }
                using (var appCmd = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Applications\AppLook.exe\shell\open\command"))
                {
                    appCmd?.SetValue(null, $"\"{appExe}\" \"%1\"");
                }
                using (var supTypes = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Applications\AppLook.exe\SupportedTypes"))
                {
                    foreach (var f in Formats)
                        supTypes?.SetValue(f.Ext, string.Empty);
                }

                using var backupKey = Registry.CurrentUser.CreateSubKey(BackupKeyPath);
                foreach (var it in _items)
                {
                    var extKeyPath = $@"Software\Classes\{it.Entry.Ext}";
                    if (it.Box.IsChecked == true)
                    {
                        using var cur = Registry.CurrentUser.OpenSubKey(extKeyPath);
                        var prev = cur?.GetValue(null) as string;
                        if (!string.IsNullOrEmpty(prev) && !string.Equals(prev, ProgId, StringComparison.OrdinalIgnoreCase))
                            backupKey?.SetValue(it.Entry.Ext, prev);

                        using var extKey = Registry.CurrentUser.CreateSubKey(extKeyPath);
                        extKey?.SetValue(null, ProgId);
                    }
                    else if (IsAssociatedWithAppLook(it.Entry.Ext))
                    {
                        var prev = backupKey?.GetValue(it.Entry.Ext) as string;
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

                SHChangeNotify(0x08000000, 0x0000, IntPtr.Zero, IntPtr.Zero);
                RefreshStates();
                _status.Text = s.AssocUpdatedOk;
                _status.Foreground = ThemeHelper.BrushFromHex(_isDark ? "#4ADE80" : "#157F3D");
            }
            catch (Exception ex)
            {
                _status.Text = s.AssocUpdateFailedPrefix + ex.Message;
                _status.Foreground = ThemeHelper.BrushFromHex(_isDark ? "#F87171" : "#C62828");
            }
        }
    }
}
