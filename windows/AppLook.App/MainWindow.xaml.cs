using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Runtime.InteropServices;
using System.Runtime.Serialization.Json;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Xml.Linq;
using AppLook.Shared;
using Microsoft.Web.WebView2.Core;
using Microsoft.Win32;

namespace AppLook.App
{
    public partial class MainWindow : Window
    {
        private const string PackageFilter =
            "App & Game Packages|*.apk;*.aab;*.apkm;*.apks;*.xapk;*.aar;*.ipa;*.tipa;*.mobileprovision;*.provisionprofile;*.hap;*.hsp;*.app;*.deb;*.pkg;*.nsp;*.xci;*.exfat;*.ffpfsc;*.xex;*.iso;*.msix;*.appx;*.msixbundle;*.appxbundle;*.nupkg;*.snupkg|All Files|*.*";

        private readonly bool _isDark;
        private readonly List<string> _startupPaths;
        private string _currentFilePath;
        private string _currentDiffOldPath;
        private string _currentDiffNewPath;
        private string _detectedAdbPath;
        private bool _webViewReady;
        private bool _webViewFailed;
        private string _pendingHtml;
        private string _tempHtmlPath;
        private ContextMenu _exportMenu;
        private CancellationTokenSource _switchFetchCts;

        public MainWindow(List<string> startupPaths)
        {
            InitializeComponent();
            _startupPaths = startupPaths ?? new List<string>();
            _isDark = ThemeHelper.IsDarkTheme();
            ThemeHelper.ApplyTitleBarTheme(this, _isDark);

            ApplyLocalizedTexts();
            ApplyThemeStyles();
            BuildExportMenu();

            PreviewKeyDown += OnWindowPreviewKeyDown;
            PreviewDragEnter += OnWindowDragEnter;
            PreviewDragOver += OnWindowDragOver;
            PreviewDragLeave += OnWindowDragLeave;
            Drop += OnWindowDrop;
            Loaded += OnWindowLoaded;
            Closed += OnWindowClosed;
        }

        private void ApplyLocalizedTexts()
        {
            var s = L10n.Current;
            Title = s.WindowTitle;
            BtnOpen.Content = s.BtnOpen;
            BtnDiff.Content = s.BtnDiff;
            BtnExport.Content = s.BtnExport;
            BtnAdb.Content = s.BtnAdbInstall;
            BtnAssoc.Content = s.BtnFileAssoc;
            BtnIntegration.Content = s.BtnIntegration;
            BtnAbout.Content = s.BtnAbout;
            StatusText.Text = s.StatusIdle;
            DropOverlayText.Text = s.DropHintOverlay;
            FallbackTitle.Text = s.WebViewMissingTitle;
            FallbackBody.Text = s.WebViewMissingBody;
            BtnDownloadWebView.Content = s.WebViewDownloadBtn;
        }

        private void ApplyThemeStyles()
        {
            var bg = ThemeHelper.BrushFromHex(_isDark ? "#1C1D21" : "#F4F5F7");
            var barBg = ThemeHelper.BrushFromHex(_isDark ? "#23252B" : "#FFFFFF");
            var cardBg = ThemeHelper.BrushFromHex(_isDark ? "#26282E" : "#FFFFFF");
            var border = ThemeHelper.BrushFromHex(_isDark ? "#383B44" : "#E2E5EA");
            var text = ThemeHelper.BrushFromHex(_isDark ? "#EEF0F4" : "#181A1F");
            var muted = ThemeHelper.BrushFromHex(_isDark ? "#9DA4B2" : "#606774");
            var btnBg = ThemeHelper.BrushFromHex(_isDark ? "#2F323A" : "#F3F4F6");
            var btnHover = ThemeHelper.BrushFromHex(_isDark ? "#3B3F4A" : "#E5E7EB");
            var accentBg = ThemeHelper.BrushFromHex(_isDark ? "#2563EB" : "#2563EB");

            Background = bg;
            Foreground = text;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");
            ToolbarBorder.Background = barBg;
            ToolbarBorder.BorderBrush = border;
            StatusText.Foreground = muted;
            FallbackCard.Background = cardBg;
            FallbackCard.BorderBrush = border;
            FallbackTitle.Foreground = text;
            FallbackBody.Foreground = muted;
            FallbackReportCard.Background = cardBg;
            FallbackReportCard.BorderBrush = border;
            FallbackReportText.Foreground = text;

            var btnStyle = CreateRoundedButtonStyle(btnBg, btnHover, border, text);
            var primaryStyle = CreateRoundedButtonStyle(accentBg, ThemeHelper.BrushFromHex("#1D4ED8"), accentBg, Brushes.White);

            BtnOpen.Style = primaryStyle;
            BtnDiff.Style = btnStyle;
            BtnExport.Style = btnStyle;
            BtnAdb.Style = btnStyle;
            BtnAssoc.Style = btnStyle;
            BtnIntegration.Style = btnStyle;
            BtnAbout.Style = btnStyle;
            BtnDownloadWebView.Style = primaryStyle;
        }

