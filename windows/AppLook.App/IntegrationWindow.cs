using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using AppLook.Shared;
using Microsoft.Win32;

namespace AppLook.App
{
    /// <summary>
    /// Windows 空格预览与缩略图集成诊断窗口：检测 QuickLook 提权、插件状态、缩略图注册与 RustyFiles 开关
    /// </summary>
    internal sealed class IntegrationWindow : Window
    {
        private const string ThumbClsid = "{A79C6F91-6639-4988-AAD3-F5EBB529D8E6}";
        private const string ThumbIid = "{E357FCCD-A995-4576-B01F-234630154E96}";
        // 覆盖移动应用、桌面安装包与全套主机游戏包共 22 种缩略图格式
        private static readonly string[] ThumbExtensions =
        {
            ".apk", ".aab", ".apkm", ".apks", ".xapk", ".aar",
            ".ipa", ".tipa", ".hap", ".hsp", ".deb",
            ".pkg", ".nsp", ".xci", ".exfat", ".ffpfsc", ".xex",
            ".msix", ".appx", ".msixbundle", ".appxbundle", ".nupkg"
        };

        private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
        private const uint TOKEN_QUERY = 0x0008;
        private const int TokenElevation = 20;

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr OpenProcess(uint desiredAccess, bool inheritHandle, int processId);

        [DllImport("advapi32.dll", SetLastError = true)]
        private static extern bool OpenProcessToken(IntPtr processHandle, uint desiredAccess, out IntPtr tokenHandle);

        [DllImport("advapi32.dll", SetLastError = true)]
        private static extern bool GetTokenInformation(IntPtr tokenHandle, int tokenInformationClass, out int tokenInformation, int tokenInformationLength, out int returnLength);

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern bool CloseHandle(IntPtr handle);

        [DllImport("shell32.dll")]
        private static extern void SHChangeNotify(uint wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);

        private readonly bool _isDark;
        private readonly StackPanel _cardsStack = new();
        private readonly Brush _cardBg;
        private readonly Brush _border;
        private readonly Brush _text;
        private readonly Brush _muted;
        private readonly Brush _okBrush;
        private readonly Brush _warnBrush;
        private readonly Brush _errBrush;
        private readonly Style _btnStyle;
        private readonly Style _primaryStyle;
        private CancellationTokenSource _preCacheCts;

