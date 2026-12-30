using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Runtime.Serialization.Json;
using System.Text;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Xml.Linq;

namespace QuickLook.Plugin.AppLook
{
    /// <summary>
    /// PlayStation PKG (PS4 CNT / PS5 FIH &amp; LIH) 与解包目录的轻量随机寻址增强器：
    /// - 毫秒级按偏移读取单个文件用于在线预览与原始提取（不加载整包，支持 50GB~100GB+ PS5 PKG）
    /// - 原生解析 PS5 UCP v1（0x60 偏移表 + tropconf.json + 多语言 tropmeta_&lt;lang&gt;.json + 分组封面与全量高清图标）
    /// - 支持实时切换奖杯语言、原图导出全部 4K 媒体图片与批量导出高清奖杯图标
    /// - 兼容旧版与新版 applook_core.dll，确保在本地或新核心下体验完全一致
    /// </summary>
    internal static class PsPkgHelper
    {
        private const long MaxMediaReadBytes = 32L * 1024 * 1024;
        private const long MaxTrophyReadBytes = 64L * 1024 * 1024;
        private const long MaxExtractBytes = 64L * 1024 * 1024;

        internal sealed class CntEntry
        {
            public uint Id;
            public uint NameOff;
            public long Offset;
            public long Size;
            public string Name;
            public bool IsSystem;
        }

        internal sealed class UcpEntry
        {
            public string Name;
            public long Offset;
            public long Size;
        }

        private sealed class ConfTrophyRec
        {
            public int IdNum;
            public string IdStr;
            public string Grade;
            public bool Hidden;
            public string GroupId;
        }

        private sealed class MetaTrophyRec
        {
            public string Name;
            public string Detail;
        }

        private sealed class ImageDecodeWork
        {
            public string Name;
            public byte[] Raw;
            public GameMediaImage Result;
        }

        private sealed class TrophyIconWork
        {
            public int IdNum;
            public byte[] Raw;
            public string Base64;
        }

        /// <summary>
        /// 对已解析的 PackageInfo 执行 PS4/PS5 PKG 毫秒级增强（补全 4K 图片、PS5 UCP 奖杯、条目 ID/偏移、DDS 头与构建日期）
        /// </summary>
        public static void EnrichIfNeeded(string path, PackageInfo info)
        {
            if (info == null || info.Game == null || string.IsNullOrWhiteSpace(path))
                return;
            if (string.IsNullOrWhiteSpace(info.FilePath))
                info.FilePath = path;

            if (!File.Exists(path))
                return;

            try
            {
                using var fs = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                var entries = ReadCntEntries(fs);
                if (entries == null || entries.Count == 0)
                    return;

                var game = info.Game;

                // 1. 补全 / 升级文件清单（保留完整 EntryId / Offset / IsSystem / DDS 分辨率与友好系统名）
                var newFiles = new List<GameEntryInfo>(entries.Count);
                foreach (var e in entries)
                {
                    if (string.IsNullOrEmpty(e.Name) && e.Size == 0) continue;
                    var disp = string.IsNullOrEmpty(e.Name) ? $"entry_0x{e.Id:x4}" : e.Name;
                    var lower = disp.ToLowerInvariant();
                    string codec = lower.EndsWith(".dds", StringComparison.Ordinal)
                        ? (InspectDdsCodec(fs, e.Offset, e.Size) ?? "DDS")
                        : InferCodec(lower);
                    newFiles.Add(new GameEntryInfo
                    {
                        Path = disp,
                        Size = e.Size,
                        SizeHuman = FormatBytes(e.Size),
                        Codec = codec,
                        EntryId = e.Id,
                        Offset = e.Offset,
                        IsSystem = e.IsSystem
                    });
                }
                if (newFiles.Count > 0)
                {
                    game.Files = newFiles;
                    game.EntryCount = newFiles.Count;
                }

                // 2. 补全 PS5 param.json 中的 pubtools.creationDate（构建日期）
                if (string.IsNullOrWhiteSpace(game.BuildDate))
                {
                    var pj = entries.FirstOrDefault(e =>
                        string.Equals(e.Name, "param.json", StringComparison.OrdinalIgnoreCase) || e.Id == 0x2000);
                    if (pj != null && pj.Size > 0 && pj.Size <= 1024 * 1024)
                    {
                        var raw = ReadRange(fs, pj.Offset, pj.Size);
                        if (raw != null)
                        {
                            var bdate = ExtractCreationDateFromParamJson(raw);
                            if (!string.IsNullOrWhiteSpace(bdate))
                                game.BuildDate = bdate;
                        }
                    }
                }

                // 3. 补全 4K 媒体图片（超过旧核心 8MB 限制的 pic0.png / pic1.png / pic2.png）并补充原始体积元数据
                game.MediaImages ??= new List<GameMediaImage>();
                var existingByName = new Dictionary<string, GameMediaImage>(StringComparer.OrdinalIgnoreCase);
                foreach (var m in game.MediaImages)
                {
                    if (!string.IsNullOrWhiteSpace(m?.Name))
                        existingByName[m.Name] = m;
                }

                var imgEntries = entries
                    .Where(e =>
                    {
                        var l = (e.Name ?? "").ToLowerInvariant();
                        return (l.EndsWith(".png", StringComparison.Ordinal)
                                || l.EndsWith(".jpg", StringComparison.Ordinal)
                                || l.EndsWith(".jpeg", StringComparison.Ordinal))
                               && e.Size > 64 && e.Size <= MaxMediaReadBytes;
                    })
                    .OrderBy(e => MediaSortRank(e.Name))
                    .Take(16)
                    .ToList();

                var imgWork = new List<ImageDecodeWork>();
                foreach (var ie in imgEntries)
                {
                    if (existingByName.TryGetValue(ie.Name, out var exist))
                    {
                        if (!exist.Size.HasValue)
                        {
                            exist.Size = ie.Size;
                            exist.SizeHuman = FormatBytes(ie.Size);
                        }
                        continue;
                    }
                    var raw = ReadRange(fs, ie.Offset, ie.Size);
                    if (raw != null)
                        imgWork.Add(new ImageDecodeWork { Name = ie.Name, Raw = raw });
                }
                if (imgWork.Count > 0)
                {
                    System.Threading.Tasks.Parallel.ForEach(imgWork, w =>
                    {
                        w.Result = EncodeMediaPreview(w.Name, w.Raw, 1024);
                    });
                    foreach (var w in imgWork)
                    {
                        if (w.Result == null) continue;
                        game.MediaImages.Add(w.Result);
                        existingByName[w.Name] = w.Result;
                        var l = w.Name.ToLowerInvariant();
                        if (string.IsNullOrWhiteSpace(game.BackgroundPngBase64)
                            && (l.Contains("pic1") || l.Contains("pic0") || l.Contains("pic2")))
                        {
                            game.BackgroundPngBase64 = w.Result.PngBase64;
                        }
                    }
                }
                game.MediaImages = game.MediaImages
                    .OrderBy(m => MediaSortRank(m.Name))
                    .ToList();

                // 4. 补全 PS5 UCP v1 奖杯（避开 uds/uds00.ucp，优先 trophy*.ucp）
                bool needTrophies = game.Trophies == null
                    || game.Trophies.Total <= 0
                    || game.Trophies.Items == null
                    || game.Trophies.Items.Count == 0
                    || string.IsNullOrWhiteSpace(game.Trophies.GroupIconBase64)
                    || game.Trophies.Languages == null
                    || game.Trophies.Languages.Count == 0;

                if (needTrophies)
                {
                    var ucpEntry = FindTrophyUcpEntry(entries);
                    if (ucpEntry != null && ucpEntry.Size > 0 && ucpEntry.Size <= MaxTrophyReadBytes)
                    {
                        var preferredLang = PreferredTrophyLanguage();
                        var parsed = ParseUcpTrophies(fs, ucpEntry.Offset, ucpEntry.Size, preferredLang);
                        if (parsed != null && parsed.Total > 0)
                        {
                            game.Trophies = parsed;
                        }
                    }
                }
            }
            catch
            {
                // 增强失败不影响已有核心数据渲染
            }
        }