        internal static Style CreateRoundedButtonStyle(Brush bg, Brush hoverBg, Brush border, Brush fg)
        {
            var style = new Style(typeof(Button));
            style.Setters.Add(new Setter(Control.BackgroundProperty, bg));
            style.Setters.Add(new Setter(Control.ForegroundProperty, fg));
            style.Setters.Add(new Setter(Control.BorderBrushProperty, border));
            style.Setters.Add(new Setter(Control.BorderThicknessProperty, new Thickness(1)));
            style.Setters.Add(new Setter(Control.FontSizeProperty, 12.5));

            var template = new ControlTemplate(typeof(Button));
            var borderFactory = new FrameworkElementFactory(typeof(Border));
            borderFactory.Name = "Bd";
            borderFactory.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Control.BackgroundProperty));
            borderFactory.SetValue(Border.BorderBrushProperty, new TemplateBindingExtension(Control.BorderBrushProperty));
            borderFactory.SetValue(Border.BorderThicknessProperty, new TemplateBindingExtension(Control.BorderThicknessProperty));
            borderFactory.SetValue(Border.CornerRadiusProperty, new CornerRadius(6));
            borderFactory.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Control.PaddingProperty));

            var cpFactory = new FrameworkElementFactory(typeof(ContentPresenter));
            cpFactory.SetValue(HorizontalAlignmentProperty, HorizontalAlignment.Center);
            cpFactory.SetValue(VerticalAlignmentProperty, VerticalAlignment.Center);
            borderFactory.AppendChild(cpFactory);
            template.VisualTree = borderFactory;

            var hoverTrigger = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hoverTrigger.Setters.Add(new Setter(Border.BackgroundProperty, hoverBg, "Bd"));
            template.Triggers.Add(hoverTrigger);

            var disabledTrigger = new Trigger { Property = UIElement.IsEnabledProperty, Value = false };
            disabledTrigger.Setters.Add(new Setter(UIElement.OpacityProperty, 0.45));
            template.Triggers.Add(disabledTrigger);

            style.Setters.Add(new Setter(Control.TemplateProperty, template));
            return style;
        }

        private void BuildExportMenu()
        {
            var s = L10n.Current;
            _exportMenu = new ContextMenu();

            var miPng = new MenuItem { Header = s.ExportIconPng };
            miPng.Click += (_, _) => ExportIconPng();
            var miMd = new MenuItem { Header = s.ExportMarkdown };
            miMd.Click += (_, _) => ExportMarkdownReport();
            var miJson = new MenuItem { Header = s.ExportJson };
            miJson.Click += (_, _) => ExportJsonReport();

            _exportMenu.Items.Add(miPng);
            _exportMenu.Items.Add(miMd);
            _exportMenu.Items.Add(miJson);
        }

        private async void OnWindowLoaded(object sender, RoutedEventArgs e)
        {
            _detectedAdbPath = FindAdbExecutable();

            // 确保启动参数先进入状态
            if (_startupPaths.Count >= 2)
                CompareFiles(_startupPaths[0], _startupPaths[1]);
            else if (_startupPaths.Count == 1)
                PreviewFile(_startupPaths[0]);
            else
                ShowWelcomePage();

            await InitializeWebViewAsync();
        }

        private void OnWindowClosed(object sender, EventArgs e)
        {
            CancelSwitchFetch();
            try
            {
                if (!string.IsNullOrEmpty(_tempHtmlPath) && File.Exists(_tempHtmlPath))
                    File.Delete(_tempHtmlPath);
            }
            catch { }
        }

        private async Task InitializeWebViewAsync()
        {
            try
            {
                var userDataDir = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "AppLook", "WebView2");
                Directory.CreateDirectory(userDataDir);

                var env = await CoreWebView2Environment.CreateAsync(null, userDataDir);
                await WebView.EnsureCoreWebView2Async(env);

                var core = WebView.CoreWebView2;
                core.Settings.AreDefaultContextMenusEnabled = true;
                core.Settings.AreDevToolsEnabled = false;
                core.Settings.IsStatusBarEnabled = false;
                core.Settings.IsZoomControlEnabled = true;

                try
                {
                    core.Profile.PreferredColorScheme = _isDark
                        ? CoreWebView2PreferredColorScheme.Dark
                        : CoreWebView2PreferredColorScheme.Light;
                }
                catch { }

                // 注入全窗口文件拖放监听（解决 WebView2 HWND 拦截 WPF Drop 事件的问题）
                const string dropScript = @"
(function() {
  if (window.__applookDropHooked) return;
  window.__applookDropHooked = true;
  window.addEventListener('dragover', function(e) {
    if (e.dataTransfer && e.dataTransfer.types && Array.prototype.indexOf.call(e.dataTransfer.types, 'Files') !== -1) {
      e.preventDefault();
      e.dataTransfer.dropEffect = 'copy';
    }
  }, true);
  window.addEventListener('drop', function(e) {
    if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      e.preventDefault();
      e.stopPropagation();
      if (window.chrome && window.chrome.webview && window.chrome.webview.postMessageWithAdditionalObjects) {
        window.chrome.webview.postMessageWithAdditionalObjects('applook:drop', Array.from(e.dataTransfer.files));
      }
    }
  }, true);
})();";
                await core.AddScriptToExecuteOnDocumentCreatedAsync(dropScript);

                core.NavigationStarting += OnWebViewNavigationStarting;
                core.NewWindowRequested += OnWebViewNewWindowRequested;
                core.WebMessageReceived += OnWebViewMessageReceived;

                _webViewReady = true;
                if (!string.IsNullOrEmpty(_pendingHtml))
                {
                    var html = _pendingHtml;
                    _pendingHtml = null;
                    LoadHtmlIntoWebView(html);
                }
            }
            catch
            {
                _webViewFailed = true;
                WebView.Visibility = Visibility.Collapsed;
                FallbackPanel.Visibility = Visibility.Visible;
                RefreshFallbackIfNeeded();
            }
        }

        private void OnWebViewNavigationStarting(object sender, CoreWebView2NavigationStartingEventArgs e)
        {
            var uri = e.Uri ?? string.Empty;
            if (uri.StartsWith("about:", StringComparison.OrdinalIgnoreCase) ||
                uri.StartsWith("data:", StringComparison.OrdinalIgnoreCase))
            {
                return;
            }

            if (!string.IsNullOrEmpty(_tempHtmlPath))
            {
                var tempUri = new Uri(_tempHtmlPath).AbsoluteUri;
                if (string.Equals(uri, tempUri, StringComparison.OrdinalIgnoreCase))
                    return;
            }

            // 欢迎页快捷动作链接
            if (uri.StartsWith("applook://", StringComparison.OrdinalIgnoreCase))
            {
                e.Cancel = true;
                var action = uri.Substring("applook://".Length).Trim('/').ToLowerInvariant();
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    switch (action)
                    {
                        case "open": OnOpenClick(this, new RoutedEventArgs()); break;
                        case "diff": OnDiffClick(this, new RoutedEventArgs()); break;
                        case "assoc": OnFileAssocClick(this, new RoutedEventArgs()); break;
                        case "integration": OnIntegrationClick(this, new RoutedEventArgs()); break;
                    }
                }));
                return;
            }

            // 外部官网链接改用系统默认浏览器打开，防止覆盖当前分析报告
            if (uri.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                uri.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                e.Cancel = true;
                ThemeHelper.OpenExternalUrl(uri);
                return;
            }

            // 若浏览器拦截到了拖放产生的 file:// 导航，将其转为 AppLook 预览
            if (uri.StartsWith("file://", StringComparison.OrdinalIgnoreCase))
            {
                e.Cancel = true;
                try
                {
                    var localPath = new Uri(uri).LocalPath;
                    if (File.Exists(localPath) || Directory.Exists(localPath))
                        Dispatcher.BeginInvoke(new Action(() => PreviewFile(localPath)));
                }
                catch { }
            }
        }

        private void OnWebViewNewWindowRequested(object sender, CoreWebView2NewWindowRequestedEventArgs e)
        {
            e.Handled = true;
            if (!string.IsNullOrWhiteSpace(e.Uri) &&
                (e.Uri.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                 e.Uri.StartsWith("https://", StringComparison.OrdinalIgnoreCase)))
            {
                ThemeHelper.OpenExternalUrl(e.Uri);
            }
        }

        private void OnWebViewMessageReceived(object sender, CoreWebView2WebMessageReceivedEventArgs e)
        {
            try
            {
                var msg = e.TryGetWebMessageAsString();
                if (string.Equals(msg, "applook:drop", StringComparison.Ordinal))
                {
                    var dropped = new List<string>();
                    if (e.AdditionalObjects != null)
                    {
                        foreach (var obj in e.AdditionalObjects)
                        {
                            if (obj is CoreWebView2File f && !string.IsNullOrWhiteSpace(f.Path))
                                dropped.Add(f.Path);
                        }
                    }

                    if (dropped.Count > 0)
                        Dispatcher.BeginInvoke(new Action(() => HandleDroppedPaths(dropped)));
                    return;
                }

                if (!string.IsNullOrWhiteSpace(msg) && msg.StartsWith("{", StringComparison.Ordinal))
                {
                    var raw = Encoding.UTF8.GetBytes(msg);
                    using var reader = JsonReaderWriterFactory.CreateJsonReader(
                        raw, 0, raw.Length, Encoding.UTF8, System.Xml.XmlDictionaryReaderQuotas.Max, null);
                    var root = XElement.Load(reader);
                    var type = root.Element("type")?.Value;

                    if (type == "applook:card")
                    {
                        var action = root.Element("action")?.Value;
                        var filename = root.Element("filename")?.Value ?? "applook-image.png";
                        var b64 = root.Element("base64")?.Value;
                        if (!string.IsNullOrWhiteSpace(b64))
                        {
                            var bytes = Convert.FromBase64String(b64);
                            Dispatcher.BeginInvoke(new Action(() =>
                            {
                                if (action == "save")
                                {
                                    SaveExportBytes(bytes, filename, "PNG Image|*.png|All Files|*.*");
                                }
                                else if (action == "copy")
                                {
                                    try
                                    {
                                        using var ms = new MemoryStream(bytes);
                                        var bmp = new BitmapImage();
                                        bmp.BeginInit();
                                        bmp.StreamSource = ms;
                                        bmp.CacheOption = BitmapCacheOption.OnLoad;
                                        bmp.EndInit();
                                        bmp.Freeze();
                                        Clipboard.SetImage(bmp);
                                        StatusText.Text = "✓ Copied image to clipboard";
                                    }
                                    catch { }
                                }
                            }));
                        }
                    }
                    else if (type == "applook:export_trophy_icons" && !string.IsNullOrWhiteSpace(_currentFilePath))
                    {
                        var filePath = _currentFilePath;
                        Dispatcher.BeginInvoke(new Action(() =>
                        {
                            var folder = PickExportFolder("Choose folder to save trophy icons");
                            if (string.IsNullOrWhiteSpace(folder)) return;
                            Task.Run(() =>
                            {
                                int n = CoreBridge.ExportTrophyIcons(filePath, folder);
                                Dispatcher.Invoke(() =>
                                {
                                    StatusText.Text = n > 0
                                        ? $"✓ Exported {n} trophy icons → {folder}"
                                        : "No trophy icons exported";
                                });
                            });
                        }));
                    }
                    else if (type == "applook:export_images" && !string.IsNullOrWhiteSpace(_currentFilePath))
                    {
                        var filePath = _currentFilePath;
                        Dispatcher.BeginInvoke(new Action(() =>
                        {
                            var folder = PickExportFolder("Choose folder to export images");
                            if (string.IsNullOrWhiteSpace(folder)) return;
                            Task.Run(() =>
                            {
                                var json = CoreBridge.InspectJson(filePath);
                                int count = 0;
                                if (!string.IsNullOrWhiteSpace(json))
                                {
                                    try
                                    {
                                        var jb = Encoding.UTF8.GetBytes(json);
                                        using var jr = JsonReaderWriterFactory.CreateJsonReader(
                                            jb, 0, jb.Length, Encoding.UTF8, System.Xml.XmlDictionaryReaderQuotas.Max, null);
                                        var doc = XElement.Load(jr);
                                        var imgs = doc.Element("game")?.Element("media_images");
                                        if (imgs != null)
                                        {
                                            Directory.CreateDirectory(folder);
                                            foreach (var it in imgs.Elements("item"))
                                            {
                                                var nm = Path.GetFileName(it.Element("name")?.Value ?? $"image_{count}.png");
                                                var b64 = it.Element("png_base64")?.Value;
                                                if (!string.IsNullOrWhiteSpace(b64))
                                                {
                                                    File.WriteAllBytes(Path.Combine(folder, nm), Convert.FromBase64String(b64));
                                                    count++;
                                                }
                                            }
                                        }
                                    }
                                    catch { }
                                }
                                Dispatcher.Invoke(() =>
                                {
                                    StatusText.Text = count > 0
                                        ? $"✓ Exported {count} images → {folder}"
                                        : "No images exported";
                                });
                            });
                        }));
                    }
                    else if (type == "applook:fetch_switch_meta")
                    {
                        var tid = root.Element("titleId")?.Value;
                        if (SwitchMetadataFetcher.IsValidSwitchTitleId(tid))
                        {
                            Dispatcher.BeginInvoke(new Action(() => StartAppSwitchMetadataFetch(tid)));
                        }
                    }
                    else if (type == "applook:preview_entry" && !string.IsNullOrWhiteSpace(_currentFilePath))
                    {
                        var entryPath = root.Element("entryPath")?.Value;
                        var filePath = _currentFilePath;
                        if (!string.IsNullOrWhiteSpace(entryPath))
                        {
                            Dispatcher.BeginInvoke(new Action(() => PreviewGameEntryInWebView(filePath, entryPath)));
                        }
                    }
                    else if (type == "applook:extract_entry" && !string.IsNullOrWhiteSpace(_currentFilePath))
                    {
                        var entryPath = root.Element("entryPath")?.Value;
                        var filePath = _currentFilePath;
                        if (!string.IsNullOrWhiteSpace(entryPath))
                        {
                            Dispatcher.BeginInvoke(new Action(() => ExtractGameEntryToFile(filePath, entryPath)));
                        }
                    }
                }
            }
            catch { }
        }

        /// <summary>
        /// 异步提取游戏包单个条目内容并格式化后推送至 WebView2 内联预览抽屉
        /// </summary>
        private void PreviewGameEntryInWebView(string filePath, string entryPath)
        {
            Task.Run(() =>
            {
                var raw = CoreBridge.ExtractGameEntry(filePath, entryPath);
                string kind = "text";
                string content = null;
                string dataUrl = null;
                string meta = raw != null ? FormatByteSize(raw.Length) : "";

                if (raw == null || raw.Length == 0)
                {
                    content = L10n.IsZh
                        ? "当前条目暂不支持直接在线预览（可能已加密、属于容器虚拟分区或体积超过 64 MB 上限）"
                        : "Inline preview unavailable for this entry (encrypted, virtual partition, or exceeds 64 MB limit)";
                }
                else if (raw.Length >= 8 && raw[0] == 0x89 && raw[1] == 0x50 && raw[2] == 0x4E && raw[3] == 0x47)
                {
                    kind = "image";
                    dataUrl = "data:image/png;base64," + Convert.ToBase64String(raw);
                }
                else if (raw.Length >= 3 && raw[0] == 0xFF && raw[1] == 0xD8 && raw[2] == 0xFF)
                {
                    kind = "image";
                    dataUrl = "data:image/jpeg;base64," + Convert.ToBase64String(raw);
                }
                else
                {
                    var lower = entryPath.ToLowerInvariant();
                    bool isTextLike = lower.EndsWith(".json") || lower.EndsWith(".xml") || lower.EndsWith(".txt")
                                   || lower.EndsWith(".ini") || lower.EndsWith(".cfg") || lower.EndsWith(".csv");
                    if (isTextLike && raw.Length <= 512 * 1024)
                    {
                        var text = Encoding.UTF8.GetString(raw).Trim('\0');
                        if (lower.EndsWith(".json")) text = PrettyPrintJsonLightweight(text);
                        content = text.Length > 65536 ? text.Substring(0, 65536) + "\n… (truncated)" : text;
                    }
                    else
                    {
                        content = BuildHexDump(raw, 512);
                    }
                }

                var sb = new StringBuilder(512);
                sb.Append("{\"path\":").Append(JsonStr(entryPath))
                  .Append(",\"meta\":").Append(JsonStr(meta))
                  .Append(",\"kind\":").Append(JsonStr(kind))
                  .Append(",\"content\":").Append(JsonStr(content ?? ""))
                  .Append(",\"dataUrl\":").Append(JsonStr(dataUrl ?? ""))
                  .Append('}');
                var payloadJson = sb.ToString();

                Dispatcher.BeginInvoke(new Action(async () =>
                {
                    if (!_webViewReady || WebView?.CoreWebView2 == null) return;
                    try
                    {
                        await WebView.CoreWebView2.ExecuteScriptAsync(
                            $"if (window.__applookShowEntryPreview) window.__applookShowEntryPreview({payloadJson});");
                    }
                    catch { }
                }));
            });
        }

        /// <summary>
        /// 将游戏包内指定条目原始字节提取并保存为本地文件
        /// </summary>
        private void ExtractGameEntryToFile(string filePath, string entryPath)
        {
            var defaultName = Path.GetFileName(entryPath.Replace('/', '\\'));
            if (string.IsNullOrWhiteSpace(defaultName)) defaultName = "entry.bin";
            var dlg = new SaveFileDialog
            {
                Title = L10n.IsZh ? "提取条目文件" : "Extract Entry File",
                FileName = defaultName,
                Filter = "All Files|*.*"
            };
            if (dlg.ShowDialog(this) != true) return;

            var dest = dlg.FileName;
            StatusText.Text = (L10n.IsZh ? "正在提取 " : "Extracting ") + defaultName + "…";
            Task.Run(() =>
            {
                var raw = CoreBridge.ExtractGameEntry(filePath, entryPath);
                string msg;
                if (raw != null && raw.Length > 0)
                {
                    try
                    {
                        File.WriteAllBytes(dest, raw);
                        msg = L10n.IsZh
                            ? $"✓ 已提取 {Path.GetFileName(dest)} ({FormatByteSize(raw.Length)})"
                            : $"✓ Extracted {Path.GetFileName(dest)} ({FormatByteSize(raw.Length)})";
                    }
                    catch (Exception ex)
                    {
                        msg = ex.Message;
                    }
                }
                else
                {
                    msg = L10n.IsZh ? "无法提取该条目（可能已加密或超限）" : "Entry extraction unavailable";
                }
                Dispatcher.Invoke(() => StatusText.Text = msg);
            });
        }

        /// <summary>
        /// 轻量 JSON 缩进美化（独立端单文件预览复用）
        /// </summary>
        private static string PrettyPrintJsonLightweight(string raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
            var sb = new StringBuilder(raw.Length + 64);
            int indent = 0;
            bool inStr = false;
            bool esc = false;
            foreach (char ch in raw)
            {
                if (inStr)
                {
                    sb.Append(ch);
                    if (esc) esc = false;
                    else if (ch == '\\') esc = true;
                    else if (ch == '"') inStr = false;
                    continue;
                }
                if (char.IsWhiteSpace(ch)) continue;
                switch (ch)
                {
                    case '"': inStr = true; sb.Append(ch); break;
                    case '{':
                    case '[':
                        sb.Append(ch).Append('\n').Append(' ', ++indent * 2);
                        break;
                    case '}':
                    case ']':
                        indent = Math.Max(0, indent - 1);
                        sb.Append('\n').Append(' ', indent * 2).Append(ch);
                        break;
                    case ',':
                        sb.Append(ch).Append('\n').Append(' ', indent * 2);
                        break;
                    case ':':
                        sb.Append(": ");
                        break;
                    default:
                        sb.Append(ch);
                        break;
                }
            }
            return sb.ToString();
        }

        /// <summary>
        /// 生成二进制条目前 N 字节的十六进制与 ASCII 对照预览文本
        /// </summary>
        private static string BuildHexDump(byte[] data, int maxBytes)
        {
            int take = Math.Min(data.Length, maxBytes);
            var sb = new StringBuilder();
            sb.AppendLine($"Binary preview ({take} / {data.Length:N0} bytes)");
            sb.AppendLine();
            for (int off = 0; off < take; off += 16)
            {
                sb.AppendFormat("{0:X8}  ", off);
                int lineLen = Math.Min(16, take - off);
                for (int i = 0; i < 16; i++)
                {
                    if (i == 8) sb.Append(' ');
                    if (i < lineLen) sb.AppendFormat("{0:X2} ", data[off + i]);
                    else sb.Append("   ");
                }
                sb.Append(" |");
                for (int i = 0; i < lineLen; i++)
                {
                    byte b = data[off + i];
                    sb.Append(b >= 32 && b < 127 ? (char)b : '.');
                }
                sb.AppendLine("|");
            }
            return sb.ToString();
        }

        private static string FormatByteSize(long bytes)
        {
            if (bytes < 1024) return $"{bytes} B";
            double kb = bytes / 1024.0;
            if (kb < 1024) return $"{kb:0.#} KB";
            double mb = kb / 1024.0;
            if (mb < 1024) return $"{mb:0.##} MB";
            return $"{mb / 1024.0:0.##} GB";
        }

        private void CancelSwitchFetch()
        {
            try
            {
                _switchFetchCts?.Cancel();
                _switchFetchCts?.Dispose();
            }
            catch { }
            _switchFetchCts = null;
        }

        private void StartAppSwitchMetadataFetch(string titleId)
        {
            CancelSwitchFetch();
            var cts = new CancellationTokenSource();
            _switchFetchCts = cts;
            var ct = cts.Token;
            var filePath = _currentFilePath;
            bool notifiedShell = false;

            void PushToWebView(SwitchOnlineMetadata meta, bool isFinal)
            {
                if (meta == null || ct.IsCancellationRequested) return;
                if (!notifiedShell && meta.IconBytes != null && meta.IconBytes.Length > 0)
                {
                    notifiedShell = true;
                    SwitchMetadataFetcher.NotifyShellThumbnailUpdated(filePath);
                }
                var json = BuildSwitchMetaJsPayload(meta);
                Dispatcher.BeginInvoke(new Action(async () =>
                {
                    if (ct.IsCancellationRequested || _switchFetchCts != cts || !_webViewReady || WebView?.CoreWebView2 == null)
                        return;
                    try
                    {
                        await WebView.CoreWebView2.ExecuteScriptAsync(
                            $"if (window.__applookApplySwitchMeta) window.__applookApplySwitchMeta({json});");
                        if (isFinal)
                        {
                            StatusText.Text = $"✓ Switch cover & {meta.Images.Count} images cached ({meta.BaseTitleId})";
                        }
                    }
                    catch { }
                }));
            }

            Task.Run(async () =>
            {
                try
                {
                    var full = await SwitchMetadataFetcher.FetchAsync(titleId, ct, partial => PushToWebView(partial, false)).ConfigureAwait(false);
                    if (full != null && !ct.IsCancellationRequested)
                        PushToWebView(full, true);
                }
                catch { }
            }, ct);
        }

        private static string BuildSwitchMetaJsPayload(SwitchOnlineMetadata meta)
        {
            var sb = new StringBuilder(1024);
            sb.Append('{');
            sb.Append("\"name\":").Append(JsonStr(meta.Name)).Append(',');
            sb.Append("\"publisher\":").Append(JsonStr(meta.Publisher)).Append(',');
            sb.Append("\"releaseDate\":").Append(JsonStr(meta.ReleaseDate)).Append(',');
            if (meta.IconBytes != null && meta.IconBytes.Length > 0)
            {
                var mime = (meta.IconBytes.Length >= 4 && meta.IconBytes[0] == 0x89 && meta.IconBytes[1] == 0x50)
                    ? "image/png" : "image/jpeg";
                sb.Append("\"iconDataUrl\":").Append(JsonStr($"data:{mime};base64,{Convert.ToBase64String(meta.IconBytes)}")).Append(',');
            }
            var banner = meta.Images.FirstOrDefault(x => x.Name != null && x.Name.StartsWith("banner", StringComparison.OrdinalIgnoreCase));
            if (banner != null && !string.IsNullOrWhiteSpace(banner.Base64))
            {
                sb.Append("\"bannerDataUrl\":").Append(JsonStr($"data:{banner.MimeType};base64,{banner.Base64}")).Append(',');
            }
            sb.Append("\"languages\":[");
            for (int i = 0; i < meta.Languages.Count; i++)
            {
                if (i > 0) sb.Append(',');
                sb.Append(JsonStr(meta.Languages[i]));
            }
            sb.Append("],\"categories\":[");
            for (int i = 0; i < meta.Categories.Count; i++)
            {
                if (i > 0) sb.Append(',');
                sb.Append(JsonStr(meta.Categories[i]));
            }
            sb.Append("],\"images\":[");
            for (int i = 0; i < meta.Images.Count; i++)
            {
                if (i > 0) sb.Append(',');
                var im = meta.Images[i];
                var dim = (im.Width > 0 && im.Height > 0) ? $"{im.Width} × {im.Height} · {im.SizeHuman}" : (im.SizeHuman ?? "");
                sb.Append("{\"name\":").Append(JsonStr(im.Name))
                  .Append(",\"src\":").Append(JsonStr($"data:{im.MimeType};base64,{im.Base64}"))
                  .Append(",\"meta\":").Append(JsonStr(dim))
                  .Append('}');
            }
            sb.Append("]}");
            return sb.ToString();
        }

        private static string JsonStr(string s)
        {
            if (s == null) return "\"\"";
            var sb = new StringBuilder(s.Length + 2);
            sb.Append('"');
            foreach (char c in s)
            {
                switch (c)
                {
                    case '"': sb.Append("\\\""); break;
                    case '\\': sb.Append("\\\\"); break;
                    case '\b': sb.Append("\\b"); break;
                    case '\f': sb.Append("\\f"); break;
                    case '\n': sb.Append("\\n"); break;
                    case '\r': sb.Append("\\r"); break;
                    case '\t': sb.Append("\\t"); break;
                    default:
                        if (c < 0x20) sb.AppendFormat("\\u{0:x4}", (int)c);
                        else sb.Append(c);
                        break;
                }
            }
            sb.Append('"');
            return sb.ToString();
        }

        private string PickExportFolder(string title) => PickExportFolderForOwner(this, title);

        /// <summary>
        /// 弹出 Windows 现代 COM 文件夹选择框（供主窗口与系统集成诊断窗口共享）
        /// </summary>
        internal static string PickExportFolderForOwner(Window owner, string title)
        {
            IAppFileOpenDialog dlg = null;
            IAppShellItem item = null;
            try
            {
                dlg = (IAppFileOpenDialog)new AppFileOpenDialogClass();
                dlg.GetOptions(out uint opts);
                dlg.SetOptions(opts | 0x00000020u | 0x00000040u | 0x00000800u);
                if (!string.IsNullOrWhiteSpace(title)) dlg.SetTitle(title);
                var hwnd = owner != null ? new WindowInteropHelper(owner).Handle : IntPtr.Zero;
                if (dlg.Show(hwnd) != 0) return null;
                dlg.GetResult(out item);
                if (item == null) return null;
                item.GetDisplayName(0x80058000u, out IntPtr psz);
                if (psz == IntPtr.Zero) return null;
                try { return Marshal.PtrToStringUni(psz); }
                finally { Marshal.FreeCoTaskMem(psz); }
            }
            catch { return null; }
            finally
            {
                if (item != null) Marshal.ReleaseComObject(item);
                if (dlg != null) Marshal.ReleaseComObject(dlg);
            }
        }

        [ComImport, Guid("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7")]
        private class AppFileOpenDialogClass { }

        [ComImport, Guid("42f85136-db7e-439c-85f1-e4075d135fc8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IAppFileOpenDialog
        {
            [PreserveSig] int Show(IntPtr parent);
            void SetFileTypes(uint cFileTypes, IntPtr rgFilterSpec);
            void SetFileTypeIndex(uint iFileType);
            void GetFileTypeIndex(out uint piFileType);
            void Advise(IntPtr pfde, out uint pdwCookie);
            void Unadvise(uint dwCookie);
            void SetOptions(uint fos);
            void GetOptions(out uint pfos);
            void SetDefaultFolder(IAppShellItem psi);
            void SetFolder(IAppShellItem psi);
            void GetFolder(out IAppShellItem ppsi);
            void GetCurrentSelection(out IAppShellItem ppsi);
            void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string pszName);
            void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string pszName);
            void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string pszTitle);
            void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string pszText);
            void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string pszLabel);
            void GetResult(out IAppShellItem ppsi);
            void AddPlace(IAppShellItem psi, int alignment);
            void SetDefaultExtension([MarshalAs(UnmanagedType.LPWStr)] string pszDefaultExtension);
            void Close(int hr);
            void SetClientGuid(ref Guid guid);
            void ClearClientData();
            void SetFilter(IntPtr pFilter);
        }

        [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IAppShellItem
        {
            void BindToHandler(IntPtr pbc, ref Guid bhid, ref Guid riid, out IntPtr ppv);
            void GetParent(out IAppShellItem ppsi);
            void GetDisplayName(uint sigdnName, out IntPtr ppszName);
            void GetAttributes(uint sfgaoMask, out uint psfgaoAttribs);
            void Compare(IAppShellItem psi, uint hint, out int piOrder);
        }

        private void LoadHtmlIntoWebView(string html)
        {
            if (_webViewFailed)
            {
                RefreshFallbackIfNeeded();
                return;
            }
            if (!_webViewReady || WebView.CoreWebView2 == null)
            {
                _pendingHtml = html;
                return;
            }

            // WebView2 NavigateToString 存在约 2MB 长度限制；超长报告自动落盘临时文件导航
            if (Encoding.UTF8.GetByteCount(html) < 1_500_000)
            {
                WebView.NavigateToString(html);
            }
            else
            {
                var dir = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "AppLook", "WebView2");
                Directory.CreateDirectory(dir);
                _tempHtmlPath = Path.Combine(dir, $"preview_{Process.GetCurrentProcess().Id}.html");
                File.WriteAllText(_tempHtmlPath, html, new UTF8Encoding(false));
                WebView.CoreWebView2.Navigate(new Uri(_tempHtmlPath).AbsoluteUri);
            }
        }

        private void RefreshFallbackIfNeeded()
        {
            if (!_webViewFailed || string.IsNullOrWhiteSpace(_currentFilePath))
                return;
            var path = _currentFilePath;
            Task.Run(() =>
            {
                var md = CoreBridge.RenderMarkdown(path, L10n.PreferredLocaleTag);
                Dispatcher.Invoke(() =>
                {
                    if (!string.IsNullOrEmpty(md))
                    {
                        FallbackReportCard.Visibility = Visibility.Visible;
                        FallbackReportText.Text = md;
                    }
                });
            });
        }

        private void UpdateActionButtons(string primaryPath)
        {
            _currentFilePath = primaryPath;
            BtnExport.IsEnabled = !string.IsNullOrWhiteSpace(primaryPath);

            var isApk = !string.IsNullOrWhiteSpace(primaryPath) &&
                        (primaryPath.EndsWith(".apk", StringComparison.OrdinalIgnoreCase) ||
                         primaryPath.EndsWith(".apk.1", StringComparison.OrdinalIgnoreCase));

            if (string.IsNullOrEmpty(_detectedAdbPath))
                _detectedAdbPath = FindAdbExecutable();

            BtnAdb.Visibility = (isApk && !string.IsNullOrEmpty(_detectedAdbPath))
                ? Visibility.Visible
                : Visibility.Collapsed;
            BtnAdb.IsEnabled = true;
        }

        private void HandleDroppedPaths(IList<string> paths)
        {
            var valid = paths.Where(p => !string.IsNullOrWhiteSpace(p) && (File.Exists(p) || Directory.Exists(p))).ToList();
            if (valid.Count >= 2)
                CompareFiles(valid[0], valid[1]);
            else if (valid.Count == 1)
                PreviewFile(valid[0]);
        }

        public void PreviewFile(string path)
        {
            CancelSwitchFetch();
            var s = L10n.Current;
            var fileName = Path.GetFileName(path);
            _currentDiffOldPath = null;
            _currentDiffNewPath = null;
            UpdateActionButtons(path);
            StatusText.Text = s.ParsingPrefix + fileName + "…";
            Title = $"{fileName} · AppLook";

            Task.Run(() =>
            {
                if (!CoreBridge.EnsureLoaded())
                {
                    var err = CoreBridge.LastLoadError ?? s.CoreMissingTitle;
                    Dispatcher.Invoke(() =>
                    {
                        StatusText.Text = err;
                        LoadHtmlIntoWebView(BuildErrorHtml(s.CoreMissingTitle, err, path));
                    });
                    return;
                }

                var customCss = CoreBridge.LoadCustomCss();
                var html = CoreBridge.RenderHtml(path, customCss, L10n.PreferredLocaleTag);
                Dispatcher.Invoke(() =>
                {
                    if (!string.IsNullOrEmpty(html))
                    {
                        StatusText.Text = path;
                        LoadHtmlIntoWebView(html);
                    }
                    else
                    {
                        StatusText.Text = s.ParseFailedPrefix + fileName;
                        LoadHtmlIntoWebView(BuildErrorHtml(s.ParseErrorTitle, fileName, path));
                    }
                });
            });
        }

        public void CompareFiles(string oldPath, string newPath)
        {
            CancelSwitchFetch();
            var s = L10n.Current;
            var oldName = Path.GetFileName(oldPath);
            var newName = Path.GetFileName(newPath);
            _currentDiffOldPath = oldPath;
            _currentDiffNewPath = newPath;
            UpdateActionButtons(newPath);
            StatusText.Text = $"{s.ComparingPrefix}{oldName} → {newName}…";
            Title = $"{oldName} ↔ {newName} · AppLook Diff";

            Task.Run(() =>
            {
                if (!CoreBridge.EnsureLoaded())
                {
                    var err = CoreBridge.LastLoadError ?? s.CoreMissingTitle;
                    Dispatcher.Invoke(() =>
                    {
                        StatusText.Text = err;
                        LoadHtmlIntoWebView(BuildErrorHtml(s.CoreMissingTitle, err, newPath));
                    });
                    return;
                }

                var customCss = CoreBridge.LoadCustomCss();
                var html = CoreBridge.DiffHtml(oldPath, newPath, customCss, L10n.PreferredLocaleTag);
                Dispatcher.Invoke(() =>
                {
                    if (!string.IsNullOrEmpty(html))
                    {
                        StatusText.Text = $"{oldName}  →  {newName}";
                        LoadHtmlIntoWebView(html);
                    }
                    else
                    {
                        StatusText.Text = s.DiffFailed;
                        LoadHtmlIntoWebView(BuildErrorHtml(s.DiffFailed, $"{oldName} → {newName}", newPath));
                    }
                });
            });
        }

        private void ShowWelcomePage()
        {
            var s = L10n.Current;
            var html = $@"<!DOCTYPE html><html><head><meta charset=""UTF-8""><style>
:root {{ --bg:#f4f5f7; --card:#ffffff; --text:#181a1f; --muted:#606774; --border:#d5dae2; --code:#eff1f5; --accent:#2563eb; --accent-hover:#1d4ed8; --btn:#eef1f6; --btn-hover:#e2e6ef; }}
@media (prefers-color-scheme: dark) {{
  :root {{ --bg:#1c1d21; --card:#23252b; --text:#eef0f4; --muted:#8f96a6; --border:#383b44; --code:#1c1e24; --accent:#3b82f6; --accent-hover:#2563eb; --btn:#2f323a; --btn-hover:#3a3e48; }}
}}
* {{ box-sizing:border-box; }}
html, body {{ height:100%; margin:0; background:var(--bg); color:var(--text);
             font-family:'Segoe UI','Microsoft YaHei UI',system-ui,sans-serif; }}
body {{ display:flex; align-items:center; justify-content:center; padding:32px; }}
.drop-zone {{ width:100%; max-width:520px; background:var(--card); border:1.5px dashed var(--border);
              border-radius:14px; padding:42px 32px; text-align:center; }}
h1 {{ margin:0 0 8px; font-size:18px; font-weight:600; }}
.hint {{ margin:0 0 18px; font-size:13px; color:var(--muted); }}
.exts {{ font-family:Consolas,monospace; font-size:11.5px; color:var(--muted);
         background:var(--code); display:inline-block; padding:5px 12px; border-radius:6px; margin-bottom:22px; }}
.actions {{ display:flex; justify-content:center; gap:10px; flex-wrap:wrap; }}
.btn {{ display:inline-block; text-decoration:none; padding:7px 16px; border-radius:7px; font-size:13px; font-weight:500;
        background:var(--btn); color:var(--text); border:1px solid var(--border); transition:background .15s; }}
.btn:hover {{ background:var(--btn-hover); }}
.btn-primary {{ background:var(--accent); color:#fff; border-color:var(--accent); }}
.btn-primary:hover {{ background:var(--accent-hover); }}
</style></head><body>
  <div class=""drop-zone"">
    <h1>{WebUtility.HtmlEncode(s.EmptyDropTitle)}</h1>
    <p class=""hint"">{WebUtility.HtmlEncode(s.EmptyDropHint)}</p>
    <div class=""exts"">.apk · .aab · .xapk · .ipa · .hap · .deb · .pkg · .msix · .nupkg</div>
    <div class=""actions"">
      <a class=""btn btn-primary"" href=""applook://open"">{WebUtility.HtmlEncode(s.WelcomeActionOpen)}</a>
      <a class=""btn"" href=""applook://diff"">{WebUtility.HtmlEncode(s.WelcomeActionDiff)}</a>
    </div>
  </div>
</body></html>";
            LoadHtmlIntoWebView(html);
        }

        private string BuildErrorHtml(string title, string detail, string path)
        {
            var s = L10n.Current;
            return $@"<!DOCTYPE html><html><head><meta charset=""UTF-8""><style>
body {{ font-family:'Segoe UI','Microsoft YaHei UI',sans-serif; padding:28px; background:#f4f5f7; color:#c62828; }}
@media (prefers-color-scheme: dark) {{ body {{ background:#1c1d21; color:#f87171; }} }}
.path {{ opacity:0.75; font-size:12px; font-family:Consolas,monospace; word-break:break-all; }}
</style></head><body>
<h3>{WebUtility.HtmlEncode(title)}</h3>
<p>{WebUtility.HtmlEncode(detail)}</p>
<p class=""path"">{WebUtility.HtmlEncode(s.PathLabel + path)}</p>
</body></html>";
        }

        private void OnOpenClick(object sender, RoutedEventArgs e)
        {
            var s = L10n.Current;
            var dlg = new OpenFileDialog
            {
                Title = s.OpenDialogTitle,
                Filter = PackageFilter,
                Multiselect = true
            };
            if (dlg.ShowDialog(this) == true && dlg.FileNames.Length > 0)
            {
                if (dlg.FileNames.Length >= 2)
                    CompareFiles(dlg.FileNames[0], dlg.FileNames[1]);
                else
                    PreviewFile(dlg.FileNames[0]);
            }
        }

        private void OnDiffClick(object sender, RoutedEventArgs e)
        {
            var s = L10n.Current;
            if (!string.IsNullOrWhiteSpace(_currentFilePath) && File.Exists(_currentFilePath))
            {
                var dlg = new OpenFileDialog
                {
                    Title = string.Format(s.DiffPickSecondTitle, Path.GetFileName(_currentFilePath)),
                    Filter = PackageFilter,
                    Multiselect = false
                };
                if (dlg.ShowDialog(this) == true && !string.IsNullOrWhiteSpace(dlg.FileName))
                {
                    CompareFiles(_currentFilePath, dlg.FileName);
                }
            }
            else
            {
                var dlg = new OpenFileDialog
                {
                    Title = s.DiffPickTwoTitle,
                    Filter = PackageFilter,
                    Multiselect = true
                };
                if (dlg.ShowDialog(this) == true)
                {
                    if (dlg.FileNames.Length >= 2)
                        CompareFiles(dlg.FileNames[0], dlg.FileNames[1]);
                    else
                        MessageBox.Show(this, s.DiffNeedTwoMsg, "AppLook", MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
        }

        private void OnExportClick(object sender, RoutedEventArgs e)
        {
            if (_exportMenu == null || string.IsNullOrWhiteSpace(_currentFilePath)) return;
            _exportMenu.PlacementTarget = BtnExport;
            _exportMenu.Placement = System.Windows.Controls.Primitives.PlacementMode.Bottom;
            _exportMenu.IsOpen = true;
        }

        private void ExportIconPng()
        {
            if (string.IsNullOrWhiteSpace(_currentFilePath)) return;
            var s = L10n.Current;
            var bytes = CoreBridge.ExtractIconPng(_currentFilePath, 512);
            if (bytes == null || bytes.Length == 0)
            {
                MessageBox.Show(this, s.NoIconMessage, s.NoIconTitle, MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }
            var stem = Path.GetFileNameWithoutExtension(_currentFilePath);
            SaveExportBytes(bytes, $"{stem}-icon.png", "PNG Image|*.png");
        }

        private void ExportMarkdownReport()
        {
            if (string.IsNullOrWhiteSpace(_currentFilePath)) return;
            var md = CoreBridge.RenderMarkdown(_currentFilePath, L10n.PreferredLocaleTag);
            if (string.IsNullOrEmpty(md)) return;
            var stem = Path.GetFileNameWithoutExtension(_currentFilePath);
            SaveExportBytes(new UTF8Encoding(false).GetBytes(md), $"{stem}-report.md", "Markdown Report|*.md");
        }

        private void ExportJsonReport()
        {
            if (string.IsNullOrWhiteSpace(_currentFilePath)) return;
            var json = CoreBridge.InspectJson(_currentFilePath);
            if (string.IsNullOrEmpty(json)) return;
            var stem = Path.GetFileNameWithoutExtension(_currentFilePath);
            SaveExportBytes(new UTF8Encoding(false).GetBytes(json), $"{stem}-inspect.json", "JSON Data|*.json");
        }

        private void SaveExportBytes(byte[] data, string defaultFileName, string filter)
        {
            var s = L10n.Current;
            var dlg = new SaveFileDialog
            {
                FileName = defaultFileName,
                Filter = filter
            };
            if (dlg.ShowDialog(this) == true)
            {
                try
                {
                    File.WriteAllBytes(dlg.FileName, data);
                    StatusText.Text = s.ExportedPrefix + Path.GetFileName(dlg.FileName);
                }
                catch (Exception ex)
                {
                    MessageBox.Show(this, ex.Message, s.ExportFailedTitle, MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
        }

        private void OnAdbInstallClick(object sender, RoutedEventArgs e)
        {
            var apkPath = _currentFilePath;
            var adb = _detectedAdbPath ?? FindAdbExecutable();
            if (string.IsNullOrWhiteSpace(apkPath) || string.IsNullOrWhiteSpace(adb))
                return;

            var s = L10n.Current;
            BtnAdb.IsEnabled = false;
            StatusText.Text = s.AdbInstallingPrefix + Path.GetFileName(apkPath) + "…";

            Task.Run(() =>
            {
                try
                {
                    var psi = new ProcessStartInfo
                    {
                        FileName = adb,
                        Arguments = $"install -r \"{apkPath}\"",
                        UseShellExecute = false,
                        CreateNoWindow = true,
                        RedirectStandardOutput = true,
                        RedirectStandardError = true,
                        StandardOutputEncoding = Encoding.UTF8,
                        StandardErrorEncoding = Encoding.UTF8
                    };
                    using var proc = Process.Start(psi);
                    var stdout = proc.StandardOutput.ReadToEnd();
                    var stderr = proc.StandardError.ReadToEnd();
                    proc.WaitForExit();

                    var output = string.Join(Environment.NewLine,
                        new[] { stdout?.Trim(), stderr?.Trim() }.Where(x => !string.IsNullOrEmpty(x)));
                    var ok = proc.ExitCode == 0;
                    if (string.IsNullOrWhiteSpace(output))
                        output = ok ? "Success" : $"Exit code {proc.ExitCode}";

                    Dispatcher.Invoke(() =>
                    {
                        BtnAdb.IsEnabled = true;
                        StatusText.Text = ok ? "✓ " + s.AdbSuccessTitle : s.AdbFailedTitle;
                        MessageBox.Show(
                            this,
                            output,
                            ok ? s.AdbSuccessTitle : s.AdbFailedTitle,
                            MessageBoxButton.OK,
                            ok ? MessageBoxImage.Information : MessageBoxImage.Warning);
                    });
                }
                catch (Exception ex)
                {
                    Dispatcher.Invoke(() =>
                    {
                        BtnAdb.IsEnabled = true;
                        StatusText.Text = s.AdbFailedTitle;
                        MessageBox.Show(this, ex.Message, s.AdbFailedTitle, MessageBoxButton.OK, MessageBoxImage.Error);
                    });
                }
            });
        }

        private void OnFileAssocClick(object sender, RoutedEventArgs e)
        {
            var dlg = new FileAssociationWindow(_isDark) { Owner = this };
            dlg.ShowDialog();
        }

        private void OnIntegrationClick(object sender, RoutedEventArgs e)
        {
            var dlg = new IntegrationWindow(_isDark) { Owner = this };
            dlg.ShowDialog();
        }

        private void OnAboutClick(object sender, RoutedEventArgs e)
        {
            ShowAboutWindow();
        }

        private void ShowAboutWindow()
        {
            const string repoUrl = "https://github.com/lx8s8/applook";
            var s = L10n.Current;
            var verObj = typeof(MainWindow).Assembly.GetName().Version;
            var ver = verObj != null ? $"{verObj.Major}.{verObj.Minor}.{verObj.Build}" : "0.4.2";

            var bg = ThemeHelper.BrushFromHex(_isDark ? "#1C1D21" : "#F4F5F7");
            var cardBg = ThemeHelper.BrushFromHex(_isDark ? "#26282E" : "#FFFFFF");
            var border = ThemeHelper.BrushFromHex(_isDark ? "#383B44" : "#E2E5EA");
            var text = ThemeHelper.BrushFromHex(_isDark ? "#EEF0F4" : "#181A1F");
            var muted = ThemeHelper.BrushFromHex(_isDark ? "#9DA4B2" : "#606774");
            var btnBg = ThemeHelper.BrushFromHex(_isDark ? "#2F323A" : "#F3F4F6");
            var btnHover = ThemeHelper.BrushFromHex(_isDark ? "#3B3F4A" : "#E5E7EB");
            var accent = ThemeHelper.BrushFromHex("#2563EB");

            var dlg = new Window
            {
                Title = s.AboutTitle,
                Width = 360,
                SizeToContent = SizeToContent.Height,
                ResizeMode = ResizeMode.NoResize,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Owner = this,
                Background = bg,
                Foreground = text,
                FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI")
            };
            ThemeHelper.ApplyTitleBarTheme(dlg, _isDark);

            var btnStyle = CreateRoundedButtonStyle(btnBg, btnHover, border, text);
            var primaryStyle = CreateRoundedButtonStyle(accent, ThemeHelper.BrushFromHex("#1D4ED8"), accent, Brushes.White);

            var card = new Border
            {
                Background = cardBg,
                BorderBrush = border,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(12),
                Padding = new Thickness(22, 20, 22, 18),
                Margin = new Thickness(16)
            };

            var stack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center };
            stack.Children.Add(new TextBlock
            {
                Text = "AppLook",
                FontSize = 18,
                FontWeight = FontWeights.Bold,
                Foreground = text,
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = $"v{ver} · MIT License",
                FontSize = 12,
                Foreground = muted,
                Margin = new Thickness(0, 4, 0, 8),
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = s.AboutSubtitle,
                FontSize = 12.5,
                Foreground = muted,
                TextWrapping = TextWrapping.Wrap,
                TextAlignment = TextAlignment.Center,
                Margin = new Thickness(0, 0, 0, 10)
            });

            var linkBtn = new Button
            {
                Content = "github.com/lx8s8/applook",
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                Foreground = ThemeHelper.BrushFromHex(_isDark ? "#60A5FA" : "#2563EB"),
                FontFamily = new FontFamily("Consolas"),
                FontSize = 12,
                Cursor = Cursors.Hand,
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 14)
            };
            linkBtn.Click += (_, _) => ThemeHelper.OpenExternalUrl(repoUrl);
            stack.Children.Add(linkBtn);

            var btnRow = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Center };
            var ghBtn = new Button
            {
                Content = s.AboutOpenGitHub,
                Style = primaryStyle,
                Padding = new Thickness(14, 6, 14, 6),
                Margin = new Thickness(0, 0, 8, 0),
                IsDefault = true,
                Cursor = Cursors.Hand
            };
            ghBtn.Click += (_, _) => ThemeHelper.OpenExternalUrl(repoUrl);

            var closeBtn = new Button
            {
                Content = s.AssocClose,
                Style = btnStyle,
                Padding = new Thickness(14, 6, 14, 6),
                IsCancel = true,
                Cursor = Cursors.Hand
            };
            closeBtn.Click += (_, _) => dlg.Close();

            btnRow.Children.Add(ghBtn);
            btnRow.Children.Add(closeBtn);
            stack.Children.Add(btnRow);

            card.Child = stack;
            dlg.Content = card;
            dlg.ShowDialog();
        }

        private void OnDownloadWebViewClick(object sender, RoutedEventArgs e)
        {
            ThemeHelper.OpenExternalUrl("https://developer.microsoft.com/microsoft-edge/webview2/");
        }

        private void OnWindowPreviewKeyDown(object sender, KeyEventArgs e)
        {
            if (Keyboard.Modifiers == ModifierKeys.Control)
            {
                switch (e.Key)
                {
                    case Key.O:
                        e.Handled = true;
                        OnOpenClick(this, new RoutedEventArgs());
                        break;
                    case Key.D:
                        e.Handled = true;
                        OnDiffClick(this, new RoutedEventArgs());
                        break;
                    case Key.I:
                        if (!string.IsNullOrWhiteSpace(_currentFilePath))
                        {
                            e.Handled = true;
                            ExportIconPng();
                        }
                        break;
                    case Key.E:
                        if (!string.IsNullOrWhiteSpace(_currentFilePath))
                        {
                            e.Handled = true;
                            ExportMarkdownReport();
                        }
                        break;
                    case Key.J:
                        if (!string.IsNullOrWhiteSpace(_currentFilePath))
                        {
                            e.Handled = true;
                            ExportJsonReport();
                        }
                        break;
                    case Key.OemComma:
                        e.Handled = true;
                        OnFileAssocClick(this, new RoutedEventArgs());
                        break;
                }
            }
            else if (e.Key == Key.F5)
            {
                e.Handled = true;
                if (!string.IsNullOrEmpty(_currentDiffOldPath) && !string.IsNullOrEmpty(_currentDiffNewPath))
                    CompareFiles(_currentDiffOldPath, _currentDiffNewPath);
                else if (!string.IsNullOrEmpty(_currentFilePath))
                    PreviewFile(_currentFilePath);
            }
        }

        private void OnWindowDragEnter(object sender, DragEventArgs e)
        {
            if (e.Data.GetDataPresent(DataFormats.FileDrop))
            {
                e.Effects = DragDropEffects.Copy;
                DropOverlay.Visibility = Visibility.Visible;
            }
            else
            {
                e.Effects = DragDropEffects.None;
            }
            e.Handled = true;
        }

        private void OnWindowDragOver(object sender, DragEventArgs e)
        {
            e.Effects = e.Data.GetDataPresent(DataFormats.FileDrop)
                ? DragDropEffects.Copy
                : DragDropEffects.None;
            e.Handled = true;
        }

        private void OnWindowDragLeave(object sender, DragEventArgs e)
        {
            DropOverlay.Visibility = Visibility.Collapsed;
        }

        private void OnWindowDrop(object sender, DragEventArgs e)
        {
            DropOverlay.Visibility = Visibility.Collapsed;
            if (e.Data.GetDataPresent(DataFormats.FileDrop) &&
                e.Data.GetData(DataFormats.FileDrop) is string[] files &&
                files.Length > 0)
            {
                HandleDroppedPaths(files);
            }
        }

        private static string FindAdbExecutable()
        {
            var candidates = new List<string>();
            var envPath = Environment.GetEnvironmentVariable("PATH") ?? string.Empty;
            foreach (var seg in envPath.Split(Path.PathSeparator))
            {
                if (!string.IsNullOrWhiteSpace(seg))
                    candidates.Add(Path.Combine(seg.Trim(), "adb.exe"));
            }

            foreach (var envName in new[] { "ANDROID_HOME", "ANDROID_SDK_ROOT" })
            {
                var sdk = Environment.GetEnvironmentVariable(envName);
                if (!string.IsNullOrWhiteSpace(sdk))
                    candidates.Add(Path.Combine(sdk, "platform-tools", "adb.exe"));
            }

            var localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (!string.IsNullOrEmpty(localAppData))
                candidates.Add(Path.Combine(localAppData, "Android", "Sdk", "platform-tools", "adb.exe"));

            candidates.Add(@"C:\Android\Sdk\platform-tools\adb.exe");

            return candidates.FirstOrDefault(File.Exists);
        }
    }
}