        public IntegrationWindow(bool isDark)
        {
            _isDark = isDark;
            ThemeHelper.ApplyTitleBarTheme(this, isDark);
            Closed += (_, _) =>
            {
                try { _preCacheCts?.Cancel(); _preCacheCts?.Dispose(); } catch { }
                _preCacheCts = null;
            };

            var s = L10n.Current;
            Title = s.IntTitle;
            Width = 650;
            Height = 620;
            MinWidth = 540;
            MinHeight = 480;
            WindowStartupLocation = WindowStartupLocation.CenterOwner;

            Background = ThemeHelper.BrushFromHex(isDark ? "#1C1D21" : "#F4F5F7");
            _cardBg = ThemeHelper.BrushFromHex(isDark ? "#26282E" : "#FFFFFF");
            _border = ThemeHelper.BrushFromHex(isDark ? "#383B44" : "#E2E5EA");
            _text = ThemeHelper.BrushFromHex(isDark ? "#EEF0F4" : "#181A1F");
            _muted = ThemeHelper.BrushFromHex(isDark ? "#9DA4B2" : "#606774");
            _okBrush = ThemeHelper.BrushFromHex(isDark ? "#4ADE80" : "#157F3D");
            _warnBrush = ThemeHelper.BrushFromHex(isDark ? "#FBBF24" : "#B45309");
            _errBrush = ThemeHelper.BrushFromHex(isDark ? "#F87171" : "#C62828");

            var btnBg = ThemeHelper.BrushFromHex(isDark ? "#2F323A" : "#F3F4F6");
            var btnHover = ThemeHelper.BrushFromHex(isDark ? "#3B3F4A" : "#E5E7EB");
            var accent = ThemeHelper.BrushFromHex("#2563EB");

            Foreground = _text;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");
            _btnStyle = MainWindow.CreateRoundedButtonStyle(btnBg, btnHover, _border, _text);
            _primaryStyle = MainWindow.CreateRoundedButtonStyle(accent, ThemeHelper.BrushFromHex("#1D4ED8"), accent, Brushes.White);

            var root = new DockPanel { Margin = new Thickness(16) };

            var subtitle = new TextBlock
            {
                Text = s.IntSubtitle,
                Foreground = _muted,
                FontSize = 12.5,
                Margin = new Thickness(0, 0, 0, 12),
                TextWrapping = TextWrapping.Wrap
            };
            DockPanel.SetDock(subtitle, Dock.Top);
            root.Children.Add(subtitle);

            var footer = new DockPanel { Margin = new Thickness(0, 12, 0, 0) };
            var btnRefresh = new Button { Content = s.IntRefresh, Style = _btnStyle, Padding = new Thickness(12, 6, 12, 6), Cursor = Cursors.Hand };
            btnRefresh.Click += (_, _) => RebuildDiagnostics();
            DockPanel.SetDock(btnRefresh, Dock.Left);
            footer.Children.Add(btnRefresh);

            var btnClose = new Button { Content = s.AssocClose, Style = _btnStyle, Padding = new Thickness(14, 6, 14, 6), HorizontalAlignment = HorizontalAlignment.Right, IsCancel = true, Cursor = Cursors.Hand };
            footer.Children.Add(btnClose);
            DockPanel.SetDock(footer, Dock.Bottom);
            root.Children.Add(footer);

            root.Children.Add(new ScrollViewer
            {
                Content = _cardsStack,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto
            });

            Content = root;
            RebuildDiagnostics();
        }

