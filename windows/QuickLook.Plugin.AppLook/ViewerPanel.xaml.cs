using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 零 WebView2 依赖的原生 WPF 深度应用包预览面板（融合 LibChecker + BinaryExplorer + QLAppBundle 展示项）
    /// </summary>
    public partial class ViewerPanel : UserControl
    {
        private readonly bool _isDark;
        private readonly Brush _bgBrush;
        private readonly Brush _cardBrush;
        private readonly Brush _borderBrush;
        private readonly Brush _textBrush;
        private readonly Brush _mutedBrush;
        private readonly Brush _pillBrush;
        private readonly Brush _hoverBrush;
        private readonly Brush _validBrush;
        private readonly Brush _expiringBrush;
        private readonly Brush _expiredBrush;
        private readonly Brush _techBrush;
        private Dictionary<string, RuleDetail> _currentRuleDetails;
        private CancellationTokenSource _switchFetchCts;

        public ViewerPanel(bool isDark)
        {
            InitializeComponent();
            Unloaded += (_, _) => CancelSwitchFetch();
            _isDark = isDark;
            _bgBrush = BrushFromHex(isDark ? "#1C1D21" : "#F4F5F7");
            _cardBrush = BrushFromHex(isDark ? "#26282E" : "#FFFFFF");
            _borderBrush = BrushFromHex(isDark ? "#383B44" : "#E2E5EA");
            _textBrush = BrushFromHex(isDark ? "#EEF0F4" : "#181A1F");
            _mutedBrush = BrushFromHex(isDark ? "#9DA4B2" : "#606774");
            _pillBrush = BrushFromHex(isDark ? "#1E2026" : "#F0F2F6");
            _hoverBrush = BrushFromHex(isDark ? "#2F333D" : "#E5E9F0");
            _validBrush = BrushFromHex(isDark ? "#4ADE80" : "#157F3D");
            _expiringBrush = BrushFromHex(isDark ? "#FBBF24" : "#B56500");
            _expiredBrush = BrushFromHex(isDark ? "#F87171" : "#C62828");
            _techBrush = BrushFromHex(isDark ? "#60A5FA" : "#2563EB");

            Background = _bgBrush;
            Foreground = _textBrush;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");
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

        public void RenderError(string message)
        {
            CancelSwitchFetch();
            GameHost.Children.Clear();
            GameHost.Visibility = Visibility.Collapsed;
            DefaultScroll.Visibility = Visibility.Visible;
            RootStack.Children.Clear();
            var card = CreateCard();
            card.Child = new TextBlock
            {
                Text = message,
                Foreground = _expiredBrush,
                FontSize = 14,
                TextWrapping = TextWrapping.Wrap
            };
            RootStack.Children.Add(card);
        }

        public void Render(PackageInfo info)
        {
            CancelSwitchFetch();
            var s = L10n.Current;
            RootStack.Children.Clear();
            GameHost.Children.Clear();
            _currentRuleDetails = info.RuleDetails ?? new Dictionary<string, RuleDetail>();

            // 主机游戏包走全窗自适应双栏多 Tab 工作台
            if (info.Game != null)
            {
                DefaultScroll.Visibility = Visibility.Collapsed;
                GameHost.Visibility = Visibility.Visible;
                RenderGame(info, info.Game);
                return;
            }

            GameHost.Visibility = Visibility.Collapsed;
            DefaultScroll.Visibility = Visibility.Visible;

            // 1. 头部核心卡片（含文件关联与更新快捷按钮）
            RootStack.Children.Add(BuildHeroCard(info));

            // 2. 警告信息
            if (info.Warnings != null && info.Warnings.Count > 0)
            {
                var warnBorder = new Border
                {
                    Background = BrushFromHex("#3B2A17"),
                    BorderBrush = BrushFromHex("#B45309"),
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(10),
                    Padding = new Thickness(12, 10, 12, 10),
                    Margin = new Thickness(0, 0, 0, 12)
                };
                var sp = new StackPanel();
                foreach (var w in info.Warnings)
                {
                    sp.Children.Add(new TextBlock
                    {
                        Text = "⚠ " + w,
                        Foreground = BrushFromHex("#FFD599"),
                        FontWeight = FontWeights.SemiBold,
                        TextWrapping = TextWrapping.Wrap
                    });
                }
                warnBorder.Child = sp;
                RootStack.Children.Add(warnBorder);
            }

            // 2.5 包体积构成可视化条
            if (info.SizeBreakdown?.Count > 0)
            {
                RootStack.Children.Add(BuildSizeBreakdownCard(info, s.PreferZhDesc));
            }

            // 3. 识别框架 / SDK / 加固特征（LibChecker 风格可点击芯片，点击弹出离线库详情）
            if (info.DetectedRules?.Count > 0)
            {
                var card = CreateCard();
                var header = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
                header.Children.Add(new TextBlock
                {
                    Text = $"{s.DetectedRulesTitle} ({info.DetectedRules.Count})".ToUpperInvariant(),
                    FontSize = 11.5,
                    FontWeight = FontWeights.Bold,
                    Foreground = _mutedBrush,
                    VerticalAlignment = VerticalAlignment.Center
                });
                if (_currentRuleDetails.Count > 0)
                {
                    var hint = new TextBlock
                    {
                        Text = s.ClickRuleHint,
                        FontSize = 11,
                        Foreground = _mutedBrush,
                        HorizontalAlignment = HorizontalAlignment.Right,
                        VerticalAlignment = VerticalAlignment.Center
                    };
                    DockPanel.SetDock(hint, Dock.Right);
                    header.Children.Add(hint);
                }

                var wrap = new WrapPanel();
                foreach (var r in info.DetectedRules)
                {
                    wrap.Children.Add(BuildRuleChip(r));
                }

                var sp = new StackPanel();
                sp.Children.Add(header);
                sp.Children.Add(wrap);
                card.Child = sp;
                RootStack.Children.Add(card);
            }

            // 4. 描述与 Archive 备注
            if (!string.IsNullOrWhiteSpace(info.Description))
                AddTextCard(s.Description, info.Description);
            if (!string.IsNullOrWhiteSpace(info.ArchiveComment))
                AddTextCard("Archive Notes", info.ArchiveComment, mono: true);

            // 5. iOS Mach-O 安全体检
            if (info.Macho != null)
            {
                var m = info.Macho;
                var rows = new List<KeyValueItem>
                {
                    new() { Key = s.Executable, Value = m.ExecutableName }
                };
                if (m.Architectures?.Count > 0)
                    rows.Add(new() { Key = s.ArchSlices, Value = string.Join(", ", m.Architectures) });
                if (m.Encrypted.HasValue)
                    rows.Add(new() { Key = s.Encryption, Value = m.Encrypted.Value ? s.FairPlayEncrypted : s.Decrypted });
                if (m.Pie.HasValue)
                    rows.Add(new() { Key = "PIE (ASLR)", Value = m.Pie.Value ? s.PieEnabled : s.PieDisabled });
                var runtime = m.UsesSwift && m.UsesObjc
                    ? "Swift + Objective-C"
                    : m.UsesSwift
                        ? "Swift"
                        : m.UsesObjc
                            ? "Objective-C"
                            : "Native / C++";
                rows.Add(new() { Key = s.Runtime, Value = runtime });
                if (m.Rpaths?.Count > 0)
                    rows.Add(new() { Key = "RPATH", Value = string.Join(", ", m.Rpaths) });
                AddKvSection(s.MachoTitle, rows, expanded: true);

                if (m.LinkedDylibs?.Count > 0)
                    AddListSection($"{s.LinkedDylibs} ({m.LinkedDylibs.Count})", m.LinkedDylibs, expanded: false);
            }

            // 6. 原生库明细：默认展开，顶部采用架构 Tab 切换，避免多架构同时展开占用过多行数
            if (info.NativeLibs?.Count > 0)
            {
                var isAndroid = info.Platform == "Android";
                var grouped = info.NativeLibs
                    .GroupBy(l => string.IsNullOrWhiteSpace(l.Abi) ? "Unknown" : l.Abi)
                    .OrderBy(g => AbiSortRank(g.Key))
                    .ThenBy(g => g.Key, StringComparer.OrdinalIgnoreCase)
                    .ToList();

                var outerTitle = isAndroid
                    ? $"{s.NativeLibsAndroid} ({info.NativeLibs.Count} {s.UnitLibs} · {grouped.Count} {s.UnitArchs})"
                    : $"{s.NativeLibsApple} ({info.NativeLibs.Count} {s.UnitLibs} · {grouped.Count} {s.UnitGroups})";

                var outerCard = CreateCard();
                var outerExp = new Expander
                {
                    Header = new TextBlock { Text = outerTitle.ToUpperInvariant(), FontSize = 11.5, FontWeight = FontWeights.Bold, Foreground = _mutedBrush },
                    IsExpanded = true,
                    Foreground = _textBrush
                };

                var bodyStack = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
                var libFilterBox = CreateFilterBox(s.PreferZhDesc ? "搜索原生库名称或 SDK…" : "Filter native libraries...");
                bodyStack.Children.Add(libFilterBox);
                var allLibRows = new List<FrameworkElement>();
                var tabBarBorder = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(9),
                    Padding = new Thickness(5),
                    Margin = new Thickness(0, 0, 0, 8)
                };
                var tabBar = new WrapPanel();
                tabBarBorder.Child = tabBar;

                var panelHost = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(10, 8, 10, 8)
                };

                var tabButtons = new List<Button>();
                var panels = new List<UIElement>();

                for (int idx = 0; idx < grouped.Count; idx++)
                {
                    var g = grouped[idx];
                    var libs = g.OrderByDescending(l => l.Size).ThenBy(l => l.Name, StringComparer.OrdinalIgnoreCase).ToList();
                    var totalSize = FormatBytes(libs.Sum(l => l.Size));
                    var badgeColor = g.Key.IndexOf("64", StringComparison.OrdinalIgnoreCase) >= 0
                        ? "#2563EB"
                        : (g.Key.IndexOf("arm", StringComparison.OrdinalIgnoreCase) >= 0 || string.Equals(g.Key, "x86", StringComparison.OrdinalIgnoreCase))
                            ? "#D97706"
                            : "#475569";

                    // 构建该架构对应的面板内容
                    var panelStack = new StackPanel();
                    var summaryRow = new WrapPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 0, 6) };
                    summaryRow.Children.Add(BuildBadge(g.Key, badgeColor));
                    summaryRow.Children.Add(new TextBlock
                    {
                        Text = $"{libs.Count} {s.UnitLibs} · {s.TotalPrefix} {totalSize}",
                        FontSize = 12,
                        Foreground = _mutedBrush,
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    panelStack.Children.Add(summaryRow);

                    foreach (var l in libs.Take(150))
                    {
                        var align = string.IsNullOrWhiteSpace(l.AlignmentNote) ? "" : $"  ({l.AlignmentNote})";
                        var row = new WrapPanel
                        {
                            VerticalAlignment = VerticalAlignment.Center,
                            Margin = new Thickness(0, 1, 0, 2),
                            Tag = $"{l.Name} {l.RuleLabel ?? ""} {l.FormatInfo ?? ""} {l.AlignmentNote ?? ""}".ToLowerInvariant()
                        };
                        row.Children.Add(new TextBox
                        {
                            Text = $"• {l.Name}  ·  {l.SizeHuman}{align}",
                            IsReadOnly = true,
                            Background = Brushes.Transparent,
                            BorderThickness = new Thickness(0),
                            Foreground = _textBrush,
                            FontFamily = new FontFamily("Consolas"),
                            FontSize = 11.5,
                            VerticalAlignment = VerticalAlignment.Center,
                            TextWrapping = TextWrapping.Wrap
                        });
                        if (!string.IsNullOrWhiteSpace(l.RuleLabel))
                        {
                            row.Children.Add(BuildRuleInlineTag(l.RuleLabel, l.RuleId, l.Name));
                        }
                        allLibRows.Add(row);
                        panelStack.Children.Add(row);
                    }
                    panels.Add(panelStack);

                    // 构建顶部架构切换按钮
                    var tabContent = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                    tabContent.Children.Add(new Border
                    {
                        Width = 7,
                        Height = 7,
                        CornerRadius = new CornerRadius(4),
                        Background = BrushFromHex(badgeColor),
                        Margin = new Thickness(0, 0, 6, 0),
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    tabContent.Children.Add(new TextBlock
                    {
                        Text = g.Key,
                        FontFamily = new FontFamily("Consolas"),
                        FontSize = 11.5,
                        FontWeight = FontWeights.SemiBold,
                        Foreground = _textBrush,
                        Margin = new Thickness(0, 0, 6, 0),
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    tabContent.Children.Add(new TextBlock
                    {
                        Text = $"({libs.Count})",
                        FontSize = 11,
                        Foreground = _mutedBrush,
                        VerticalAlignment = VerticalAlignment.Center
                    });

                    var capturedIdx = idx;
                    var tabBtn = CreateRoundedButton(
                        tabContent,
                        cornerRadius: 7,
                        bg: Brushes.Transparent,
                        border: Brushes.Transparent,
                        padding: new Thickness(10, 4, 10, 4),
                        margin: new Thickness(0, 0, 6, 2)
                    );
                    tabBtn.ToolTip = $"{s.SwitchToPrefix} {g.Key} ({libs.Count} {s.UnitLibs} · {totalSize})";
                    tabButtons.Add(tabBtn);
                    tabBar.Children.Add(tabBtn);

                    tabBtn.Click += (_, __) =>
                    {
                        for (int j = 0; j < tabButtons.Count; j++)
                        {
                            var active = j == capturedIdx;
                            tabButtons[j].Background = active ? _cardBrush : Brushes.Transparent;
                            tabButtons[j].BorderBrush = active ? _techBrush : Brushes.Transparent;
                        }
                        panelHost.Child = panels[capturedIdx];
                    };
                }

                // 默认选中第一个架构 Tab
                if (tabButtons.Count > 0)
                {
                    tabButtons[0].Background = _cardBrush;
                    tabButtons[0].BorderBrush = _techBrush;
                    panelHost.Child = panels[0];
                }

                libFilterBox.TextChanged += (_, __) => ApplyTagFilter(libFilterBox.Text, allLibRows);
                bodyStack.Children.Add(tabBarBorder);
                bodyStack.Children.Add(panelHost);
                outerExp.Content = bodyStack;
                outerCard.Child = outerExp;
                RootStack.Children.Add(outerCard);
            }

            // 7. Android 组件、清单安全标志与四大组件明细
            if (info.ActivitiesCount > 0 || info.ServicesCount > 0 || info.ReceiversCount > 0 ||
                info.ProvidersCount > 0 || !string.IsNullOrWhiteSpace(info.LaunchActivity))
            {
                var rows = new List<KeyValueItem>
                {
                    new() { Key = s.ComponentCounts, Value = $"Activities: {info.ActivitiesCount} · Services: {info.ServicesCount} · Receivers: {info.ReceiversCount} · Providers: {info.ProvidersCount}" }
                };
                if (!string.IsNullOrWhiteSpace(info.LaunchActivity))
                    rows.Add(new() { Key = "Launcher Activity", Value = info.LaunchActivity });
                var flags = new List<string>();
                if (info.AllowBackup.HasValue) flags.Add($"allowBackup={info.AllowBackup.Value}");
                if (info.UsesCleartextTraffic.HasValue) flags.Add($"usesCleartextTraffic={info.UsesCleartextTraffic.Value}");
                if (info.ExtractNativeLibs.HasValue) flags.Add($"extractNativeLibs={info.ExtractNativeLibs.Value}");
                if (flags.Count > 0)
                    rows.Add(new() { Key = s.ManifestFlags, Value = string.Join(" · ", flags) });
                AddKvSection(s.AndroidComponentsTitle, rows, expanded: true);

                if (info.Components?.Count > 0)
                {
                    var compCard = CreateCard();
                    var compExp = new Expander
                    {
                        Header = new TextBlock
                        {
                            Text = $"{s.ComponentsDetail} ({info.Components.Count})".ToUpperInvariant(),
                            FontSize = 11.5,
                            FontWeight = FontWeights.Bold,
                            Foreground = _mutedBrush
                        },
                        IsExpanded = false,
                        Foreground = _textBrush
                    };
                    var compStack = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
                    var compFilterBox = CreateFilterBox(s.PreferZhDesc ? "搜索组件类名或 SDK…" : "Filter components...");
                    var compItemsPanel = new StackPanel();
                    var compRows = new List<FrameworkElement>();
                    foreach (var c in info.Components)
                    {
                        var expTxt = c.Exported == true ? " [exported]" : "";
                        var row = new WrapPanel
                        {
                            VerticalAlignment = VerticalAlignment.Center,
                            Margin = new Thickness(0, 1, 0, 2),
                            Tag = $"{c.Kind} {c.Name} {c.RuleLabel ?? ""} {expTxt}".ToLowerInvariant()
                        };
                        row.Children.Add(new TextBox
                        {
                            Text = $"• [{c.Kind}] {c.Name}{expTxt}",
                            IsReadOnly = true,
                            Background = Brushes.Transparent,
                            BorderThickness = new Thickness(0),
                            Foreground = _textBrush,
                            FontFamily = new FontFamily("Consolas"),
                            FontSize = 11.5,
                            VerticalAlignment = VerticalAlignment.Center,
                            TextWrapping = TextWrapping.Wrap
                        });
                        if (!string.IsNullOrWhiteSpace(c.RuleLabel))
                        {
                            row.Children.Add(BuildRuleInlineTag(c.RuleLabel, c.RuleId, c.Name));
                        }
                        compRows.Add(row);
                        compItemsPanel.Children.Add(row);
                    }
                    compFilterBox.TextChanged += (_, __) => ApplyTagFilter(compFilterBox.Text, compRows);
                    compStack.Children.Add(compFilterBox);
                    compStack.Children.Add(compItemsPanel);
                    compExp.Content = compStack;
                    compCard.Child = compExp;
                    RootStack.Children.Add(compCard);
                }
            }

            // 8. iOS 内嵌扩展、PrivacyInfo 隐私清单、URL Schemes
            if (info.EmbeddedExtensions?.Count > 0)
            {
                var extRows = info.EmbeddedExtensions
                    .Select(e => new KeyValueItem { Key = e.Name, Value = $"{e.BundleId ?? "-"}  ({e.ExtensionPoint ?? "-"})" })
                    .ToList();
                AddKvSection($"{s.EmbeddedExtTitle} ({info.EmbeddedExtensions.Count})", extRows, expanded: true);
            }

            if (info.PrivacyManifest != null)
            {
                var pm = info.PrivacyManifest;
                var rows = new List<KeyValueItem>();
                if (pm.TrackingEnabled.HasValue)
                    rows.Add(new() { Key = "NSPrivacyTracking", Value = pm.TrackingEnabled.Value ? s.TrackingTrue : "false" });
                if (pm.TrackingDomains?.Count > 0)
                    rows.Add(new() { Key = s.TrackingDomains, Value = string.Join(", ", pm.TrackingDomains) });
                if (pm.AccessedApiTypes?.Count > 0)
                    rows.Add(new() { Key = "Required Reason API", Value = string.Join("; ", pm.AccessedApiTypes) });
                if (pm.CollectedDataTypes?.Count > 0)
                    rows.Add(new() { Key = s.CollectedData, Value = string.Join(", ", pm.CollectedDataTypes) });
                AddKvSection($"{s.PrivacyManifestTitle} ({pm.FilesFound?.Count ?? 0})", rows, expanded: true);
            }

            if (info.UrlSchemes?.Count > 0 || info.BackgroundModes?.Count > 0 || info.QuerySchemes?.Count > 0)
            {
                var rows = new List<KeyValueItem>();
                if (info.UrlSchemes?.Count > 0) rows.Add(new() { Key = "URL Schemes", Value = string.Join(", ", info.UrlSchemes) });
                if (info.BackgroundModes?.Count > 0) rows.Add(new() { Key = s.BackgroundModes, Value = string.Join(", ", info.BackgroundModes) });
                if (info.QuerySchemes?.Count > 0) rows.Add(new() { Key = $"{s.QuerySchemes} ({info.QuerySchemes.Count})", Value = string.Join(", ", info.QuerySchemes) });
                AddKvSection(s.UrlSchemesTitle, rows, expanded: true);
            }

            // 9. 模块与分包列表
            if (info.SplitModules?.Count > 0)
                AddListSection($"{s.AabModules} ({info.SplitModules.Count})", info.SplitModules, expanded: true);
            if (info.SplitApks?.Count > 0)
                AddListSection($"{s.SplitApks} ({info.SplitApks.Count})", info.SplitApks, expanded: info.SplitApks.Count <= 8);

            // 10. Apple Provisioning Profile
            if (info.Provisioning != null)
            {
                var p = info.Provisioning;
                var rows = new List<KeyValueItem>();
                if (!string.IsNullOrWhiteSpace(p.ProfileName)) rows.Add(new() { Key = "Profile Name", Value = p.ProfileName });
                if (!string.IsNullOrWhiteSpace(p.Uuid)) rows.Add(new() { Key = "UUID", Value = p.Uuid });
                if (!string.IsNullOrWhiteSpace(p.ProfileType))
                {
                    var pf = p.Platforms?.Count > 0 ? $"{string.Join(", ", p.Platforms)} · {p.ProfileType}" : p.ProfileType;
                    rows.Add(new() { Key = "Profile Type", Value = pf });
                }
                if (!string.IsNullOrWhiteSpace(p.TeamName))
                {
                    var ids = p.TeamIds?.Count > 0 ? $"{p.TeamName} ({string.Join(", ", p.TeamIds)})" : p.TeamName;
                    rows.Add(new() { Key = "Team", Value = ids });
                }
                if (!string.IsNullOrWhiteSpace(p.CreationDate)) rows.Add(new() { Key = "Creation Date", Value = p.CreationDate });
                if (!string.IsNullOrWhiteSpace(p.ExpirationDate)) rows.Add(new() { Key = "Expiration Date", Value = $"{p.ExpirationDate} [{p.ExpireStatus}]" });
                AddKvSection("Provisioning Profile", rows, expanded: true);

                if (p.ProvisionedDevices?.Count > 0)
                    AddListSection($"Provisioned Devices ({p.ProvisionedDevices.Count})", p.ProvisionedDevices, expanded: p.ProvisionedDevices.Count <= 6);
            }

            // 11. 签名证书 / Entitlements / ATS / 特性 / 权限
            if (info.Certificates?.Count > 0)
            {
                var rows = new List<KeyValueItem>();
                foreach (var c in info.Certificates)
                {
                    var subj = string.IsNullOrWhiteSpace(c.Scheme) ? c.Subject : $"{c.Subject} [{c.Scheme}]";
                    rows.Add(new() { Key = s.CertSubject, Value = subj });
                    if (!string.IsNullOrWhiteSpace(c.Issuer)) rows.Add(new() { Key = s.CertIssuer, Value = c.Issuer });
                    if (!string.IsNullOrWhiteSpace(c.NotAfter)) rows.Add(new() { Key = s.CertValidity, Value = $"{c.NotBefore} → {c.NotAfter}" });
                    if (!string.IsNullOrWhiteSpace(c.Sha256)) rows.Add(new() { Key = "SHA-256", Value = c.Sha256 });
                    if (!string.IsNullOrWhiteSpace(c.Sha1)) rows.Add(new() { Key = "SHA-1", Value = c.Sha1 });
                    if (!string.IsNullOrWhiteSpace(c.Md5)) rows.Add(new() { Key = "MD5", Value = c.Md5 });
                }
                AddKvSection($"{s.CertificatesTitle} ({info.Certificates.Count})", rows, expanded: true);
            }

            if (info.Entitlements?.Count > 0)
                AddKvSection($"Entitlements ({info.Entitlements.Count})", info.Entitlements, expanded: info.Entitlements.Count <= 8);
            if (info.TransportSecurity?.Count > 0)
                AddKvSection("App Transport Security", info.TransportSecurity, expanded: true);
            if (info.ExtraFields?.Count > 0)
                AddKvSection(s.ExtraFields, info.ExtraFields, expanded: true);

            if (info.FeaturesRequired?.Count > 0)
                AddListSection($"{s.FeaturesRequired} ({info.FeaturesRequired.Count})", info.FeaturesRequired, expanded: info.FeaturesRequired.Count <= 6);
            if (info.FeaturesOptional?.Count > 0)
                AddListSection($"{s.FeaturesOptional} ({info.FeaturesOptional.Count})", info.FeaturesOptional, expanded: false);
            if (info.Permissions?.Count > 0)
                AddPermissionsSection(info, s);

            // 12. 文件基础信息
            var fileRows = new List<KeyValueItem>
            {
                new() { Key = s.PackageType, Value = info.KindLabel },
                new() { Key = s.FileName, Value = info.FileName },
                new() { Key = s.FileSize, Value = $"{info.FileSizeHuman} ({info.FileSize:N0} bytes)" }
            };
            if (!string.IsNullOrWhiteSpace(info.FileSha256))
                fileRows.Add(new() { Key = "SHA-256", Value = info.FileSha256 });
            if (!string.IsNullOrWhiteSpace(info.ModifiedAt))
                fileRows.Add(new() { Key = s.ModifiedAt, Value = info.ModifiedAt });
            if (info.SupportedLocales?.Count > 0)
            {
                var summary = info.SupportedLocales.Count > 16
                    ? $"{string.Join(", ", info.SupportedLocales.Take(16))} … {info.SupportedLocales.Count} {s.LocalesTotal}"
                    : string.Join(", ", info.SupportedLocales);
                fileRows.Add(new() { Key = s.SupportedLocales, Value = summary });
            }
            AddKvSection(s.FileInfoTitle, fileRows, expanded: true);
        }

        private Border BuildHeroCard(PackageInfo info)
        {
            var s = L10n.Current;
            var card = CreateCard();
            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            var iconElement = BuildIconElement(info);
            iconElement.Margin = new Thickness(0, 0, 16, 0);
            Grid.SetColumn(iconElement, 0);
            grid.Children.Add(iconElement);

            var right = new StackPanel();
            Grid.SetColumn(right, 1);

            var topBar = new DockPanel();
            var topActions = new StackPanel
            {
                Orientation = Orientation.Horizontal,
                VerticalAlignment = VerticalAlignment.Top,
                Margin = new Thickness(8, 0, 0, 0)
            };
            topActions.Children.Add(BuildUpdateButton());
            var assocBtn = CreateRoundedButton(
                new TextBlock { Text = s.BtnFileAssoc, FontSize = 11, Foreground = _textBrush },
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(9, 3, 9, 3),
                margin: new Thickness(6, 0, 0, 0)
            );
            assocBtn.Click += (_, _) => new FileAssociationDialog().ShowDialog();
            topActions.Children.Add(assocBtn);
            topActions.Children.Add(BuildAboutButton());
            DockPanel.SetDock(topActions, Dock.Right);
            topBar.Children.Add(topActions);

            var titleBar = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            titleBar.Children.Add(new TextBlock
            {
                Text = string.IsNullOrWhiteSpace(info.AppName) ? info.FileName : info.AppName,
                FontSize = 19,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush,
                Margin = new Thickness(0, 0, 8, 0),
                TextWrapping = TextWrapping.Wrap
            });
            titleBar.Children.Add(BuildBadge(info.Badge ?? "PKG", PlatformColor(info.Platform)));
            if (info.Debuggable == true)
                titleBar.Children.Add(BuildBadge("DEBUG", "#D97706"));
            topBar.Children.Add(titleBar);
            right.Children.Add(topBar);

            if (!string.IsNullOrWhiteSpace(info.PackageId))
            {
                var pkgBtn = new Button
                {
                    Content = info.PackageId,
                    HorizontalAlignment = HorizontalAlignment.Left,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _mutedBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 12,
                    Padding = new Thickness(0, 3, 0, 3),
                    Cursor = System.Windows.Input.Cursors.Hand,
                    ToolTip = "点击复制包名 / Bundle ID"
                };
                pkgBtn.Click += (_, _) => Clipboard.SetText(info.PackageId);
                right.Children.Add(pkgBtn);
            }

            var metaWrap = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            var version = (!string.IsNullOrWhiteSpace(info.VersionName) && !string.IsNullOrWhiteSpace(info.VersionCode) && info.VersionName != info.VersionCode)
                ? $"{info.VersionName} ({info.VersionCode})"
                : (info.VersionName ?? info.VersionCode);
            AddMetaChip(metaWrap, s.Version, version);
            AddMetaChip(metaWrap, s.Size, info.FileSizeHuman);
            AddMetaChip(metaWrap, s.MinOs, info.MinOs);
            AddMetaChip(metaWrap, s.TargetOs, info.TargetOs);
            AddMetaChip(metaWrap, s.CompileSdk, info.CompileSdk);
            AddMetaChip(metaWrap, s.Publisher, info.Publisher);
            AddMetaChip(metaWrap, s.Page16kb, info.Page16kbSummary);
            if (info.DexCount > 0) AddMetaChip(metaWrap, s.DexFiles, info.DexCount.ToString());
            AddMetaChip(metaWrap, s.ExtensionType, info.ExtensionType);
            right.Children.Add(metaWrap);

            var pills = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            if (info.Architectures != null)
                foreach (var a in info.Architectures) pills.Children.Add(BuildPill(a, _textBrush));
            if (info.DeviceFamilies != null)
                foreach (var d in info.DeviceFamilies) pills.Children.Add(BuildPill(d, _textBrush));
            if (info.SignatureSchemes != null)
                foreach (var sig in info.SignatureSchemes) pills.Children.Add(BuildPill($"Sig {sig}", _validBrush));
            if (info.TechTags != null)
            {
                foreach (var t in info.TechTags)
                {
                    var fg = (t.StartsWith("加固") || t.Contains("非 16KB") || t.Contains("32-bit Only"))
                        ? _expiredBrush
                        : (t.Contains("✓") || t.Contains("Pure 64") || t.Contains("Decrypted"))
                            ? _validBrush
                            : _techBrush;
                    pills.Children.Add(BuildPill(t, fg));
                }
            }
            if (pills.Children.Count > 0)
                right.Children.Add(pills);

            grid.Children.Add(right);
            card.Child = grid;
            return card;
        }

        private FrameworkElement BuildIconElement(PackageInfo info)
        {
            if (!string.IsNullOrWhiteSpace(info.IconPngBase64))
            {
                try
                {
                    var bytes = Convert.FromBase64String(info.IconPngBase64);
                    using var ms = new MemoryStream(bytes);
                    var bmp = new BitmapImage();
                    bmp.BeginInit();
                    bmp.StreamSource = ms;
                    bmp.CacheOption = BitmapCacheOption.OnLoad;
                    bmp.EndInit();
                    bmp.Freeze();

                    return new Border
                    {
                        Width = 82,
                        Height = 82,
                        CornerRadius = new CornerRadius(16),
                        ClipToBounds = true,
                        Background = _pillBrush,
                        Child = new Image { Source = bmp, Stretch = Stretch.Uniform }
                    };
                }
                catch { }
            }

            return new Border
            {
                Width = 82,
                Height = 82,
                CornerRadius = new CornerRadius(16),
                Background = BrushFromHex(PlatformColor(info.Platform)),
                Child = new TextBlock
                {
                    Text = info.Badge ?? "APP",
                    Foreground = Brushes.White,
                    FontWeight = FontWeights.Bold,
                    FontSize = 13,
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                }
            };
        }

        private void AddMetaChip(WrapPanel wrap, string label, string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return;
            var sp = new StackPanel { MinWidth = 145, Margin = new Thickness(0, 0, 14, 6) };
            sp.Children.Add(new TextBlock { Text = label, FontSize = 11, Foreground = _mutedBrush });
            sp.Children.Add(new TextBlock { Text = value, FontSize = 12.5, FontWeight = FontWeights.Medium, Foreground = _textBrush, TextWrapping = TextWrapping.Wrap });
            wrap.Children.Add(sp);
        }

        private void AddTextCard(string title, string text, bool mono = false)
        {
            var card = CreateCard();
            var sp = new StackPanel();
            sp.Children.Add(new TextBlock { Text = title.ToUpperInvariant(), FontSize = 11, FontWeight = FontWeights.Bold, Foreground = _mutedBrush, Margin = new Thickness(0, 0, 0, 6) });
            sp.Children.Add(new TextBlock
            {
                Text = text,
                Foreground = _textBrush,
                FontFamily = mono ? new FontFamily("Consolas") : FontFamily,
                FontSize = 12.5,
                TextWrapping = TextWrapping.Wrap
            });
            card.Child = sp;
            RootStack.Children.Add(card);
        }

        private void AddKvSection(string title, List<KeyValueItem> rows, bool expanded)
        {
            var card = CreateCard();
            var exp = new Expander
            {
                Header = new TextBlock { Text = title.ToUpperInvariant(), FontSize = 11.5, FontWeight = FontWeights.Bold, Foreground = _mutedBrush },
                IsExpanded = expanded,
                Foreground = _textBrush
            };
            var grid = new Grid { Margin = new Thickness(0, 8, 0, 0) };
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(175) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            for (int i = 0; i < rows.Count; i++)
            {
                grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                var k = new TextBlock
                {
                    Text = rows[i].Key,
                    Foreground = _mutedBrush,
                    FontSize = 12,
                    Margin = new Thickness(0, 3, 10, 3),
                    TextWrapping = TextWrapping.Wrap
                };
                var v = new TextBox
                {
                    Text = rows[i].Value,
                    IsReadOnly = true,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 12,
                    Margin = new Thickness(0, 2, 0, 2),
                    TextWrapping = TextWrapping.Wrap
                };
                Grid.SetRow(k, i); Grid.SetColumn(k, 0);
                grid.Children.Add(k);

                var rowKey = rows[i].Key ?? "";
                var rowVal = rows[i].Value ?? "";
                if (rowKey.IndexOf("SHA", StringComparison.OrdinalIgnoreCase) >= 0
                    || string.Equals(rowKey, "MD5", StringComparison.OrdinalIgnoreCase))
                {
                    var cell = new DockPanel();
                    var cpBtn = CreateRoundedButton(
                        new TextBlock { Text = "📋", FontSize = 11, Foreground = _textBrush },
                        cornerRadius: 5,
                        bg: _pillBrush,
                        border: _borderBrush,
                        padding: new Thickness(6, 1, 6, 1),
                        margin: new Thickness(6, 1, 0, 1)
                    );
                    cpBtn.VerticalAlignment = VerticalAlignment.Top;
                    cpBtn.ToolTip = "Copy";
                    cpBtn.Click += (_, __) =>
                    {
                        try { Clipboard.SetText(rowVal); } catch { }
                    };
                    DockPanel.SetDock(cpBtn, Dock.Right);
                    cell.Children.Add(cpBtn);
                    cell.Children.Add(v);
                    Grid.SetRow(cell, i); Grid.SetColumn(cell, 1);
                    grid.Children.Add(cell);
                }
                else
                {
                    Grid.SetRow(v, i); Grid.SetColumn(v, 1);
                    grid.Children.Add(v);
                }
            }

            exp.Content = grid;
            card.Child = exp;
            RootStack.Children.Add(card);
        }

        private void AddListSection(string title, List<string> items, bool expanded)
        {
            var card = CreateCard();
            var exp = new Expander
            {
                Header = new TextBlock { Text = title.ToUpperInvariant(), FontSize = 11.5, FontWeight = FontWeights.Bold, Foreground = _mutedBrush },
                IsExpanded = expanded,
                Foreground = _textBrush
            };
            var sp = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
            foreach (var item in items)
            {
                sp.Children.Add(new TextBox
                {
                    Text = "• " + item,
                    IsReadOnly = true,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    Margin = new Thickness(0, 1, 0, 1),
                    TextWrapping = TextWrapping.Wrap
                });
            }
            exp.Content = sp;
            card.Child = exp;
            RootStack.Children.Add(card);
        }

        private Border BuildSizeBreakdownCard(PackageInfo info, bool preferZh)
        {
            var card = CreateCard();
            var sp = new StackPanel();
            var head = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            head.Children.Add(new TextBlock
            {
                Text = (preferZh ? "包体积构成" : "PACKAGE SIZE BREAKDOWN").ToUpperInvariant(),
                FontSize = 11.5,
                FontWeight = FontWeights.Bold,
                Foreground = _mutedBrush
            });
            var totalLbl = new TextBlock
            {
                Text = info.FileSizeHuman,
                FontSize = 11.5,
                Foreground = _mutedBrush,
                HorizontalAlignment = HorizontalAlignment.Right
            };
            DockPanel.SetDock(totalLbl, Dock.Right);
            head.Children.Add(totalLbl);
            sp.Children.Add(head);

            // 比例色条
            var barGrid = new Grid { Height = 10 };
            int colIdx = 0;
            foreach (var seg in info.SizeBreakdown)
            {
                if (seg.Percent < 0.2f) continue;
                barGrid.ColumnDefinitions.Add(new ColumnDefinition
                {
                    Width = new GridLength(Math.Max(0.2, seg.Percent), GridUnitType.Star)
                });
                var rect = new Border
                {
                    Background = BrushFromHex(SegmentColor(seg.Key)),
                    Margin = new Thickness(colIdx == 0 ? 0 : 1, 0, 0, 0),
                    ToolTip = $"{seg.Label}: {seg.BytesHuman} ({seg.Percent:F1}%)"
                };
                Grid.SetColumn(rect, colIdx++);
                barGrid.Children.Add(rect);
            }
            var barBorder = new Border
            {
                CornerRadius = new CornerRadius(5),
                ClipToBounds = true,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Child = barGrid
            };
            sp.Children.Add(barBorder);

            var legend = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            foreach (var seg in info.SizeBreakdown)
            {
                var item = new StackPanel
                {
                    Orientation = Orientation.Horizontal,
                    Margin = new Thickness(0, 0, 12, 4),
                    VerticalAlignment = VerticalAlignment.Center
                };
                item.Children.Add(new Border
                {
                    Width = 8,
                    Height = 8,
                    CornerRadius = new CornerRadius(4),
                    Background = BrushFromHex(SegmentColor(seg.Key)),
                    Margin = new Thickness(0, 0, 5, 0),
                    VerticalAlignment = VerticalAlignment.Center
                });
                item.Children.Add(new TextBlock
                {
                    Text = $"{seg.Label} ",
                    FontSize = 11.5,
                    FontWeight = FontWeights.SemiBold,
                    Foreground = _textBrush
                });
                item.Children.Add(new TextBlock
                {
                    Text = $"{seg.BytesHuman} ({seg.Percent:F1}%)",
                    FontSize = 11,
                    FontFamily = new FontFamily("Consolas"),
                    Foreground = _mutedBrush
                });
                legend.Children.Add(item);
            }
            sp.Children.Add(legend);
            card.Child = sp;
            return card;
        }

        private void AddPermissionsSection(PackageInfo info, UiStrings ui)
        {
            var details = info.PermissionDetails;
            var highCnt = details?.Count(p => string.Equals(p.Risk, "high", StringComparison.OrdinalIgnoreCase)) ?? 0;
            var medCnt = details?.Count(p => string.Equals(p.Risk, "medium", StringComparison.OrdinalIgnoreCase)) ?? 0;

            var headerPanel = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            headerPanel.Children.Add(new TextBlock
            {
                Text = $"{ui.PermissionsTitle} ({info.Permissions.Count})".ToUpperInvariant(),
                FontSize = 11.5,
                FontWeight = FontWeights.Bold,
                Foreground = _mutedBrush,
                Margin = new Thickness(0, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center
            });
            if (highCnt > 0)
                headerPanel.Children.Add(BuildBadge(ui.PreferZhDesc ? $"高危 {highCnt}" : $"High {highCnt}", "#DC2626"));
            if (medCnt > 0)
                headerPanel.Children.Add(BuildBadge(ui.PreferZhDesc ? $"中危 {medCnt}" : $"Med {medCnt}", "#D97706"));

            var card = CreateCard();
            var exp = new Expander
            {
                Header = headerPanel,
                IsExpanded = info.Permissions.Count <= 12 || highCnt > 0,
                Foreground = _textBrush
            };

            var body = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
            var filterBox = CreateFilterBox(ui.PreferZhDesc ? "搜索权限名称或说明…" : "Filter permissions...");
            body.Children.Add(filterBox);

            var listPanel = new StackPanel();
            var rows = new List<FrameworkElement>();

            if (details?.Count > 0)
            {
                foreach (var perm in details)
                {
                    var isHigh = string.Equals(perm.Risk, "high", StringComparison.OrdinalIgnoreCase);
                    var isMed = string.Equals(perm.Risk, "medium", StringComparison.OrdinalIgnoreCase);
                    var desc = ui.PreferZhDesc ? (perm.DescZh ?? perm.DescEn) : (perm.DescEn ?? perm.DescZh);
                    var itemBorder = new Border
                    {
                        Background = _pillBrush,
                        BorderBrush = isHigh ? _expiredBrush : (isMed ? _expiringBrush : _borderBrush),
                        BorderThickness = new Thickness(isHigh || isMed ? 3 : 1, 1, 1, 1),
                        CornerRadius = new CornerRadius(6),
                        Padding = new Thickness(8, 5, 8, 5),
                        Margin = new Thickness(0, 0, 0, 5),
                        Tag = $"{perm.Name} {desc ?? ""} {perm.Risk}".ToLowerInvariant()
                    };
                    var inner = new StackPanel();
                    var line = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
                    if (isHigh) line.Children.Add(BuildBadge(ui.PreferZhDesc ? "高危" : "HIGH", "#DC2626"));
                    else if (isMed) line.Children.Add(BuildBadge(ui.PreferZhDesc ? "中危" : "MED", "#D97706"));
                    line.Children.Add(new TextBox
                    {
                        Text = perm.Name,
                        IsReadOnly = true,
                        Background = Brushes.Transparent,
                        BorderThickness = new Thickness(0),
                        Foreground = _textBrush,
                        FontFamily = new FontFamily("Consolas"),
                        FontSize = 11.5,
                        TextWrapping = TextWrapping.Wrap
                    });
                    inner.Children.Add(line);
                    if (!string.IsNullOrWhiteSpace(desc))
                    {
                        inner.Children.Add(new TextBlock
                        {
                            Text = desc,
                            FontSize = 11.5,
                            Foreground = _mutedBrush,
                            Margin = new Thickness(0, 2, 0, 0),
                            TextWrapping = TextWrapping.Wrap
                        });
                    }
                    itemBorder.Child = inner;
                    rows.Add(itemBorder);
                    listPanel.Children.Add(itemBorder);
                }
            }
            else
            {
                foreach (var pName in info.Permissions)
                {
                    var tb = new TextBox
                    {
                        Text = "• " + pName,
                        IsReadOnly = true,
                        Background = Brushes.Transparent,
                        BorderThickness = new Thickness(0),
                        Foreground = _textBrush,
                        FontFamily = new FontFamily("Consolas"),
                        FontSize = 11.5,
                        Margin = new Thickness(0, 1, 0, 1),
                        TextWrapping = TextWrapping.Wrap,
                        Tag = pName.ToLowerInvariant()
                    };
                    rows.Add(tb);
                    listPanel.Children.Add(tb);
                }
            }

            filterBox.TextChanged += (_, __) => ApplyTagFilter(filterBox.Text, rows);
            body.Children.Add(listPanel);
            exp.Content = body;
            card.Child = exp;
            RootStack.Children.Add(card);
        }

        private TextBox CreateFilterBox(string placeholder)
        {
            var tb = new TextBox
            {
                Background = _pillBrush,
                Foreground = _textBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(8, 4, 8, 4),
                Margin = new Thickness(0, 0, 0, 8),
                FontSize = 12,
                ToolTip = placeholder
            };
            return tb;
        }

        private static void ApplyTagFilter(string query, List<FrameworkElement> rows)
        {
            var q = (query ?? "").Trim().ToLowerInvariant();
            foreach (var r in rows)
            {
                var tag = r.Tag as string ?? "";
                r.Visibility = string.IsNullOrEmpty(q) || tag.Contains(q)
                    ? Visibility.Visible
                    : Visibility.Collapsed;
            }
        }

        private static string SegmentColor(string key) => key switch
        {
            "dex" => "#3B82F6",
            "native" => "#F59E0B",
            "resources" => "#10B981",
            "assets" => "#8B5CF6",
            "frameworks" => "#6366F1",
            "plugins" => "#EC4899",
            "binary" => "#EF4444",
            "mapping" => "#14B8A6",
            "splits" => "#0EA5E9",
            "localization" => "#A855F7",
            _ => "#64748B"
        };

        private Border CreateCard() => new Border
        {
            Background = _cardBrush,
            BorderBrush = _borderBrush,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(12),
            Padding = new Thickness(15),
            Margin = new Thickness(0, 0, 0, 12)
        };

        private Border BuildBadge(string text, string hex) => new Border
        {
            Background = BrushFromHex(hex),
            // 使用精确圆角半径（避免 WPF 在 CornerRadius=999 时高 DPI 下出现畸形斜切倒角）
            CornerRadius = new CornerRadius(9),
            Padding = new Thickness(8, 2, 8, 2),
            Margin = new Thickness(0, 0, 6, 0),
            VerticalAlignment = VerticalAlignment.Center,
            SnapsToDevicePixels = true,
            UseLayoutRounding = true,
            Child = new TextBlock { Text = text, Foreground = Brushes.White, FontSize = 11, FontWeight = FontWeights.Bold }
        };

        private Border BuildPill(string text, Brush fg) => new Border
        {
            Background = _pillBrush,
            BorderBrush = _borderBrush,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(7),
            Padding = new Thickness(8, 2, 8, 2),
            Margin = new Thickness(0, 0, 6, 4),
            SnapsToDevicePixels = true,
            UseLayoutRounding = true,
            Child = new TextBlock { Text = text, Foreground = fg, FontSize = 11, FontWeight = FontWeights.SemiBold }
        };

        /// <summary>
        /// 构造带自定义真圆角 ControlTemplate 的 WPF 按钮（彻底消除 Aero2 默认方框、灰蓝悬停与高 DPI 畸形倒角）
        /// </summary>
        private Button CreateRoundedButton(
            object content,
            double cornerRadius,
            Brush bg,
            Brush border,
            Thickness padding,
            Thickness margin,
            Brush hoverBg = null)
        {
            var template = new ControlTemplate(typeof(Button));
            var bdFactory = new FrameworkElementFactory(typeof(Border));
            bdFactory.Name = "Bd";
            bdFactory.SetValue(Border.CornerRadiusProperty, new CornerRadius(cornerRadius));
            bdFactory.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Button.BackgroundProperty));
            bdFactory.SetValue(Border.BorderBrushProperty, new TemplateBindingExtension(Button.BorderBrushProperty));
            bdFactory.SetValue(Border.BorderThicknessProperty, new TemplateBindingExtension(Button.BorderThicknessProperty));
            bdFactory.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Button.PaddingProperty));
            bdFactory.SetValue(UIElement.SnapsToDevicePixelsProperty, true);

            var cpFactory = new FrameworkElementFactory(typeof(ContentPresenter));
            cpFactory.SetValue(ContentPresenter.HorizontalAlignmentProperty, HorizontalAlignment.Center);
            cpFactory.SetValue(ContentPresenter.VerticalAlignmentProperty, VerticalAlignment.Center);
            bdFactory.AppendChild(cpFactory);
            template.VisualTree = bdFactory;

            var hoverTrigger = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hoverTrigger.Setters.Add(new Setter(Border.BackgroundProperty, hoverBg ?? _hoverBrush, "Bd"));
            hoverTrigger.Setters.Add(new Setter(Border.BorderBrushProperty, _techBrush, "Bd"));
            template.Triggers.Add(hoverTrigger);

            var pressedTrigger = new Trigger { Property = Button.IsPressedProperty, Value = true };
            pressedTrigger.Setters.Add(new Setter(UIElement.OpacityProperty, 0.85, "Bd"));
            template.Triggers.Add(pressedTrigger);

            return new Button
            {
                Content = content,
                Template = template,
                Background = bg,
                BorderBrush = border,
                BorderThickness = new Thickness(1),
                Padding = padding,
                Margin = margin,
                Cursor = Cursors.Hand,
                Focusable = false,
                SnapsToDevicePixels = true,
                UseLayoutRounding = true
            };
        }

        private Button BuildUpdateButton()
        {
            var zh = L10n.Current.PreferZhDesc;
            var avail = UpdateManager.AvailableRelease;
            var isAvail = avail != null;
            var accentBg = BrushFromHex("#2563EB");
            var accentHover = BrushFromHex("#1D4ED8");

            var lbl = new TextBlock
            {
                Text = isAvail
                    ? (zh ? $"⬆ 更新 {avail.TagName}" : $"⬆ Update {avail.TagName}")
                    : (zh ? "检查更新" : "Updates"),
                FontSize = 11,
                FontWeight = isAvail ? FontWeights.Bold : FontWeights.Normal,
                Foreground = isAvail ? Brushes.White : _textBrush
            };
            var btn = CreateRoundedButton(
                lbl,
                cornerRadius: 7,
                bg: isAvail ? accentBg : _pillBrush,
                border: isAvail ? accentBg : _borderBrush,
                padding: new Thickness(9, 3, 9, 3),
                margin: new Thickness(0),
                hoverBg: isAvail ? accentHover : _hoverBrush
            );
            btn.Click += (_, _) =>
            {
                var rel = UpdateManager.AvailableRelease;
                if (rel != null)
                {
                    new UpdateDialog(rel, _isDark).ShowDialog();
                    return;
                }
                lbl.Text = zh ? "检查中…" : "Checking…";
                btn.IsEnabled = false;
                UpdateManager.CheckInBackground(manual: true, onManualDone: (found, err) =>
                {
                    Dispatcher.Invoke(() =>
                    {
                        btn.IsEnabled = true;
                        if (found != null)
                        {
                            lbl.Text = zh ? $"⬆ 更新 {found.TagName}" : $"⬆ Update {found.TagName}";
                            lbl.Foreground = Brushes.White;
                            lbl.FontWeight = FontWeights.Bold;
                            btn.Background = accentBg;
                            btn.BorderBrush = accentBg;
                            new UpdateDialog(found, _isDark).ShowDialog();
                        }
                        else if (!string.IsNullOrEmpty(err))
                        {
                            lbl.Text = zh ? "检查失败" : "Check Failed";
                            MessageBox.Show(err, "AppLook", MessageBoxButton.OK, MessageBoxImage.Warning);
                        }
                        else
                        {
                            lbl.Text = zh ? $"✓ 已最新 (v{UpdateManager.CurrentVersion})" : $"✓ Up to date (v{UpdateManager.CurrentVersion})";
                        }
                    });
                });
            };
            return btn;
        }

        private Button BuildAboutButton()
        {
            var s = L10n.Current;
            var btn = CreateRoundedButton(
                new TextBlock { Text = s.BtnAbout, FontSize = 11, Foreground = _textBrush },
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(9, 3, 9, 3),
                margin: new Thickness(6, 0, 0, 0)
            );
            btn.Click += (_, _) => ShowAboutDialog();
            return btn;
        }

        private void ShowAboutDialog()
        {
            const string repoUrl = "https://github.com/lx8s8/applook";
            var s = L10n.Current;

            var dlg = new Window
            {
                Title = s.AboutTitle,
                Width = 350,
                SizeToContent = SizeToContent.Height,
                ResizeMode = ResizeMode.NoResize,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Background = _bgBrush,
                Foreground = _textBrush,
                FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI")
            };
            var owner = Window.GetWindow(this);
            if (owner != null) dlg.Owner = owner;

            var card = new Border
            {
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(12),
                Padding = new Thickness(20, 18, 20, 16),
                Margin = new Thickness(14)
            };

            var stack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center };
            stack.Children.Add(new TextBlock
            {
                Text = "AppLook",
                FontSize = 17,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush,
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = $"v{UpdateManager.CurrentVersion} · MIT License",
                FontSize = 12,
                Foreground = _mutedBrush,
                Margin = new Thickness(0, 4, 0, 8),
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = s.AboutSubtitle,
                FontSize = 12.5,
                Foreground = _mutedBrush,
                TextWrapping = TextWrapping.Wrap,
                TextAlignment = TextAlignment.Center,
                Margin = new Thickness(0, 0, 0, 10)
            });

            var linkBtn = new Button
            {
                Content = "github.com/lx8s8/applook",
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                Foreground = _techBrush,
                FontFamily = new FontFamily("Consolas"),
                FontSize = 12,
                Cursor = Cursors.Hand,
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 14)
            };
            linkBtn.Click += (_, _) =>
            {
                try { Process.Start(new ProcessStartInfo(repoUrl) { UseShellExecute = true }); } catch { }
            };
            stack.Children.Add(linkBtn);

            var btnRow = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Center };
            var accentBg = BrushFromHex("#2563EB");
            var accentHover = BrushFromHex("#1D4ED8");
            var ghBtn = CreateRoundedButton(
                new TextBlock { Text = s.AboutOpenGitHub, Foreground = Brushes.White, FontSize = 12, FontWeight = FontWeights.SemiBold },
                cornerRadius: 7,
                bg: accentBg,
                border: accentBg,
                padding: new Thickness(12, 5, 12, 5),
                margin: new Thickness(0, 0, 8, 0),
                hoverBg: accentHover
            );
            ghBtn.IsDefault = true;
            ghBtn.Click += (_, _) =>
            {
                try { Process.Start(new ProcessStartInfo(repoUrl) { UseShellExecute = true }); } catch { }
            };

            var closeBtn = CreateRoundedButton(
                new TextBlock { Text = s.Close, Foreground = _textBrush, FontSize = 12 },
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(12, 5, 12, 5),
                margin: new Thickness(0)
            );
            closeBtn.IsCancel = true;
            closeBtn.Click += (_, _) => dlg.Close();

            btnRow.Children.Add(ghBtn);
            btnRow.Children.Add(closeBtn);
            stack.Children.Add(btnRow);

            card.Child = stack;
            dlg.Content = card;
            dlg.ShowDialog();
        }

        private static int AbiSortRank(string abi) => abi switch
        {
            "arm64-v8a" or "arm64e" or "arm64" => 0,
            "armeabi-v7a" or "armeabi" => 1,
            "x86_64" => 2,
            "x86" => 3,
            "riscv64" => 4,
            "Framework" => 0,
            "Dylib" => 1,
            _ => 9
        };

        private static string FormatBytes(long bytes)
        {
            if (bytes >= 1024L * 1024 * 1024) return $"{bytes / (1024.0 * 1024 * 1024):F2} GB";
            if (bytes >= 1024L * 1024) return $"{bytes / (1024.0 * 1024):F2} MB";
            if (bytes >= 1024L) return $"{bytes / 1024.0:F1} KB";
            return $"{bytes} B";
        }

        private static string PlatformColor(string platform) => platform switch
        {
            "Android" => "#2E8B57",
            "Apple" => "#2563EB",
            "HarmonyOS" => "#4F46E5",
            "Windows" => "#0284C7",
            "PlayStation" => "#1D4ED8",
            "Switch" => "#E11D48",
            "Nintendo" or "Wii U" => "#009AC7",
            "Xbox" => "#16A34A",
            _ => "#64748B"
        };

        private static string CategoryColor(string category) => category switch
        {
            "Packer" => "#DC2626",
            "Framework" => "#2563EB",
            "Push" => "#7C3AED",
            "Ads" => "#D97706",
            "Analytics" => "#0891B2",
            "Security" => "#059669",
            "Payment" => "#0D9488",
            _ => "#4B5563"
        };

        private UIElement BuildRuleChip(DetectedRule rule)
        {
            var hasDetail = !string.IsNullOrWhiteSpace(rule.RuleId)
                && _currentRuleDetails != null
                && _currentRuleDetails.ContainsKey(rule.RuleId);

            var inner = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            inner.Children.Add(new Border
            {
                Background = BrushFromHex(CategoryColor(rule.Category)),
                CornerRadius = new CornerRadius(4),
                Padding = new Thickness(5, 1, 5, 1),
                Margin = new Thickness(0, 0, 6, 0),
                Child = new TextBlock
                {
                    Text = rule.Category ?? "SDK",
                    Foreground = Brushes.White,
                    FontSize = 10,
                    FontWeight = FontWeights.Bold
                }
            });
            inner.Children.Add(new TextBlock
            {
                Text = rule.Name ?? "",
                Foreground = _textBrush,
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                Margin = new Thickness(0, 0, 6, 0),
                VerticalAlignment = VerticalAlignment.Center
            });
            if (!string.IsNullOrWhiteSpace(rule.Source))
            {
                inner.Children.Add(new TextBlock
                {
                    Text = rule.Source,
                    Foreground = _mutedBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11,
                    MaxWidth = 220,
                    TextTrimming = TextTrimming.CharacterEllipsis,
                    VerticalAlignment = VerticalAlignment.Center
                });
            }
            if (hasDetail)
            {
                inner.Children.Add(new TextBlock
                {
                    Text = " ⓘ",
                    Foreground = _techBrush,
                    FontSize = 11.5,
                    FontWeight = FontWeights.Bold,
                    VerticalAlignment = VerticalAlignment.Center
                });
            }

            if (!hasDetail)
            {
                return new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(8, 4, 8, 4),
                    Margin = new Thickness(0, 0, 8, 6),
                    Child = inner
                };
            }

            var btn = CreateRoundedButton(
                inner,
                cornerRadius: 8,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(8, 4, 8, 4),
                margin: new Thickness(0, 0, 8, 6)
            );
            btn.ToolTip = L10n.Current.TooltipDetail;
            var rid = rule.RuleId;
            var src = rule.Source;
            btn.Click += (_, __) => ShowRuleDetailWindow(rid, src);
            return btn;
        }

        private UIElement BuildRuleInlineTag(string label, string ruleId, string matchedSource)
        {
            var hasDetail = !string.IsNullOrWhiteSpace(ruleId)
                && _currentRuleDetails != null
                && _currentRuleDetails.ContainsKey(ruleId);
            if (!hasDetail)
            {
                return new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(5),
                    Padding = new Thickness(6, 1, 6, 1),
                    Margin = new Thickness(6, 0, 0, 0),
                    SnapsToDevicePixels = true,
                    UseLayoutRounding = true,
                    Child = new TextBlock { Text = label, Foreground = _textBrush, FontSize = 10.5, FontWeight = FontWeights.SemiBold }
                };
            }

            var btn = CreateRoundedButton(
                new TextBlock { Text = label + " ⓘ", Foreground = _techBrush, FontSize = 10.5, FontWeight = FontWeights.SemiBold },
                cornerRadius: 5,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(6, 1, 6, 1),
                margin: new Thickness(6, 0, 0, 0)
            );
            btn.ToolTip = L10n.Current.TooltipDetail;
            btn.Click += (_, __) => ShowRuleDetailWindow(ruleId, matchedSource);
            return btn;
        }

        private void ShowRuleDetailWindow(string ruleId, string matchedSource)
        {
            if (_currentRuleDetails == null || !_currentRuleDetails.TryGetValue(ruleId, out var detail))
                return;

            var s = L10n.Current;
            var dlg = new Window
            {
                Title = $"{detail.Label} · {s.DetailWindowSuffix}",
                Width = 520,
                SizeToContent = SizeToContent.Height,
                MaxHeight = 620,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                ResizeMode = ResizeMode.NoResize,
                Background = _cardBrush,
                Foreground = _textBrush,
                FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI")
            };
            var owner = Window.GetWindow(this);
            if (owner != null) dlg.Owner = owner;

            var scroll = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
            var root = new StackPanel { Margin = new Thickness(20) };

            // 头部徽章与名称
            var titleRow = new WrapPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 0, 6) };
            titleRow.Children.Add(BuildBadge(detail.Category ?? "SDK", CategoryColor(detail.Category)));
            titleRow.Children.Add(new TextBlock
            {
                Text = detail.Label ?? ruleId,
                FontSize = 17,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush,
                VerticalAlignment = VerticalAlignment.Center,
                TextWrapping = TextWrapping.Wrap
            });
            root.Children.Add(titleRow);

            var metaParts = new List<string>();
            if (!string.IsNullOrWhiteSpace(detail.DevTeam)) metaParts.Add(s.DevTeamPrefix + detail.DevTeam);
            if (!string.IsNullOrWhiteSpace(detail.RuleSource)) metaParts.Add(s.RulesetPrefix + detail.RuleSource);
            if (metaParts.Count > 0)
            {
                root.Children.Add(new TextBlock
                {
                    Text = string.Join("  ·  ", metaParts),
                    Foreground = _mutedBrush,
                    FontSize = 12,
                    Margin = new Thickness(0, 0, 0, 12),
                    TextWrapping = TextWrapping.Wrap
                });
            }

            // 按当前系统语言自动优先中文或英文简介
            string primaryDesc;
            string secondaryDesc = null;
            string secondaryTitle = null;
            if (s.PreferZhDesc)
            {
                primaryDesc = !string.IsNullOrWhiteSpace(detail.DescriptionZh) ? detail.DescriptionZh : detail.DescriptionEn;
                if (!string.IsNullOrWhiteSpace(detail.DescriptionZh) && !string.IsNullOrWhiteSpace(detail.DescriptionEn))
                {
                    secondaryDesc = detail.DescriptionEn;
                    secondaryTitle = "English Description";
                }
            }
            else
            {
                primaryDesc = !string.IsNullOrWhiteSpace(detail.DescriptionEn) ? detail.DescriptionEn : detail.DescriptionZh;
                if (!string.IsNullOrWhiteSpace(detail.DescriptionEn) && !string.IsNullOrWhiteSpace(detail.DescriptionZh))
                {
                    secondaryDesc = detail.DescriptionZh;
                    secondaryTitle = "中文简介";
                }
            }
            if (string.IsNullOrWhiteSpace(primaryDesc))
                primaryDesc = s.NoDescFallback;

            var descBox = new TextBox
            {
                Text = primaryDesc,
                IsReadOnly = true,
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Foreground = _textBrush,
                Padding = new Thickness(10),
                FontSize = 13,
                TextWrapping = TextWrapping.Wrap,
                Margin = new Thickness(0, 0, 0, 10)
            };
            root.Children.Add(descBox);

            if (!string.IsNullOrWhiteSpace(secondaryDesc))
            {
                var secExp = new Expander
                {
                    Header = new TextBlock { Text = secondaryTitle, FontSize = 11.5, Foreground = _mutedBrush },
                    IsExpanded = false,
                    Margin = new Thickness(0, 0, 0, 10)
                };
                secExp.Content = new TextBox
                {
                    Text = secondaryDesc,
                    IsReadOnly = true,
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    Foreground = _textBrush,
                    Padding = new Thickness(8),
                    FontSize = 12,
                    TextWrapping = TextWrapping.Wrap,
                    Margin = new Thickness(0, 6, 0, 0)
                };
                root.Children.Add(secExp);
            }

            // 本包命中来源
            var sources = new List<string>();
            if (!string.IsNullOrWhiteSpace(matchedSource)) sources.Add(matchedSource);
            if (detail.MatchedSources != null)
            {
                foreach (var srcItem in detail.MatchedSources)
                {
                    if (!string.IsNullOrWhiteSpace(srcItem) && !sources.Contains(srcItem))
                        sources.Add(srcItem);
                }
            }
            if (sources.Count > 0)
            {
                root.Children.Add(new TextBlock
                {
                    Text = s.MatchedItemsTitle,
                    FontSize = 11,
                    FontWeight = FontWeights.Bold,
                    Foreground = _mutedBrush,
                    Margin = new Thickness(0, 2, 0, 4)
                });
                root.Children.Add(new TextBox
                {
                    Text = string.Join("\n", sources),
                    IsReadOnly = true,
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    Padding = new Thickness(8),
                    TextWrapping = TextWrapping.Wrap,
                    Margin = new Thickness(0, 0, 0, 10)
                });
            }

            if (detail.Contributors?.Count > 0)
            {
                root.Children.Add(new TextBlock
                {
                    Text = s.ContributorsPrefix + string.Join(", ", detail.Contributors),
                    Foreground = _mutedBrush,
                    FontSize = 11.5,
                    Margin = new Thickness(0, 0, 0, 10),
                    TextWrapping = TextWrapping.Wrap
                });
            }

            // 底部按钮栏（官网链接 + 复制 + 关闭）
            var btnBar = new StackPanel
            {
                Orientation = Orientation.Horizontal,
                HorizontalAlignment = HorizontalAlignment.Right,
                Margin = new Thickness(0, 6, 0, 0)
            };
            if (!string.IsNullOrWhiteSpace(detail.SourceLink)
                && (detail.SourceLink.StartsWith("http://", StringComparison.OrdinalIgnoreCase)
                    || detail.SourceLink.StartsWith("https://", StringComparison.OrdinalIgnoreCase)))
            {
                var url = detail.SourceLink;
                var openBtn = CreateRoundedButton(
                    new TextBlock { Text = s.OpenWebsite, Foreground = _textBrush, FontSize = 12 },
                    cornerRadius: 7,
                    bg: _pillBrush,
                    border: _borderBrush,
                    padding: new Thickness(12, 5, 12, 5),
                    margin: new Thickness(0, 0, 8, 0)
                );
                openBtn.Click += (_, __) =>
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
                    }
                    catch { }
                };
                btnBar.Children.Add(openBtn);

                var copyLbl = new TextBlock { Text = s.CopyLink, Foreground = _textBrush, FontSize = 12 };
                var copyBtn = CreateRoundedButton(
                    copyLbl,
                    cornerRadius: 7,
                    bg: _pillBrush,
                    border: _borderBrush,
                    padding: new Thickness(12, 5, 12, 5),
                    margin: new Thickness(0, 0, 8, 0)
                );
                copyBtn.Click += (_, __) =>
                {
                    try
                    {
                        Clipboard.SetText(url);
                        copyLbl.Text = s.Copied;
                    }
                    catch { }
                };
                btnBar.Children.Add(copyBtn);
            }

            var closeBtn = CreateRoundedButton(
                new TextBlock { Text = s.Close, Foreground = _textBrush, FontSize = 12 },
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(14, 5, 14, 5),
                margin: new Thickness(0)
            );
            closeBtn.IsCancel = true;
            closeBtn.Click += (_, __) => dlg.Close();
            btnBar.Children.Add(closeBtn);
            root.Children.Add(btnBar);

            scroll.Content = root;
            dlg.Content = scroll;
            dlg.ShowDialog();
        }

        private static Brush BrushFromHex(string hex)
        {
            var brush = (SolidColorBrush)new BrushConverter().ConvertFromString(hex);
            brush.Freeze();
            return brush;
        }
    }
}
