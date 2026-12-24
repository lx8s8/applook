using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 零 WebView2 依赖的原生 WPF 应用包预览面板，支持深浅色主题自适应与一键复制包名/指纹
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

            // 1. 头部核心卡片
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

            // 3. 描述与 Archive 备注
            if (!string.IsNullOrWhiteSpace(info.Description))
            {
                AddTextCard("简介", info.Description);
            }
            if (!string.IsNullOrWhiteSpace(info.ArchiveComment))
            {
                AddTextCard("Archive Notes", info.ArchiveComment, mono: true);
            }

            // 4. Android 组件统计
            if (info.ActivitiesCount > 0 || info.ServicesCount > 0 || info.ReceiversCount > 0 ||
                info.ProvidersCount > 0 || !string.IsNullOrWhiteSpace(info.LaunchActivity))
            {
                var rows = new List<KeyValueItem>
                {
                    new() { Key = "组件数量", Value = $"Activities: {info.ActivitiesCount}  ·  Services: {info.ServicesCount}  ·  Receivers: {info.ReceiversCount}  ·  Providers: {info.ProvidersCount}" }
                };
                if (!string.IsNullOrWhiteSpace(info.LaunchActivity))
                    rows.Add(new KeyValueItem { Key = "Launcher Activity", Value = info.LaunchActivity });
                AddKvSection("组件概览", rows, expanded: true);
            }

            // 5. 模块与分包列表
            if (info.SplitModules?.Count > 0)
                AddListSection($"AAB 模块列表 ({info.SplitModules.Count})", info.SplitModules, expanded: true);
            if (info.SplitApks?.Count > 0)
                AddListSection($"内嵌分包文件 ({info.SplitApks.Count})", info.SplitApks, expanded: info.SplitApks.Count <= 8);

            // 6. Apple Provisioning Profile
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

            // 7. 签名证书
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

            // 8. Entitlements / ATS / Extra
            if (info.Entitlements?.Count > 0)
                AddKvSection($"Entitlements ({info.Entitlements.Count})", info.Entitlements, expanded: info.Entitlements.Count <= 8);
            if (info.TransportSecurity?.Count > 0)
                AddKvSection("App Transport Security", info.TransportSecurity, expanded: true);
            if (info.ExtraFields?.Count > 0)
                AddKvSection("附加属性", info.ExtraFields, expanded: true);

            // 9. 特性与权限
            if (info.FeaturesRequired?.Count > 0)
                AddListSection($"必需特性 ({info.FeaturesRequired.Count})", info.FeaturesRequired, expanded: info.FeaturesRequired.Count <= 6);
            if (info.FeaturesOptional?.Count > 0)
                AddListSection($"可选特性 ({info.FeaturesOptional.Count})", info.FeaturesOptional, expanded: false);
            if (info.Permissions?.Count > 0)
                AddListSection($"权限清单 ({info.Permissions.Count})", info.Permissions, expanded: info.Permissions.Count <= 10);

            // 10. 文件基础信息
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

            // 左侧图标
            var iconElement = BuildIconElement(info);
            iconElement.Margin = new Thickness(0, 0, 16, 0);
            Grid.SetColumn(iconElement, 0);
            grid.Children.Add(iconElement);

            // 右侧元信息
            var right = new StackPanel();
            Grid.SetColumn(right, 1);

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
            right.Children.Add(titleBar);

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

            // 摘要字段流式网格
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
            AddMetaChip(metaWrap, "扩展点", info.ExtensionType);
            right.Children.Add(metaWrap);

            // 架构与签名标签
            var pills = new WrapPanel { Margin = new Thickness(0, 8, 0, 0) };
            if (info.Architectures != null)
                foreach (var a in info.Architectures) pills.Children.Add(BuildPill(a, _textBrush));
            if (info.DeviceFamilies != null)
                foreach (var d in info.DeviceFamilies) pills.Children.Add(BuildPill(d, _textBrush));
            if (info.SignatureSchemes != null)
                foreach (var s in info.SignatureSchemes) pills.Children.Add(BuildPill($"Sig {s}", _validBrush));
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
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(160) });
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

        private static string PlatformColor(string platform) => platform switch
        {
            "Android" => "#2E8B57",
            "Apple" => "#2563EB",
            "HarmonyOS" => "#4F46E5",
            "Windows" => "#0284C7",
            _ => "#64748B"
        };

        private static Brush BrushFromHex(string hex)
        {
            var brush = (SolidColorBrush)new BrushConverter().ConvertFromString(hex);
            brush.Freeze();
            return brush;
        }
    }
}