        private void RebuildDiagnostics()
        {
            _cardsStack.Children.Clear();
            var s = L10n.Current;

            // 1. QL-Win / QuickLook 状态与提权检测
            var qlExe = FindQuickLookExe();
            var qlStoreDir = FindStoreQuickLookDir();
            var qlProcs = Process.GetProcessesByName("QuickLook");
            var qlRunning = qlProcs.Length > 0;
            var qlElevated = qlRunning && qlProcs.Any(IsProcessElevated);

            string qlStatus;
            Brush qlColor;
            var qlActions = new List<Button>();

            if (qlRunning && qlElevated)
            {
                qlStatus = s.IntQlElevatedWarn;
                qlColor = _errBrush;
            }
            else if (qlRunning)
            {
                qlStatus = s.IntQlRunningOk + (qlExe != null ? $"\n{qlExe}" : "");
                qlColor = _okBrush;
            }
            else if (qlExe != null || qlStoreDir != null)
            {
                qlStatus = s.IntQlStopped + (qlExe != null ? $"\n{qlExe}" : "");
                qlColor = _warnBrush;
                if (qlExe != null)
                {
                    qlActions.Add(MakeBtn(s.IntStartQuickLook, primary: true, () =>
                    {
                        try
                        {
                            ThemeHelper.StartUnelevated(qlExe);
                            System.Threading.Thread.Sleep(500);
                            RebuildDiagnostics();
                        }
                        catch (Exception ex)
                        {
                            MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
                        }
                    }));
                }
            }
            else
            {
                qlStatus = s.IntQlNotInstalled;
                qlColor = _errBrush;
                qlActions.Add(MakeBtn(s.IntDownloadQuickLook, primary: true, () =>
                    ThemeHelper.OpenExternalUrl("https://github.com/QL-Win/QuickLook/releases")));
            }
            _cardsStack.Children.Add(BuildCard(s.IntQuickLookTitle, qlStatus, qlColor, qlActions));

            // 2. QuickLook.Plugin.AppLook 状态
            var pluginDll = FindInstalledPluginDll();
            var pluginActions = new List<Button>();
            string pluginStatus;
            Brush pluginColor;
            if (pluginDll != null)
            {
                var ver = FileVersionInfo.GetVersionInfo(pluginDll).FileVersion ?? "0.3.2";
                var dir = Path.GetDirectoryName(pluginDll);
                pluginStatus = string.Format(s.IntPluginInstalled, ver, dir);
                pluginColor = _okBrush;
                pluginActions.Add(MakeBtn(s.IntOpenFolder, primary: false, () => OpenInShell(dir)));
            }
            else
            {
                pluginStatus = s.IntPluginMissing;
                pluginColor = _warnBrush;
            }
            _cardsStack.Children.Add(BuildCard(s.IntPluginTitle, pluginStatus, pluginColor, pluginActions));

            // 3. Windows Shell 缩略图扩展状态
            var registeredThumbDll = GetRegisteredThumbnailDll();
            var thumbRegistered = !string.IsNullOrWhiteSpace(registeredThumbDll) && File.Exists(registeredThumbDll);
            var thumbActions = new List<Button>
            {
                MakeBtn(s.IntRegisterThumb, primary: !thumbRegistered, () => RegisterThumbnails(clearCache: false)),
                MakeBtn(s.IntRebuildThumbCache, primary: false, () => RegisterThumbnails(clearCache: true))
            };
            if (thumbRegistered)
                thumbActions.Add(MakeBtn(s.IntUnregisterThumb, primary: false, UnregisterThumbnails));

            var thumbStatus = thumbRegistered
                ? string.Format(s.IntThumbRegistered, registeredThumbDll)
                : s.IntThumbMissing;
            _cardsStack.Children.Add(BuildCard(s.IntThumbTitle, thumbStatus, thumbRegistered ? _okBrush : _muted, thumbActions));

            // 4. RustyFiles 集成检测
            var rfSettings = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "rustyfiles", "settings.toml");
            var rfActions = new List<Button>();
            string rfStatus;
            Brush rfColor;
            if (File.Exists(rfSettings))
            {
                var content = File.ReadAllText(rfSettings, Encoding.UTF8);
                var m = Regex.Match(content, @"^\s*space_quicklook\s*=\s*(true|false)", RegexOptions.Multiline | RegexOptions.IgnoreCase);
                var enabled = m.Success && string.Equals(m.Groups[1].Value, "true", StringComparison.OrdinalIgnoreCase);
                if (enabled)
                {
                    rfStatus = s.IntRustyEnabled;
                    rfColor = _okBrush;
                }
                else
                {
                    rfStatus = s.IntRustyDisabledWarn;
                    rfColor = _warnBrush;
                    rfActions.Add(MakeBtn(s.IntEnableRustyQl, primary: true, () => EnableRustyFilesQuickLook(rfSettings)));
                }
                rfActions.Add(MakeBtn(s.IntOpenFolder, primary: false, () => OpenInShell(Path.GetDirectoryName(rfSettings))));
            }
            else
            {
                rfStatus = s.IntRustyNotFound;
                rfColor = _muted;
            }
            _cardsStack.Children.Add(BuildCard(s.IntRustyTitle, rfStatus, rfColor, rfActions));

            // 5. Nintendo Switch 密钥与封面批量预缓存工具
            var zh = L10n.IsZh;
            var prodKeysPath = FindExistingSwitchProdKeys();
            var swCacheDir = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "AppLook", "cache", "switch");
            int cachedGames = 0;
            try
            {
                if (Directory.Exists(swCacheDir))
                    cachedGames = Directory.GetDirectories(swCacheDir).Length;
            }
            catch { }

