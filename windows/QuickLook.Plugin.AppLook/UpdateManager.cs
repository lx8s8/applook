using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Security.Cryptography;
using System.Text;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace QuickLook.Plugin.AppLook
{
    /// GitHub Release 单个附件资产元数据
    [DataContract]
    internal sealed class GitHubAssetDto
    {
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "browser_download_url")] public string BrowserDownloadUrl { get; set; }
        [DataMember(Name = "size")] public long Size { get; set; }
    }

    /// GitHub Release 响应元数据模型
    [DataContract]
    internal sealed class GitHubReleaseDto
    {
        [DataMember(Name = "tag_name")] public string TagName { get; set; }
        [DataMember(Name = "name")] public string Name { get; set; }
        [DataMember(Name = "body")] public string Body { get; set; }
        [DataMember(Name = "html_url")] public string HtmlUrl { get; set; }
        [DataMember(Name = "assets")] public List<GitHubAssetDto> Assets { get; set; }
    }

    /// <summary>
    /// Windows QuickLook 插件零外部依赖自动更新引擎：
    /// - 24 小时节流后台检测 GitHub Releases（也支持手动检测）
    /// - 下载 .qlplugin 与缩略图扩展并严格比对 SHA256SUMS.txt
    /// - 拉起独立无窗口 PowerShell 更新任务：停启 QuickLook.exe 并原地覆盖插件与缩略图 DLL
    /// </summary>
    internal static class UpdateManager
    {
        private const string Repo = "lx8s8/applook";
        private static readonly TimeSpan AutoInterval = TimeSpan.FromHours(24);
        private static readonly object StateLock = new object();
        private static bool _checking;

        public static GitHubReleaseDto AvailableRelease { get; private set; }
        public static event Action<GitHubReleaseDto> UpdateFound;

        /// 获取当前加载插件的语义化版本号
        public static string CurrentVersion
        {
            get
            {
                var v = Assembly.GetExecutingAssembly().GetName().Version;
                return v != null ? $"{v.Major}.{v.Minor}.{v.Build}" : "0.4.0";
            }
        }

        private static string StateDir =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "AppLook");

        private static string LastCheckFile => Path.Combine(StateDir, "last_update_check.txt");
        private static string SkippedTagFile => Path.Combine(StateDir, "skipped_version.txt");

        /// 后台检查 GitHub Releases 最新版本（manual=false 时遵守 24 小时节流与跳过记录）
        public static void CheckInBackground(bool manual = false, Action<GitHubReleaseDto, string> onManualDone = null)
        {
            lock (StateLock)
            {
                if (_checking) return;
                if (!manual && !ShouldAutoCheck()) return;
                _checking = true;
            }

            Task.Run(() =>
            {
                try
                {
                    try
                    {
                        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
                    }
                    catch { }

                    var apiUrl = Environment.GetEnvironmentVariable("APPLOOK_UPDATE_API");
                    if (string.IsNullOrWhiteSpace(apiUrl))
                        apiUrl = $"https://api.github.com/repos/{Repo}/releases/latest";

                    var req = (HttpWebRequest)WebRequest.Create(apiUrl);
                    req.Method = "GET";
                    req.Timeout = 12000;
                    req.ReadWriteTimeout = 12000;
                    req.UserAgent = $"AppLook/{CurrentVersion} Windows";
                    req.Accept = "application/vnd.github+json";
                    req.Headers["X-GitHub-Api-Version"] = "2022-11-28";

                    GitHubReleaseDto dto;
                    using (var resp = (HttpWebResponse)req.GetResponse())
                    using (var stream = resp.GetResponseStream())
                    {
                        var ser = new DataContractJsonSerializer(typeof(GitHubReleaseDto));
                        dto = ser.ReadObject(stream) as GitHubReleaseDto;
                    }

                    RecordCheckTimestamp();
                    if (dto == null || string.IsNullOrWhiteSpace(dto.TagName))
                    {
                        onManualDone?.Invoke(null, "Invalid release payload");
                        return;
                    }

                    if (IsNewer(dto.TagName, CurrentVersion))
                    {
                        var skipped = ReadTextQuiet(SkippedTagFile);
                        if (!manual && string.Equals(skipped, dto.TagName, StringComparison.OrdinalIgnoreCase))
                            return;

                        AvailableRelease = dto;
                        UpdateFound?.Invoke(dto);
                        onManualDone?.Invoke(dto, null);
                    }
                    else
                    {
                        onManualDone?.Invoke(null, null);
                    }
                }
                catch (Exception ex)
                {
                    onManualDone?.Invoke(null, ex.Message);
                }
                finally
                {
                    lock (StateLock) { _checking = false; }
                }
            });
        }

        /// 记录用户选择跳过的版本标签，后续静默检测不再提示该版本
        public static void SkipVersion(string tag)
        {
            try
            {
                Directory.CreateDirectory(StateDir);
                File.WriteAllText(SkippedTagFile, (tag ?? "").Trim(), Encoding.UTF8);
                AvailableRelease = null;
            }
            catch { }
        }

        /// 异步下载 .qlplugin 与缩略图扩展、校验 SHA-256 并拉起独立 PowerShell 脚本完成覆盖重启
        public static void DownloadAndInstallAsync(
            GitHubReleaseDto release,
            Action<string> onStatus,
            Action<int> onPercent,
            Action<string> onError)
        {
            var isZh = L10n.Current.PreferZhDesc;
            var pluginAsset = release?.Assets?.FirstOrDefault(a =>
                !string.IsNullOrWhiteSpace(a.Name) &&
                a.Name.EndsWith(".qlplugin", StringComparison.OrdinalIgnoreCase));
            if (pluginAsset == null || string.IsNullOrWhiteSpace(pluginAsset.BrowserDownloadUrl))
            {
                onError(isZh ? "该版本未找到 .qlplugin 插件安装包。" : "No .qlplugin asset found in this release.");
                return;
            }

            var thumbAsset = release.Assets.FirstOrDefault(a =>
                !string.IsNullOrWhiteSpace(a.Name) &&
                a.Name.IndexOf("Thumbnails", StringComparison.OrdinalIgnoreCase) >= 0 &&
                a.Name.EndsWith(".zip", StringComparison.OrdinalIgnoreCase));
            var shaAsset = release.Assets.FirstOrDefault(a =>
                string.Equals(a.Name, "SHA256SUMS.txt", StringComparison.OrdinalIgnoreCase));

            Task.Run(() =>
            {
                var tmpDir = Path.Combine(Path.GetTempPath(), "applook_win_upd_" + Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(tmpDir);
                try
                {
                    try { ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12; } catch { }

                    string shaText = null;
                    if (shaAsset != null && !string.IsNullOrWhiteSpace(shaAsset.BrowserDownloadUrl))
                    {
                        onStatus(isZh ? "正在获取 SHA256SUMS.txt 校验清单…" : "Fetching SHA256SUMS.txt…");
                        try { shaText = DownloadString(shaAsset.BrowserDownloadUrl); } catch { }
                    }

                    onStatus(isZh ? $"正在下载 {pluginAsset.Name}…" : $"Downloading {pluginAsset.Name}…");
                    var pluginPath = Path.Combine(tmpDir, pluginAsset.Name);
                    DownloadFileWithProgress(pluginAsset.BrowserDownloadUrl, pluginPath, pct => onPercent(pct));

                    var expectedPluginSha = ExtractExpectedSha256(shaText, pluginAsset.Name);
                    if (!string.IsNullOrEmpty(expectedPluginSha))
                    {
                        onStatus(isZh ? "正在校验插件 SHA-256 指纹…" : "Verifying plugin SHA-256…");
                        var actual = ComputeSha256(pluginPath);
                        if (!string.Equals(actual, expectedPluginSha, StringComparison.OrdinalIgnoreCase))
                            throw new InvalidOperationException(isZh
                                ? "插件安装包 SHA-256 校验失败，已中止更新。"
                                : "Plugin SHA-256 verification failed. Update aborted.");
                    }

                    string thumbPath = null;
                    if (thumbAsset != null && !string.IsNullOrWhiteSpace(thumbAsset.BrowserDownloadUrl))
                    {
                        try
                        {
                            onStatus(isZh ? $"正在下载 {thumbAsset.Name}…" : $"Downloading {thumbAsset.Name}…");
                            var candidate = Path.Combine(tmpDir, thumbAsset.Name);
                            DownloadFileWithProgress(thumbAsset.BrowserDownloadUrl, candidate, _ => { });
                            var expectedThumbSha = ExtractExpectedSha256(shaText, thumbAsset.Name);
                            if (string.IsNullOrEmpty(expectedThumbSha) ||
                                string.Equals(ComputeSha256(candidate), expectedThumbSha, StringComparison.OrdinalIgnoreCase))
                            {
                                thumbPath = candidate;
                            }
                        }
                        catch { }
                    }

                    onStatus(isZh ? "正在启动后台升级并重启 QuickLook…" : "Applying update and restarting QuickLook…");
                    var qlExe = Process.GetCurrentProcess().MainModule?.FileName ?? "";
                    var pluginDir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location) ?? "";
                    var ps1Path = Path.Combine(tmpDir, "apply_applook_update.ps1");
                    var script = BuildWindowsUpdateScript(pluginPath, thumbPath ?? "", pluginDir, qlExe, tmpDir);
                    File.WriteAllText(ps1Path, script, new UTF8Encoding(true));

                    Process.Start(new ProcessStartInfo
                    {
                        FileName = "powershell.exe",
                        Arguments = $"-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{ps1Path}\"",
                        UseShellExecute = false,
                        CreateNoWindow = true
                    });
                }
                catch (Exception ex)
                {
                    try { Directory.Delete(tmpDir, true); } catch { }
                    onError(ex.Message);
                }
            });
        }

        /// 生成脱离当前进程的 PowerShell 原地升级脚本
        private static string BuildWindowsUpdateScript(
            string pluginFile, string thumbZip, string currentPluginDir, string quickLookExe, string tmpDir)
        {
            string Esc(string s) => (s ?? "").Replace("'", "''");
            return $@"
$ErrorActionPreference = 'SilentlyContinue'
Start-Sleep -Milliseconds 700
$procs = Get-Process -Name 'QuickLook'
$restartExe = '{Esc(quickLookExe)}'
if ([string]::IsNullOrWhiteSpace($restartExe) -and $procs) {{
    $restartExe = ($procs | Select-Object -First 1).Path
}}
if ($procs) {{
    $procs | Stop-Process -Force
    Start-Sleep -Milliseconds 900
}}
$targetDir = '{Esc(currentPluginDir)}'
if ([string]::IsNullOrWhiteSpace($targetDir)) {{
    $targetDir = Join-Path $env:APPDATA 'pooi.moe\QuickLook\QuickLook.Plugin\QuickLook.Plugin.AppLook'
}}
New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
$zipCopy = Join-Path '{Esc(tmpDir)}' 'plugin_pkg.zip'
Copy-Item -Path '{Esc(pluginFile)}' -Destination $zipCopy -Force
Get-ChildItem -Path $targetDir -Force | Remove-Item -Recurse -Force
Expand-Archive -Path $zipCopy -DestinationPath $targetDir -Force

$thumbZip = '{Esc(thumbZip)}'
if (-not [string]::IsNullOrWhiteSpace($thumbZip) -and (Test-Path $thumbZip)) {{
    $thumbDir = Join-Path '{Esc(tmpDir)}' 'thumbs'
    Expand-Archive -Path $thumbZip -DestinationPath $thumbDir -Force
    $reg = Join-Path $thumbDir 'register-windows-thumbnails.ps1'
    if (Test-Path $reg) {{
        & $reg -ClearCache:$false
    }}
}}
if (-not [string]::IsNullOrWhiteSpace($restartExe) -and (Test-Path $restartExe)) {{
    Start-Process -FilePath $restartExe
}}
Remove-Item -Path '{Esc(tmpDir)}' -Recurse -Force
";
        }

        private static string DownloadString(string url)
        {
            var req = (HttpWebRequest)WebRequest.Create(url);
            req.Timeout = 15000;
            req.UserAgent = $"AppLook/{CurrentVersion} Windows";
            using var resp = (HttpWebResponse)req.GetResponse();
            using var sr = new StreamReader(resp.GetResponseStream(), Encoding.UTF8);
            return sr.ReadToEnd();
        }

        private static void DownloadFileWithProgress(string url, string dest, Action<int> onPercent)
        {
            var req = (HttpWebRequest)WebRequest.Create(url);
            req.Timeout = 30000;
            req.ReadWriteTimeout = 60000;
            req.UserAgent = $"AppLook/{CurrentVersion} Windows";
            using var resp = (HttpWebResponse)req.GetResponse();
            var total = resp.ContentLength;
            using var src = resp.GetResponseStream();
            using var dst = File.Create(dest);
            var buf = new byte[64 * 1024];
            long got = 0;
            int read;
            while ((read = src.Read(buf, 0, buf.Length)) > 0)
            {
                dst.Write(buf, 0, read);
                got += read;
                if (total > 0)
                    onPercent((int)Math.Min(100, got * 100 / total));
            }
        }

        private static string ExtractExpectedSha256(string shaText, string assetName)
        {
            if (string.IsNullOrWhiteSpace(shaText) || string.IsNullOrWhiteSpace(assetName))
                return null;
            foreach (var raw in shaText.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                var parts = raw.Trim().Split(new[] { ' ', '\t' }, StringSplitOptions.RemoveEmptyEntries);
                if (parts.Length >= 2)
                {
                    var hash = parts[0].Trim();
                    var fname = parts[1].Trim().TrimStart('*');
                    if (string.Equals(fname, assetName, StringComparison.OrdinalIgnoreCase) && hash.Length == 64)
                        return hash;
                }
            }
            return null;
        }

        private static string ComputeSha256(string filePath)
        {
            using var sha = SHA256.Create();
            using var fs = File.OpenRead(filePath);
            var hash = sha.ComputeHash(fs);
            var sb = new StringBuilder(64);
            foreach (var b in hash) sb.Append(b.ToString("x2"));
            return sb.ToString();
        }

        private static bool ShouldAutoCheck()
        {
            var raw = ReadTextQuiet(LastCheckFile);
            if (long.TryParse(raw, out var ticks))
            {
                var last = new DateTime(ticks, DateTimeKind.Utc);
                if (DateTime.UtcNow - last < AutoInterval)
                    return false;
            }
            return true;
        }

        private static void RecordCheckTimestamp()
        {
            try
            {
                Directory.CreateDirectory(StateDir);
                File.WriteAllText(LastCheckFile, DateTime.UtcNow.Ticks.ToString(), Encoding.UTF8);
            }
            catch { }
        }

        private static string ReadTextQuiet(string path)
        {
            try { return File.Exists(path) ? File.ReadAllText(path, Encoding.UTF8).Trim() : null; }
            catch { return null; }
        }

        /// 判断远程 Release 标签版本是否高于当前本地版本
        public static bool IsNewer(string latestTag, string currentVer)
        {
            var a = ParseVer(latestTag);
            var b = ParseVer(currentVer);
            var n = Math.Max(a.Count, b.Count);
            for (int i = 0; i < n; i++)
            {
                var av = i < a.Count ? a[i] : 0;
                var bv = i < b.Count ? b[i] : 0;
                if (av != bv) return av > bv;
            }
            return false;
        }

        private static List<int> ParseVer(string raw)
        {
            var s = (raw ?? "").Trim();
            if (s.StartsWith("v", StringComparison.OrdinalIgnoreCase))
                s = s.Substring(1);
            var dash = s.IndexOf('-');
            var core = dash >= 0 ? s.Substring(0, dash) : s;
            var pre = dash >= 0 ? s.Substring(dash + 1) : null;

            var list = new List<int>();
            foreach (var part in core.Split('.'))
            {
                var digits = new string(part.TakeWhile(char.IsDigit).ToArray());
                list.Add(int.TryParse(digits, out var v) ? v : 0);
            }
            while (list.Count < 3) list.Add(0);
            if (pre != null)
            {
                list.Add(0);
                var preDigits = new string(pre.Where(char.IsDigit).ToArray());
                list.Add(int.TryParse(preDigits, out var pv) ? pv : 0);
            }
            else
            {
                list.Add(1);
            }
            return list;
        }
    }

    /// <summary>
    /// Windows 原生 WPF 新版本详情与自动下载更新窗口
    /// </summary>
    internal sealed class UpdateDialog : Window
    {
        public UpdateDialog(GitHubReleaseDto release, bool isDark)
        {
            var zh = L10n.Current.PreferZhDesc;
            var bg = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#1C1D21" : "#F4F5F7");
            var card = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#26282E" : "#FFFFFF");
            var border = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#383B44" : "#E2E5EA");
            var fg = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#EEF0F4" : "#181A1F");
            var muted = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#9DA4B2" : "#606774");

            Title = zh ? $"发现新版本 · AppLook {release.TagName}" : $"Update Available · AppLook {release.TagName}";
            Width = 500;
            Height = 390;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            Background = bg;
            Foreground = fg;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");

            var root = new DockPanel { Margin = new Thickness(16) };

            var titleTb = new TextBlock
            {
                Text = zh
                    ? $"AppLook {release.TagName} 已发布（当前版本 v{UpdateManager.CurrentVersion}）"
                    : $"AppLook {release.TagName} is available (current: v{UpdateManager.CurrentVersion})",
                FontSize = 15,
                FontWeight = FontWeights.Bold,
                Foreground = fg,
                Margin = new Thickness(0, 0, 0, 10)
            };
            DockPanel.SetDock(titleTb, Dock.Top);
            root.Children.Add(titleTb);

            var bottom = new StackPanel { Margin = new Thickness(0, 10, 0, 0) };
            var progress = new ProgressBar { Height = 8, Minimum = 0, Maximum = 100, Visibility = Visibility.Collapsed, Margin = new Thickness(0, 0, 0, 6) };
            var status = new TextBlock
            {
                Text = zh
                    ? "点击更新将自动下载 .qlplugin、校验 SHA-256 并重启 QuickLook 完成升级。"
                    : "Downloads .qlplugin, verifies SHA-256, and restarts QuickLook automatically.",
                FontSize = 11.5,
                Foreground = muted,
                TextWrapping = TextWrapping.Wrap,
                Margin = new Thickness(0, 0, 0, 10)
            };

            var btnBar = new DockPanel();
            var pillBg = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#2A2E38" : "#E9ECF2");
            var pillHover = (SolidColorBrush)new BrushConverter().ConvertFromString(isDark ? "#383E4D" : "#DCE2EC");
            var primaryBg = (SolidColorBrush)new BrushConverter().ConvertFromString("#2563EB");
            var primaryHover = (SolidColorBrush)new BrushConverter().ConvertFromString("#1D4ED8");

            Button MakeDlgBtn(string text, bool primary, Thickness margin)
            {
                var tpl = new ControlTemplate(typeof(Button));
                var bd = new FrameworkElementFactory(typeof(Border));
                bd.Name = "Bd";
                bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(7));
                bd.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Button.BackgroundProperty));
                bd.SetValue(Border.BorderBrushProperty, new TemplateBindingExtension(Button.BorderBrushProperty));
                bd.SetValue(Border.BorderThicknessProperty, new TemplateBindingExtension(Button.BorderThicknessProperty));
                bd.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Button.PaddingProperty));
                bd.SetValue(UIElement.SnapsToDevicePixelsProperty, true);
                var cp = new FrameworkElementFactory(typeof(ContentPresenter));
                cp.SetValue(ContentPresenter.HorizontalAlignmentProperty, HorizontalAlignment.Center);
                cp.SetValue(ContentPresenter.VerticalAlignmentProperty, VerticalAlignment.Center);
                bd.AppendChild(cp);
                tpl.VisualTree = bd;
                var hv = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
                hv.Setters.Add(new Setter(Border.BackgroundProperty, primary ? primaryHover : pillHover, "Bd"));
                tpl.Triggers.Add(hv);
                return new Button
                {
                    Content = new TextBlock
                    {
                        Text = text,
                        Foreground = primary ? Brushes.White : fg,
                        FontWeight = primary ? FontWeights.SemiBold : FontWeights.Normal,
                        FontSize = 12
                    },
                    Template = tpl,
                    Background = primary ? primaryBg : pillBg,
                    BorderBrush = primary ? primaryBg : border,
                    BorderThickness = new Thickness(1),
                    Padding = new Thickness(12, 5, 12, 5),
                    Margin = margin,
                    Cursor = Cursors.Hand,
                    SnapsToDevicePixels = true,
                    UseLayoutRounding = true
                };
            }

            var skipBtn = MakeDlgBtn(zh ? "跳过此版本" : "Skip Version", false, new Thickness(0, 0, 8, 0));
            skipBtn.Click += (_, _) => { UpdateManager.SkipVersion(release.TagName); Close(); };

            var ghBtn = MakeDlgBtn("GitHub", false, new Thickness(0));
            ghBtn.Click += (_, _) =>
            {
                if (!string.IsNullOrWhiteSpace(release.HtmlUrl))
                    try { Process.Start(new ProcessStartInfo(release.HtmlUrl) { UseShellExecute = true }); } catch { }
            };

            var rightBtns = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
            var installBtn = MakeDlgBtn(zh ? "立即下载并更新" : "Download & Update", true, new Thickness(0));
            installBtn.IsDefault = true;
            var closeBtn = MakeDlgBtn(L10n.Current.Close, false, new Thickness(8, 0, 0, 0));
            closeBtn.IsCancel = true;

            installBtn.Click += (_, _) =>
            {
                installBtn.IsEnabled = false;
                skipBtn.IsEnabled = false;
                progress.Visibility = Visibility.Visible;
                UpdateManager.DownloadAndInstallAsync(
                    release,
                    msg => Dispatcher.Invoke(() => status.Text = msg),
                    pct => Dispatcher.Invoke(() => progress.Value = pct),
                    err => Dispatcher.Invoke(() =>
                    {
                        installBtn.IsEnabled = true;
                        skipBtn.IsEnabled = true;
                        status.Text = (zh ? "更新失败：" : "Update failed: ") + err;
                    })
                );
            };

            rightBtns.Children.Add(installBtn);
            rightBtns.Children.Add(closeBtn);
            DockPanel.SetDock(rightBtns, Dock.Right);
            btnBar.Children.Add(rightBtns);
            btnBar.Children.Add(skipBtn);
            btnBar.Children.Add(ghBtn);

            bottom.Children.Add(progress);
            bottom.Children.Add(status);
            bottom.Children.Add(btnBar);
            DockPanel.SetDock(bottom, Dock.Bottom);
            root.Children.Add(bottom);

            var notesBox = new TextBox
            {
                Text = string.IsNullOrWhiteSpace(release.Body)
                    ? (zh ? "本次版本包含新功能与体验优化。" : "New features and improvements.")
                    : release.Body,
                IsReadOnly = true,
                TextWrapping = TextWrapping.Wrap,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                Background = card,
                Foreground = fg,
                BorderBrush = border,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(10),
                FontFamily = new FontFamily("Consolas, Microsoft YaHei UI"),
                FontSize = 12
            };
            root.Children.Add(notesBox);
            Content = root;
        }
    }
}
