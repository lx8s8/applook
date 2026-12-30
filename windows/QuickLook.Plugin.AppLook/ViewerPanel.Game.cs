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
    /// 主机游戏包专属双栏多 Tab 原生 WPF 视图（参考 Loopayeh/pkg-viewer：左封面卡 + 右 Info/Files/Images/Trophies/Details）
    /// </summary>
    public partial class ViewerPanel
    {
        /// 渲染主机游戏包专属左封面右多 Tab 双栏工作台
        private void RenderGame(PackageInfo info, GamePackageInfo game)
        {
            var s = L10n.Current;
            var zh = s.PreferZhDesc;

            // 顶部快捷条（建议命名 + 文件关联 + 检查更新/新版高亮）
            var headerBar = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
            var rightTools = new StackPanel { Orientation = Orientation.Horizontal };
            rightTools.Children.Add(BuildUpdateButton());
            var assocBtn = CreateRoundedButton(
                new TextBlock { Text = s.BtnFileAssoc, FontSize = 11, Foreground = _textBrush },
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(9, 3, 9, 3),
                margin: new Thickness(6, 0, 0, 0)
            );
            assocBtn.Click += (_, _) => new FileAssociationDialog().ShowDialog();
            rightTools.Children.Add(assocBtn);
            rightTools.Children.Add(BuildAboutButton());
            DockPanel.SetDock(rightTools, Dock.Right);
            headerBar.Children.Add(rightTools);

            var fileHint = new TextBlock
            {
                Text = info.FileName ?? "",
                FontFamily = new FontFamily("Consolas"),
                FontSize = 12,
                Foreground = _mutedBrush,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            headerBar.Children.Add(fileHint);
            RootStack.Children.Add(headerBar);

            // 主双栏容器：左封面（248px）+ 右多 Tab 工作台
            var shellBorder = new Border
            {
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(14),
                ClipToBounds = true,
                SnapsToDevicePixels = true,
                UseLayoutRounding = true
            };
            var shellGrid = new Grid();
            shellGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(248) });
            shellGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            // ==================== 左侧封面栏 ====================
            var coverPane = new Border
            {
                Background = BrushFromHex(_isDark ? "#151822" : "#1E2433"),
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 0, 1, 0),
                Padding = new Thickness(16, 18, 16, 18)
            };
            var coverStack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Stretch };

            // 大封面图（圆角 16px）
            var coverFrame = new Border
            {
                Width = 200,
                Height = 200,
                CornerRadius = new CornerRadius(16),
                ClipToBounds = true,
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 14),
                Background = BrushFromHex(PlatformColor(info.Platform)),
                SnapsToDevicePixels = true
            };
            var bmp = DecodeBase64Image(info.IconPngBase64);
            if (bmp != null)
            {
                coverFrame.Child = new Image { Source = bmp, Stretch = Stretch.UniformToFill };
            }
            else
            {
                coverFrame.Child = new TextBlock
                {
                    Text = info.Badge ?? game.Console ?? "GAME",
                    Foreground = Brushes.White,
                    FontSize = 28,
                    FontWeight = FontWeights.ExtraBold,
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                };
            }
            coverStack.Children.Add(coverFrame);

            // 格式方标 + 游戏标题
            var titleRow = new DockPanel { Margin = new Thickness(0, 0, 0, 6) };
            var fmtTag = new Border
            {
                Background = BrushFromHex(PlatformColor(info.Platform)),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(6, 2, 6, 2),
                Margin = new Thickness(0, 2, 8, 0),
                VerticalAlignment = VerticalAlignment.Top,
                Child = new TextBlock
                {
                    Text = info.Badge ?? "PKG",
                    Foreground = Brushes.White,
                    FontSize = 10.5,
                    FontWeight = FontWeights.Bold
                }
            };
            DockPanel.SetDock(fmtTag, Dock.Left);
            titleRow.Children.Add(fmtTag);
            titleRow.Children.Add(new TextBlock
            {
                Text = string.IsNullOrWhiteSpace(info.AppName) ? info.FileName : info.AppName,
                Foreground = Brushes.White,
                FontSize = 15,
                FontWeight = FontWeights.Bold,
                TextWrapping = TextWrapping.Wrap
            });
            coverStack.Children.Add(titleRow);

            // 左侧小胶囊（版本 / 大小 / 最低固件）
            var leftPills = new WrapPanel { Margin = new Thickness(0, 6, 0, 0) };
            var ver = game.ContentVersion ?? info.VersionName;
            if (!string.IsNullOrWhiteSpace(ver))
                leftPills.Children.Add(BuildDarkGlassPill(ver.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? ver : "v" + ver));
            if (!string.IsNullOrWhiteSpace(info.FileSizeHuman))
                leftPills.Children.Add(BuildDarkGlassPill(info.FileSizeHuman));
            if (!string.IsNullOrWhiteSpace(game.RequiredFirmware))
                leftPills.Children.Add(BuildDarkGlassPill("FW " + game.RequiredFirmware));
            coverStack.Children.Add(leftPills);

            coverPane.Child = coverStack;
            Grid.SetColumn(coverPane, 0);
            shellGrid.Children.Add(coverPane);

            // ==================== 右侧多 Tab 工作台 ====================
            var rightDock = new DockPanel { Background = _cardBrush };

            var tabDefs = new List<KeyValuePair<string, UIElement>>
            {
                new KeyValuePair<string, UIElement>(zh ? "概览 Info" : "Info", BuildGameInfoTab(info, game, zh))
            };
            if (game.Files?.Count > 0)
                tabDefs.Add(new KeyValuePair<string, UIElement>($"{(zh ? "文件" : "Files")} ({game.Files.Count})", BuildGameFilesTab(game, zh)));
            if (game.MediaImages?.Count > 0)
                tabDefs.Add(new KeyValuePair<string, UIElement>($"{(zh ? "图集" : "Images")} ({game.MediaImages.Count})", BuildGameImagesTab(game)));
            if (game.Trophies?.Items?.Count > 0)
                tabDefs.Add(new KeyValuePair<string, UIElement>($"{(zh ? "奖杯" : "Trophies")} ({game.Trophies.Total})", BuildGameTrophiesTab(game.Trophies, zh)));
            if (game.RawParams?.Count > 0)
                tabDefs.Add(new KeyValuePair<string, UIElement>($"{(zh ? "参数" : "Details")} ({game.RawParams.Count})", BuildGameDetailsTab(game, zh)));

            var tabBarBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 0, 0, 1),
                Padding = new Thickness(12, 8, 12, 8)
            };
            var tabBar = new WrapPanel();
            tabBarBorder.Child = tabBar;
            DockPanel.SetDock(tabBarBorder, Dock.Top);
            rightDock.Children.Add(tabBarBorder);

            // 底部状态条
            var statusBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 1, 0, 0),
                Padding = new Thickness(14, 7, 14, 7)
            };
            var statusParts = new List<string>();
            if (!string.IsNullOrWhiteSpace(game.Category)) statusParts.Add(game.Category);
            if (!string.IsNullOrWhiteSpace(game.RegionShort ?? game.Region)) statusParts.Add($"({game.RegionShort ?? game.Region})");
            if (!string.IsNullOrWhiteSpace(ver)) statusParts.Add(ver.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? ver : "v" + ver);
            if (!string.IsNullOrWhiteSpace(game.RequiredFirmware)) statusParts.Add($"System {game.RequiredFirmware}");
            if (game.EntryCount.HasValue) statusParts.Add($"{game.EntryCount} entries");
            statusBorder.Child = new TextBlock
            {
                Text = statusParts.Count > 0 ? string.Join(" · ", statusParts) : (info.KindLabel ?? ""),
                FontSize = 11.5,
                Foreground = _mutedBrush
            };
            DockPanel.SetDock(statusBorder, Dock.Bottom);
            rightDock.Children.Add(statusBorder);

            var contentHost = new Border { Padding = new Thickness(14) };
            var tabButtons = new List<Button>();
            for (int i = 0; i < tabDefs.Count; i++)
            {
                var captured = i;
                var lbl = new TextBlock
                {
                    Text = tabDefs[i].Key,
                    FontSize = 12,
                    FontWeight = FontWeights.SemiBold,
                    Foreground = _textBrush
                };
                var btn = CreateRoundedButton(
                    lbl,
                    cornerRadius: 7,
                    bg: Brushes.Transparent,
                    border: Brushes.Transparent,
                    padding: new Thickness(10, 4, 10, 4),
                    margin: new Thickness(0, 0, 6, 0)
                );
                btn.Click += (_, _) =>
                {
                    for (int j = 0; j < tabButtons.Count; j++)
                    {
                        var active = j == captured;
                        tabButtons[j].Background = active ? _cardBrush : Brushes.Transparent;
                        tabButtons[j].BorderBrush = active ? _techBrush : Brushes.Transparent;
                    }
                    contentHost.Child = tabDefs[captured].Value;
                };
                tabButtons.Add(btn);
                tabBar.Children.Add(btn);
            }
            if (tabButtons.Count > 0)
            {
                tabButtons[0].Background = _cardBrush;
                tabButtons[0].BorderBrush = _techBrush;
                contentHost.Child = tabDefs[0].Value;
            }

            rightDock.Children.Add(contentHost);
            Grid.SetColumn(rightDock, 1);
            shellGrid.Children.Add(rightDock);

            shellBorder.Child = shellGrid;
            RootStack.Children.Add(shellBorder);
        }

        /// 构建游戏概览标签页（ID 复制栏、2 列规格表、状态胶囊、体积构成与快捷动作）
        private UIElement BuildGameInfoTab(PackageInfo info, GamePackageInfo game, bool zh)
        {
            var stack = new StackPanel();

            // 警告
            if (info.Warnings?.Count > 0)
            {
                var wb = new Border
                {
                    Background = BrushFromHex("#3B2A17"),
                    BorderBrush = BrushFromHex("#B45309"),
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(10, 7, 10, 7),
                    Margin = new Thickness(0, 0, 0, 10)
                };
                var wsp = new StackPanel();
                foreach (var w in info.Warnings)
                {
                    wsp.Children.Add(new TextBlock
                    {
                        Text = "⚠ " + w,
                        Foreground = BrushFromHex("#FFD599"),
                        FontSize = 11.5,
                        TextWrapping = TextWrapping.Wrap
                    });
                }
                wb.Child = wsp;
                stack.Children.Add(wb);
            }

            // Content ID / Title ID 高亮复制栏
            var primaryId = game.ContentId ?? game.TitleId ?? info.PackageId;
            if (!string.IsNullOrWhiteSpace(primaryId))
            {
                var idBar = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(10, 6, 8, 6),
                    Margin = new Thickness(0, 0, 0, 12)
                };
                var dock = new DockPanel();
                var copyLbl = new TextBlock { Text = zh ? "复制" : "Copy", FontSize = 11, Foreground = _textBrush };
                var cpBtn = CreateRoundedButton(
                    copyLbl,
                    cornerRadius: 6,
                    bg: _cardBrush,
                    border: _borderBrush,
                    padding: new Thickness(8, 2, 8, 2),
                    margin: new Thickness(8, 0, 0, 0)
                );
                cpBtn.Click += (_, _) =>
                {
                    try
                    {
                        Clipboard.SetText(primaryId);
                        copyLbl.Text = "✓";
                    }
                    catch { }
                };
                DockPanel.SetDock(cpBtn, Dock.Right);
                dock.Children.Add(cpBtn);

                var idLbl = new TextBlock
                {
                    Text = game.ContentId != null ? "CONTENT ID  " : "TITLE ID  ",
                    FontSize = 10.5,
                    FontWeight = FontWeights.Bold,
                    Foreground = _mutedBrush,
                    VerticalAlignment = VerticalAlignment.Center
                };
                DockPanel.SetDock(idLbl, Dock.Left);
                dock.Children.Add(idLbl);

                dock.Children.Add(new TextBox
                {
                    Text = primaryId,
                    IsReadOnly = true,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 12,
                    FontWeight = FontWeights.Bold,
                    VerticalAlignment = VerticalAlignment.Center
                });
                idBar.Child = dock;
                stack.Children.Add(idBar);
            }

            // 2 列核心规格网格
            var specs = new List<KeyValueItem>();
            void AddSpec(string k, string v)
            {
                if (!string.IsNullOrWhiteSpace(v) && v != "-")
                    specs.Add(new KeyValueItem { Key = k, Value = v });
            }
            AddSpec("TITLE ID", game.TitleId);
            AddSpec("CONCEPT ID", game.ConceptId);
            AddSpec("MEDIA ID", game.MediaId);
            AddSpec("CONTENT VER", game.ContentVersion ?? info.VersionName);
            AddSpec("MASTER / BASE VER", game.MasterVersion);
            AddSpec("MIN. SYSTEM", game.RequiredFirmware);
            AddSpec("DRM", game.DrmType);
            if (!string.IsNullOrWhiteSpace(game.Distribution))
                AddSpec("SIGNATURE", game.IsOfficial == true ? "official" : (game.IsOfficial == false ? "debug / fake" : game.Distribution));
            AddSpec("SDK", game.SdkVersion);
            AddSpec("PFS IMAGE", game.PfsImageSummary);
            if (game.EntryCount.HasValue) AddSpec("ENTRIES", game.EntryCount.Value.ToString());
            if (game.LanguageCount.HasValue) AddSpec("LANGUAGES", game.LanguageCount.Value.ToString());
            AddSpec("BUILT", game.BuildDate);
            AddSpec("PUBLISHER", info.Publisher);
            if (info.ExtraFields != null)
            {
                foreach (var ef in info.ExtraFields)
                    AddSpec((ef.Key ?? "").ToUpperInvariant(), ef.Value);
            }

            if (specs.Count > 0)
            {
                var specGrid = new Grid { Margin = new Thickness(0, 0, 0, 12) };
                specGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                specGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                int rows = (specs.Count + 1) / 2;
                for (int r = 0; r < rows; r++)
                    specGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

                for (int i = 0; i < specs.Count; i++)
                {
                    var cell = new StackPanel { Margin = new Thickness(0, 0, 12, 8) };
                    cell.Children.Add(new TextBlock
                    {
                        Text = specs[i].Key,
                        FontSize = 10.5,
                        FontWeight = FontWeights.Bold,
                        Foreground = _mutedBrush
                    });
                    cell.Children.Add(new TextBlock
                    {
                        Text = specs[i].Value,
                        FontSize = 13,
                        FontWeight = FontWeights.Bold,
                        Foreground = _textBrush,
                        TextWrapping = TextWrapping.Wrap
                    });
                    Grid.SetRow(cell, i / 2);
                    Grid.SetColumn(cell, i % 2);
                    specGrid.Children.Add(cell);
                }
                stack.Children.Add(specGrid);
            }

            // 彩色真圆角状态胶囊行
            var badges = new WrapPanel { Margin = new Thickness(0, 0, 0, 12) };
            if (!string.IsNullOrWhiteSpace(game.Container))
                badges.Children.Add(BuildBadge(game.Container, "#475569"));
            if (!string.IsNullOrWhiteSpace(game.Region))
                badges.Children.Add(BuildBadge(game.Region, "#E06C75"));
            if (!string.IsNullOrWhiteSpace(info.FileSizeHuman))
                badges.Children.Add(BuildBadge(info.FileSizeHuman, "#334155"));
            if (!string.IsNullOrWhiteSpace(game.Category))
                badges.Children.Add(BuildBadge(game.Category, "#16A34A"));
            if (!string.IsNullOrWhiteSpace(game.Distribution))
            {
                var shortD = game.Distribution.Contains("OFC") ? "OFC"
                    : game.Distribution.Contains("FPKG") ? "FPKG"
                    : game.Distribution;
                badges.Children.Add(BuildBadge(shortD, game.IsOfficial == true ? "#10B981" : "#2563EB"));
            }
            if (game.Trophies?.Total > 0)
                badges.Children.Add(BuildBadge($"🏆 {game.Trophies.Total}", "#D97706"));
            stack.Children.Add(badges);

            // 体积构成条
            if (info.SizeBreakdown?.Count > 0)
            {
                var bd = BuildSizeBreakdownCard(info, zh);
                bd.Margin = new Thickness(0, 0, 0, 10);
                stack.Children.Add(bd);
            }

            // 底部动作条：复制推荐文件名 / 复制摘要
            var actions = new WrapPanel { Margin = new Thickness(0, 2, 0, 0) };
            var copyInfoLbl = new TextBlock { Text = zh ? "📋 复制摘要" : "📋 Copy Info", FontSize = 11.5, Foreground = _textBrush };
            var copyInfoBtn = CreateRoundedButton(
                copyInfoLbl,
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(10, 4, 10, 4),
                margin: new Thickness(0, 0, 8, 4)
            );
            copyInfoBtn.Click += (_, _) =>
            {
                var summary = $"{info.AppName} [{game.Console}]\nContent ID: {game.ContentId ?? "-"}\nTitle ID: {game.TitleId ?? "-"}\nVersion: {game.ContentVersion ?? info.VersionName ?? "-"}\nMin. System: {game.RequiredFirmware ?? "-"}\nRegion: {game.Region ?? "-"}\nSize: {info.FileSizeHuman}";
                try { Clipboard.SetText(summary); copyInfoLbl.Text = zh ? "✓ 已复制摘要" : "✓ Copied"; } catch { }
            };
            actions.Children.Add(copyInfoBtn);

            if (!string.IsNullOrWhiteSpace(game.SuggestedFilename))
            {
                var copyNameLbl = new TextBlock { Text = zh ? "🏷 复制推荐文件名" : "🏷 Copy Clean Name", FontSize = 11.5, Foreground = _textBrush };
                var copyNameBtn = CreateRoundedButton(
                    copyNameLbl,
                    cornerRadius: 7,
                    bg: _pillBrush,
                    border: _borderBrush,
                    padding: new Thickness(10, 4, 10, 4),
                    margin: new Thickness(0, 0, 8, 4)
                );
                copyNameBtn.ToolTip = game.SuggestedFilename;
                copyNameBtn.Click += (_, _) =>
                {
                    try { Clipboard.SetText(game.SuggestedFilename); copyNameLbl.Text = zh ? "✓ 已复制文件名" : "✓ Copied"; } catch { }
                };
                actions.Children.Add(copyNameBtn);
            }
            stack.Children.Add(actions);

            if (!string.IsNullOrWhiteSpace(game.SuggestedFilename))
            {
                stack.Children.Add(new TextBlock
                {
                    Text = (zh ? "推荐文件名：" : "Suggested: ") + game.SuggestedFilename,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11,
                    Foreground = _mutedBrush,
                    Margin = new Thickness(0, 4, 0, 0),
                    TextWrapping = TextWrapping.Wrap
                });
            }

            return stack;
        }

        /// 构建游戏内部文件清单标签页（支持实时关键字筛选）
        private UIElement BuildGameFilesTab(GamePackageInfo game, bool zh)
        {
            var sp = new StackPanel();
            var filter = CreateFilterBox(zh ? "搜索文件路径或类型…" : "Filter files...");
            sp.Children.Add(filter);

            var listHost = new StackPanel();
            var rows = new List<FrameworkElement>();
            foreach (var f in game.Files.Take(400))
            {
                var row = new DockPanel
                {
                    Margin = new Thickness(0, 2, 0, 2),
                    Tag = $"{f.Path} {f.Codec ?? ""}".ToLowerInvariant()
                };
                var sizeTb = new TextBlock
                {
                    Text = f.SizeHuman ?? "",
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    Foreground = _mutedBrush,
                    Margin = new Thickness(8, 0, 0, 0)
                };
                DockPanel.SetDock(sizeTb, Dock.Right);
                row.Children.Add(sizeTb);

                if (!string.IsNullOrWhiteSpace(f.Codec))
                {
                    var codecPill = BuildPill(f.Codec, _techBrush);
                    codecPill.Margin = new Thickness(6, 0, 0, 0);
                    DockPanel.SetDock(codecPill, Dock.Right);
                    row.Children.Add(codecPill);
                }

                row.Children.Add(new TextBox
                {
                    Text = f.Path,
                    IsReadOnly = true,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    TextWrapping = TextWrapping.Wrap
                });
                rows.Add(row);
                listHost.Children.Add(row);
            }
            filter.TextChanged += (_, _) => ApplyTagFilter(filter.Text, rows);

            var scroll = new ScrollViewer
            {
                MaxHeight = 360,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                Content = listHost
            };
            sp.Children.Add(scroll);
            return sp;
        }

        /// 构建游戏内嵌封面与背景图集画廊标签页
        private UIElement BuildGameImagesTab(GamePackageInfo game)
        {
            var wrap = new WrapPanel();
            foreach (var img in game.MediaImages)
            {
                var bmp = DecodeBase64Image(img.PngBase64);
                if (bmp == null) continue;
                var card = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(10),
                    Padding = new Thickness(8),
                    Margin = new Thickness(0, 0, 10, 10),
                    Width = 178
                };
                var sp = new StackPanel();
                sp.Children.Add(new Image
                {
                    Source = bmp,
                    Height = 118,
                    Stretch = Stretch.Uniform,
                    Margin = new Thickness(0, 0, 0, 6)
                });
                sp.Children.Add(new TextBlock
                {
                    Text = $"{img.Name}  ({img.Width}×{img.Height})",
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11,
                    Foreground = _mutedBrush,
                    TextTrimming = TextTrimming.CharacterEllipsis
                });
                card.Child = sp;
                wrap.Children.Add(card);
            }
            return new ScrollViewer { MaxHeight = 390, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Content = wrap };
        }

        /// 构建 PlayStation 奖杯统计与可搜索明细标签页
        private UIElement BuildGameTrophiesTab(TrophySummary tr, bool zh)
        {
            var sp = new StackPanel();
            var top = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(10, 7, 10, 7),
                Margin = new Thickness(0, 0, 0, 8)
            };
            var topDock = new DockPanel();
            var grades = new TextBlock
            {
                Text = $"🏆 {tr.Platinum}   🥇 {tr.Gold}   🥈 {tr.Silver}   🥉 {tr.Bronze}",
                FontSize = 12,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush
            };
            DockPanel.SetDock(grades, Dock.Right);
            topDock.Children.Add(grades);
            topDock.Children.Add(new TextBlock
            {
                Text = $"{tr.Total} {(zh ? "个奖杯" : "trophies")}  {(tr.Format ?? "")}  {(tr.NpCommId ?? "")}".Trim(),
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                Foreground = _textBrush
            });
            top.Child = topDock;
            sp.Children.Add(top);

            var filter = CreateFilterBox(zh ? "搜索奖杯名称或解锁条件…" : "Filter trophies...");
            sp.Children.Add(filter);

            var list = new StackPanel();
            var rows = new List<FrameworkElement>();
            foreach (var item in tr.Items)
            {
                var rowBorder = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(8, 6, 8, 6),
                    Margin = new Thickness(0, 0, 0, 6),
                    Tag = $"{item.Id} {item.Grade} {item.Name} {item.Detail ?? ""}".ToLowerInvariant()
                };
                var dock = new DockPanel();
                var iconBmp = DecodeBase64Image(item.IconBase64);
                if (iconBmp != null)
                {
                    var im = new Image { Source = iconBmp, Width = 34, Height = 34, Margin = new Thickness(0, 0, 10, 0) };
                    DockPanel.SetDock(im, Dock.Left);
                    dock.Children.Add(im);
                }
                var gradeColor = item.Grade switch
                {
                    "Platinum" => "#3B82F6",
                    "Gold" => "#D97706",
                    "Silver" => "#64748B",
                    _ => "#B45309"
                };
                var gradeBadge = BuildBadge(item.Grade ?? "Bronze", gradeColor);
                DockPanel.SetDock(gradeBadge, Dock.Right);
                dock.Children.Add(gradeBadge);

                var infoSp = new StackPanel();
                infoSp.Children.Add(new TextBlock
                {
                    Text = $"#{item.Id}  {item.Name}" + (item.Hidden ? (zh ? " [隐藏]" : " [Hidden]") : ""),
                    FontWeight = FontWeights.SemiBold,
                    FontSize = 12,
                    Foreground = _textBrush,
                    TextWrapping = TextWrapping.Wrap
                });
                if (!string.IsNullOrWhiteSpace(item.Detail))
                {
                    infoSp.Children.Add(new TextBlock
                    {
                        Text = item.Detail,
                        FontSize = 11.5,
                        Foreground = _mutedBrush,
                        TextWrapping = TextWrapping.Wrap
                    });
                }
                dock.Children.Add(infoSp);
                rowBorder.Child = dock;
                rows.Add(rowBorder);
                list.Children.Add(rowBorder);
            }
            filter.TextChanged += (_, _) => ApplyTagFilter(filter.Text, rows);

            sp.Children.Add(new ScrollViewer { MaxHeight = 330, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Content = list });
            return sp;
        }

        /// 构建原始参数键值对详情标签页（支持实时筛选）
        private UIElement BuildGameDetailsTab(GamePackageInfo game, bool zh)
        {
            var sp = new StackPanel();
            var filter = CreateFilterBox(zh ? "搜索原始参数键名或值…" : "Filter raw parameters...");
            sp.Children.Add(filter);

            var list = new StackPanel();
            var rows = new List<FrameworkElement>();
            foreach (var kv in game.RawParams)
            {
                var row = new Grid
                {
                    Margin = new Thickness(0, 2, 0, 2),
                    Tag = $"{kv.Key} {kv.Value}".ToLowerInvariant()
                };
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(175) });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

                var k = new TextBlock
                {
                    Text = kv.Key,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    Foreground = _mutedBrush,
                    Margin = new Thickness(0, 2, 8, 2),
                    TextWrapping = TextWrapping.Wrap
                };
                var v = new TextBox
                {
                    Text = kv.Value,
                    IsReadOnly = true,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Foreground = _textBrush,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    TextWrapping = TextWrapping.Wrap
                };
                Grid.SetColumn(k, 0);
                Grid.SetColumn(v, 1);
                row.Children.Add(k);
                row.Children.Add(v);
                rows.Add(row);
                list.Children.Add(row);
            }
            filter.TextChanged += (_, _) => ApplyTagFilter(filter.Text, rows);

            sp.Children.Add(new ScrollViewer { MaxHeight = 360, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Content = list });
            return sp;
        }

        /// 构建左侧深色氛围栏内的毛玻璃风格摘要胶囊
        private Border BuildDarkGlassPill(string text) => new Border
        {
            Background = BrushFromHex("#2D3548"),
            BorderBrush = BrushFromHex("#45506B"),
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(6),
            Padding = new Thickness(7, 2, 7, 2),
            Margin = new Thickness(0, 0, 6, 4),
            SnapsToDevicePixels = true,
            Child = new TextBlock { Text = text, Foreground = Brushes.White, FontSize = 11, FontWeight = FontWeights.SemiBold }
        };

        /// 将 Base64 PNG/JPEG 数据解码为冻结的 WPF BitmapImage（及时释放内存流）
        private static BitmapImage DecodeBase64Image(string b64)
        {
            if (string.IsNullOrWhiteSpace(b64)) return null;
            try
            {
                var bytes = Convert.FromBase64String(b64);
                using var ms = new MemoryStream(bytes);
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.StreamSource = ms;
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            }
            catch
            {
                return null;
            }
        }
    }
}
