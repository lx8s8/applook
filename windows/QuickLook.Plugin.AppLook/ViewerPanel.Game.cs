using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using AppLook.Shared;
using Microsoft.Win32;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// 主机游戏包专属全窗自适应双栏多 Tab 原生 WPF 工作台：
    /// - 浅/深色主题左右完全统一（消除浅色模式下左灰右白割裂）
    /// - 支持一键折叠/展开左侧封面栏（Hide cover）、窗口缩放自适应满屏
    /// - Files：按目录/系统条目分组折叠、大小占比条、排序、点击实时预览（图片/格式化JSON/十六进制）与单文件提取
    /// - Images：支持 4K 大图、尺寸与原体积标注、全屏 Lightbox 切换预览、复制图片、单张/全部原图导出
    /// - Trophies：PS5 UCP v1 / PS4 TRP 双栏工作台（分组折叠、等级筛选、多语言实时切换、高清封面+选中奖杯大图、批量导出高清图标与清单）
    /// - Details：按参数前缀自动分组折叠（如 ageLevel 68 项默认折叠）
    /// </summary>
    public partial class ViewerPanel
    {
        private sealed class FilterRowRec
        {
            public FrameworkElement Row;
            public Expander OwnerExp;
            public string Tag;
            public string Grade;
        }

        private sealed class TrophyGroupBucket
        {
            public string GroupId;
            public string GroupName;
            public List<TrophyItem> Items = new List<TrophyItem>();
        }

        private sealed class GameTabSlot
        {
            public string Key;
            public TextBlock Label;
            public Button Button;
            public UIElement Content;
        }

        private Brush CoverPaneBrush => BrushFromHex(_isDark ? "#1E2026" : "#F6F8FB");
        private Brush CoverPillBgBrush => BrushFromHex(_isDark ? "#2A2D36" : "#FFFFFF");
        private Brush RowSelectedBrush => BrushFromHex(_isDark ? "#243554" : "#E8F0FE");
        private Brush SizeBarFillBrush => BrushFromHex(_isDark ? "#263B5E" : "#DCEAFE");
        private Brush WarnBgBrush => BrushFromHex(_isDark ? "#3B2A17" : "#FFF7ED");
        private Brush WarnBorderBrush => BrushFromHex(_isDark ? "#B45309" : "#F59E0B");
        private Brush WarnTextBrush => BrushFromHex(_isDark ? "#FFD599" : "#92400E");

        /// <summary>
        /// 渲染主机游戏包专属全窗自适应双栏多 Tab 工作台（支持 Switch 异步局部增量刷新而不打断文件页浏览）
        /// </summary>
        private void RenderGame(PackageInfo info, GamePackageInfo game)
        {
            var s = L10n.Current;
            var zh = s.PreferZhDesc;
            var pkgPath = info.FilePath;

            // 若为 Switch 包且无本地解密封面，先同步命中本地缓存（0ms）；半截或未命中时后台增量补齐
            bool needAsyncSwitchFetch = false;
            if (string.Equals(game.Console, "Switch", StringComparison.OrdinalIgnoreCase)
                && string.IsNullOrWhiteSpace(info.IconPngBase64)
                && SwitchMetadataFetcher.IsValidSwitchTitleId(game.TitleId))
            {
                var cached = SwitchMetadataFetcher.TryLoadFromCache(game.TitleId);
                if (cached != null)
                {
                    ApplySwitchOnlineMetadata(info, game, cached);
                    if (!cached.IsComplete)
                        needAsyncSwitchFetch = true;
                }
                else
                {
                    needAsyncSwitchFetch = true;
                }
            }

            GameHost.Children.Clear();
            var outerGrid = new Grid();
            outerGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            outerGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            // ==================== 主双栏容器：左封面（可折叠 240px）+ 右多 Tab 工作台 ====================
            var shellBorder = new Border
            {
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(12),
                ClipToBounds = true,
                SnapsToDevicePixels = true,
                UseLayoutRounding = true
            };
            var shellGrid = new Grid();
            bool coverCollapsed = false;
            var coverCol = new ColumnDefinition { Width = new GridLength(240) };
            shellGrid.ColumnDefinitions.Add(coverCol);
            shellGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            // ==================== 顶部快捷工具栏 ====================
            var headerBar = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var rightTools = new StackPanel { Orientation = Orientation.Horizontal };

            var toggleCoverLbl = new TextBlock
            {
                Text = zh ? "◧ 收起封面" : "◧ Hide cover",
                FontSize = 11,
                Foreground = _textBrush
            };
            var toggleCoverBtn = CreateRoundedButton(
                toggleCoverLbl,
                cornerRadius: 7,
                bg: _pillBrush,
                border: _borderBrush,
                padding: new Thickness(9, 3, 9, 3),
                margin: new Thickness(0, 0, 6, 0)
            );
            rightTools.Children.Add(toggleCoverBtn);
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
                TextTrimming = TextTrimming.CharacterEllipsis,
                ToolTip = info.FilePath ?? info.FileName
            };
            headerBar.Children.Add(fileHint);
            Grid.SetRow(headerBar, 0);
            outerGrid.Children.Add(headerBar);

            // ==================== 左侧封面栏（与右侧浅/深色完全统一） ====================
            var coverPane = new Border
            {
                Background = CoverPaneBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 0, 1, 0),
                Padding = new Thickness(16, 18, 16, 16)
            };
            var coverScroll = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled
            };
            var coverStack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Stretch };

            // 大封面图（圆角 14px + 浅/深色协调边框）
            var coverFrame = new Border
            {
                Width = 198,
                Height = 198,
                CornerRadius = new CornerRadius(14),
                ClipToBounds = true,
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 14),
                Background = BrushFromHex(PlatformColor(info.Platform)),
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                SnapsToDevicePixels = true
            };
            var coverBmp = DecodeBase64Image(info.IconPngBase64);
            if (coverBmp != null)
            {
                coverFrame.Child = new Image { Source = coverBmp, Stretch = Stretch.UniformToFill };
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

            // 格式方标 + 游戏标题（跟随当前浅/深色主题文本色）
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
            var coverTitleTb = new TextBlock
            {
                Text = string.IsNullOrWhiteSpace(info.AppName) ? info.FileName : info.AppName,
                Foreground = _textBrush,
                FontSize = 15,
                FontWeight = FontWeights.Bold,
                TextWrapping = TextWrapping.Wrap
            };
            titleRow.Children.Add(coverTitleTb);
            coverStack.Children.Add(titleRow);

            // Title ID 副标题
            if (!string.IsNullOrWhiteSpace(game.TitleId))
            {
                coverStack.Children.Add(new TextBlock
                {
                    Text = game.TitleId,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    Foreground = _mutedBrush,
                    Margin = new Thickness(0, 0, 0, 6)
                });
            }

            // 左侧小胶囊（版本 / 大小 / 最低固件 / 奖杯数）
            var leftPills = new WrapPanel { Margin = new Thickness(0, 4, 0, 0) };
            var ver = game.ContentVersion ?? info.VersionName;
            if (!string.IsNullOrWhiteSpace(ver))
                leftPills.Children.Add(BuildUnifiedCoverPill(ver.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? ver : "v" + ver));
            if (!string.IsNullOrWhiteSpace(info.FileSizeHuman))
                leftPills.Children.Add(BuildUnifiedCoverPill(info.FileSizeHuman));
            if (!string.IsNullOrWhiteSpace(game.RequiredFirmware))
                leftPills.Children.Add(BuildUnifiedCoverPill("FW " + game.RequiredFirmware));
            if (game.Trophies?.Total > 0)
                leftPills.Children.Add(BuildUnifiedCoverPill($"🏆 {game.Trophies.Total}"));
            coverStack.Children.Add(leftPills);

            coverScroll.Content = coverStack;
            coverPane.Child = coverScroll;
            coverPane.Visibility = coverCollapsed ? Visibility.Collapsed : Visibility.Visible;
            Grid.SetColumn(coverPane, 0);
            shellGrid.Children.Add(coverPane);

            toggleCoverBtn.Click += (_, _) =>
            {
                coverCollapsed = !coverCollapsed;
                coverPane.Visibility = coverCollapsed ? Visibility.Collapsed : Visibility.Visible;
                coverCol.Width = coverCollapsed ? new GridLength(0) : new GridLength(240);
                toggleCoverLbl.Text = coverCollapsed
                    ? (zh ? "◨ 展开封面" : "◨ Show cover")
                    : (zh ? "◧ 收起封面" : "◧ Hide cover");
            };

            // ==================== 右侧多 Tab 工作台 ====================
            var rightDock = new DockPanel { Background = _cardBrush };

            var statusText = new TextBlock
            {
                FontSize = 11.5,
                Foreground = _mutedBrush,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            var statusParts = new List<string>();
            if (!string.IsNullOrWhiteSpace(game.Category)) statusParts.Add(game.Category);
            if (!string.IsNullOrWhiteSpace(game.RegionShort ?? game.Region)) statusParts.Add($"({game.RegionShort ?? game.Region})");
            if (!string.IsNullOrWhiteSpace(ver)) statusParts.Add(ver.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? ver : "v" + ver);
            if (!string.IsNullOrWhiteSpace(game.RequiredFirmware)) statusParts.Add($"System {game.RequiredFirmware}");
            if (game.EntryCount.HasValue) statusParts.Add($"{game.EntryCount} entries");
            if (game.Trophies?.Total > 0) statusParts.Add($"{game.Trophies.Total} trophies");
            var defaultStatus = statusParts.Count > 0 ? string.Join(" · ", statusParts) : (info.KindLabel ?? "");
            statusText.Text = defaultStatus;

            void SetStatus(string msg) => statusText.Text = string.IsNullOrWhiteSpace(msg) ? defaultStatus : msg;

            var tabBarBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 0, 0, 1),
                Padding = new Thickness(12, 7, 12, 7)
            };
            var tabBar = new WrapPanel();
            tabBarBorder.Child = tabBar;
            DockPanel.SetDock(tabBarBorder, Dock.Top);
            rightDock.Children.Add(tabBarBorder);

            var statusBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(0, 1, 0, 0),
                Padding = new Thickness(14, 6, 14, 6),
                Child = statusText
            };
            DockPanel.SetDock(statusBorder, Dock.Bottom);
            rightDock.Children.Add(statusBorder);

            var contentHost = new Border { Padding = new Thickness(14, 12, 14, 12) };
            var tabSlots = new List<GameTabSlot>();
            string activeTabKey = "info";

            void ActivateTab(string key)
            {
                var target = tabSlots.FirstOrDefault(t => t.Key == key) ?? tabSlots.FirstOrDefault();
                if (target == null) return;
                activeTabKey = target.Key;
                foreach (var sl in tabSlots)
                {
                    bool active = sl.Key == target.Key;
                    sl.Button.Background = active ? _cardBrush : Brushes.Transparent;
                    sl.Button.BorderBrush = active ? _techBrush : Brushes.Transparent;
                }
                contentHost.Child = target.Content;
            }

            GameTabSlot AddOrInsertTab(string key, string labelText, UIElement content, int insertIndex = -1)
            {
                var lbl = new TextBlock
                {
                    Text = labelText,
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
                var slot = new GameTabSlot { Key = key, Label = lbl, Button = btn, Content = content };
                btn.Click += (_, _) => ActivateTab(key);
                if (insertIndex >= 0 && insertIndex <= tabSlots.Count)
                {
                    tabSlots.Insert(insertIndex, slot);
                    tabBar.Children.Insert(insertIndex, btn);
                }
                else
                {
                    tabSlots.Add(slot);
                    tabBar.Children.Add(btn);
                }
                return slot;
            }

            AddOrInsertTab("info", zh ? "概览 Info" : "Info", BuildGameInfoTab(info, game, pkgPath, zh, SetStatus));
            if (game.Files?.Count > 0)
                AddOrInsertTab("files", $"{(zh ? "文件" : "Files")} ({game.Files.Count})", BuildGameFilesTab(info, game, pkgPath, zh, SetStatus));
            if (game.MediaImages?.Count > 0)
                AddOrInsertTab("images", $"{(zh ? "图集" : "Images")} ({game.MediaImages.Count})", BuildGameImagesTab(info, game, pkgPath, zh, SetStatus));
            if (game.Trophies?.Items?.Count > 0)
                AddOrInsertTab("trophies", $"{(zh ? "奖杯" : "Trophies")} ({game.Trophies.Total})", BuildGameTrophiesTab(info, game.Trophies, pkgPath, zh, SetStatus));
            if (game.RawParams?.Count > 0)
                AddOrInsertTab("details", $"{(zh ? "参数" : "Details")} ({game.RawParams.Count})", BuildGameDetailsTab(game, zh));

            ActivateTab("info");

            rightDock.Children.Add(contentHost);
            Grid.SetColumn(rightDock, 1);
            shellGrid.Children.Add(rightDock);

            shellBorder.Child = shellGrid;
            Grid.SetRow(shellBorder, 1);
            outerGrid.Children.Add(shellBorder);
            GameHost.Children.Add(outerGrid);

            if (needAsyncSwitchFetch)
            {
                // 异步拉取到位后仅局部刷新封面、概览与图集页，避免重置用户正在浏览的文件页滚动和筛选状态
                void ApplyIncrementalUi()
                {
                    var newBmp = DecodeBase64Image(info.IconPngBase64);
                    if (newBmp != null)
                        coverFrame.Child = new Image { Source = newBmp, Stretch = Stretch.UniformToFill };
                    if (!string.IsNullOrWhiteSpace(info.AppName))
                        coverTitleTb.Text = info.AppName;

                    var infoSlot = tabSlots.FirstOrDefault(t => t.Key == "info");
                    if (infoSlot != null)
                    {
                        infoSlot.Content = BuildGameInfoTab(info, game, pkgPath, zh, SetStatus);
                        if (activeTabKey == "info")
                            contentHost.Child = infoSlot.Content;
                    }

                    if (game.MediaImages?.Count > 0)
                    {
                        var imgTitle = $"{(zh ? "图集" : "Images")} ({game.MediaImages.Count})";
                        var imgSlot = tabSlots.FirstOrDefault(t => t.Key == "images");
                        if (imgSlot == null)
                        {
                            // 将图集页插在文件页之后（无文件页则紧跟概览页）
                            int filesIdx = tabSlots.FindIndex(t => t.Key == "files");
                            int insertAt = filesIdx >= 0 ? filesIdx + 1 : 1;
                            AddOrInsertTab("images", imgTitle, BuildGameImagesTab(info, game, pkgPath, zh, SetStatus), insertAt);
                        }
                        else
                        {
                            imgSlot.Label.Text = imgTitle;
                            imgSlot.Content = BuildGameImagesTab(info, game, pkgPath, zh, SetStatus);
                            if (activeTabKey == "images")
                                contentHost.Child = imgSlot.Content;
                        }
                    }

                    if (game.RawParams?.Count > 0)
                    {
                        var detSlot = tabSlots.FirstOrDefault(t => t.Key == "details");
                        var detTitle = $"{(zh ? "参数" : "Details")} ({game.RawParams.Count})";
                        if (detSlot != null && activeTabKey != "details")
                        {
                            detSlot.Label.Text = detTitle;
                            detSlot.Content = BuildGameDetailsTab(game, zh);
                        }
                    }
                }

                StartAsyncSwitchMetadataFetch(info, game, pkgPath, zh, ApplyIncrementalUi, SetStatus);
            }
        }

        /// <summary>
        /// 后台异步拉取 Switch 官方封面与图集，并通过局部回调增量更新界面
        /// </summary>
        private void StartAsyncSwitchMetadataFetch(
            PackageInfo info,
            GamePackageInfo game,
            string pkgPath,
            bool zh,
            Action applyIncrementalUi,
            Action<string> setStatus)
        {
            CancelSwitchFetch();
            var cts = new CancellationTokenSource();
            _switchFetchCts = cts;
            var ct = cts.Token;
            var tid = game.TitleId;

            setStatus(zh
                ? $"正在联网获取 Switch 封面与官方信息 ({tid})…"
                : $"Fetching Switch cover & eShop metadata ({tid})…");

            int lastAppliedImgCount = -1;
            bool notifiedShell = false;
            Task.Run(async () =>
            {
                try
                {
                    var full = await SwitchMetadataFetcher.FetchAsync(tid, ct, partial =>
                    {
                        if (ct.IsCancellationRequested || partial == null) return;
                        if (!notifiedShell && partial.IconBytes != null && partial.IconBytes.Length > 0)
                        {
                            notifiedShell = true;
                            SwitchMetadataFetcher.NotifyShellThumbnailUpdated(pkgPath);
                        }
                        _ = Dispatcher.BeginInvoke(new Action(() =>
                        {
                            if (ct.IsCancellationRequested || _switchFetchCts != cts) return;
                            ApplySwitchOnlineMetadata(info, game, partial);
                            lastAppliedImgCount = game.MediaImages?.Count ?? 0;
                            applyIncrementalUi();
                            setStatus(zh
                                ? "✓ 已获取 Switch 封面，正在加载更多官方图集…"
                                : "✓ Loaded Switch cover, fetching banner & screenshots…");
                        }));
                    }).ConfigureAwait(false);

                    if (ct.IsCancellationRequested) return;
                    if (!notifiedShell && full?.IconBytes != null && full.IconBytes.Length > 0)
                    {
                        notifiedShell = true;
                        SwitchMetadataFetcher.NotifyShellThumbnailUpdated(pkgPath);
                    }

                    _ = Dispatcher.BeginInvoke(new Action(() =>
                    {
                        if (ct.IsCancellationRequested || _switchFetchCts != cts) return;
                        if (full != null)
                        {
                            ApplySwitchOnlineMetadata(info, game, full);
                            int imgCnt = game.MediaImages?.Count ?? 0;
                            if (imgCnt != lastAppliedImgCount)
                                applyIncrementalUi();
                            setStatus(zh
                                ? $"✓ 已获取 Switch 官方封面与 {imgCnt} 张图集（已缓存）"
                                : $"✓ Loaded Switch cover & {imgCnt} eShop images (cached)");
                        }
                        else
                        {
                            setStatus(zh
                                ? "未检测到本地 prod.keys，且当前未能联网获取 Switch 封面"
                                : "No local prod.keys found; online Switch cover lookup unavailable");
                        }
                    }));
                }
                catch (OperationCanceledException) { }
                catch
                {
                    if (!ct.IsCancellationRequested)
                    {
                        _ = Dispatcher.BeginInvoke(new Action(() =>
                        {
                            if (!ct.IsCancellationRequested && _switchFetchCts == cts)
                                setStatus(null);
                        }));
                    }
                }
            }, ct);
        }

        private static void ApplySwitchOnlineMetadata(PackageInfo info, GamePackageInfo game, SwitchOnlineMetadata meta)
        {
            if (info == null || game == null || meta == null) return;

            if (string.IsNullOrWhiteSpace(info.IconPngBase64) && meta.IconBytes != null && meta.IconBytes.Length > 0)
                info.IconPngBase64 = Convert.ToBase64String(meta.IconBytes);

            if (!string.IsNullOrWhiteSpace(meta.Name))
                info.AppName = meta.Name;

            if (string.IsNullOrWhiteSpace(info.Publisher) && !string.IsNullOrWhiteSpace(meta.Publisher))
                info.Publisher = meta.Publisher;

            if (string.IsNullOrWhiteSpace(game.BuildDate) && !string.IsNullOrWhiteSpace(meta.ReleaseDate))
                game.BuildDate = meta.ReleaseDate;

            if (string.IsNullOrWhiteSpace(info.Description))
            {
                var d = !string.IsNullOrWhiteSpace(meta.Intro) ? meta.Intro : meta.Description;
                if (!string.IsNullOrWhiteSpace(d)) info.Description = d;
            }

            if (meta.Languages != null && meta.Languages.Count > 0)
            {
                if (!game.LanguageCount.HasValue || game.LanguageCount.Value == 0)
                    game.LanguageCount = meta.Languages.Count;
                game.RawParams ??= new List<KeyValueItem>();
                if (!game.RawParams.Any(p => string.Equals(p.Key, "eShop.Languages", StringComparison.OrdinalIgnoreCase)))
                    game.RawParams.Add(new KeyValueItem { Key = "eShop.Languages", Value = string.Join(", ", meta.Languages) });
            }

            if (meta.Categories != null && meta.Categories.Count > 0)
            {
                info.ExtraFields ??= new List<KeyValueItem>();
                if (!info.ExtraFields.Any(f => string.Equals(f.Key, "Genre", StringComparison.OrdinalIgnoreCase)))
                    info.ExtraFields.Add(new KeyValueItem { Key = "Genre", Value = string.Join(" / ", meta.Categories) });
            }

            if (meta.Players > 0)
            {
                game.RawParams ??= new List<KeyValueItem>();
                if (!game.RawParams.Any(p => string.Equals(p.Key, "eShop.Players", StringComparison.OrdinalIgnoreCase)))
                    game.RawParams.Add(new KeyValueItem { Key = "eShop.Players", Value = meta.Players.ToString(CultureInfo.InvariantCulture) });
            }

            if (!string.IsNullOrWhiteSpace(meta.NsuId))
            {
                game.RawParams ??= new List<KeyValueItem>();
                if (!game.RawParams.Any(p => string.Equals(p.Key, "eShop.NSUId", StringComparison.OrdinalIgnoreCase)))
                    game.RawParams.Add(new KeyValueItem { Key = "eShop.NSUId", Value = meta.NsuId });
            }

            if (meta.Images != null && meta.Images.Count > 0)
            {
                game.MediaImages ??= new List<GameMediaImage>();
                foreach (var img in meta.Images)
                {
                    if (string.IsNullOrWhiteSpace(img.Base64)) continue;
                    if (game.MediaImages.Any(m => string.Equals(m.Name, img.Name, StringComparison.OrdinalIgnoreCase)))
                        continue;
                    game.MediaImages.Add(new GameMediaImage
                    {
                        Name = img.Name,
                        Width = img.Width,
                        Height = img.Height,
                        Size = img.Bytes?.Length,
                        SizeHuman = img.SizeHuman,
                        PngBase64 = img.Base64
                    });
                }
            }
        }

        // ==================== Tab 1: 概览 Info ====================

        private UIElement BuildGameInfoTab(PackageInfo info, GamePackageInfo game, string pkgPath, bool zh, Action<string> setStatus)
        {
            var stack = new StackPanel();

            // 警告（自适应浅/深色主题）
            if (info.Warnings?.Count > 0)
            {
                var wb = new Border
                {
                    Background = WarnBgBrush,
                    BorderBrush = WarnBorderBrush,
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
                        Foreground = WarnTextBrush,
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
                    try { Clipboard.SetText(primaryId); copyLbl.Text = "✓"; } catch { }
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
            if (game.EntryCount.HasValue) AddSpec("ENTRIES", game.EntryCount.Value.ToString(CultureInfo.InvariantCulture));
            if (game.LanguageCount.HasValue) AddSpec("LANGUAGES", game.LanguageCount.Value.ToString(CultureInfo.InvariantCulture));
            AddSpec("BUILT", game.BuildDate);
            AddSpec("PUBLISHER", info.Publisher);
            if (info.ExtraFields != null)
            {
                foreach (var ef in info.ExtraFields)
                    AddSpec((ef.Key ?? "").ToUpperInvariant(), ef.Value);
            }

            if (specs.Count > 0)
            {
                var specGrid = new Grid { Margin = new Thickness(0, 0, 0, 10) };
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

            // 简介（Switch eShop 等在线/本地元信息）
            if (!string.IsNullOrWhiteSpace(info.Description))
            {
                var descBorder = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(10, 8, 10, 8),
                    Margin = new Thickness(0, 0, 0, 10),
                    Child = new TextBlock
                    {
                        Text = info.Description,
                        Foreground = _textBrush,
                        FontSize = 12,
                        TextWrapping = TextWrapping.Wrap
                    }
                };
                stack.Children.Add(descBorder);
            }

            // 底部快捷动作条
            var actions = new WrapPanel { Margin = new Thickness(0, 2, 0, 0) };

            var copyInfoLbl = new TextBlock { Text = zh ? "📋 复制摘要" : "📋 Copy Info", FontSize = 11.5, Foreground = _textBrush };
            var copyInfoBtn = CreateRoundedButton(copyInfoLbl, 7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 8, 6));
            copyInfoBtn.Click += (_, _) =>
            {
                var summary = $"{info.AppName} [{game.Console}]\nContent ID: {game.ContentId ?? "-"}\nTitle ID: {game.TitleId ?? "-"}\nVersion: {game.ContentVersion ?? info.VersionName ?? "-"}\nMin. System: {game.RequiredFirmware ?? "-"}\nRegion: {game.Region ?? "-"}\nSize: {info.FileSizeHuman}";
                try { Clipboard.SetText(summary); copyInfoLbl.Text = zh ? "✓ 已复制摘要" : "✓ Copied"; } catch { }
            };
            actions.Children.Add(copyInfoBtn);

            if (!string.IsNullOrWhiteSpace(game.SuggestedFilename))
            {
                var copyNameLbl = new TextBlock { Text = zh ? "🏷 复制推荐文件名" : "🏷 Copy Clean Name", FontSize = 11.5, Foreground = _textBrush };
                var copyNameBtn = CreateRoundedButton(copyNameLbl, 7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 8, 6));
                copyNameBtn.ToolTip = game.SuggestedFilename;
                copyNameBtn.Click += (_, _) =>
                {
                    try { Clipboard.SetText(game.SuggestedFilename); copyNameLbl.Text = zh ? "✓ 已复制文件名" : "✓ Copied"; } catch { }
                };
                actions.Children.Add(copyNameBtn);
            }

            if (game.MediaImages?.Count > 0)
            {
                var expImgsBtn = CreateRoundedButton(
                    new TextBlock { Text = zh ? $"🖼 导出全部图片 ({game.MediaImages.Count})" : $"🖼 Export Images ({game.MediaImages.Count})", FontSize = 11.5, Foreground = _textBrush },
                    7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 8, 6));
                expImgsBtn.Click += (_, _) => TriggerExportAllImages(pkgPath, game, zh, setStatus);
                actions.Children.Add(expImgsBtn);
            }

            if (game.Trophies?.Total > 0)
            {
                var expTrBtn = CreateRoundedButton(
                    new TextBlock { Text = zh ? "🏆 导出奖杯图标…" : "🏆 Save Trophy Icons…", FontSize = 11.5, Foreground = _textBrush },
                    7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 8, 6));
                expTrBtn.Click += (_, _) => TriggerExportTrophyIcons(pkgPath, game.Trophies, zh, setStatus);
                actions.Children.Add(expTrBtn);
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
                    Margin = new Thickness(0, 2, 0, 4),
                    TextWrapping = TextWrapping.Wrap
                });
            }

            return new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = stack
            };
        }

        // ==================== Tab 2: 文件 Files（分组折叠 + 排序 + 在线预览 + 提取） ====================

        private UIElement BuildGameFilesTab(PackageInfo info, GamePackageInfo game, string pkgPath, bool zh, Action<string> setStatus)
        {
            var root = new Grid();
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            // 顶部筛选 + 排序 + 折叠工具栏
            var toolDock = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var toolRight = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };

            string sortMode = "default";
            bool showPreview = true;

            var sortBtns = new Dictionary<string, Button>();
            Action rebuildList = null;

            Button MakeSortBtn(string mode, string text)
            {
                var b = CreateRoundedButton(
                    new TextBlock { Text = text, FontSize = 11, Foreground = _textBrush },
                    6, _pillBrush, _borderBrush, new Thickness(7, 3, 7, 3), new Thickness(4, 0, 0, 0));
                b.Click += (_, _) =>
                {
                    sortMode = mode;
                    foreach (var kv in sortBtns)
                        kv.Value.BorderBrush = kv.Key == sortMode ? _techBrush : _borderBrush;
                    rebuildList?.Invoke();
                };
                sortBtns[mode] = b;
                return b;
            }

            toolRight.Children.Add(MakeSortBtn("default", zh ? "默认" : "Default"));
            toolRight.Children.Add(MakeSortBtn("size", zh ? "大小↓" : "Size↓"));
            toolRight.Children.Add(MakeSortBtn("name", zh ? "名称" : "Name"));
            sortBtns["default"].BorderBrush = _techBrush;

            var expanders = new List<Expander>();
            var expAllBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "展开" : "Expand", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(7, 3, 7, 3), new Thickness(8, 0, 0, 0));
            expAllBtn.Click += (_, _) => { foreach (var ex in expanders) ex.IsExpanded = true; };
            var colAllBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "折叠" : "Collapse", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(7, 3, 7, 3), new Thickness(4, 0, 0, 0));
            colAllBtn.Click += (_, _) => { foreach (var ex in expanders) ex.IsExpanded = false; };
            toolRight.Children.Add(expAllBtn);
            toolRight.Children.Add(colAllBtn);

            var previewToggleLbl = new TextBlock { Text = zh ? "👁 预览" : "👁 Preview", FontSize = 11, Foreground = _textBrush };
            var previewToggleBtn = CreateRoundedButton(
                previewToggleLbl, 6, _pillBrush, _techBrush, new Thickness(7, 3, 7, 3), new Thickness(6, 0, 0, 0));
            toolRight.Children.Add(previewToggleBtn);

            DockPanel.SetDock(toolRight, Dock.Right);
            toolDock.Children.Add(toolRight);

            var filterBox = CreateFilterBox(zh ? "搜索文件名、ID 或类型…" : "Filter files, ID or codec...");
            filterBox.Margin = new Thickness(0, 0, 6, 0);
            toolDock.Children.Add(filterBox);

            Grid.SetRow(toolDock, 0);
            root.Children.Add(toolDock);

            // 主体双栏：左可折叠文件树 + 右实时文件预览与提取栏
            var splitGrid = new Grid();
            var listCol = new ColumnDefinition { Width = new GridLength(1.18, GridUnitType.Star), MinWidth = 220 };
            var splitterCol = new ColumnDefinition { Width = new GridLength(8) };
            var prevCol = new ColumnDefinition { Width = new GridLength(0.82, GridUnitType.Star), MinWidth = 220 };
            splitGrid.ColumnDefinitions.Add(listCol);
            splitGrid.ColumnDefinitions.Add(splitterCol);
            splitGrid.ColumnDefinitions.Add(prevCol);

            var listHost = new StackPanel();
            var listScroll = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = listHost
            };
            var listFrame = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(6),
                Child = listScroll
            };
            Grid.SetColumn(listFrame, 0);
            splitGrid.Children.Add(listFrame);

            var splitter = new GridSplitter
            {
                Width = 6,
                HorizontalAlignment = HorizontalAlignment.Center,
                VerticalAlignment = VerticalAlignment.Stretch,
                Background = Brushes.Transparent,
                Cursor = Cursors.SizeWE
            };
            Grid.SetColumn(splitter, 1);
            splitGrid.Children.Add(splitter);

            // 右侧文件预览面板
            var previewBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(10)
            };
            var previewGrid = new Grid();
            previewGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            previewGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            var prevHeader = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var prevTitle = new TextBlock
            {
                Text = zh ? "点击左侧文件进行预览或提取" : "Select a file to preview or extract",
                FontSize = 12,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush,
                TextTrimming = TextTrimming.CharacterEllipsis,
                VerticalAlignment = VerticalAlignment.Center
            };
            var prevMeta = new TextBlock
            {
                Text = "",
                FontFamily = new FontFamily("Consolas"),
                FontSize = 10.5,
                Foreground = _mutedBrush,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            var prevTitleStack = new StackPanel();
            prevTitleStack.Children.Add(prevTitle);
            prevTitleStack.Children.Add(prevMeta);

            var prevActions = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            var extractBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 提取…" : "⬇ Extract…", FontSize = 11, Foreground = _textBrush },
                6, _cardBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(6, 0, 0, 0));
            extractBtn.IsEnabled = false;
            prevActions.Children.Add(extractBtn);
            DockPanel.SetDock(prevActions, Dock.Right);
            prevHeader.Children.Add(prevActions);
            prevHeader.Children.Add(prevTitleStack);
            Grid.SetRow(prevHeader, 0);
            previewGrid.Children.Add(prevHeader);

            var prevBodyHost = new Border
            {
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(7),
                Padding = new Thickness(8),
                Child = new TextBlock
                {
                    Text = zh
                        ? "支持预览 PNG/JPG 图片、格式化 JSON/XML/文本，以及二进制文件的十六进制头，并可直接提取任意原始文件。"
                        : "Supports PNG/JPG image preview, formatted JSON/XML/text, binary hex preview, and raw file extraction.",
                    Foreground = _mutedBrush,
                    FontSize = 11.5,
                    TextWrapping = TextWrapping.Wrap,
                    VerticalAlignment = VerticalAlignment.Center,
                    HorizontalAlignment = HorizontalAlignment.Center,
                    TextAlignment = TextAlignment.Center,
                    Margin = new Thickness(12)
                }
            };
            Grid.SetRow(prevBodyHost, 1);
            previewGrid.Children.Add(prevBodyHost);
            previewBorder.Child = previewGrid;
            Grid.SetColumn(previewBorder, 2);
            splitGrid.Children.Add(previewBorder);

            previewToggleBtn.Click += (_, _) =>
            {
                showPreview = !showPreview;
                previewBorder.Visibility = showPreview ? Visibility.Visible : Visibility.Collapsed;
                splitter.Visibility = showPreview ? Visibility.Visible : Visibility.Collapsed;
                splitterCol.Width = showPreview ? new GridLength(8) : new GridLength(0);
                prevCol.Width = showPreview ? new GridLength(0.82, GridUnitType.Star) : new GridLength(0);
                prevCol.MinWidth = showPreview ? 220 : 0;
                previewToggleBtn.BorderBrush = showPreview ? _techBrush : _borderBrush;
            };

            GameEntryInfo selectedEntry = null;
            Border selectedRowBorder = null;
            int previewSeq = 0;

            extractBtn.Click += (_, _) =>
            {
                if (selectedEntry == null) return;
                var fname = Path.GetFileName(selectedEntry.Path ?? "entry.bin");
                var dlg = new SaveFileDialog
                {
                    Title = zh ? "提取文件" : "Extract File",
                    FileName = fname,
                    Filter = "All Files|*.*"
                };
                if (dlg.ShowDialog() != true) return;
                var targetEntry = selectedEntry;
                var dest = dlg.FileName;
                setStatus(zh ? $"正在提取 {fname}…" : $"Extracting {fname}…");
                Task.Run(() =>
                {
                    var bytes = PsPkgHelper.ReadEntryBytes(pkgPath, targetEntry);
                    Dispatcher.Invoke(() =>
                    {
                        if (bytes != null && bytes.Length > 0)
                        {
                            try
                            {
                                File.WriteAllBytes(dest, bytes);
                                setStatus(zh ? $"✓ 已提取 {fname} ({PsPkgHelper.FormatBytes(bytes.Length)})" : $"✓ Extracted {fname} ({PsPkgHelper.FormatBytes(bytes.Length)})");
                            }
                            catch (Exception ex)
                            {
                                MessageBox.Show(ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
                            }
                        }
                        else
                        {
                            setStatus(zh ? $"提取失败：{fname}（容器不支持或超过大小上限）" : $"Extract failed: {fname}");
                        }
                    });
                });
            };

            void PreviewFileEntry(GameEntryInfo entry, Border rowBorder)
            {
                if (selectedRowBorder != null)
                    selectedRowBorder.Background = Brushes.Transparent;
                selectedRowBorder = rowBorder;
                if (rowBorder != null)
                    rowBorder.Background = RowSelectedBrush;

                selectedEntry = entry;
                extractBtn.IsEnabled = entry.Size > 0;
                var idStr = entry.EntryId.HasValue ? $" · ID 0x{entry.EntryId.Value:X4} ({entry.EntryId.Value})" : "";
                prevTitle.Text = entry.Path ?? "";
                prevMeta.Text = $"{entry.SizeHuman} ({entry.Size:N0} B){idStr}{(string.IsNullOrWhiteSpace(entry.Codec) ? "" : " · " + entry.Codec)}";
                setStatus($"{entry.Path} · {entry.SizeHuman}{(string.IsNullOrWhiteSpace(entry.Codec) ? "" : " · " + entry.Codec)}");

                if (!showPreview) return;

                var mySeq = ++previewSeq;
                var lower = (entry.Path ?? "").ToLowerInvariant();

                // 优先使用内存中已缓存的媒体图快速显示（毫秒级）
                if (lower.EndsWith(".png", StringComparison.Ordinal)
                    || lower.EndsWith(".jpg", StringComparison.Ordinal)
                    || lower.EndsWith(".jpeg", StringComparison.Ordinal))
                {
                    var cached = game.MediaImages?.FirstOrDefault(m =>
                        string.Equals(m.Name, entry.Path, StringComparison.OrdinalIgnoreCase)
                        || string.Equals(Path.GetFileName(m.Name ?? ""), Path.GetFileName(entry.Path ?? ""), StringComparison.OrdinalIgnoreCase));
                    if (cached != null)
                    {
                        var bmp = DecodeBase64Image(cached.PngBase64);
                        if (bmp != null)
                        {
                            prevMeta.Text = $"{cached.Width}×{cached.Height} · {entry.SizeHuman}{idStr}";
                            prevBodyHost.Child = BuildInlineImagePreview(cached, bmp, pkgPath, game, zh, setStatus);
                            return;
                        }
                    }
                }

                prevBodyHost.Child = new TextBlock
                {
                    Text = zh ? "正在读取预览…" : "Loading preview…",
                    Foreground = _mutedBrush,
                    FontSize = 11.5,
                    HorizontalAlignment = HorizontalAlignment.Center,
                    VerticalAlignment = VerticalAlignment.Center
                };

                Task.Run(() =>
                {
                    bool isImg = lower.EndsWith(".png", StringComparison.Ordinal)
                              || lower.EndsWith(".jpg", StringComparison.Ordinal)
                              || lower.EndsWith(".jpeg", StringComparison.Ordinal);
                    bool isText = lower.EndsWith(".json", StringComparison.Ordinal)
                               || lower.EndsWith(".xml", StringComparison.Ordinal)
                               || lower.EndsWith(".txt", StringComparison.Ordinal)
                               || lower.EndsWith(".sfm", StringComparison.Ordinal);

                    long cap = isImg ? 32L * 1024 * 1024 : (isText ? 1024L * 1024 : 512L);
                    var raw = PsPkgHelper.ReadEntryBytes(pkgPath, entry, cap, allowTruncate: !isImg && !isText);

                    Dispatcher.Invoke(() =>
                    {
                        if (mySeq != previewSeq) return;
                        if (raw == null || raw.Length == 0)
                        {
                            prevBodyHost.Child = new TextBlock
                            {
                                Text = zh
                                    ? "该容器条目不支持直接预览（仅支持展示清单与大小）。"
                                    : "Direct preview is unavailable for this container entry.",
                                Foreground = _mutedBrush,
                                FontSize = 11.5,
                                TextWrapping = TextWrapping.Wrap,
                                VerticalAlignment = VerticalAlignment.Center,
                                HorizontalAlignment = HorizontalAlignment.Center
                            };
                            return;
                        }

                        if (isImg)
                        {
                            try
                            {
                                using var ms = new MemoryStream(raw);
                                var bmp = new BitmapImage();
                                bmp.BeginInit();
                                bmp.StreamSource = ms;
                                bmp.CacheOption = BitmapCacheOption.OnLoad;
                                bmp.EndInit();
                                bmp.Freeze();
                                var tmpMedia = new GameMediaImage
                                {
                                    Name = entry.Path,
                                    Width = bmp.PixelWidth,
                                    Height = bmp.PixelHeight,
                                    Size = entry.Size,
                                    SizeHuman = entry.SizeHuman
                                };
                                prevMeta.Text = $"{bmp.PixelWidth}×{bmp.PixelHeight} · {entry.SizeHuman}{idStr}";
                                prevBodyHost.Child = BuildInlineImagePreview(tmpMedia, bmp, pkgPath, game, zh, setStatus);
                                return;
                            }
                            catch { }
                        }

                        string textPreview;
                        if (isText)
                        {
                            var txt = Encoding.UTF8.GetString(raw).TrimEnd('\0');
                            textPreview = lower.EndsWith(".json", StringComparison.Ordinal)
                                ? PsPkgHelper.PrettyPrintJson(txt)
                                : txt;
                        }
                        else
                        {
                            textPreview = PsPkgHelper.BuildHexPreview(raw, entry.Size, 512);
                        }

                        var tb = new TextBox
                        {
                            Text = textPreview,
                            IsReadOnly = true,
                            Background = Brushes.Transparent,
                            BorderThickness = new Thickness(0),
                            Foreground = _textBrush,
                            FontFamily = new FontFamily("Consolas"),
                            FontSize = 11,
                            TextWrapping = isText ? TextWrapping.Wrap : TextWrapping.NoWrap,
                            VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                            HorizontalScrollBarVisibility = ScrollBarVisibility.Auto
                        };
                        prevBodyHost.Child = tb;
                    });
                });
            }

            // 按目录/系统条目分组构建文件树
            long maxFileSize = Math.Max(1L, game.Files.Max(x => x.Size));
            var allRowItems = new List<FilterRowRec>();

            rebuildList = () =>
            {
                listHost.Children.Clear();
                expanders.Clear();
                allRowItems.Clear();
                selectedRowBorder = null;

                IEnumerable<GameEntryInfo> ordered = game.Files.Take(500);
                if (sortMode == "size") ordered = ordered.OrderByDescending(f => f.Size);
                else if (sortMode == "name") ordered = ordered.OrderBy(f => f.Path, StringComparer.OrdinalIgnoreCase);

                var dirMap = new SortedDictionary<string, List<GameEntryInfo>>(StringComparer.OrdinalIgnoreCase);
                var sysList = new List<GameEntryInfo>();
                foreach (var f in ordered)
                {
                    if (f.IsSystem)
                    {
                        sysList.Add(f);
                    }
                    else
                    {
                        int slash = (f.Path ?? "").LastIndexOf('/');
                        string grp = slash > 0 ? f.Path.Substring(0, slash + 1) : (zh ? "根目录 (/)" : "Root (/)");
                        if (!dirMap.TryGetValue(grp, out var lst))
                        {
                            lst = new List<GameEntryInfo>();
                            dirMap[grp] = lst;
                        }
                        lst.Add(f);
                    }
                }

                void AddGroup(string title, List<GameEntryInfo> items, bool defaultExpanded)
                {
                    if (items.Count == 0) return;
                    long grpBytes = items.Sum(x => x.Size);

                    var headDock = new DockPanel { LastChildFill = true };
                    var metaTb = new TextBlock
                    {
                        Text = $"{items.Count} · {PsPkgHelper.FormatBytes(grpBytes)}",
                        FontFamily = new FontFamily("Consolas"),
                        FontSize = 11,
                        Foreground = _mutedBrush,
                        Margin = new Thickness(8, 0, 2, 0),
                        VerticalAlignment = VerticalAlignment.Center
                    };
                    DockPanel.SetDock(metaTb, Dock.Right);
                    headDock.Children.Add(metaTb);
                    headDock.Children.Add(new TextBlock
                    {
                        Text = title,
                        FontSize = 11.5,
                        FontWeight = FontWeights.Bold,
                        Foreground = _textBrush,
                        VerticalAlignment = VerticalAlignment.Center
                    });

                    var exp = new Expander
                    {
                        Header = headDock,
                        IsExpanded = defaultExpanded,
                        Foreground = _textBrush,
                        Margin = new Thickness(0, 0, 0, 6)
                    };
                    var grpPanel = new StackPanel { Margin = new Thickness(4, 4, 0, 2) };

                    foreach (var f in items)
                    {
                        var rowBorder = new Border
                        {
                            CornerRadius = new CornerRadius(5),
                            Padding = new Thickness(6, 4, 6, 4),
                            Margin = new Thickness(0, 1, 0, 1),
                            Background = Brushes.Transparent,
                            Cursor = Cursors.Hand
                        };
                        var rowGrid = new Grid();
                        rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                        rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                        rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(82) });

                        var namePanel = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                        namePanel.Children.Add(new TextBlock
                        {
                            Text = f.Path ?? "",
                            FontFamily = new FontFamily("Consolas"),
                            FontSize = 11.5,
                            Foreground = _textBrush,
                            TextTrimming = TextTrimming.CharacterEllipsis
                        });
                        if (f.EntryId.HasValue)
                        {
                            namePanel.Children.Add(new TextBlock
                            {
                                Text = $"  0x{f.EntryId.Value:X4}",
                                FontFamily = new FontFamily("Consolas"),
                                FontSize = 10,
                                Foreground = _mutedBrush,
                                VerticalAlignment = VerticalAlignment.Center
                            });
                        }
                        Grid.SetColumn(namePanel, 0);
                        rowGrid.Children.Add(namePanel);

                        if (!string.IsNullOrWhiteSpace(f.Codec))
                        {
                            var codecPill = BuildPill(f.Codec, _techBrush);
                            codecPill.Margin = new Thickness(6, 0, 6, 0);
                            codecPill.Padding = new Thickness(5, 1, 5, 1);
                            Grid.SetColumn(codecPill, 1);
                            rowGrid.Children.Add(codecPill);
                        }

                        // 右侧带比例底条的大小单元格
                        double ratio = Math.Min(1.0, Math.Max(0.0, (double)f.Size / maxFileSize));
                        var szHost = new Grid { VerticalAlignment = VerticalAlignment.Center };
                        if (ratio >= 0.01)
                        {
                            szHost.Children.Add(new Border
                            {
                                Background = SizeBarFillBrush,
                                CornerRadius = new CornerRadius(3),
                                HorizontalAlignment = HorizontalAlignment.Right,
                                Width = Math.Max(4, 78 * ratio),
                                Height = 16
                            });
                        }
                        szHost.Children.Add(new TextBlock
                        {
                            Text = f.SizeHuman ?? "",
                            FontFamily = new FontFamily("Consolas"),
                            FontSize = 11,
                            Foreground = _mutedBrush,
                            HorizontalAlignment = HorizontalAlignment.Right,
                            VerticalAlignment = VerticalAlignment.Center,
                            Margin = new Thickness(0, 0, 3, 0)
                        });
                        Grid.SetColumn(szHost, 2);
                        rowGrid.Children.Add(szHost);

                        rowBorder.Child = rowGrid;
                        var captured = f;
                        rowBorder.MouseLeftButtonUp += (_, _) => PreviewFileEntry(captured, rowBorder);
                        rowBorder.MouseEnter += (_, _) =>
                        {
                            if (selectedRowBorder != rowBorder) rowBorder.Background = _hoverBrush;
                        };
                        rowBorder.MouseLeave += (_, _) =>
                        {
                            if (selectedRowBorder != rowBorder) rowBorder.Background = Brushes.Transparent;
                        };

                        var tag = $"{f.Path} {f.Codec ?? ""} {(f.EntryId.HasValue ? $"0x{f.EntryId.Value:x4} {f.EntryId.Value}" : "")}".ToLowerInvariant();
                        allRowItems.Add(new FilterRowRec { Row = rowBorder, OwnerExp = exp, Tag = tag });
                        grpPanel.Children.Add(rowBorder);
                    }

                    exp.Content = grpPanel;
                    expanders.Add(exp);
                    listHost.Children.Add(exp);
                }

                // 优先将根目录排在最前
                var rootKey = zh ? "根目录 (/)" : "Root (/)";
                if (dirMap.TryGetValue(rootKey, out var rootItems))
                {
                    AddGroup(rootKey, rootItems, true);
                    dirMap.Remove(rootKey);
                }
                foreach (var kv in dirMap)
                    AddGroup(kv.Key, kv.Value, true);
                if (sysList.Count > 0)
                    AddGroup(zh ? "系统内部条目 (System)" : "System Metadata Entries", sysList, false);

                // 重新应用搜索过滤
                ApplyFileFilter(filterBox.Text);
            };

            void ApplyFileFilter(string query)
            {
                var q = (query ?? "").Trim().ToLowerInvariant();
                var expHit = new Dictionary<Expander, int>();
                foreach (var item in allRowItems)
                {
                    bool ok = string.IsNullOrEmpty(q) || item.Tag.Contains(q);
                    item.Row.Visibility = ok ? Visibility.Visible : Visibility.Collapsed;
                    if (!expHit.ContainsKey(item.OwnerExp)) expHit[item.OwnerExp] = 0;
                    if (ok) expHit[item.OwnerExp]++;
                }
                foreach (var kv in expHit)
                {
                    kv.Key.Visibility = string.IsNullOrEmpty(q) || kv.Value > 0 ? Visibility.Visible : Visibility.Collapsed;
                    if (!string.IsNullOrEmpty(q) && kv.Value > 0)
                        kv.Key.IsExpanded = true;
                }
            }

            filterBox.TextChanged += (_, _) => ApplyFileFilter(filterBox.Text);
            rebuildList();

            Grid.SetRow(splitGrid, 1);
            root.Children.Add(splitGrid);
            return root;
        }

        private UIElement BuildInlineImagePreview(
            GameMediaImage media,
            BitmapImage bmp,
            string pkgPath,
            GamePackageInfo game,
            bool zh,
            Action<string> setStatus)
        {
            var grid = new Grid();
            grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

            var img = new Image
            {
                Source = bmp,
                Stretch = Stretch.Uniform,
                Cursor = Cursors.Hand,
                Margin = new Thickness(4)
            };
            img.MouseLeftButtonUp += (_, _) =>
            {
                int idx = game.MediaImages?.FindIndex(m => string.Equals(m.Name, media.Name, StringComparison.OrdinalIgnoreCase)) ?? -1;
                if (idx >= 0) ShowImageLightbox(game.MediaImages, idx, pkgPath, zh, setStatus);
                else ShowImageLightbox(new List<GameMediaImage> { media }, 0, pkgPath, zh, setStatus, bmp);
            };
            Grid.SetRow(img, 0);
            grid.Children.Add(img);

            var bar = new WrapPanel { HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 6, 0, 0) };
            var zoomBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "🔍 大图查看" : "🔍 Full Preview", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(0, 0, 6, 0));
            zoomBtn.Click += (_, _) =>
            {
                int idx = game.MediaImages?.FindIndex(m => string.Equals(m.Name, media.Name, StringComparison.OrdinalIgnoreCase)) ?? -1;
                if (idx >= 0) ShowImageLightbox(game.MediaImages, idx, pkgPath, zh, setStatus);
                else ShowImageLightbox(new List<GameMediaImage> { media }, 0, pkgPath, zh, setStatus, bmp);
            };
            var saveBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 保存原图…" : "⬇ Save Original…", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(0));
            saveBtn.Click += (_, _) => TriggerSaveSingleImage(pkgPath, media, zh, setStatus);
            bar.Children.Add(zoomBtn);
            bar.Children.Add(saveBtn);
            Grid.SetRow(bar, 1);
            grid.Children.Add(bar);

            return grid;
        }

        // ==================== Tab 3: 图集 Images（大图预览 + 复制 + 批量原图导出） ====================

        private UIElement BuildGameImagesTab(PackageInfo info, GamePackageInfo game, string pkgPath, bool zh, Action<string> setStatus)
        {
            var root = new Grid();
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            // 顶部汇总与导出全部按钮
            long totalBytes = game.MediaImages.Where(m => m.Size.HasValue).Sum(m => m.Size.Value);
            var topBar = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
            var expAllBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 导出全部图片…" : "⬇ Export All Images…", FontSize = 11.5, FontWeight = FontWeights.SemiBold, Foreground = _textBrush },
                7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0));
            expAllBtn.Click += (_, _) => TriggerExportAllImages(pkgPath, game, zh, setStatus);
            DockPanel.SetDock(expAllBtn, Dock.Right);
            topBar.Children.Add(expAllBtn);

            var summaryStr = zh
                ? $"共 {game.MediaImages.Count} 张媒体图片" + (totalBytes > 0 ? $" · 原图合计 {PsPkgHelper.FormatBytes(totalBytes)}" : "") + "（点击任意图片放大预览或保存原图）"
                : $"{game.MediaImages.Count} images" + (totalBytes > 0 ? $" · {PsPkgHelper.FormatBytes(totalBytes)} total" : "") + " (click any image for full preview)";
            topBar.Children.Add(new TextBlock
            {
                Text = summaryStr,
                FontSize = 11.5,
                Foreground = _mutedBrush,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            });
            Grid.SetRow(topBar, 0);
            root.Children.Add(topBar);

            var wrap = new WrapPanel();
            for (int i = 0; i < game.MediaImages.Count; i++)
            {
                var idx = i;
                var img = game.MediaImages[i];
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
                    Width = 204,
                    Cursor = Cursors.Hand
                };
                var sp = new StackPanel();
                var imgFrame = new Border
                {
                    Height = 128,
                    CornerRadius = new CornerRadius(7),
                    ClipToBounds = true,
                    Background = _cardBrush,
                    Margin = new Thickness(0, 0, 0, 7),
                    Child = new Image { Source = bmp, Stretch = Stretch.Uniform }
                };
                sp.Children.Add(imgFrame);

                sp.Children.Add(new TextBlock
                {
                    Text = img.Name,
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 11.5,
                    FontWeight = FontWeights.SemiBold,
                    Foreground = _textBrush,
                    TextTrimming = TextTrimming.CharacterEllipsis
                });

                var metaRow = new DockPanel { Margin = new Thickness(0, 3, 0, 0) };
                var saveOneBtn = CreateRoundedButton(
                    new TextBlock { Text = zh ? "保存" : "Save", FontSize = 10.5, Foreground = _textBrush },
                    5, _cardBrush, _borderBrush, new Thickness(7, 1, 7, 1), new Thickness(4, 0, 0, 0));
                saveOneBtn.Click += (s2, e2) =>
                {
                    e2.Handled = true;
                    TriggerSaveSingleImage(pkgPath, img, zh, setStatus);
                };
                DockPanel.SetDock(saveOneBtn, Dock.Right);
                metaRow.Children.Add(saveOneBtn);

                var szPart = string.IsNullOrWhiteSpace(img.SizeHuman) ? "" : $" · {img.SizeHuman}";
                metaRow.Children.Add(new TextBlock
                {
                    Text = $"{img.Width}×{img.Height}{szPart}",
                    FontFamily = new FontFamily("Consolas"),
                    FontSize = 10.5,
                    Foreground = _mutedBrush,
                    VerticalAlignment = VerticalAlignment.Center,
                    TextTrimming = TextTrimming.CharacterEllipsis
                });
                sp.Children.Add(metaRow);

                card.Child = sp;
                card.MouseLeftButtonUp += (_, _) => ShowImageLightbox(game.MediaImages, idx, pkgPath, zh, setStatus);
                card.MouseEnter += (_, _) => card.BorderBrush = _techBrush;
                card.MouseLeave += (_, _) => card.BorderBrush = _borderBrush;
                wrap.Children.Add(card);
            }

            var scroll = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = wrap
            };
            Grid.SetRow(scroll, 1);
            root.Children.Add(scroll);
            return root;
        }

        /// <summary>
        /// 弹出大图预览 Lightbox 窗口（支持上/下一张切换、复制到剪贴板与保存无损原图）
        /// </summary>
        private void ShowImageLightbox(
            List<GameMediaImage> images,
            int startIndex,
            string pkgPath,
            bool zh,
            Action<string> setStatus,
            BitmapImage overrideBmp = null)
        {
            if (images == null || images.Count == 0) return;
            int idx = Math.Max(0, Math.Min(startIndex, images.Count - 1));

            var dlg = new Window
            {
                Title = zh ? "图片预览 · AppLook" : "Image Preview · AppLook",
                Width = 860,
                Height = 620,
                MinWidth = 520,
                MinHeight = 400,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Background = _bgBrush,
                Foreground = _textBrush,
                FontFamily = new FontFamily("Segoe UI, Microsoft YaHei UI")
            };
            var owner = Window.GetWindow(this);
            if (owner != null) dlg.Owner = owner;

            var grid = new Grid { Margin = new Thickness(14) };
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

            var headerTb = new TextBlock
            {
                FontFamily = new FontFamily("Consolas"),
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                Foreground = _mutedBrush,
                Margin = new Thickness(0, 0, 0, 8)
            };
            Grid.SetRow(headerTb, 0);
            grid.Children.Add(headerTb);

            var imgView = new Image { Stretch = Stretch.Uniform };
            var imgHost = new Border
            {
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(10),
                Child = imgView
            };
            Grid.SetRow(imgHost, 1);
            grid.Children.Add(imgHost);

            var bar = new DockPanel { Margin = new Thickness(0, 10, 0, 0) };
            var navPanel = new StackPanel { Orientation = Orientation.Horizontal };
            var prevBtn = CreateRoundedButton(new TextBlock { Text = zh ? "◀ 上一张" : "◀ Prev", FontSize = 11.5, Foreground = _textBrush }, 7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 6, 0));
            var nextBtn = CreateRoundedButton(new TextBlock { Text = zh ? "下一张 ▶" : "Next ▶", FontSize = 11.5, Foreground = _textBrush }, 7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0));
            navPanel.Children.Add(prevBtn);
            navPanel.Children.Add(nextBtn);
            navPanel.Visibility = images.Count > 1 ? Visibility.Visible : Visibility.Collapsed;
            DockPanel.SetDock(navPanel, Dock.Left);
            bar.Children.Add(navPanel);

            var actPanel = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
            var copyLbl = new TextBlock { Text = zh ? "📋 复制图片" : "📋 Copy Image", FontSize = 11.5, Foreground = _textBrush };
            var copyBtn = CreateRoundedButton(copyLbl, 7, _pillBrush, _borderBrush, new Thickness(10, 4, 10, 4), new Thickness(0, 0, 8, 0));
            var saveBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 保存原图…" : "⬇ Save Original…", FontSize = 11.5, FontWeight = FontWeights.SemiBold, Foreground = Brushes.White },
                7, BrushFromHex("#2563EB"), BrushFromHex("#2563EB"), new Thickness(12, 4, 12, 4), new Thickness(0, 0, 8, 0), BrushFromHex("#1D4ED8"));
            var closeBtn = CreateRoundedButton(new TextBlock { Text = zh ? "关闭" : "Close", FontSize = 11.5, Foreground = _textBrush }, 7, _pillBrush, _borderBrush, new Thickness(12, 4, 12, 4), new Thickness(0));
            closeBtn.IsCancel = true;
            closeBtn.Click += (_, _) => dlg.Close();
            actPanel.Children.Add(copyBtn);
            actPanel.Children.Add(saveBtn);
            actPanel.Children.Add(closeBtn);
            bar.Children.Add(actPanel);

            Grid.SetRow(bar, 2);
            grid.Children.Add(bar);

            BitmapImage currentBmp = null;
            void Refresh()
            {
                var cur = images[idx];
                currentBmp = (overrideBmp != null && images.Count == 1) ? overrideBmp : DecodeBase64Image(cur.PngBase64);
                imgView.Source = currentBmp;
                var szStr = string.IsNullOrWhiteSpace(cur.SizeHuman) ? "" : $" · {cur.SizeHuman}";
                headerTb.Text = $"[{idx + 1}/{images.Count}]  {cur.Name}  ·  {cur.Width} × {cur.Height}{szStr}";
                dlg.Title = $"{cur.Name} ({cur.Width}×{cur.Height}) · AppLook";
                copyLbl.Text = zh ? "📋 复制图片" : "📋 Copy Image";
            }

            prevBtn.Click += (_, _) => { idx = (idx - 1 + images.Count) % images.Count; Refresh(); };
            nextBtn.Click += (_, _) => { idx = (idx + 1) % images.Count; Refresh(); };
            copyBtn.Click += (_, _) =>
            {
                if (currentBmp == null) return;
                try
                {
                    Clipboard.SetImage(currentBmp);
                    copyLbl.Text = zh ? "✓ 已复制" : "✓ Copied";
                }
                catch { }
            };
            saveBtn.Click += (_, _) => TriggerSaveSingleImage(pkgPath, images[idx], zh, setStatus);

            dlg.PreviewKeyDown += (_, e) =>
            {
                if (images.Count > 1 && e.Key == Key.Left) { idx = (idx - 1 + images.Count) % images.Count; Refresh(); e.Handled = true; }
                else if (images.Count > 1 && e.Key == Key.Right) { idx = (idx + 1) % images.Count; Refresh(); e.Handled = true; }
            };

            Refresh();
            dlg.Content = grid;
            dlg.ShowDialog();
        }

        // ==================== Tab 4: 奖杯 Trophies（双栏预览 + 多语言切换 + 分组折叠 + 图标导出） ====================

        private UIElement BuildGameTrophiesTab(PackageInfo info, TrophySummary initialTr, string pkgPath, bool zh, Action<string> setStatus)
        {
            var currentTr = initialTr;
            var root = new Grid();
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            // 1. 顶部汇总条（总数 / NPWR / 图标匹配数 / 语言切换 / 导出图标 / 导出清单）
            var topBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(10, 6, 10, 6),
                Margin = new Thickness(0, 0, 0, 8)
            };
            var topDock = new DockPanel();
            var topActions = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };

            var saveIconsBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 导出奖杯图标…" : "⬇ Save icons…", FontSize = 11, FontWeight = FontWeights.SemiBold, Foreground = _textBrush },
                6, _cardBrush, _borderBrush, new Thickness(9, 3, 9, 3), new Thickness(6, 0, 0, 0));
            saveIconsBtn.Click += (_, _) => TriggerExportTrophyIcons(pkgPath, currentTr, zh, setStatus);

            var exportTxtBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "📄 导出清单…" : "📄 Export List…", FontSize = 11, Foreground = _textBrush },
                6, _cardBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(5, 0, 0, 0));
            exportTxtBtn.Click += (_, _) =>
            {
                var dlg = new SaveFileDialog
                {
                    Title = zh ? "导出奖杯清单" : "Export Trophy List",
                    FileName = $"{info.Game?.TitleId ?? "trophies"}-trophies.txt",
                    Filter = "Text File|*.txt"
                };
                if (dlg.ShowDialog() != true) return;
                try
                {
                    File.WriteAllText(dlg.FileName, PsPkgHelper.BuildTrophyListText(info, currentTr), new UTF8Encoding(false));
                    setStatus(zh ? $"✓ 已导出奖杯清单：{Path.GetFileName(dlg.FileName)}" : $"✓ Exported {Path.GetFileName(dlg.FileName)}");
                }
                catch (Exception ex)
                {
                    MessageBox.Show(ex.Message, "AppLook", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            };

            ComboBox langCombo = null;
            if (currentTr.Languages != null && currentTr.Languages.Count > 1 && File.Exists(pkgPath))
            {
                langCombo = new ComboBox
                {
                    ItemsSource = currentTr.Languages,
                    SelectedItem = currentTr.SelectedLanguage ?? currentTr.Languages[0],
                    FontSize = 11,
                    Width = 88,
                    VerticalAlignment = VerticalAlignment.Center,
                    ToolTip = zh ? "切换 UCP 内置奖杯语言" : "Switch UCP trophy language"
                };
                topActions.Children.Add(langCombo);
            }
            topActions.Children.Add(saveIconsBtn);
            topActions.Children.Add(exportTxtBtn);
            DockPanel.SetDock(topActions, Dock.Right);
            topDock.Children.Add(topActions);

            var summaryTitle = new TextBlock
            {
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                Foreground = _textBrush,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            void UpdateSummaryHeader()
            {
                var iconPart = currentTr.IconCount > 0 ? $" · icons {currentTr.IconCount}/{currentTr.Total}" : "";
                summaryTitle.Text = $"{currentTr.Total} {(zh ? "个奖杯" : "trophies")} ({currentTr.Format ?? "TRP"}){(string.IsNullOrWhiteSpace(currentTr.NpCommId) ? "" : " — " + currentTr.NpCommId)}{iconPart}";
            }
            UpdateSummaryHeader();
            topDock.Children.Add(summaryTitle);
            topBorder.Child = topDock;
            Grid.SetRow(topBorder, 0);
            root.Children.Add(topBorder);

            // 2. 搜索 + 等级筛选胶囊栏
            var filterDock = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var gradeBar = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            string activeGrade = "";
            var gradeBtns = new Dictionary<string, Button>();
            Action applyTrophyFilter = null;

            void AddGradeBtn(string gradeKey, string text)
            {
                var b = CreateRoundedButton(
                    new TextBlock { Text = text, FontSize = 11, Foreground = _textBrush },
                    6, _pillBrush, _borderBrush, new Thickness(7, 3, 7, 3), new Thickness(4, 0, 0, 0));
                b.Click += (_, _) =>
                {
                    activeGrade = activeGrade == gradeKey ? "" : gradeKey;
                    foreach (var kv in gradeBtns)
                        kv.Value.BorderBrush = kv.Key == activeGrade ? _techBrush : _borderBrush;
                    applyTrophyFilter?.Invoke();
                };
                gradeBtns[gradeKey] = b;
                gradeBar.Children.Add(b);
            }
            AddGradeBtn("", zh ? "全部" : "All");
            if (currentTr.Platinum > 0) AddGradeBtn("Platinum", $"🏆 {currentTr.Platinum}");
            if (currentTr.Gold > 0) AddGradeBtn("Gold", $"🥇 {currentTr.Gold}");
            if (currentTr.Silver > 0) AddGradeBtn("Silver", $"🥈 {currentTr.Silver}");
            if (currentTr.Bronze > 0) AddGradeBtn("Bronze", $"🥉 {currentTr.Bronze}");
            gradeBtns[""].BorderBrush = _techBrush;

            DockPanel.SetDock(gradeBar, Dock.Right);
            filterDock.Children.Add(gradeBar);

            var filterBox = CreateFilterBox(zh ? "搜索奖杯名称或解锁条件…" : "Filter trophies...");
            filterBox.Margin = new Thickness(0, 0, 6, 0);
            filterDock.Children.Add(filterBox);
            Grid.SetRow(filterDock, 1);
            root.Children.Add(filterDock);

            // 3. 双栏主体：左侧奖杯分组列表 + 右侧高清封面与选中奖杯大图（对标 PKG Viewer）
            var split = new Grid();
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(10) });
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(226) });

            var listHost = new StackPanel();
            var listScroll = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = listHost
            };
            var listFrame = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(6),
                Child = listScroll
            };
            Grid.SetColumn(listFrame, 0);
            split.Children.Add(listFrame);

            // 右侧高清预览面板
            var previewBorder = new Border
            {
                Background = _pillBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(10)
            };
            var previewStack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Stretch };

            var groupCoverImg = new Image { Width = 112, Height = 112, Stretch = Stretch.UniformToFill };
            var groupCoverFrame = new Border
            {
                Width = 112,
                Height = 112,
                CornerRadius = new CornerRadius(10),
                ClipToBounds = true,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 10),
                Child = groupCoverImg
            };
            var grpBmp = DecodeBase64Image(currentTr.GroupIconBase64);
            if (grpBmp != null) groupCoverImg.Source = grpBmp;
            else groupCoverFrame.Visibility = Visibility.Collapsed;
            previewStack.Children.Add(groupCoverFrame);

            var selIconImg = new Image { Width = 136, Height = 136, Stretch = Stretch.Uniform };
            var selIconFrame = new Border
            {
                Width = 144,
                Height = 144,
                CornerRadius = new CornerRadius(12),
                Background = _cardBrush,
                BorderBrush = _borderBrush,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(4),
                HorizontalAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 8),
                Child = selIconImg
            };
            previewStack.Children.Add(selIconFrame);

            var selTitleTb = new TextBlock
            {
                FontSize = 13,
                FontWeight = FontWeights.Bold,
                Foreground = _textBrush,
                TextAlignment = TextAlignment.Center,
                TextWrapping = TextWrapping.Wrap,
                Margin = new Thickness(0, 0, 0, 3)
            };
            var selMetaTb = new TextBlock
            {
                FontFamily = new FontFamily("Consolas"),
                FontSize = 11,
                Foreground = _mutedBrush,
                TextAlignment = TextAlignment.Center,
                Margin = new Thickness(0, 0, 0, 6)
            };
            var selDetailTb = new TextBlock
            {
                FontSize = 11.5,
                Foreground = _mutedBrush,
                TextAlignment = TextAlignment.Center,
                TextWrapping = TextWrapping.Wrap,
                Margin = new Thickness(0, 0, 0, 10)
            };
            previewStack.Children.Add(selTitleTb);
            previewStack.Children.Add(selMetaTb);
            previewStack.Children.Add(selDetailTb);

            TrophyItem selectedTrophy = null;
            var selBtnBar = new WrapPanel { HorizontalAlignment = HorizontalAlignment.Center };
            var saveOneIconBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "⬇ 保存图标" : "⬇ Save Icon", FontSize = 11, Foreground = _textBrush },
                6, _cardBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(0, 0, 6, 4));
            saveOneIconBtn.Click += (_, _) =>
            {
                if (selectedTrophy == null || string.IsNullOrWhiteSpace(selectedTrophy.IconBase64)) return;
                var dlg = new SaveFileDialog
                {
                    Title = zh ? "保存奖杯图标" : "Save Trophy Icon",
                    FileName = $"trop{selectedTrophy.Id}.png",
                    Filter = "PNG Image|*.png"
                };
                if (dlg.ShowDialog() != true) return;
                try
                {
                    File.WriteAllBytes(dlg.FileName, Convert.FromBase64String(selectedTrophy.IconBase64));
                    setStatus(zh ? $"✓ 已保存 {Path.GetFileName(dlg.FileName)}" : $"✓ Saved {Path.GetFileName(dlg.FileName)}");
                }
                catch { }
            };
            var copyTrLbl = new TextBlock { Text = zh ? "📋 复制" : "📋 Copy", FontSize = 11, Foreground = _textBrush };
            var copyTrBtn = CreateRoundedButton(copyTrLbl, 6, _cardBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(0, 0, 0, 4));
            copyTrBtn.Click += (_, _) =>
            {
                if (selectedTrophy == null) return;
                try
                {
                    Clipboard.SetText($"#{selectedTrophy.Id} [{selectedTrophy.Grade}] {selectedTrophy.Name}\n{selectedTrophy.Detail ?? ""}".Trim());
                    copyTrLbl.Text = "✓";
                }
                catch { }
            };
            selBtnBar.Children.Add(saveOneIconBtn);
            selBtnBar.Children.Add(copyTrBtn);
            previewStack.Children.Add(selBtnBar);

            previewBorder.Child = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = previewStack
            };
            Grid.SetColumn(previewBorder, 2);
            split.Children.Add(previewBorder);

            var rowRecords = new List<FilterRowRec>();
            Border selectedRowBorder = null;

            void SelectTrophy(TrophyItem item, Border rowBorder)
            {
                if (selectedRowBorder != null)
                    selectedRowBorder.Background = _cardBrush;
                selectedRowBorder = rowBorder;
                if (rowBorder != null)
                    rowBorder.Background = RowSelectedBrush;

                selectedTrophy = item;
                copyTrLbl.Text = zh ? "📋 复制" : "📋 Copy";
                var bmp = DecodeBase64Image(item.IconBase64);
                selIconImg.Source = bmp;
                selIconFrame.Visibility = bmp != null ? Visibility.Visible : Visibility.Collapsed;
                saveOneIconBtn.IsEnabled = bmp != null;
                selTitleTb.Text = item.Name + (item.Hidden ? (zh ? " [隐藏]" : " [Hidden]") : "");
                var grpTxt = string.IsNullOrWhiteSpace(item.GroupName) ? "" : $" · {item.GroupName}";
                selMetaTb.Text = $"#{item.Id} · {item.Grade}{grpTxt}";
                selDetailTb.Text = item.Detail ?? "";
            }

            void RebuildTrophyRows()
            {
                listHost.Children.Clear();
                rowRecords.Clear();
                selectedRowBorder = null;

                var groups = new List<TrophyGroupBucket>();
                foreach (var it in currentTr.Items ?? new List<TrophyItem>())
                {
                    var gid = string.IsNullOrWhiteSpace(it.GroupId) ? "0000" : it.GroupId;
                    var gname = !string.IsNullOrWhiteSpace(it.GroupName)
                        ? it.GroupName
                        : (gid == "0000" ? (info.AppName ?? (zh ? "游戏本体" : "Base Game")) : $"DLC #{gid}");
                    var existing = groups.FirstOrDefault(g => g.GroupId == gid);
                    if (existing == null)
                    {
                        existing = new TrophyGroupBucket { GroupId = gid, GroupName = gname };
                        groups.Add(existing);
                    }
                    existing.Items.Add(it);
                }

                bool multiGroup = groups.Count > 1;
                Border firstRowBorder = null;
                TrophyItem firstItem = null;

                foreach (var g in groups)
                {
                    StackPanel targetPanel;
                    Expander ownerExp = null;
                    if (multiGroup)
                    {
                        var hdr = new TextBlock
                        {
                            Text = $"{g.GroupName}  ({g.Items.Count})",
                            FontSize = 11.5,
                            FontWeight = FontWeights.Bold,
                            Foreground = _textBrush
                        };
                        ownerExp = new Expander
                        {
                            Header = hdr,
                            IsExpanded = true,
                            Foreground = _textBrush,
                            Margin = new Thickness(0, 0, 0, 6)
                        };
                        targetPanel = new StackPanel { Margin = new Thickness(0, 4, 0, 2) };
                        ownerExp.Content = targetPanel;
                        listHost.Children.Add(ownerExp);
                    }
                    else
                    {
                        targetPanel = listHost;
                    }

                    foreach (var item in g.Items)
                    {
                        var rowBorder = new Border
                        {
                            Background = _cardBrush,
                            BorderBrush = _borderBrush,
                            BorderThickness = new Thickness(1),
                            CornerRadius = new CornerRadius(7),
                            Padding = new Thickness(7, 5, 7, 5),
                            Margin = new Thickness(0, 0, 0, 4),
                            Cursor = Cursors.Hand
                        };
                        var dock = new DockPanel();
                        var iconBmp = DecodeBase64Image(item.IconBase64);
                        if (iconBmp != null)
                        {
                            var im = new Image { Source = iconBmp, Width = 34, Height = 34, Margin = new Thickness(0, 0, 9, 0) };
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

                        var infoSp = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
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
                                FontSize = 11,
                                Foreground = _mutedBrush,
                                TextWrapping = TextWrapping.Wrap
                            });
                        }
                        dock.Children.Add(infoSp);
                        rowBorder.Child = dock;

                        var captured = item;
                        rowBorder.MouseLeftButtonUp += (_, _) => SelectTrophy(captured, rowBorder);
                        var tag = $"{item.Id} {item.Grade} {item.Name} {item.Detail ?? ""} {g.GroupName}".ToLowerInvariant();
                        rowRecords.Add(new FilterRowRec { Row = rowBorder, OwnerExp = ownerExp, Tag = tag, Grade = item.Grade ?? "Bronze" });
                        targetPanel.Children.Add(rowBorder);

                        if (firstItem == null)
                        {
                            firstItem = item;
                            firstRowBorder = rowBorder;
                        }
                    }
                }

                if (firstItem != null)
                    SelectTrophy(firstItem, firstRowBorder);
                applyTrophyFilter?.Invoke();
            }

            applyTrophyFilter = () =>
            {
                var q = (filterBox.Text ?? "").Trim().ToLowerInvariant();
                var expHits = new Dictionary<Expander, int>();
                foreach (var rec in rowRecords)
                {
                    bool okQ = string.IsNullOrEmpty(q) || rec.Tag.Contains(q);
                    bool okG = string.IsNullOrEmpty(activeGrade) || string.Equals(rec.Grade, activeGrade, StringComparison.OrdinalIgnoreCase);
                    bool ok = okQ && okG;
                    rec.Row.Visibility = ok ? Visibility.Visible : Visibility.Collapsed;
                    if (rec.OwnerExp != null)
                    {
                        if (!expHits.ContainsKey(rec.OwnerExp)) expHits[rec.OwnerExp] = 0;
                        if (ok) expHits[rec.OwnerExp]++;
                    }
                }
                foreach (var kv in expHits)
                {
                    kv.Key.Visibility = (string.IsNullOrEmpty(q) && string.IsNullOrEmpty(activeGrade)) || kv.Value > 0
                        ? Visibility.Visible
                        : Visibility.Collapsed;
                    if ((!string.IsNullOrEmpty(q) || !string.IsNullOrEmpty(activeGrade)) && kv.Value > 0)
                        kv.Key.IsExpanded = true;
                }
            };

            filterBox.TextChanged += (_, _) => applyTrophyFilter();

            if (langCombo != null)
            {
                langCombo.SelectionChanged += (_, _) =>
                {
                    var picked = langCombo.SelectedItem as string;
                    if (string.IsNullOrWhiteSpace(picked) || string.Equals(picked, currentTr.SelectedLanguage, StringComparison.OrdinalIgnoreCase))
                        return;
                    langCombo.IsEnabled = false;
                    setStatus(zh ? $"正在切换奖杯语言至 {picked}…" : $"Switching trophy language to {picked}…");
                    Task.Run(() =>
                    {
                        var updated = PsPkgHelper.SwitchUcpTrophyLanguage(pkgPath, picked);
                        Dispatcher.Invoke(() =>
                        {
                            langCombo.IsEnabled = true;
                            if (updated != null && updated.Total > 0)
                            {
                                currentTr = updated;
                                UpdateSummaryHeader();
                                RebuildTrophyRows();
                                setStatus(zh ? $"✓ 已切换奖杯语言：{picked}" : $"✓ Switched language: {picked}");
                            }
                        });
                    });
                };
            }

            RebuildTrophyRows();

            Grid.SetRow(split, 2);
            root.Children.Add(split);
            return root;
        }

        // ==================== Tab 5: 参数 Details（按前缀自动折叠分组） ====================

        private UIElement BuildGameDetailsTab(GamePackageInfo game, bool zh)
        {
            var root = new Grid();
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

            var toolDock = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var foldBar = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            var expanders = new List<Expander>();

            var expAllBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "全部展开" : "Expand all", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(6, 0, 0, 0));
            expAllBtn.Click += (_, _) => { foreach (var ex in expanders) ex.IsExpanded = true; };
            var colAllBtn = CreateRoundedButton(
                new TextBlock { Text = zh ? "全部折叠" : "Collapse all", FontSize = 11, Foreground = _textBrush },
                6, _pillBrush, _borderBrush, new Thickness(8, 3, 8, 3), new Thickness(4, 0, 0, 0));
            colAllBtn.Click += (_, _) => { foreach (var ex in expanders) ex.IsExpanded = false; };
            foldBar.Children.Add(expAllBtn);
            foldBar.Children.Add(colAllBtn);
            DockPanel.SetDock(foldBar, Dock.Right);
            toolDock.Children.Add(foldBar);

            var filter = CreateFilterBox(zh ? "搜索原始参数键名或值…" : "Filter raw parameters...");
            filter.Margin = new Thickness(0);
            toolDock.Children.Add(filter);
            Grid.SetRow(toolDock, 0);
            root.Children.Add(toolDock);

            // 按点号前缀分组（General 优先展开，ageLevel 等超长组默认折叠）
            var groupMap = new SortedDictionary<string, List<KeyValueItem>>(StringComparer.OrdinalIgnoreCase);
            foreach (var kv in game.RawParams)
            {
                var k = kv.Key ?? "";
                int dot = k.IndexOf('.');
                string grp = dot > 0 ? k.Substring(0, dot) : "General";
                if (!groupMap.TryGetValue(grp, out var list))
                {
                    list = new List<KeyValueItem>();
                    groupMap[grp] = list;
                }
                list.Add(kv);
            }

            var listHost = new StackPanel();
            var allRows = new List<FilterRowRec>();

            void AddParamGroup(string grpName, List<KeyValueItem> items, bool defaultOpen)
            {
                var border = new Border
                {
                    Background = _pillBrush,
                    BorderBrush = _borderBrush,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(8),
                    Padding = new Thickness(8, 5, 8, 5),
                    Margin = new Thickness(0, 0, 0, 7)
                };
                var exp = new Expander
                {
                    Header = new TextBlock
                    {
                        Text = $"{grpName}  ({items.Count})",
                        FontSize = 11.5,
                        FontWeight = FontWeights.Bold,
                        Foreground = _textBrush
                    },
                    IsExpanded = defaultOpen,
                    Foreground = _textBrush
                };
                var body = new StackPanel { Margin = new Thickness(2, 6, 2, 2) };
                foreach (var kv in items)
                {
                    var row = new Grid { Margin = new Thickness(0, 2, 0, 2) };
                    row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(185) });
                    row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

                    var kTb = new TextBlock
                    {
                        Text = kv.Key,
                        FontFamily = new FontFamily("Consolas"),
                        FontSize = 11.5,
                        Foreground = _mutedBrush,
                        Margin = new Thickness(0, 2, 8, 2),
                        TextWrapping = TextWrapping.Wrap
                    };
                    var vTb = new TextBox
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
                    Grid.SetColumn(kTb, 0);
                    Grid.SetColumn(vTb, 1);
                    row.Children.Add(kTb);
                    row.Children.Add(vTb);
                    body.Children.Add(row);
                    allRows.Add(new FilterRowRec { Row = row, OwnerExp = exp, Tag = $"{kv.Key} {kv.Value}".ToLowerInvariant() });
                }
                exp.Content = body;
                border.Child = exp;
                expanders.Add(exp);
                listHost.Children.Add(border);
            }

            if (groupMap.TryGetValue("General", out var genItems))
            {
                AddParamGroup("General", genItems, true);
                groupMap.Remove("General");
            }
            foreach (var kv in groupMap)
            {
                bool defaultOpen = kv.Value.Count <= 15 && !string.Equals(kv.Key, "ageLevel", StringComparison.OrdinalIgnoreCase);
                AddParamGroup(kv.Key, kv.Value, defaultOpen);
            }

            filter.TextChanged += (_, _) =>
            {
                var q = (filter.Text ?? "").Trim().ToLowerInvariant();
                var expHits = new Dictionary<Expander, int>();
                foreach (var r in allRows)
                {
                    bool ok = string.IsNullOrEmpty(q) || r.Tag.Contains(q);
                    r.Row.Visibility = ok ? Visibility.Visible : Visibility.Collapsed;
                    if (!expHits.ContainsKey(r.OwnerExp)) expHits[r.OwnerExp] = 0;
                    if (ok) expHits[r.OwnerExp]++;
                }
                foreach (var kv in expHits)
                {
                    var parentCard = kv.Key.Parent as FrameworkElement;
                    bool show = string.IsNullOrEmpty(q) || kv.Value > 0;
                    if (parentCard != null) parentCard.Visibility = show ? Visibility.Visible : Visibility.Collapsed;
                    if (!string.IsNullOrEmpty(q) && kv.Value > 0)
                        kv.Key.IsExpanded = true;
                }
            };

            var scroll = new ScrollViewer
            {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Content = listHost
            };
            Grid.SetRow(scroll, 1);
            root.Children.Add(scroll);
            return root;
        }

        // ==================== 通用导出动作与样式辅助 ====================

        private void TriggerSaveSingleImage(string pkgPath, GameMediaImage img, bool zh, Action<string> setStatus)
        {
            if (img == null) return;
            var fname = Path.GetFileName(img.Name ?? "artwork.png");
            var dlg = new SaveFileDialog
            {
                Title = zh ? "保存图片" : "Save Image",
                FileName = fname,
                Filter = "PNG Image|*.png|JPEG Image|*.jpg;*.jpeg|All Files|*.*"
            };
            if (dlg.ShowDialog() != true) return;
            var dest = dlg.FileName;
            setStatus(zh ? $"正在导出 {fname}…" : $"Saving {fname}…");
            Task.Run(() =>
            {
                bool ok = PsPkgHelper.ExportSingleImage(pkgPath, img, dest);
                Dispatcher.Invoke(() =>
                {
                    if (ok)
                    {
                        var len = new FileInfo(dest).Length;
                        setStatus(zh ? $"✓ 已保存原图 {Path.GetFileName(dest)} ({PsPkgHelper.FormatBytes(len)})" : $"✓ Saved {Path.GetFileName(dest)} ({PsPkgHelper.FormatBytes(len)})");
                    }
                    else
                    {
                        setStatus(zh ? $"保存失败：{fname}" : $"Save failed: {fname}");
                    }
                });
            });
        }

        private void TriggerExportAllImages(string pkgPath, GamePackageInfo game, bool zh, Action<string> setStatus)
        {
            var folder = PsPkgHelper.PickFolder(Window.GetWindow(this), zh ? "选择导出全部图片的文件夹" : "Choose folder to export images");
            if (string.IsNullOrWhiteSpace(folder)) return;
            setStatus(zh ? "正在导出全部原图…" : "Exporting all images…");
            Task.Run(() =>
            {
                int count = PsPkgHelper.ExportAllImages(pkgPath, game, folder);
                Dispatcher.Invoke(() =>
                {
                    setStatus(zh ? $"✓ 已导出 {count} 张图片至 {folder}" : $"✓ Exported {count} images to {folder}");
                });
            });
        }

        private void TriggerExportTrophyIcons(string pkgPath, TrophySummary trophies, bool zh, Action<string> setStatus)
        {
            var folder = PsPkgHelper.PickFolder(Window.GetWindow(this), zh ? "选择导出奖杯图标的文件夹" : "Choose folder to save trophy icons");
            if (string.IsNullOrWhiteSpace(folder)) return;
            setStatus(zh ? "正在导出奖杯高清图标…" : "Saving trophy icons…");
            Task.Run(() =>
            {
                int count = PsPkgHelper.ExportAllTrophyIcons(pkgPath, trophies, folder);
                Dispatcher.Invoke(() =>
                {
                    setStatus(zh ? $"✓ 已导出 {count} 个奖杯图标至 {folder}" : $"✓ Saved {count} trophy icons to {folder}");
                });
            });
        }

        /// <summary>
        /// 构建与当前浅/深色主题完全协调的左侧封面栏摘要胶囊
        /// </summary>
        private Border BuildUnifiedCoverPill(string text) => new Border
        {
            Background = CoverPillBgBrush,
            BorderBrush = _borderBrush,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(6),
            Padding = new Thickness(7, 2, 7, 2),
            Margin = new Thickness(0, 0, 6, 4),
            SnapsToDevicePixels = true,
            Child = new TextBlock { Text = text, Foreground = _textBrush, FontSize = 11, FontWeight = FontWeights.SemiBold }
        };

        /// <summary>
        /// 将 Base64 PNG/JPEG 数据解码为冻结的 WPF BitmapImage（及时释放内存流）
        /// </summary>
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