            string swStatus = prodKeysPath != null
                ? (zh
                    ? $"已检测到 prod.keys：{prodKeysPath}\n已缓存 Switch 游戏封面：{cachedGames} 款（支持桌面离线缩略图）"
                    : $"Detected prod.keys: {prodKeysPath}\nCached Switch game covers: {cachedGames}")
                : (zh
                    ? $"未检测到本机 prod.keys（已缓存在线封面：{cachedGames} 款）\n可导入自备 prod.keys 实现纯离线解密，或一键扫描 ROM 目录批量点亮桌面缩略图"
                    : $"No local prod.keys found (cached online covers: {cachedGames})\nImport your own prod.keys for offline decryption, or batch pre-cache a ROM folder");
            Brush swColor = prodKeysPath != null || cachedGames > 0 ? _okBrush : _muted;

            var swActions = new List<Button>
            {
                MakeBtn(zh ? "导入 prod.keys…" : "Import prod.keys…", primary: false, ImportSwitchProdKeys),
                MakeBtn(zh ? "扫描目录预缓存封面…" : "Pre-cache Switch Folder…", primary: true, StartBatchPreCacheSwitchFolder),
                MakeBtn(zh ? "打开缓存目录" : "Open Cache Folder", primary: false, () =>
                {
                    Directory.CreateDirectory(swCacheDir);
                    OpenInShell(swCacheDir);
                })
            };
            _cardsStack.Children.Add(BuildCard(
                zh ? "Nintendo Switch 封面与密钥配置" : "Nintendo Switch Covers & Keys",
                swStatus,
                swColor,
                swActions));

