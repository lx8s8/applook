using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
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
        private readonly Brush _bgBrush;
        private readonly Brush _cardBrush;
        private readonly Brush _borderBrush;
        private readonly Brush _textBrush;
        private readonly Brush _mutedBrush;
        private readonly Brush _pillBrush;
        private readonly Brush _validBrush;
        private readonly Brush _expiringBrush;
        private readonly Brush _expiredBrush;
        private readonly Brush _techBrush;
        private Dictionary<string, RuleDetail> _currentRuleDetails;

        public ViewerPanel(bool isDark)
        {
            InitializeComponent();
            _bgBrush = BrushFromHex(isDark ? "#1C1D21" : "#F4F5F7");
            _cardBrush = BrushFromHex(isDark ? "#26282E" : "#FFFFFF");
            _borderBrush = BrushFromHex(isDark ? "#383B44" : "#E2E5EA");
            _textBrush = BrushFromHex(isDark ? "#EEF0F4" : "#181A1F");
            _mutedBrush = BrushFromHex(isDark ? "#9DA4B2" : "#606774");
            _pillBrush = BrushFromHex(isDark ? "#1E2026" : "#F0F2F6");
            _validBrush = BrushFromHex(isDark ? "#4ADE80" : "#157F3D");
            _expiringBrush = BrushFromHex(isDark ? "#FBBF24" : "#B56500");
            _expiredBrush = BrushFromHex(isDark ? "#F87171" : "#C62828");
            _techBrush = BrushFromHex(isDark ? "#60A5FA" : "#2563EB");

            Background = _bgBrush;
            Foreground = _textBrush;
            FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI");
        }

        public void RenderError(string message)
        {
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
            RootStack.Children.Clear();
            _currentRuleDetails = info.RuleDetails ?? new Dictionary<string, RuleDetail>();

            // 1. 头部核心卡片（含文件关联快捷按钮）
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

            // 3. 识别框架 / SDK / 加固特征（LibChecker 风格可点击芯片，点击弹出离线库详情）
            if (info.DetectedRules?.Count > 0)
            {
                var card = CreateCard();
                var header = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
                header.Children.Add(new TextBlock
                {
                    Text = $"识别框架 / SDK / 特征 ({info.DetectedRules.Count})".ToUpperInvariant(),
                    FontSize = 11.5,
                    FontWeight = FontWeights.Bold,
                    Foreground = _mutedBrush,
                    VerticalAlignment = VerticalAlignment.Center
                });
                if (_currentRuleDetails.Count > 0)
                {
                    var hint = new TextBlock
                    {
                        Text = "点击条目查看库详情",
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
                AddTextCard("简介", info.Description);
            if (!string.IsNullOrWhiteSpace(info.ArchiveComment))
                AddTextCard("Archive Notes", info.ArchiveComment, mono: true);

            // 5. iOS Mach-O 安全体检
            if (info.Macho != null)
            {
                var m = info.Macho;
                var rows = new List<KeyValueItem>
                {
                    new() { Key = "可执行文件", Value = m.ExecutableName }
                };
                if (m.Architectures?.Count > 0)
                    rows.Add(new() { Key = "真实架构切片", Value = string.Join(", ", m.Architectures) });
                if (m.Encrypted.HasValue)
                    rows.Add(new() { Key = "FairPlay 加密", Value = m.Encrypted.Value ? "已加密 (App Store)" : "未加密 / 已砸壳 (Decrypted)" });
                if (m.Pie.HasValue)
                    rows.Add(new() { Key = "PIE (ASLR)", Value = m.Pie.Value ? "已启用 ✓" : "未启用 ⚠" });
                var runtime = m.UsesSwift && m.UsesObjc
                    ? "Swift + Objective-C"
                    : m.UsesSwift
                        ? "Swift"
                        : m.UsesObjc
                            ? "Objective-C"
                            : "Native / C++";
                rows.Add(new() { Key = "运行时", Value = runtime });
                if (m.Rpaths?.Count > 0)
                    rows.Add(new() { Key = "RPATH", Value = string.Join(", ", m.Rpaths) });
                AddKvSection("Mach-O 二进制体检", rows, expanded: true);

                if (m.LinkedDylibs?.Count > 0)
                    AddListSection($"动态链接库 ({m.LinkedDylibs.Count})", m.LinkedDylibs, expanded: false);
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
                    ? $"原生库 Native Libraries（共 {info.NativeLibs.Count} 个 · {grouped.Count} 种架构）"
                    : $"内嵌 Frameworks & Dylibs（共 {info.NativeLibs.Count} 个 · {grouped.Count} 类）";

                var outerCard = CreateCard();
                var outerExp = new Expander
                {
                    Header = new TextBlock { Text = outerTitle.ToUpperInvariant(), FontSize = 11.5, FontWeight = FontWeights.Bold, Foreground = _mutedBrush },
                    IsExpanded = true,
                    Foreground = _textBrush
                };

                var bodyStack = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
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
                        Text = $"{libs.Count} 个库 · 共 {totalSize}",
                        FontSize = 12,
                        Foreground = _mutedBrush,
                        VerticalAlignment = VerticalAlignment.Center
                    });
                    panelStack.Children.Add(summaryRow);

                    foreach (var l in libs.Take(150))
                    {
                        var align = string.IsNullOrWhiteSpace(l.AlignmentNote) ? "" : $"  ({l.AlignmentNote})";
                        var row = new WrapPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 1, 0, 2) };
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
                    var tabBtn = new Button
                    {
                        Content = tabContent,
                        Background = Brushes.Transparent,
                        BorderBrush = Brushes.Transparent,
                        BorderThickness = new Thickness(1),
                        Padding = new Thickness(9, 4, 9, 4),
                        Margin = new Thickness(0, 0, 6, 2),
                        Cursor = Cursors.Hand,
                        ToolTip = $"切换到 {g.Key}（{libs.Count} 个库 · {totalSize}）"
                    };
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
                    new() { Key = "组件数量", Value = $"Activities: {info.ActivitiesCount} · Services: {info.ServicesCount} · Receivers: {info.ReceiversCount} · Providers: {info.ProvidersCount}" }
                };
                if (!string.IsNullOrWhiteSpace(info.LaunchActivity))
                    rows.Add(new() { Key = "Launcher Activity", Value = info.LaunchActivity });
                var flags = new List<string>();
                if (info.AllowBackup.HasValue) flags.Add($"allowBackup={info.AllowBackup.Value}");
                if (info.UsesCleartextTraffic.HasValue) flags.Add($"usesCleartextTraffic={info.UsesCleartextTraffic.Value}");
                if (info.ExtractNativeLibs.HasValue) flags.Add($"extractNativeLibs={info.ExtractNativeLibs.Value}");
                if (flags.Count > 0)
                    rows.Add(new() { Key = "清单安全标志", Value = string.Join(" · ", flags) });
                AddKvSection("Android 组件与清单安全", rows, expanded: true);

                if (info.Components?.Count > 0)
                {
                    var compCard = CreateCard();
                    var compExp = new Expander
                    {
                        Header = new TextBlock
                        {
                            Text = $"四大组件明细 ({info.Components.Count})".ToUpperInvariant(),
                            FontSize = 11.5,
                            FontWeight = FontWeights.Bold,
                            Foreground = _mutedBrush
                        },
                        IsExpanded = false,
                        Foreground = _textBrush
                    };
                    var compStack = new StackPanel { Margin = new Thickness(0, 8, 0, 0) };
                    foreach (var c in info.Components)
                    {
                        var expTxt = c.Exported == true ? " [exported]" : "";
                        var row = new WrapPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 1, 0, 2) };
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
                        compStack.Children.Add(row);
                    }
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
                AddKvSection($"内嵌扩展 / Watch ({info.EmbeddedExtensions.Count})", extRows, expanded: true);
            }

            if (info.PrivacyManifest != null)
            {
                var pm = info.PrivacyManifest;
                var rows = new List<KeyValueItem>();
                if (pm.TrackingEnabled.HasValue)
                    rows.Add(new() { Key = "NSPrivacyTracking", Value = pm.TrackingEnabled.Value ? "true（跨应用追踪）" : "false" });
                if (pm.TrackingDomains?.Count > 0)
                    rows.Add(new() { Key = "追踪域名", Value = string.Join(", ", pm.TrackingDomains) });
                if (pm.AccessedApiTypes?.Count > 0)
                    rows.Add(new() { Key = "Required Reason API", Value = string.Join("; ", pm.AccessedApiTypes) });
                if (pm.CollectedDataTypes?.Count > 0)
                    rows.Add(new() { Key = "收集数据类型", Value = string.Join(", ", pm.CollectedDataTypes) });
                AddKvSection($"iOS 隐私清单 PrivacyInfo ({pm.FilesFound?.Count ?? 0})", rows, expanded: true);
            }

            if (info.UrlSchemes?.Count > 0 || info.BackgroundModes?.Count > 0 || info.QuerySchemes?.Count > 0)
            {
                var rows = new List<KeyValueItem>();
                if (info.UrlSchemes?.Count > 0) rows.Add(new() { Key = "URL Schemes", Value = string.Join(", ", info.UrlSchemes) });
                if (info.BackgroundModes?.Count > 0) rows.Add(new() { Key = "后台模式", Value = string.Join(", ", info.BackgroundModes) });
                if (info.QuerySchemes?.Count > 0) rows.Add(new() { Key = $"查询白名单 ({info.QuerySchemes.Count})", Value = string.Join(", ", info.QuerySchemes) });
                AddKvSection("URL Schemes 与后台能力", rows, expanded: true);
            }

            // 9. 模块与分包列表
            if (info.SplitModules?.Count > 0)
                AddListSection($"AAB 模块列表 ({info.SplitModules.Count})", info.SplitModules, expanded: true);
            if (info.SplitApks?.Count > 0)
                AddListSection($"内嵌分包文件 ({info.SplitApks.Count})", info.SplitApks, expanded: info.SplitApks.Count <= 8);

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
                    rows.Add(new() { Key = "证书主体", Value = c.Subject });
                    if (!string.IsNullOrWhiteSpace(c.Issuer)) rows.Add(new() { Key = "颁发者", Value = c.Issuer });
                    if (!string.IsNullOrWhiteSpace(c.NotAfter)) rows.Add(new() { Key = "有效期", Value = $"{c.NotBefore} → {c.NotAfter}" });
                    if (!string.IsNullOrWhiteSpace(c.Sha256)) rows.Add(new() { Key = "SHA-256", Value = c.Sha256 });
                }
                AddKvSection($"签名证书 ({info.Certificates.Count})", rows, expanded: true);
            }

            if (info.Entitlements?.Count > 0)
                AddKvSection($"Entitlements ({info.Entitlements.Count})", info.Entitlements, expanded: info.Entitlements.Count <= 8);
            if (info.TransportSecurity?.Count > 0)
                AddKvSection("App Transport Security", info.TransportSecurity, expanded: true);
            if (info.ExtraFields?.Count > 0)
                AddKvSection("附加属性", info.ExtraFields, expanded: true);

            if (info.FeaturesRequired?.Count > 0)
                AddListSection($"必需特性 ({info.FeaturesRequired.Count})", info.FeaturesRequired, expanded: info.FeaturesRequired.Count <= 6);
            if (info.FeaturesOptional?.Count > 0)
                AddListSection($"可选特性 ({info.FeaturesOptional.Count})", info.FeaturesOptional, expanded: false);
            if (info.Permissions?.Count > 0)
                AddListSection($"权限清单 ({info.Permissions.Count})", info.Permissions, expanded: info.Permissions.Count <= 10);

            // 12. 文件基础信息
            var fileRows = new List<KeyValueItem>
            {
                new() { Key = "包类型", Value = info.KindLabel },
                new() { Key = "文件名", Value = info.FileName },
                new() { Key = "文件大小", Value = $"{info.FileSizeHuman} ({info.FileSize:N0} bytes)" }
            };
            if (!string.IsNullOrWhiteSpace(info.ModifiedAt))
                fileRows.Add(new() { Key = "修改时间", Value = info.ModifiedAt });
            if (info.SupportedLocales?.Count > 0)
            {
                var summary = info.SupportedLocales.Count > 16
                    ? $"{string.Join(", ", info.SupportedLocales.Take(16))} … 共 {info.SupportedLocales.Count} 种语言"
                    : string.Join(", ", info.SupportedLocales);
                fileRows.Add(new() { Key = "支持语言", Value = summary });
            }
            AddKvSection("文件信息", fileRows, expanded: true);
        }

        private Border BuildHeroCard(PackageInfo info)
        {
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
            var assocBtn = new Button
            {
                Content = "文件关联设置…",
                FontSize = 11,
                Padding = new Thickness(8, 3, 8, 3),
                Background = _pillBrush,
                Foreground = _textBrush,
                BorderBrush = _borderBrush,
                Cursor = System.Windows.Input.Cursors.Hand,
                VerticalAlignment = VerticalAlignment.Top
            };
            assocBtn.Click += (_, _) => new FileAssociationDialog().ShowDialog();
            DockPanel.SetDock(assocBtn, Dock.Right);
            topBar.Children.Add(assocBtn);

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
            AddMetaChip(metaWrap, "版本", version);
            AddMetaChip(metaWrap, "大小", info.FileSizeHuman);
            AddMetaChip(metaWrap, "最低系统", info.MinOs);
            AddMetaChip(metaWrap, "目标系统", info.TargetOs);
            AddMetaChip(metaWrap, "编译 SDK", info.CompileSdk);
            AddMetaChip(metaWrap, "发布者 / 团队", info.Publisher);
            AddMetaChip(metaWrap, "16KB 页对齐", info.Page16kbSummary);
            if (info.DexCount > 0) AddMetaChip(metaWrap, "DEX 数量", $"{info.DexCount} 个");
            AddMetaChip(metaWrap, "扩展点", info.ExtensionType);
            right.Children.Add(metaWrap);

            var pills = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            if (info.Architectures != null)
                foreach (var a in info.Architectures) pills.Children.Add(BuildPill(a, _textBrush));
            if (info.DeviceFamilies != null)
                foreach (var d in info.DeviceFamilies) pills.Children.Add(BuildPill(d, _textBrush));
            if (info.SignatureSchemes != null)
                foreach (var s in info.SignatureSchemes) pills.Children.Add(BuildPill($"Sig {s}", _validBrush));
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
                    var bmp = new BitmapImage();
                    bmp.BeginInit();
                    bmp.StreamSource = new MemoryStream(bytes);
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
                Grid.SetRow(v, i); Grid.SetColumn(v, 1);
                grid.Children.Add(k);
                grid.Children.Add(v);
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
            CornerRadius = new CornerRadius(999),
            Padding = new Thickness(8, 2, 8, 2),
            Margin = new Thickness(0, 0, 6, 0),
            VerticalAlignment = VerticalAlignment.Center,
            Child = new TextBlock { Text = text, Foreground = Brushes.White, FontSize = 11, FontWeight = FontWeights.Bold }
        };

        private Border BuildPill(string text, Brush fg) => new Border
        {
            Background = _pillBrush,
            BorderBrush = _borderBrush,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(6),
            Padding = new Thickness(7, 2, 7, 2),
            Margin = new Thickness(0, 0, 6, 4),
            Child = new TextBlock { Text = text, Foreground = fg, FontSize = 11, FontWeight = FontWeights.SemiBold }
        };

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

            var btn = new Button
            {
                Content = inner,
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(8, 4, 8, 4),
                Margin = new Thickness(0, 0, 8, 6),
                Cursor = Cursors.Hand,
                ToolTip = $"点击查看 {rule.Name} 详细说明"
            };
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
                    CornerRadius = new CornerRadius(4),
                    Padding = new Thickness(6, 1, 6, 1),
                    Margin = new Thickness(6, 0, 0, 0),
                    Child = new TextBlock { Text = label, Foreground = _textBrush, FontSize = 10.5, FontWeight = FontWeights.SemiBold }
                };
            }

            var btn = new Button
            {
                Content = label + " ⓘ",
                Background = _pillBrush,
                Foreground = _techBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(6, 1, 6, 1),
                Margin = new Thickness(6, 0, 0, 0),
                FontSize = 10.5,
                FontWeight = FontWeights.SemiBold,
                Cursor = Cursors.Hand,
                ToolTip = $"点击查看 {label} 详细说明"
            };
            btn.Click += (_, __) => ShowRuleDetailWindow(ruleId, matchedSource);
            return btn;
        }

        private void ShowRuleDetailWindow(string ruleId, string matchedSource)
        {
            if (_currentRuleDetails == null || !_currentRuleDetails.TryGetValue(ruleId, out var detail))
                return;

            var dlg = new Window
            {
                Title = $"{detail.Label} · 库详情",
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
            if (!string.IsNullOrWhiteSpace(detail.DevTeam)) metaParts.Add("开发团队：" + detail.DevTeam);
            if (!string.IsNullOrWhiteSpace(detail.RuleSource)) metaParts.Add("规则库：" + detail.RuleSource);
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

            // 中英文简介正文
            var descText = !string.IsNullOrWhiteSpace(detail.DescriptionZh)
                ? detail.DescriptionZh
                : (!string.IsNullOrWhiteSpace(detail.DescriptionEn)
                    ? detail.DescriptionEn
                    : "该规则来自离线 LibChecker-Rules 规则库，上游暂未收录详细文字说明。");

            var descBox = new TextBox
            {
                Text = descText,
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

            if (!string.IsNullOrWhiteSpace(detail.DescriptionZh) && !string.IsNullOrWhiteSpace(detail.DescriptionEn))
            {
                var enExp = new Expander
                {
                    Header = new TextBlock { Text = "English Description", FontSize = 11.5, Foreground = _mutedBrush },
                    IsExpanded = false,
                    Margin = new Thickness(0, 0, 0, 10)
                };
                enExp.Content = new TextBox
                {
                    Text = detail.DescriptionEn,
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
                root.Children.Add(enExp);
            }

            // 本包命中来源
            var sources = new List<string>();
            if (!string.IsNullOrWhiteSpace(matchedSource)) sources.Add(matchedSource);
            if (detail.MatchedSources != null)
            {
                foreach (var s in detail.MatchedSources)
                {
                    if (!string.IsNullOrWhiteSpace(s) && !sources.Contains(s))
                        sources.Add(s);
                }
            }
            if (sources.Count > 0)
            {
                root.Children.Add(new TextBlock
                {
                    Text = "本包命中项",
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
                    Text = "规则贡献者：" + string.Join(", ", detail.Contributors),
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
                var openBtn = new Button
                {
                    Content = "打开项目官网",
                    Padding = new Thickness(12, 5, 12, 5),
                    Margin = new Thickness(0, 0, 8, 0),
                    Cursor = Cursors.Hand
                };
                openBtn.Click += (_, __) =>
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
                    }
                    catch { }
                };
                btnBar.Children.Add(openBtn);

                var copyBtn = new Button
                {
                    Content = "复制链接",
                    Padding = new Thickness(12, 5, 12, 5),
                    Margin = new Thickness(0, 0, 8, 0),
                    Cursor = Cursors.Hand
                };
                copyBtn.Click += (_, __) =>
                {
                    try
                    {
                        Clipboard.SetText(url);
                        copyBtn.Content = "已复制 ✓";
                    }
                    catch { }
                };
                btnBar.Children.Add(copyBtn);
            }

            var closeBtn = new Button
            {
                Content = "关闭",
                IsCancel = true,
                Padding = new Thickness(14, 5, 14, 5),
                Cursor = Cursors.Hand
            };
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