        /// <summary>
        /// 在线切换 PS5 UCP 奖杯展示语言（如 zh-Hans / zh-Hant / en-US / ja-JP / de-DE）
        /// </summary>
        public static TrophySummary SwitchUcpTrophyLanguage(string pkgPath, string langTag)
        {
            if (string.IsNullOrWhiteSpace(pkgPath) || !File.Exists(pkgPath))
                return null;
            try
            {
                using var fs = new FileStream(pkgPath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                var entries = ReadCntEntries(fs);
                var ucpEntry = FindTrophyUcpEntry(entries);
                if (ucpEntry == null || ucpEntry.Size <= 0 || ucpEntry.Size > MaxTrophyReadBytes)
                    return null;
                return ParseUcpTrophies(fs, ucpEntry.Offset, ucpEntry.Size, langTag);
            }
            catch
            {
                return null;
            }
        }

        /// <summary>
        /// 按需读取包内任意条目的原始字节（支持 PS4/PS5 PKG 偏移直读与解包目录相对路径读取；allowTruncate=true 时仅读头部用于二进制十六进制预览）
        /// </summary>
        public static byte[] ReadEntryBytes(string packagePath, GameEntryInfo entry, long maxBytes = MaxExtractBytes, bool allowTruncate = false)
        {
            if (string.IsNullOrWhiteSpace(packagePath) || entry == null || maxBytes <= 0)
                return null;

            // 解包游戏目录直接读磁盘文件
            if (Directory.Exists(packagePath))
            {
                var rel = (entry.Path ?? "").Replace('/', Path.DirectorySeparatorChar);
                var full = Path.Combine(packagePath, rel);
                if (File.Exists(full))
                {
                    var fi = new FileInfo(full);
                    if (fi.Length <= 0) return null;
                    if (!allowTruncate && fi.Length > maxBytes) return null;
                    using var dfs = new FileStream(full, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                    return ReadRange(dfs, 0, Math.Min(fi.Length, maxBytes));
                }
                return null;
            }

            if (!File.Exists(packagePath))
                return null;

            try
            {
                using var fs = new FileStream(packagePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                if (entry.Offset.HasValue && entry.Size > 0 && (allowTruncate || entry.Size <= maxBytes))
                {
                    return ReadRange(fs, entry.Offset.Value, Math.Min(entry.Size, maxBytes));
                }
                var entries = ReadCntEntries(fs);
                if (entries != null)
                {
                    var hit = entries.FirstOrDefault(e =>
                        string.Equals(e.Name, entry.Path, StringComparison.OrdinalIgnoreCase)
                        || (entry.EntryId.HasValue && e.Id == entry.EntryId.Value));
                    if (hit != null && hit.Size > 0 && (allowTruncate || hit.Size <= maxBytes))
                        return ReadRange(fs, hit.Offset, Math.Min(hit.Size, maxBytes));
                }
            }
            catch { }

            return null;
        }

        /// <summary>
        /// 导出单张媒体原图（PS4/PS5 PKG 直读原始未缩放 PNG；其余格式写出已解码 PNG）
        /// </summary>
        public static bool ExportSingleImage(string packagePath, GameMediaImage img, string destFile)
        {
            if (img == null || string.IsNullOrWhiteSpace(destFile))
                return false;

            byte[] raw = TryReadRawImageByName(packagePath, img.Name);
            if (raw == null && !string.IsNullOrWhiteSpace(img.PngBase64))
            {
                try { raw = Convert.FromBase64String(img.PngBase64); } catch { }
            }
            if (raw == null || raw.Length == 0)
                return false;

            File.WriteAllBytes(destFile, raw);
            return true;
        }

        /// <summary>
        /// 批量导出全部媒体图片到目标文件夹（优先导出原始全分辨率文件），返回成功数量
        /// </summary>
        public static int ExportAllImages(string packagePath, GamePackageInfo game, string outDir)
        {
            if (game?.MediaImages == null || game.MediaImages.Count == 0 || string.IsNullOrWhiteSpace(outDir))
                return 0;

            Directory.CreateDirectory(outDir);
            int count = 0;
            foreach (var img in game.MediaImages)
            {
                var safeName = SanitizeFileName(Path.GetFileName(img.Name ?? $"image_{count}.png"));
                if (string.IsNullOrWhiteSpace(safeName)) safeName = $"image_{count}.png";
                var dest = Path.Combine(outDir, safeName);
                if (ExportSingleImage(packagePath, img, dest))
                    count++;
            }
            return count;
        }

        /// <summary>
        /// 批量导出全部原始高清奖杯图标（含封面 icon0 与 DLC 分组图 grXXXX），返回成功数量
        /// </summary>
        public static int ExportAllTrophyIcons(string packagePath, TrophySummary trophies, string outDir)
        {
            if (string.IsNullOrWhiteSpace(outDir))
                return 0;
            Directory.CreateDirectory(outDir);
            int exported = 0;

            // 1. 优先从 PS5 UCP / PS4 TRP 直接导出原始全分辨率 PNG
            if (!string.IsNullOrWhiteSpace(packagePath) && File.Exists(packagePath))
            {
                try
                {
                    using var fs = new FileStream(packagePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                    var entries = ReadCntEntries(fs);
                    var ucpEntry = FindTrophyUcpEntry(entries);
                    if (ucpEntry != null && ucpEntry.Size > 0 && ucpEntry.Size <= MaxTrophyReadBytes)
                    {
                        var ucpFiles = ParseUcpEntries(fs, ucpEntry.Offset, ucpEntry.Size);
                        foreach (var uf in ucpFiles)
                        {
                            if (!uf.Name.EndsWith(".png", StringComparison.OrdinalIgnoreCase) || uf.Size <= 32)
                                continue;
                            var raw = ReadRange(fs, ucpEntry.Offset + uf.Offset, uf.Size);
                            if (raw == null) continue;
                            var safe = SanitizeFileName(Path.GetFileName(uf.Name));
                            if (string.IsNullOrWhiteSpace(safe)) continue;
                            File.WriteAllBytes(Path.Combine(outDir, safe), raw);
                            exported++;
                        }
                        if (exported > 0)
                            return exported;
                    }
                }
                catch { }
            }

            // 2. 兜底：导出内存模型中已解码的 Base64 图标
            if (trophies != null)
            {
                if (!string.IsNullOrWhiteSpace(trophies.GroupIconBase64))
                {
                    try
                    {
                        File.WriteAllBytes(Path.Combine(outDir, "icon0.png"), Convert.FromBase64String(trophies.GroupIconBase64));
                        exported++;
                    }
                    catch { }
                }
                if (trophies.Items != null)
                {
                    foreach (var item in trophies.Items)
                    {
                        if (string.IsNullOrWhiteSpace(item.IconBase64)) continue;
                        try
                        {
                            var safeId = SanitizeFileName(item.Id ?? exported.ToString("D4", CultureInfo.InvariantCulture));
                            File.WriteAllBytes(Path.Combine(outDir, $"trop{safeId}.png"), Convert.FromBase64String(item.IconBase64));
                            exported++;
                        }
                        catch { }
                    }
                }
            }
            return exported;
        }

        /// <summary>
        /// 导出奖杯清单为易读文本或 JSON
        /// </summary>
        public static string BuildTrophyListText(PackageInfo info, TrophySummary tr)
        {
            var sb = new StringBuilder();
            sb.AppendLine($"{info?.AppName ?? info?.FileName} — Trophies ({tr.Total})");
            if (!string.IsNullOrWhiteSpace(tr.NpCommId))
                sb.AppendLine($"NP Comm ID: {tr.NpCommId}  |  Format: {tr.Format ?? "-"}  |  Lang: {tr.SelectedLanguage ?? "-"}");
            sb.AppendLine($"Platinum: {tr.Platinum}  Gold: {tr.Gold}  Silver: {tr.Silver}  Bronze: {tr.Bronze}");
            sb.AppendLine(new string('=', 72));
            if (tr.Items != null)
            {
                string lastGroup = null;
                foreach (var it in tr.Items)
                {
                    var grp = it.GroupName ?? it.GroupId;
                    if (!string.IsNullOrWhiteSpace(grp) && grp != lastGroup)
                    {
                        sb.AppendLine();
                        sb.AppendLine($"[{grp}]");
                        lastGroup = grp;
                    }
                    var hid = it.Hidden ? " [Hidden]" : "";
                    sb.AppendLine($"#{it.Id}  [{it.Grade,-8}]  {it.Name}{hid}");
                    if (!string.IsNullOrWhiteSpace(it.Detail))
                        sb.AppendLine($"       {it.Detail}");
                }
            }
            return sb.ToString();
        }

        /// <summary>
        /// 零依赖轻量 JSON 缩进美化（用于 Files Tab 在线预览 param.json / playgo-scenario.json）
        /// </summary>
        public static string PrettyPrintJson(string raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
            var sb = new StringBuilder(raw.Length + 256);
            int indent = 0;
            bool inStr = false;
            bool escaped = false;
            for (int i = 0; i < raw.Length; i++)
            {
                char ch = raw[i];
                if (inStr)
                {
                    sb.Append(ch);
                    if (escaped) escaped = false;
                    else if (ch == '\\') escaped = true;
                    else if (ch == '"') inStr = false;
                    continue;
                }
                if (char.IsWhiteSpace(ch)) continue;
                switch (ch)
                {
                    case '"':
                        inStr = true;
                        sb.Append(ch);
                        break;
                    case '{':
                    case '[':
                        sb.Append(ch);
                        indent++;
                        sb.AppendLine();
                        sb.Append(' ', indent * 2);
                        break;
                    case '}':
                    case ']':
                        indent = Math.Max(0, indent - 1);
                        sb.AppendLine();
                        sb.Append(' ', indent * 2);
                        sb.Append(ch);
                        break;
                    case ',':
                        sb.Append(ch);
                        sb.AppendLine();
                        sb.Append(' ', indent * 2);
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
        /// 生成二进制条目十六进制 + ASCII 头部预览
        /// </summary>
        public static string BuildHexPreview(byte[] data, long totalSize, int maxBytes = 512)
        {
            if (data == null || data.Length == 0) return "(empty)";
            int take = Math.Min(data.Length, maxBytes);
            var sb = new StringBuilder();
            sb.AppendLine($"Binary preview ({take} / {totalSize:N0} bytes)");
            sb.AppendLine();
            for (int off = 0; off < take; off += 16)
            {
                sb.AppendFormat(CultureInfo.InvariantCulture, "{0:X8}  ", off);
                int lineLen = Math.Min(16, take - off);
                for (int i = 0; i < 16; i++)
                {
                    if (i == 8) sb.Append(' ');
                    if (i < lineLen) sb.AppendFormat(CultureInfo.InvariantCulture, "{0:X2} ", data[off + i]);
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
            if (totalSize > take)
                sb.AppendLine($"... ({FormatBytes(totalSize - take)} more; click Export to extract full file)");
            return sb.ToString();
        }

        /// <summary>
        /// 弹出 Windows 现代资源管理器文件夹选择对话框（COM IFileOpenDialog，零 WinForms 依赖）
        /// </summary>
        public static string PickFolder(Window owner, string title)
        {
            IFileOpenDialog dlg = null;
            IShellItem resultItem = null;
            try
            {
                dlg = (IFileOpenDialog)new FileOpenDialogClass();
                dlg.GetOptions(out uint opts);
                // FOS_PICKFOLDERS (0x20) | FOS_FORCEFILESYSTEM (0x40) | FOS_PATHMUSTEXIST (0x800)
                dlg.SetOptions(opts | 0x00000020u | 0x00000040u | 0x00000800u);
                if (!string.IsNullOrWhiteSpace(title))
                    dlg.SetTitle(title);

                var hwnd = owner != null ? new WindowInteropHelper(owner).Handle : IntPtr.Zero;
                int hr = dlg.Show(hwnd);
                if (hr != 0) return null;

                dlg.GetResult(out resultItem);
                if (resultItem == null) return null;
                resultItem.GetDisplayName(0x80058000u, out IntPtr psz); // SIGDN_FILESYSPATH
                if (psz == IntPtr.Zero) return null;
                try
                {
                    return Marshal.PtrToStringUni(psz);
                }
                finally
                {
                    Marshal.FreeCoTaskMem(psz);
                }
            }
            catch
            {
                return null;
            }
            finally
            {
                if (resultItem != null) Marshal.ReleaseComObject(resultItem);
                if (dlg != null) Marshal.ReleaseComObject(dlg);
            }
        }

        // ==================== 内部二进制解析辅助 ====================

        private static byte[] TryReadRawImageByName(string packagePath, string name)
        {
            if (string.IsNullOrWhiteSpace(packagePath) || string.IsNullOrWhiteSpace(name))
                return null;

            if (Directory.Exists(packagePath))
            {
                var rel = name.Replace('/', Path.DirectorySeparatorChar);
                var p = Path.Combine(packagePath, rel);
                if (File.Exists(p)) return File.ReadAllBytes(p);
                return null;
            }

            if (!File.Exists(packagePath))
                return null;

            try
            {
                using var fs = new FileStream(packagePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite);
                var entries = ReadCntEntries(fs);
                var hit = entries?.FirstOrDefault(e =>
                    string.Equals(e.Name, name, StringComparison.OrdinalIgnoreCase)
                    || string.Equals(Path.GetFileName(e.Name ?? ""), Path.GetFileName(name), StringComparison.OrdinalIgnoreCase));
                if (hit != null && hit.Size > 0 && hit.Size <= MaxMediaReadBytes)
                    return ReadRange(fs, hit.Offset, hit.Size);
            }
            catch { }
            return null;
        }

        private static List<CntEntry> ReadCntEntries(FileStream fs)
        {
            if (fs.Length < 0x80) return null;
            var head = ReadRange(fs, 0, Math.Min(256L, fs.Length));
            if (head == null || head.Length < 0x80) return null;

            long baseOff = 0;
            byte[] chdr;
            if (MatchMagic(head, 0x7f, (byte)'F', (byte)'I', (byte)'H')
                || MatchMagic(head, 0x7f, (byte)'L', (byte)'I', (byte)'H'))
            {
                bool isLih = head[1] == (byte)'L';
                long embOff = (long)BitConverter.ToUInt64(head, isLih ? 0x30 : 0x58);
                if (embOff <= 0 || embOff + 0x80 > fs.Length) return null;
                chdr = ReadRange(fs, embOff, 0x80);
                if (chdr == null || !MatchMagic(chdr, 0x7f, (byte)'C', (byte)'N', (byte)'T'))
                    return null;
                baseOff = embOff;
            }
            else if (MatchMagic(head, 0x7f, (byte)'C', (byte)'N', (byte)'T'))
            {
                chdr = new byte[0x80];
                Buffer.BlockCopy(head, 0, chdr, 0, 0x80);
            }
            else
            {
                return null;
            }

            int ec = (int)Math.Min(ReadU32BE(chdr, 0x10), 20000u);
            long etOff = ReadU32BE(chdr, 0x18);
            if (ec <= 0) return null;

            var rawEt = ReadRange(fs, baseOff + etOff, ec * 32L);
            if (rawEt == null) return null;

            var entries = new List<CntEntry>(ec);
            for (int i = 0; i < ec; i++)
            {
                int o = i * 32;
                if (o + 24 > rawEt.Length) break;
                uint id = ReadU32BE(rawEt, o);
                uint nameOff = ReadU32BE(rawEt, o + 4);
                long off = ReadU32BE(rawEt, o + 16);
                long size = ReadU32BE(rawEt, o + 20);
                entries.Add(new CntEntry
                {
                    Id = id,
                    NameOff = nameOff,
                    Offset = baseOff + off,
                    Size = size,
                    IsSystem = id < 0x1000 || id == 0x2020 || id == 0x2021
                });
            }

            byte[] nameTable = null;
            var nt = entries.FirstOrDefault(e => e.Id == 0x200 && e.Size > 0 && e.Size <= 4 * 1024 * 1024);
            if (nt != null)
                nameTable = ReadRange(fs, nt.Offset, nt.Size);

            foreach (var e in entries)
            {
                if (e.Id == 0x0200)
                {
                    e.Name = "entry_names";
                    continue;
                }
                string nm = string.Empty;
                if (nameTable != null && e.NameOff < (uint)nameTable.Length)
                    nm = ReadCString(nameTable, (int)e.NameOff, nameTable.Length - (int)e.NameOff);

                if (string.IsNullOrEmpty(nm))
                {
                    nm = e.Id switch
                    {
                        0x0001 => "digests",
                        0x0010 => "entry_keys",
                        0x0020 => "image_key",
                        0x0080 => "general_digests",
                        0x0100 => "metas",
                        0x0400 => "license.dat",
                        0x0401 => "license.info",
                        0x0402 => "nptitle.dat",
                        0x0404 => "selfinfo.dat",
                        0x0406 => "imageinfo.dat",
                        0x0407 => "targetdeltapatch.dat",
                        0x0408 => "origin_deltapatch.dat",
                        0x0409 => "psreserved.dat",
                        0x040a => "pfs_image_digest.dat",
                        0x1000 => "param.sfo",
                        0x1001 => "playgo-chunk.dat",
                        0x1006 => "pic1.png",
                        0x100c => "shareoverlayimage.png",
                        0x1200 => "icon0.png",
                        0x1220 => "pic0.png",
                        0x1240 => "pic1.png",
                        0x1280 => "icon0.dds",
                        0x12a0 => "pic0.dds",
                        0x12c0 => "pic1.dds",
                        0x2000 => "param.json",
                        0x2040 => "pic2.png",
                        0x2060 => "pic2.dds",
                        _ => string.Empty
                    };
                }
                e.Name = nm;
            }
            return entries;
        }

        private static CntEntry FindTrophyUcpEntry(List<CntEntry> entries)
        {
            if (entries == null || entries.Count == 0) return null;
            return entries
                .Where(e =>
                {
                    var l = (e.Name ?? "").ToLowerInvariant();
                    return (l.EndsWith(".ucp", StringComparison.Ordinal) || e.Id == 0x1480)
                           && e.Size > 0x80 && e.Size <= MaxTrophyReadBytes;
                })
                .OrderBy(e =>
                {
                    var l = (e.Name ?? "").ToLowerInvariant();
                    if (l.Contains("trophy") || e.Id == 0x1480) return 0;
                    if (l.Contains("uds")) return 2;
                    return 1;
                })
                .FirstOrDefault();
        }

        private static List<UcpEntry> ParseUcpEntries(FileStream fs, long ucpBase, long ucpSize)
        {
            var result = new List<UcpEntry>();
            if (ucpSize < 0x80) return result;
            var hdr = ReadRange(fs, ucpBase, 0x60);
            if (hdr == null || hdr.Length < 0x60) return result;
            if (!MatchMagic(hdr, 0xb2, 0x28, 0xc6, 0x0a)) return result;

            uint count = ReadU32BE(hdr, 0x10);
            uint esize = ReadU32BE(hdr, 0x14);
            if (count == 0 || count > 4096 || esize != 0x40) return result;
            long tblBytes = count * (long)esize;
            if (0x60 + tblBytes > ucpSize) return result;

            var tbl = ReadRange(fs, ucpBase + 0x60, tblBytes);
            if (tbl == null) return result;
            for (int i = 0; i < count; i++)
            {
                int eo = i * (int)esize;
                var nm = ReadCString(tbl, eo, 32);
                long off = (long)ReadU64BE(tbl, eo + 32);
                long sz = (long)ReadU64BE(tbl, eo + 40);
                if (!string.IsNullOrEmpty(nm) && sz > 0 && off >= 0 && off + sz <= ucpSize)
                {
                    result.Add(new UcpEntry { Name = nm, Offset = off, Size = sz });
                }
            }
            return result;
        }

        private static TrophySummary ParseUcpTrophies(FileStream fs, long ucpBase, long ucpSize, string preferredLang)
        {
            var files = ParseUcpEntries(fs, ucpBase, ucpSize);
            if (files.Count == 0) return null;

            // 1. 扫描 tropconf.json 与所有语言 tropmeta_<lang>.json
            UcpEntry confEntry = null;
            var metaEntries = new List<KeyValuePair<string, UcpEntry>>();
            UcpEntry groupIconEntry = null;
            UcpEntry fallbackGroupEntry = null;
            var trophyIconEntries = new Dictionary<string, UcpEntry>(StringComparer.OrdinalIgnoreCase);

            foreach (var f in files)
            {
                var l = f.Name.ToLowerInvariant();
                if (l == "tropconf.json") confEntry = f;
                else if (l.StartsWith("tropmeta_", StringComparison.Ordinal) && l.EndsWith(".json", StringComparison.Ordinal))
                {
                    var lang = f.Name.Substring(9, f.Name.Length - 14);
                    metaEntries.Add(new KeyValuePair<string, UcpEntry>(lang, f));
                }
                else if (l.EndsWith(".png", StringComparison.Ordinal) && f.Size > 32 && f.Size <= 4 * 1024 * 1024)
                {
                    if (l.StartsWith("icon0", StringComparison.Ordinal) && groupIconEntry == null)
                        groupIconEntry = f;
                    else if (l.StartsWith("gr", StringComparison.Ordinal) && fallbackGroupEntry == null)
                        fallbackGroupEntry = f;
                    else
                        trophyIconEntries[l] = f;
                }
            }
            metaEntries.Sort((a, b) => string.CompareOrdinal(a.Key, b.Key));

            var summary = new TrophySummary
            {
                Format = "UCP",
                Languages = metaEntries.Select(x => x.Key).ToList(),
                Groups = new List<KeyValueItem>(),
                Items = new List<TrophyItem>()
            };

            // 2. 解析 tropconf.json
            var confList = new List<ConfTrophyRec>();
            string defaultLang = "en-US";
            if (confEntry != null)
            {
                var rawConf = ReadRange(fs, ucpBase + confEntry.Offset, confEntry.Size);
                if (rawConf != null)
                {
                    var root = ParseJsonToXElement(rawConf);
                    if (root != null)
                    {
                        var np = root.Element("trophyNpCommId")?.Value ?? root.Element("udsNpCommId")?.Value;
                        if (!string.IsNullOrWhiteSpace(np)) summary.NpCommId = np.Trim();
                        var dl = root.Element("defaultLanguage")?.Value;
                        if (!string.IsNullOrWhiteSpace(dl)) defaultLang = dl.Trim();

                        var trArr = root.Element("trophies");
                        if (trArr != null)
                        {
                            int idx = 0;
                            foreach (var el in trArr.Elements("item"))
                            {
                                var rawId = el.Element("id")?.Value ?? idx.ToString(CultureInfo.InvariantCulture);
                                int idNum = int.TryParse(rawId, out var parsedNum) ? parsedNum : idx;
                                string idStr = idNum.ToString("D4", CultureInfo.InvariantCulture);
                                string grade = NormalizeGrade(el.Element("grade")?.Value);
                                bool hidden = string.Equals(el.Element("hidden")?.Value, "true", StringComparison.OrdinalIgnoreCase);
                                string gid = el.Element("groupId")?.Value;
                                if (string.IsNullOrWhiteSpace(gid)) gid = "0000";
                                confList.Add(new ConfTrophyRec
                                {
                                    IdNum = idNum,
                                    IdStr = idStr,
                                    Grade = grade,
                                    Hidden = hidden,
                                    GroupId = gid
                                });
                                idx++;
                            }
                        }
                    }
                }
            }

            // 3. 选择最佳语言 tropmeta_<lang>.json
            var chosen = PickMetaEntry(metaEntries, preferredLang, defaultLang);
            var groupNames = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            var metaById = new Dictionary<string, MetaTrophyRec>(StringComparer.OrdinalIgnoreCase);

            if (chosen.Value != null)
            {
                summary.SelectedLanguage = chosen.Key;
                var rawMeta = ReadRange(fs, ucpBase + chosen.Value.Offset, chosen.Value.Size);
                if (rawMeta != null)
                {
                    var root = ParseJsonToXElement(rawMeta);
                    if (root != null)
                    {
                        if (string.IsNullOrWhiteSpace(summary.NpCommId))
                        {
                            var np = root.Element("trophyNpCommId")?.Value ?? root.Element("npCommunicationId")?.Value;
                            if (!string.IsNullOrWhiteSpace(np)) summary.NpCommId = np.Trim();
                        }
                        var md = root.Element("metadata");
                        if (md != null)
                        {
                            var titleName = md.Element("titleMetadata")?.Element("name")?.Value?.Trim();
                            if (!string.IsNullOrWhiteSpace(titleName))
                            {
                                groupNames["0000"] = titleName;
                                summary.Groups.Add(new KeyValueItem { Key = "0000", Value = titleName });
                            }
                            var gm = md.Element("groupMetadata");
                            if (gm != null)
                            {
                                foreach (var gEl in gm.Elements("item"))
                                {
                                    var gid = gEl.Element("id")?.Value?.Trim();
                                    var gname = gEl.Element("name")?.Value?.Trim();
                                    if (!string.IsNullOrWhiteSpace(gid) && !string.IsNullOrWhiteSpace(gname))
                                    {
                                        groupNames[gid] = gname;
                                        summary.Groups.Add(new KeyValueItem { Key = gid, Value = gname });
                                    }
                                }
                            }
                            var tm = md.Element("trophyMetadata");
                            if (tm != null)
                            {
                                int idx = 0;
                                foreach (var tEl in tm.Elements("item"))
                                {
                                    var rawId = tEl.Element("id")?.Value ?? idx.ToString(CultureInfo.InvariantCulture);
                                    int idNum = int.TryParse(rawId, out var pn) ? pn : idx;
                                    string idStr = idNum.ToString("D4", CultureInfo.InvariantCulture);
                                    string name = tEl.Element("name")?.Value?.Trim() ?? "";
                                    string detail = tEl.Element("detail")?.Value?.Trim();
                                    metaById[idStr] = new MetaTrophyRec
                                    {
                                        Name = name,
                                        Detail = string.IsNullOrWhiteSpace(detail) ? null : detail
                                    };
                                    idx++;
                                }
                            }
                        }
                    }
                }
            }

            if (confList.Count == 0 && metaById.Count == 0)
                return null;

            // 4. 顺序读取原始字节后多核并行缩放编码组封面与奖杯图标（显著降低 50+ 图标解码耗时）
            var chosenGrpIcon = groupIconEntry ?? fallbackGroupEntry;
            byte[] grpRaw = chosenGrpIcon != null ? ReadRange(fs, ucpBase + chosenGrpIcon.Offset, chosenGrpIcon.Size) : null;

            var iconWorkMap = new Dictionary<int, TrophyIconWork>();
            IEnumerable<int> allIdNums = confList.Count > 0
                ? confList.Select(c => c.IdNum)
                : metaById.Keys.Select(k => int.TryParse(k, out var n) ? n : -1).Where(n => n >= 0);

            foreach (var idNum in allIdNums)
            {
                if (iconWorkMap.ContainsKey(idNum)) continue;
                var k4 = $"trop{idNum:D4}.png";
                var k3 = $"trop{idNum:D3}.png";
                if (trophyIconEntries.TryGetValue(k4, out var ue) || trophyIconEntries.TryGetValue(k3, out ue))
                {
                    var raw = ReadRange(fs, ucpBase + ue.Offset, ue.Size);
                    if (raw != null)
                        iconWorkMap[idNum] = new TrophyIconWork { IdNum = idNum, Raw = raw };
                }
            }

            if (grpRaw != null)
                summary.GroupIconBase64 = ResizePngToBase64(grpRaw, 220);

            if (iconWorkMap.Count > 0)
            {
                System.Threading.Tasks.Parallel.ForEach(iconWorkMap.Values, w =>
                {
                    w.Base64 = ResizePngToBase64(w.Raw, 128);
                });
            }

            if (confList.Count > 0)
            {
                foreach (var c in confList)
                {
                    metaById.TryGetValue(c.IdStr, out var m);
                    string iconB64 = iconWorkMap.TryGetValue(c.IdNum, out var iw) ? iw.Base64 : null;
                    groupNames.TryGetValue(c.GroupId, out var gname);
                    AddTrophyItem(summary, new TrophyItem
                    {
                        Id = c.IdStr,
                        Grade = c.Grade,
                        Name = string.IsNullOrWhiteSpace(m?.Name) ? $"Trophy #{c.IdStr}" : m.Name,
                        Detail = m?.Detail,
                        Hidden = c.Hidden,
                        IconBase64 = iconB64,
                        GroupId = c.GroupId,
                        GroupName = gname
                    });
                }
            }
            else
            {
                foreach (var kv in metaById.OrderBy(k => k.Key, StringComparer.Ordinal))
                {
                    int idNum = int.TryParse(kv.Key, out var n) ? n : summary.Total;
                    string iconB64 = iconWorkMap.TryGetValue(idNum, out var iw) ? iw.Base64 : null;
                    AddTrophyItem(summary, new TrophyItem
                    {
                        Id = kv.Key,
                        Grade = idNum == 0 ? "Platinum" : "Bronze",
                        Name = string.IsNullOrWhiteSpace(kv.Value?.Name) ? $"Trophy #{kv.Key}" : kv.Value.Name,
                        Detail = kv.Value?.Detail,
                        Hidden = false,
                        IconBase64 = iconB64
                    });
                }
            }

            return summary.Total > 0 ? summary : null;
        }

        private static KeyValuePair<string, UcpEntry> PickMetaEntry(
            List<KeyValuePair<string, UcpEntry>> list,
            string preferred,
            string defaultLang)
        {
            if (list.Count == 0) return default;
            if (!string.IsNullOrWhiteSpace(preferred))
            {
                var exact = list.FirstOrDefault(x => string.Equals(x.Key, preferred, StringComparison.OrdinalIgnoreCase));
                if (exact.Value != null) return exact;
                var prefix = preferred.Split('-')[0];
                var prefMatch = list.FirstOrDefault(x => x.Key.StartsWith(prefix, StringComparison.OrdinalIgnoreCase));
                if (prefMatch.Value != null) return prefMatch;
            }
            var zh = list.FirstOrDefault(x => x.Key.Equals("zh-Hans", StringComparison.OrdinalIgnoreCase)
                                           || x.Key.Equals("zh-CN", StringComparison.OrdinalIgnoreCase));
            if (zh.Value != null) return zh;
            var def = list.FirstOrDefault(x => string.Equals(x.Key, defaultLang, StringComparison.OrdinalIgnoreCase));
            if (def.Value != null) return def;
            var en = list.FirstOrDefault(x => x.Key.StartsWith("en", StringComparison.OrdinalIgnoreCase));
            if (en.Value != null) return en;
            return list[0];
        }

        private static string PreferredTrophyLanguage()
        {
            var ui = (CultureInfo.CurrentUICulture?.Name ?? "").Replace('_', '-');
            if (string.IsNullOrWhiteSpace(ui))
                ui = (CultureInfo.InstalledUICulture?.Name ?? "en-US").Replace('_', '-');
            if (ui.StartsWith("zh", StringComparison.OrdinalIgnoreCase) || L10n.Current.PreferZhDesc)
            {
                if (ui.IndexOf("Hant", StringComparison.OrdinalIgnoreCase) >= 0
                    || ui.EndsWith("-TW", StringComparison.OrdinalIgnoreCase)
                    || ui.EndsWith("-HK", StringComparison.OrdinalIgnoreCase))
                    return "zh-Hant";
                return "zh-Hans";
            }
            return ui;
        }

        private static void AddTrophyItem(TrophySummary s, TrophyItem item)
        {
            switch (item.Grade)
            {
                case "Platinum": s.Platinum++; break;
                case "Gold": s.Gold++; break;
                case "Silver": s.Silver++; break;
                default: s.Bronze++; break;
            }
            if (!string.IsNullOrWhiteSpace(item.IconBase64))
                s.IconCount++;
            s.Total++;
            s.Items.Add(item);
        }

        private static string NormalizeGrade(string raw)
        {
            switch ((raw ?? "").Trim().ToLowerInvariant())
            {
                case "p":
                case "platinum": return "Platinum";
                case "g":
                case "gold": return "Gold";
                case "s":
                case "silver": return "Silver";
                default: return "Bronze";
            }
        }

        private static string ExtractCreationDateFromParamJson(byte[] raw)
        {
            var root = ParseJsonToXElement(raw);
            var dt = root?.Element("pubtools")?.Element("creationDate")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(dt) && dt.Length >= 10 && !dt.StartsWith("1970-01-01", StringComparison.Ordinal))
                return dt.Substring(0, 10);
            return null;
        }

        private static XElement ParseJsonToXElement(byte[] raw)
        {
            try
            {
                using var reader = JsonReaderWriterFactory.CreateJsonReader(
                    raw, 0, raw.Length, Encoding.UTF8, System.Xml.XmlDictionaryReaderQuotas.Max, null);
                return XElement.Load(reader);
            }
            catch
            {
                return null;
            }
        }

        private static GameMediaImage EncodeMediaPreview(string name, byte[] raw, int maxSide)
        {
            try
            {
                // 快速读 PNG IHDR 原图尺寸（无需整图解压）
                int origW = 0, origH = 0;
                if (IsPng(raw) && raw.Length >= 24 && raw[12] == (byte)'I' && raw[13] == (byte)'H' && raw[14] == (byte)'D' && raw[15] == (byte)'R')
                {
                    origW = (int)ReadU32BE(raw, 16);
                    origH = (int)ReadU32BE(raw, 20);
                }
                else
                {
                    using var msMeta = new MemoryStream(raw);
                    var dec = BitmapDecoder.Create(msMeta, BitmapCreateOptions.DelayCreation, BitmapCacheOption.None);
                    if (dec.Frames.Count > 0)
                    {
                        origW = dec.Frames[0].PixelWidth;
                        origH = dec.Frames[0].PixelHeight;
                    }
                }
                if (origW <= 0 || origH <= 0) return null;

                byte[] pngBytes;
                if (origW <= maxSide && origH <= maxSide && IsPng(raw))
                {
                    pngBytes = raw;
                }
                else
                {
                    using var ms = new MemoryStream(raw);
                    var bmp = new BitmapImage();
                    bmp.BeginInit();
                    bmp.StreamSource = ms;
                    bmp.CacheOption = BitmapCacheOption.OnLoad;
                    if (origW >= origH) bmp.DecodePixelWidth = Math.Min(maxSide, origW);
                    else bmp.DecodePixelHeight = Math.Min(maxSide, origH);
                    bmp.EndInit();
                    bmp.Freeze();

                    var enc = new PngBitmapEncoder();
                    enc.Frames.Add(BitmapFrame.Create(bmp));
                    using var outMs = new MemoryStream();
                    enc.Save(outMs);
                    pngBytes = outMs.ToArray();
                }

                return new GameMediaImage
                {
                    Name = name,
                    Width = origW,
                    Height = origH,
                    PngBase64 = Convert.ToBase64String(pngBytes),
                    Size = raw.Length,
                    SizeHuman = FormatBytes(raw.Length)
                };
            }
            catch
            {
                return null;
            }
        }

        private static string ResizePngToBase64(byte[] raw, int maxSide)
        {
            try
            {
                int w = 0, h = 0;
                if (IsPng(raw) && raw.Length >= 24 && raw[12] == (byte)'I' && raw[13] == (byte)'H')
                {
                    w = (int)ReadU32BE(raw, 16);
                    h = (int)ReadU32BE(raw, 20);
                }
                if (w > 0 && h > 0 && w <= maxSide && h <= maxSide && IsPng(raw))
                    return Convert.ToBase64String(raw);

                using var ms = new MemoryStream(raw);
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.StreamSource = ms;
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                if (w > 0 && h > 0)
                {
                    if (w >= h) bmp.DecodePixelWidth = Math.Min(maxSide, w);
                    else bmp.DecodePixelHeight = Math.Min(maxSide, h);
                }
                else
                {
                    bmp.DecodePixelWidth = maxSide;
                }
                bmp.EndInit();
                bmp.Freeze();

                var enc = new PngBitmapEncoder();
                enc.Frames.Add(BitmapFrame.Create(bmp));
                using var outMs = new MemoryStream();
                enc.Save(outMs);
                return Convert.ToBase64String(outMs.ToArray());
            }
            catch
            {
                return null;
            }
        }

        private static string InspectDdsCodec(FileStream fs, long off, long size)
        {
            if (size < 128) return null;
            var hdr = ReadRange(fs, off, Math.Min(size, 148L));
            if (hdr == null || hdr.Length < 128) return null;
            if (!MatchMagic(hdr, (byte)'D', (byte)'D', (byte)'S', (byte)' ')) return null;
            uint h = BitConverter.ToUInt32(hdr, 12);
            uint w = BitConverter.ToUInt32(hdr, 16);
            uint pfFlags = BitConverter.ToUInt32(hdr, 80);
            string fmt = "RGBA";
            if ((pfFlags & 0x4u) != 0)
            {
                string fourcc = Encoding.ASCII.GetString(hdr, 84, 4);
                if (fourcc == "DX10" && hdr.Length >= 132)
                {
                    uint dxgi = BitConverter.ToUInt32(hdr, 128);
                    fmt = dxgi switch
                    {
                        >= 70 and <= 72 => "BC1",
                        >= 73 and <= 75 => "BC2",
                        >= 76 and <= 78 => "BC3",
                        >= 79 and <= 81 => "BC4",
                        >= 82 and <= 84 => "BC5",
                        >= 94 and <= 96 => "BC6H",
                        >= 97 and <= 99 => "BC7",
                        28 or 29 => "RGBA8",
                        87 or 91 => "BGRA8",
                        _ => "DX10"
                    };
                }
                else
                {
                    fmt = fourcc == "DXT1" || fourcc == "DXT3" || fourcc == "DXT5" ? fourcc : "DDS";
                }
            }
            return (w > 0 && h > 0 && w <= 16384 && h <= 16384)
                ? $"DDS · {fmt} {w}×{h}"
                : $"DDS · {fmt}";
        }

        private static string InferCodec(string lower)
        {
            if (lower.EndsWith(".png", StringComparison.Ordinal)) return "PNG";
            if (lower.EndsWith(".jpg", StringComparison.Ordinal) || lower.EndsWith(".jpeg", StringComparison.Ordinal)) return "JPEG";
            if (lower.EndsWith(".dds", StringComparison.Ordinal)) return "DDS";
            if (lower.EndsWith(".json", StringComparison.Ordinal)) return "JSON";
            if (lower.EndsWith(".sfo", StringComparison.Ordinal)) return "SFO";
            if (lower.EndsWith(".trp", StringComparison.Ordinal)) return "TRP";
            if (lower.EndsWith(".ucp", StringComparison.Ordinal)) return "UCP";
            if (lower.EndsWith(".at9", StringComparison.Ordinal)) return "ATRAC9";
            if (lower.EndsWith(".at3", StringComparison.Ordinal)) return "ATRAC3";
            if (lower.EndsWith(".xml", StringComparison.Ordinal)) return "XML";
            if (lower.EndsWith(".dat", StringComparison.Ordinal) || lower.EndsWith(".info", StringComparison.Ordinal)) return "System";
            return null;
        }

        private static int MediaSortRank(string name)
        {
            var l = (name ?? "").ToLowerInvariant();
            if (l == "icon0.png" || l.EndsWith("/icon0.png", StringComparison.Ordinal)) return 0;
            if (l == "pic1.png" || l.EndsWith("/pic1.png", StringComparison.Ordinal)) return 1;
            if (l == "pic0.png" || l.EndsWith("/pic0.png", StringComparison.Ordinal)) return 2;
            if (l == "pic2.png" || l.EndsWith("/pic2.png", StringComparison.Ordinal)) return 3;
            if (l.Contains("shareoverlay")) return 4;
            return 5;
        }

        private static byte[] ReadRange(FileStream fs, long off, long len)
        {
            if (off < 0 || len <= 0 || len > MaxTrophyReadBytes || off + len > fs.Length)
                return null;
            fs.Position = off;
            var buf = new byte[(int)len];
            int total = 0;
            while (total < buf.Length)
            {
                int r = fs.Read(buf, total, buf.Length - total);
                if (r <= 0) return null;
                total += r;
            }
            return buf;
        }

        private static bool MatchMagic(byte[] buf, byte b0, byte b1, byte b2, byte b3) =>
            buf != null && buf.Length >= 4 && buf[0] == b0 && buf[1] == b1 && buf[2] == b2 && buf[3] == b3;

        private static bool IsPng(byte[] buf) =>
            buf != null && buf.Length >= 8
            && buf[0] == 0x89 && buf[1] == 0x50 && buf[2] == 0x4E && buf[3] == 0x47;

        private static uint ReadU32BE(byte[] b, int o) =>
            ((uint)b[o] << 24) | ((uint)b[o + 1] << 16) | ((uint)b[o + 2] << 8) | b[o + 3];

        private static ulong ReadU64BE(byte[] b, int o) =>
            ((ulong)ReadU32BE(b, o) << 32) | ReadU32BE(b, o + 4);

        private static string ReadCString(byte[] b, int off, int maxLen)
        {
            int lim = Math.Min(b.Length, off + maxLen);
            int end = off;
            while (end < lim && b[end] != 0) end++;
            return end > off ? Encoding.UTF8.GetString(b, off, end - off) : string.Empty;
        }

        private static string SanitizeFileName(string name)
        {
            if (string.IsNullOrWhiteSpace(name)) return string.Empty;
            var invalid = Path.GetInvalidFileNameChars();
            var sb = new StringBuilder(name.Length);
            foreach (var ch in name)
                sb.Append(Array.IndexOf(invalid, ch) >= 0 ? '_' : ch);
            return sb.ToString().Trim();
        }

        public static string FormatBytes(long bytes)
        {
            if (bytes >= 1024L * 1024 * 1024) return $"{bytes / (1024.0 * 1024 * 1024):F2} GB";
            if (bytes >= 1024L * 1024) return $"{bytes / (1024.0 * 1024):F2} MB";
            if (bytes >= 1024L) return $"{bytes / 1024.0:F1} KB";
            return $"{bytes} B";
        }

        // ==================== COM IFileOpenDialog（现代文件夹选择器） ====================

        [ComImport, Guid("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7")]
        private class FileOpenDialogClass { }

        [ComImport, Guid("42f85136-db7e-439c-85f1-e4075d135fc8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IFileOpenDialog
        {
            [PreserveSig] int Show(IntPtr parent);
            void SetFileTypes(uint cFileTypes, IntPtr rgFilterSpec);
            void SetFileTypeIndex(uint iFileType);
            void GetFileTypeIndex(out uint piFileType);
            void Advise(IntPtr pfde, out uint pdwCookie);
            void Unadvise(uint dwCookie);
            void SetOptions(uint fos);
            void GetOptions(out uint pfos);
            void SetDefaultFolder(IShellItem psi);
            void SetFolder(IShellItem psi);
            void GetFolder(out IShellItem ppsi);
            void GetCurrentSelection(out IShellItem ppsi);
            void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string pszName);
            void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string pszName);
            void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string pszTitle);
            void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string pszText);
            void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string pszLabel);
            void GetResult(out IShellItem ppsi);
            void AddPlace(IShellItem psi, int alignment);
            void SetDefaultExtension([MarshalAs(UnmanagedType.LPWStr)] string pszDefaultExtension);
            void Close(int hr);
            void SetClientGuid(ref Guid guid);
            void ClearClientData();
            void SetFilter(IntPtr pFilter);
        }

        [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IShellItem
        {
            void BindToHandler(IntPtr pbc, ref Guid bhid, ref Guid riid, out IntPtr ppv);
            void GetParent(out IShellItem ppsi);
            void GetDisplayName(uint sigdnName, out IntPtr ppszName);
            void GetAttributes(uint sfgaoMask, out uint psfgaoAttribs);
            void Compare(IShellItem psi, uint hint, out int piOrder);
        }
    }
}