            // 6. 自定义 CSS 样式目录
            var cssDir = CoreBridge.CustomCssDirectory;
            var cssActions = new List<Button>
            {
                MakeBtn(s.IntOpenCssFolder, primary: false, () =>
                {
                    Directory.CreateDirectory(cssDir);
                    OpenInShell(cssDir);
                })
            };
            _cardsStack.Children.Add(BuildCard(s.IntCssTitle, string.Format(s.IntCssDesc, cssDir), _muted, cssActions));
        }

        /// <summary>
        /// 按标准路径探测本机是否已备有 Switch prod.keys
        /// </summary>
        private static string FindExistingSwitchProdKeys()
        {
            var appData = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
            var localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            var userProfile = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            var cands = new[]
            {
                Path.Combine(appData, "AppLook", "prod.keys"),
                Path.Combine(localAppData, "AppLook", "prod.keys"),
                Path.Combine(userProfile, ".switch", "prod.keys"),
                Path.Combine(appData, "PKGViewer", "prod.keys"),
                Path.Combine(appData, "Ryujinx", "system", "prod.keys"),
                Path.Combine(appData, "yuzu", "keys", "prod.keys"),
                Path.Combine(appData, "suyu", "keys", "prod.keys"),
                Path.Combine(appData, "sudachi", "keys", "prod.keys"),
                Path.Combine(appData, "eden", "keys", "prod.keys")
            };
            return cands.FirstOrDefault(p => !string.IsNullOrWhiteSpace(p) && File.Exists(p));
        }

        /// <summary>
        /// 导入用户自备的 prod.keys 至 AppLook 配置目录并授予缩略图沙箱只读权限
        /// </summary>
        private void ImportSwitchProdKeys()
        {
            var zh = L10n.IsZh;
            var dlg = new OpenFileDialog
            {
                Title = zh ? "选择本地 Switch prod.keys 文件" : "Select Switch prod.keys",
                Filter = "Switch Keys (prod.keys)|prod.keys;*.keys|All Files|*.*"
            };
            if (dlg.ShowDialog(this) != true) return;

            try
            {
                var content = File.ReadAllText(dlg.FileName, Encoding.UTF8);
                if (content.IndexOf("header_key", StringComparison.OrdinalIgnoreCase) < 0)
                {
                    MessageBox.Show(
                        this,
                        zh ? "所选文件未包含有效的 header_key，请确认选择的是正确的 prod.keys" : "Selected file does not contain a valid header_key",
                        "AppLook",
                        MessageBoxButton.OK,
                        MessageBoxImage.Warning);
                    return;
                }

                var destDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "AppLook");
                Directory.CreateDirectory(destDir);
                var destFile = Path.Combine(destDir, "prod.keys");
                File.Copy(dlg.FileName, destFile, overwrite: true);
                SwitchMetadataFetcher.GrantAppContainerReadAcl(destDir, isDirectory: true);
                SwitchMetadataFetcher.GrantAppContainerReadAcl(destFile, isDirectory: false);

                RebuildDiagnostics();
                MessageBox.Show(
                    this,
                    zh ? $"已导入 prod.keys 至 {destFile}\n现已支持离线解密 Switch 封面与元数据" : $"Imported prod.keys to {destFile}",
                    "AppLook",
                    MessageBoxButton.OK,
                    MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        /// <summary>
        /// 批量扫描指定目录中的 Switch .xci / .nsp 文件并预缓存官方封面，同时通知资源管理器刷新缩略图
        /// </summary>
        private void StartBatchPreCacheSwitchFolder()
        {
            var zh = L10n.IsZh;
            var folder = MainWindow.PickExportFolderForOwner(
                this,
                zh ? "选择要预缓存封面的 Switch ROM 文件夹" : "Choose Switch ROM folder to pre-cache covers");
            if (string.IsNullOrWhiteSpace(folder)) return;

            try { _preCacheCts?.Cancel(); _preCacheCts?.Dispose(); } catch { }
            var cts = new CancellationTokenSource();
            _preCacheCts = cts;
            var ct = cts.Token;

            var origTitle = Title;
            Title = zh ? "正在扫描并缓存 Switch 封面…" : "Pre-caching Switch covers…";

            Task.Run(async () =>
            {
                try
                {
                    int hit = await SwitchMetadataFetcher.PreCacheDirectoryAsync(folder, ct, (done, total, name) =>
                    {
                        _ = Dispatcher.BeginInvoke(new Action(() =>
                        {
                            if (!ct.IsCancellationRequested)
                                Title = zh ? $"Switch 封面预缓存 ({done}/{total}) - {name}" : $"Caching Switch covers ({done}/{total}) - {name}";
                        }));
                    }).ConfigureAwait(false);

                    if (ct.IsCancellationRequested) return;
                    _ = Dispatcher.BeginInvoke(new Action(() =>
                    {
                        Title = origTitle;
                        RebuildDiagnostics();
                        MessageBox.Show(
                            this,
                            zh
                                ? $"扫描完成：共成功缓存并通知刷新 {hit} 个 Switch 文件的官方封面\n若资源管理器仍显示旧图标，请按 F5 或点击上方「清理缩略图缓存」"
                                : $"Completed: cached and notified {hit} Switch game covers",
                            "AppLook",
                            MessageBoxButton.OK,
                            MessageBoxImage.Information);
                    }));
                }
                catch (OperationCanceledException) { }
                catch (Exception ex)
                {
                    _ = Dispatcher.BeginInvoke(new Action(() =>
                    {
                        Title = origTitle;
                        MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Warning);
                    }));
                }
            }, ct);
        }

        private Border BuildCard(string title, string statusText, Brush statusBrush, List<Button> actions)
        {
            var card = new Border
            {
                Background = _cardBg,
                BorderBrush = _border,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(14, 12, 14, 12),
                Margin = new Thickness(0, 0, 0, 10)
            };

            var sp = new StackPanel();
            sp.Children.Add(new TextBlock
            {
                Text = title,
                FontWeight = FontWeights.SemiBold,
                FontSize = 13,
                Foreground = _text,
                Margin = new Thickness(0, 0, 0, 5)
            });
            sp.Children.Add(new TextBlock
            {
                Text = statusText,
                FontSize = 12,
                Foreground = statusBrush,
                TextWrapping = TextWrapping.Wrap,
                LineHeight = 18
            });

            if (actions != null && actions.Count > 0)
            {
                var bar = new WrapPanel { Margin = new Thickness(0, 9, 0, 0) };
                foreach (var b in actions)
                {
                    b.Margin = new Thickness(0, 0, 8, 4);
                    bar.Children.Add(b);
                }
                sp.Children.Add(bar);
            }

            card.Child = sp;
            return card;
        }

        private Button MakeBtn(string label, bool primary, Action onClick)
        {
            var btn = new Button
            {
                Content = label,
                Style = primary ? _primaryStyle : _btnStyle,
                Padding = new Thickness(11, 4, 11, 4),
                Cursor = Cursors.Hand
            };
            btn.Click += (_, _) => onClick();
            return btn;
        }

        private void EnableRustyFilesQuickLook(string settingsPath)
        {
            var s = L10n.Current;
            try
            {
                var content = File.ReadAllText(settingsPath, Encoding.UTF8);
                var rx = new Regex(@"^(\s*space_quicklook\s*=\s*)(true|false)", RegexOptions.Multiline | RegexOptions.IgnoreCase);
                string updated;
                if (rx.IsMatch(content))
                    updated = rx.Replace(content, "${1}true");
                else
                    updated = content.TrimEnd() + Environment.NewLine + "space_quicklook = true" + Environment.NewLine;

                File.WriteAllText(settingsPath, updated, new UTF8Encoding(false));
                RebuildDiagnostics();
                MessageBox.Show(this, s.IntRustyUpdatedMsg, "AppLook", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void RegisterThumbnails(bool clearCache)
        {
            var s = L10n.Current;
            var srcDll = FindThumbnailSourceDll();
            if (srcDll == null)
            {
                MessageBox.Show(this, s.IntThumbRegNoDll, "AppLook", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            try
            {
                var installDir = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "AppLook", "ShellThumbnail");
                Directory.CreateDirectory(installDir);

                var destDll = Path.Combine(installDir, "applook_thumb.dll");
                if (!string.Equals(Path.GetFullPath(srcDll), Path.GetFullPath(destDll), StringComparison.OrdinalIgnoreCase))
                {
                    try
                    {
                        File.Copy(srcDll, destDll, overwrite: true);
                    }
                    catch
                    {
                        var stamp = DateTime.UtcNow.ToString("yyyyMMddHHmmss");
                        destDll = Path.Combine(installDir, $"applook_thumb_{stamp}.dll");
                        File.Copy(srcDll, destDll, overwrite: true);
                    }
                }

                // 授予 AppContainer 缩略图隔离沙箱只读执行权限 (S-1-15-2-1)
                try
                {
                    var psi = new ProcessStartInfo
                    {
                        FileName = "icacls.exe",
                        Arguments = $"\"{installDir}\" /grant \"*S-1-15-2-1:(OI)(CI)(RX)\" /T /Q",
                        UseShellExecute = false,
                        CreateNoWindow = true
                    };
                    using var p = Process.Start(psi);
                    p?.WaitForExit(5000);

                    var switchCacheDir = Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                        "AppLook", "cache", "switch");
                    Directory.CreateDirectory(switchCacheDir);
                    var psiCache = new ProcessStartInfo
                    {
                        FileName = "icacls.exe",
                        Arguments = $"\"{switchCacheDir}\" /grant \"*S-1-15-2-1:(OI)(CI)(RX)\" /T /Q",
                        UseShellExecute = false,
                        CreateNoWindow = true
                    };
                    using var pc = Process.Start(psiCache);
                    pc?.WaitForExit(5000);
                }
                catch { }

                using (var clsidKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\CLSID\{ThumbClsid}"))
                    clsidKey?.SetValue(null, "AppLook Package Thumbnail Provider");
                using (var inprocKey = Registry.CurrentUser.CreateSubKey($@"Software\Classes\CLSID\{ThumbClsid}\InprocServer32"))
                {
                    inprocKey?.SetValue(null, destDll);
                    inprocKey?.SetValue("ThreadingModel", "Apartment");
                }

                using (var progKey = Registry.CurrentUser.CreateSubKey(@"Software\Classes\AppLook.Package"))
                {
                    progKey?.SetValue("Treatment", 0, RegistryValueKind.DWord);
                    progKey?.SetValue("ThumbnailCutoff", 1, RegistryValueKind.DWord);
                }
                using (var progThumb = Registry.CurrentUser.CreateSubKey($@"Software\Classes\AppLook.Package\ShellEx\{ThumbIid}"))
                    progThumb?.SetValue(null, ThumbClsid);

                foreach (var ext in ThumbExtensions)
                {
                    using (var extRoot = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ext}"))
                    {
                        extRoot?.SetValue("Treatment", 0, RegistryValueKind.DWord);
                        extRoot?.SetValue("ThumbnailCutoff", 1, RegistryValueKind.DWord);
                    }
                    using (var extThumb = Registry.CurrentUser.CreateSubKey($@"Software\Classes\{ext}\ShellEx\{ThumbIid}"))
                        extThumb?.SetValue(null, ThumbClsid);

                    using (var sfaRoot = Registry.CurrentUser.CreateSubKey($@"Software\Classes\SystemFileAssociations\{ext}"))
                    {
                        sfaRoot?.SetValue("Treatment", 0, RegistryValueKind.DWord);
                        sfaRoot?.SetValue("ThumbnailCutoff", 1, RegistryValueKind.DWord);
                    }
                    using (var sfaThumb = Registry.CurrentUser.CreateSubKey($@"Software\Classes\SystemFileAssociations\{ext}\ShellEx\{ThumbIid}"))
                        sfaThumb?.SetValue(null, ThumbClsid);
                }

                RefreshShellCache(clearCache);
                RebuildDiagnostics();
                MessageBox.Show(this, s.IntThumbRegOk, "AppLook", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private void UnregisterThumbnails()
        {
            var s = L10n.Current;
            try
            {
                foreach (var ext in ThumbExtensions)
                {
                    foreach (var p in new[]
                    {
                        $@"Software\Classes\{ext}\ShellEx\{ThumbIid}",
                        $@"Software\Classes\SystemFileAssociations\{ext}\ShellEx\{ThumbIid}"
                    })
                    {
                        using var k = Registry.CurrentUser.OpenSubKey(p);
                        if (string.Equals(k?.GetValue(null) as string, ThumbClsid, StringComparison.OrdinalIgnoreCase))
                            Registry.CurrentUser.DeleteSubKeyTree(p, throwOnMissingSubKey: false);
                    }
                }
                Registry.CurrentUser.DeleteSubKeyTree($@"Software\Classes\AppLook.Package\ShellEx\{ThumbIid}", false);
                Registry.CurrentUser.DeleteSubKeyTree($@"Software\Classes\CLSID\{ThumbClsid}", false);

                RefreshShellCache(restartExplorer: false);
                RebuildDiagnostics();
                MessageBox.Show(this, s.IntThumbUnregOk, "AppLook", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }

        private static void RefreshShellCache(bool restartExplorer)
        {
            SHChangeNotify(0x08000000, 0, IntPtr.Zero, IntPtr.Zero);
            try
            {
                using var p = Process.Start(new ProcessStartInfo("ie4uinit.exe", "-show")
                {
                    UseShellExecute = false,
                    CreateNoWindow = true
                });
                p?.WaitForExit(3000);
            }
            catch { }

            if (restartExplorer)
            {
                try
                {
                    foreach (var exp in Process.GetProcessesByName("explorer"))
                    {
                        try { exp.Kill(); } catch { }
                    }
                    System.Threading.Thread.Sleep(700);
                    var cacheDir = Path.Combine(
                        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                        "Microsoft", "Windows", "Explorer");
                    if (Directory.Exists(cacheDir))
                    {
                        foreach (var db in Directory.GetFiles(cacheDir, "thumbcache_*.db"))
                        {
                            try { File.Delete(db); } catch { }
                        }
                    }
                }
                finally
                {
                    try { Process.Start("explorer.exe"); } catch { }
                }
            }
        }

        private static bool IsProcessElevated(Process proc)
        {
            var hProc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, proc.Id);
            if (hProc == IntPtr.Zero)
                return Marshal.GetLastWin32Error() == 5; // ERROR_ACCESS_DENIED => higher integrity

            try
            {
                if (!OpenProcessToken(hProc, TOKEN_QUERY, out var hToken))
                    return Marshal.GetLastWin32Error() == 5;

                try
                {
                    if (GetTokenInformation(hToken, TokenElevation, out int elevated, sizeof(int), out _))
                        return elevated != 0;
                    return false;
                }
                finally
                {
                    CloseHandle(hToken);
                }
            }
            finally
            {
                CloseHandle(hProc);
            }
        }

        private static string FindQuickLookExe()
        {
            var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            var pf = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
            var pf86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
            var candidates = new[]
            {
                Path.Combine(local, "Programs", "QuickLook", "QuickLook.exe"),
                Path.Combine(pf, "QuickLook", "QuickLook.exe"),
                Path.Combine(pf86, "QuickLook", "QuickLook.exe")
            };
            return candidates.FirstOrDefault(c => !string.IsNullOrEmpty(c) && File.Exists(c));
        }

        private static string FindStoreQuickLookDir()
        {
            var pkgRoot = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Packages");
            if (!Directory.Exists(pkgRoot)) return null;
            try
            {
                return Directory.GetDirectories(pkgRoot, "21090PaddyXu.QuickLook_*").FirstOrDefault();
            }
            catch
            {
                return null;
            }
        }

        private static string FindInstalledPluginDll()
        {
            var candidates = new List<string>();
            var roaming = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
            if (!string.IsNullOrEmpty(roaming))
            {
                candidates.Add(Path.Combine(
                    roaming, "pooi.moe", "QuickLook", "QuickLook.Plugin",
                    "QuickLook.Plugin.AppLook", "QuickLook.Plugin.AppLook.dll"));
            }

            var storeDir = FindStoreQuickLookDir();
            if (!string.IsNullOrEmpty(storeDir))
            {
                candidates.Add(Path.Combine(
                    storeDir, "LocalCache", "Roaming", "pooi.moe", "QuickLook",
                    "QuickLook.Plugin", "QuickLook.Plugin.AppLook", "QuickLook.Plugin.AppLook.dll"));
            }

            return candidates.FirstOrDefault(File.Exists);
        }

        private static string GetRegisteredThumbnailDll()
        {
            try
            {
                using var k = Registry.CurrentUser.OpenSubKey($@"Software\Classes\CLSID\{ThumbClsid}\InprocServer32");
                return k?.GetValue(null) as string;
            }
            catch
            {
                return null;
            }
        }

        private static string FindThumbnailSourceDll()
        {
            var arch = CoreBridge.CurrentArchFolder();
            var exeDir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location)
                         ?? AppDomain.CurrentDomain.BaseDirectory;
            var localThumb = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "AppLook", "ShellThumbnail", "applook_thumb.dll");

            var candidates = new[]
            {
                Path.Combine(exeDir, "shell", $"applook_thumb_{arch}.dll"),
                Path.Combine(exeDir, "shell", "applook_thumb.dll"),
                Path.Combine(exeDir, $"applook_thumb_{arch}.dll"),
                Path.Combine(exeDir, "applook_thumb.dll"),
                localThumb
            };
            return candidates.FirstOrDefault(File.Exists);
        }

        private static void OpenInShell(string path)
        {
            if (string.IsNullOrWhiteSpace(path) || !Directory.Exists(path)) return;
            try
            {
                Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
            }
            catch { }
        }
    }
}
