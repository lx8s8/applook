using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.Serialization.Json;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Xml.Linq;

namespace AppLook.Shared
{
    /// <summary>
    /// 单个已缓存的 Switch 官方媒体图片数据模型
    /// </summary>
    public sealed class SwitchCachedImage
    {
        public string Name;
        public byte[] Bytes;
        public int Width;
        public int Height;
        public string MimeType;
        public string SizeHuman;
        public string Base64;
    }

    /// <summary>
    /// Nintendo Switch 在线与本地缓存聚合元数据模型
    /// </summary>
    public sealed class SwitchOnlineMetadata
    {
        public string BaseTitleId;
        public string Name;
        public string Publisher;
        public string ReleaseDate;
        public string Intro;
        public string Description;
        public List<string> Categories = new List<string>();
        public List<string> Languages = new List<string>();
        public int Players;
        public string NsuId;
        public byte[] IconBytes;
        public List<SwitchCachedImage> Images = new List<SwitchCachedImage>();
        public bool FromCache;
        public bool IsComplete;
    }

    /// <summary>
    /// Nintendo Switch 官方封面 / 横幅 / 截图 / 元数据无阻塞联网补齐与本地磁盘缓存器（零第三方依赖，兼容 .NET Framework 4.6.2）
    /// - 缓存目录：%LOCALAPPDATA%\AppLook\cache\switch\&lt;BASE_TID&gt;\（与 Rust applook-core 离线缓存目录完全一致）
    /// - 支持多进程安全原子落盘、半截缓存自动续补、10 分钟 404 负缓存节流、批量目录预缓存及资源管理器自动刷新通知
    /// </summary>
    public static class SwitchMetadataFetcher
    {
        private const int HttpTimeoutMs = 6500;
        private const int MaxImageBytes = 6 * 1024 * 1024;
        private const int MaxScreenshots = 4;
        private static readonly TimeSpan NegativeCacheTtl = TimeSpan.FromMinutes(10);

        // 动态组装 User-Agent 避免版本递增时遗漏硬编码版本号
        private static readonly string UserAgentString = BuildUserAgent();

        // 内存级 404 短期负缓存，避免未知自制包每次打开重复等待联网超时
        private static readonly ConcurrentDictionary<string, DateTime> NegativeCache =
            new ConcurrentDictionary<string, DateTime>(StringComparer.OrdinalIgnoreCase);

        private static readonly string CacheRoot = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "AppLook",
            "cache",
            "switch");
        private static int _aclInitialized;

        [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
        private static extern void SHChangeNotify(int wEventId, uint uFlags, string dwItem1, IntPtr dwItem2);

        static SwitchMetadataFetcher()
        {
            try
            {
                ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
                if (ServicePointManager.DefaultConnectionLimit < 12)
                    ServicePointManager.DefaultConnectionLimit = 12;
            }
            catch { }
        }

        private static string BuildUserAgent()
        {
            try
            {
                var v = Assembly.GetExecutingAssembly().GetName().Version;
                if (v != null) return $"AppLook/{v.Major}.{v.Minor}.{v.Build}";
            }
            catch { }
            return "AppLook/0.4";
        }

        /// <summary>
        /// 通知 Windows 资源管理器刷新指定文件（如 .xci / .nsp）的桌面与文件夹缩略图
        /// </summary>
        public static void NotifyShellThumbnailUpdated(string filePath)
        {
            if (string.IsNullOrWhiteSpace(filePath)) return;
            try
            {
                const int SHCNE_UPDATEITEM = 0x00002000;
                const uint SHCNF_PATHW = 0x0005;
                const uint SHCNF_FLUSH = 0x1000;
                SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW | SHCNF_FLUSH, filePath, IntPtr.Zero);
            }
            catch { }
        }

        /// <summary>
        /// 为指定文件或目录授予 ALL APPLICATION PACKAGES (S-1-15-2-1) 只读权限，供 Windows 缩略图隔离沙箱访问
        /// </summary>
        public static void GrantAppContainerReadAcl(string targetPath, bool isDirectory)
        {
            if (string.IsNullOrWhiteSpace(targetPath)) return;
            try
            {
                var sid = new SecurityIdentifier("S-1-15-2-1");
                if (isDirectory)
                {
                    Directory.CreateDirectory(targetPath);
                    var sec = Directory.GetAccessControl(targetPath);
                    var rule = new FileSystemAccessRule(
                        sid,
                        FileSystemRights.ReadAndExecute,
                        InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit,
                        PropagationFlags.None,
                        AccessControlType.Allow);
                    sec.AddAccessRule(rule);
                    Directory.SetAccessControl(targetPath, sec);
                }
                else if (File.Exists(targetPath))
                {
                    var sec = File.GetAccessControl(targetPath);
                    var rule = new FileSystemAccessRule(
                        sid,
                        FileSystemRights.ReadAndExecute,
                        AccessControlType.Allow);
                    sec.AddAccessRule(rule);
                    File.SetAccessControl(targetPath, sec);
                }
            }
            catch { }
        }

        private static void EnsureCacheDirAccessibleToAppContainer()
        {
            if (Interlocked.Exchange(ref _aclInitialized, 1) != 0) return;
            GrantAppContainerReadAcl(CacheRoot, isDirectory: true);
        }

        /// <summary>
        /// 校验字符串是否为合法 16 位十六进制 Switch Title ID（排除全 0 与全 F 占位串）
        /// </summary>
        public static bool IsValidSwitchTitleId(string tid)
        {
            if (string.IsNullOrWhiteSpace(tid)) return false;
            var s = tid.Trim();
            if (s.Length != 16) return false;
            bool allZero = true;
            bool allF = true;
            for (int i = 0; i < 16; i++)
            {
                char c = s[i];
                bool hex = (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');
                if (!hex) return false;
                if (c != '0') allZero = false;
                if (c != 'f' && c != 'F') allF = false;
            }
            return !allZero && !allF;
        }

        /// <summary>
        /// 从文件名或父目录路径中提取 16 位 Switch Title ID（优先匹配 0100 开头）
        /// </summary>
        public static string ExtractTitleIdFromPath(string filePath)
        {
            if (string.IsNullOrWhiteSpace(filePath)) return null;
            var name = Path.GetFileNameWithoutExtension(filePath);
            var hit = ExtractTitleIdFromText(name);
            if (!string.IsNullOrEmpty(hit)) return hit;
            var parent = Path.GetFileName(Path.GetDirectoryName(filePath));
            return ExtractTitleIdFromText(parent);
        }

        private static string ExtractTitleIdFromText(string text)
        {
            if (string.IsNullOrWhiteSpace(text)) return null;
            string fallback = null;
            int i = 0;
            while (i < text.Length)
            {
                if (IsHexChar(text[i]))
                {
                    int start = i;
                    while (i < text.Length && IsHexChar(text[i])) i++;
                    if (i - start == 16)
                    {
                        var cand = text.Substring(start, 16).ToUpperInvariant();
                        if (IsValidSwitchTitleId(cand))
                        {
                            if (cand.StartsWith("0100", StringComparison.Ordinal) || cand.StartsWith("010", StringComparison.Ordinal))
                                return cand;
                            if (fallback == null) fallback = cand;
                        }
                    }
                }
                else
                {
                    i++;
                }
            }
            return fallback;
        }

        private static bool IsHexChar(char c) =>
            (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');

        /// <summary>
        /// 按 Switch Title ID 规范推导本体 Base Title ID 候选顺序（Base 000 / Update 800 / DLC +0x1000）
        /// </summary>
        public static List<string> GetBaseTitleIdCandidates(string titleId)
        {
            var outList = new List<string>();
            if (!IsValidSwitchTitleId(titleId)) return outList;

            var clean = titleId.Trim().ToUpperInvariant();
            if (!ulong.TryParse(clean, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out ulong val))
            {
                outList.Add(clean);
                return outList;
            }

            ulong low = val & 0xFFFu;
            if (low == 0x000u)
            {
                outList.Add(clean);
            }
            else if (low == 0x800u)
            {
                outList.Add((val & ~0xFFFuL).ToString("X16", CultureInfo.InvariantCulture));
                outList.Add(clean);
            }
            else
            {
                ulong aligned = val & ~0xFFFuL;
                if (aligned >= 0x1000uL)
                    outList.Add((aligned - 0x1000uL).ToString("X16", CultureInfo.InvariantCulture));
                outList.Add(aligned.ToString("X16", CultureInfo.InvariantCulture));
                outList.Add(clean);
            }
            return outList;
        }

        /// <summary>
        /// 同步检查本地磁盘缓存（0 ms 离线命中，并标记是否已完整拉齐横幅与截图）
        /// </summary>
        public static SwitchOnlineMetadata TryLoadFromCache(string titleId)
        {
            var cands = GetBaseTitleIdCandidates(titleId);
            foreach (var baseTid in cands)
            {
                var dir = Path.Combine(CacheRoot, baseTid);
                if (!Directory.Exists(dir)) continue;

                byte[] iconBytes = TryReadValidImageFile(Path.Combine(dir, "icon.jpg"))
                                ?? TryReadValidImageFile(Path.Combine(dir, "icon.png"));
                string metaPath = Path.Combine(dir, "meta.json");
                bool hasMeta = File.Exists(metaPath);
                if (iconBytes == null && !hasMeta) continue;

                // 兼容早期版本已拉齐横幅的缓存目录，同时识别显式 .complete 完成标记
                bool hasBanner = File.Exists(Path.Combine(dir, "banner.jpg"));
                bool isComplete = File.Exists(Path.Combine(dir, ".complete")) || (iconBytes != null && hasMeta && hasBanner);

                var meta = new SwitchOnlineMetadata
                {
                    BaseTitleId = baseTid,
                    IconBytes = iconBytes,
                    FromCache = true,
                    IsComplete = isComplete
                };

                if (hasMeta)
                {
                    try
                    {
                        ParseNlibMetadata(File.ReadAllBytes(metaPath), meta);
                    }
                    catch { }
                }

                if (iconBytes != null)
                    AddImageIfValid(meta.Images, "cover.jpg", iconBytes);

                foreach (var fname in new[] { "banner.jpg", "screen_1.jpg", "screen_2.jpg", "screen_3.jpg", "screen_4.jpg" })
                {
                    var imgBytes = TryReadValidImageFile(Path.Combine(dir, fname));
                    if (imgBytes != null)
                        AddImageIfValid(meta.Images, fname, imgBytes);
                }

                if (meta.IconBytes != null || !string.IsNullOrWhiteSpace(meta.Name))
                    return meta;
            }
            return null;
        }

        /// <summary>
        /// 异步拉取 Switch 官方封面、横幅、截图与元数据并写入本地缓存
        /// 若上次缓存仅完成一半（例如用户提前关窗取消），本次会自动续补缺失的横幅与截图
        /// </summary>
        public static async Task<SwitchOnlineMetadata> FetchAsync(
            string titleId,
            CancellationToken ct,
            Action<SwitchOnlineMetadata> onPartialReady = null)
        {
            var cached = TryLoadFromCache(titleId);
            if (cached != null && cached.IsComplete)
                return cached;

            var cands = GetBaseTitleIdCandidates(titleId);
            if (cands.Count == 0) return cached;

            // 若在 10 分钟短期负缓存期内，直接跳过无谓网络等待
            var primaryKey = cands[0];
            if (cached == null && NegativeCache.TryGetValue(primaryKey, out DateTime failedAt))
            {
                if (DateTime.UtcNow - failedAt < NegativeCacheTtl)
                    return null;
                NegativeCache.TryRemove(primaryKey, out _);
            }

            string hitTid = cached?.BaseTitleId;
            byte[] iconBytes = cached?.IconBytes;
            byte[] metaJsonBytes = null;
            if (!string.IsNullOrEmpty(hitTid))
            {
                var mp = Path.Combine(CacheRoot, hitTid, "meta.json");
                if (File.Exists(mp))
                {
                    try { metaJsonBytes = File.ReadAllBytes(mp); } catch { }
                }
            }

            if (iconBytes == null || metaJsonBytes == null)
            {
                var searchList = !string.IsNullOrEmpty(hitTid) ? new List<string> { hitTid } : cands;
                foreach (var cand in searchList)
                {
                    ct.ThrowIfCancellationRequested();

                    // 按缺口并行拉取主封面（tinfoil.media 512x512）与官方元数据（api.nlib.cc）
                    var tinfoilTask = iconBytes == null
                        ? DownloadBytesAsync($"https://tinfoil.media/ti/{cand}/512/512/", ct)
                        : Task.FromResult<byte[]>(null);
                    var metaTask = metaJsonBytes == null
                        ? DownloadBytesAsync($"https://api.nlib.cc/nx/{cand}", ct)
                        : Task.FromResult<byte[]>(null);

                    await Task.WhenAll(tinfoilTask, metaTask).ConfigureAwait(false);
                    ct.ThrowIfCancellationRequested();

                    if (iconBytes == null && IsValidImageBytes(tinfoilTask.Result))
                        iconBytes = tinfoilTask.Result;
                    if (metaJsonBytes == null && metaTask.Result != null && metaTask.Result.Length > 10 && metaTask.Result[0] == (byte)'{')
                        metaJsonBytes = metaTask.Result;

                    // tinfoil.media 不可达时回退拉取 nlib 官方 icon
                    if (iconBytes == null)
                    {
                        var nlibIcon = await DownloadBytesAsync($"https://api.nlib.cc/nx/{cand}/icon", ct).ConfigureAwait(false);
                        if (IsValidImageBytes(nlibIcon))
                            iconBytes = nlibIcon;
                    }

                    if (iconBytes != null || metaJsonBytes != null)
                    {
                        hitTid = cand;
                        break;
                    }
                }
            }

            if (string.IsNullOrEmpty(hitTid))
            {
                NegativeCache[primaryKey] = DateTime.UtcNow;
                return null;
            }

            NegativeCache.TryRemove(primaryKey, out _);
            var result = new SwitchOnlineMetadata
            {
                BaseTitleId = hitTid,
                IconBytes = iconBytes,
                FromCache = false,
                IsComplete = false
            };

            int screenCount = 0;
            if (metaJsonBytes != null)
            {
                try { screenCount = ParseNlibMetadata(metaJsonBytes, result); } catch { }
            }

            if (iconBytes != null)
                AddImageIfValid(result.Images, "cover.jpg", iconBytes);

            // 先把封面与元数据安全落盘，并立即通知界面先刷新封面
            SaveFileQuietly(hitTid, "icon.jpg", iconBytes);
            SaveFileQuietly(hitTid, "meta.json", metaJsonBytes);

            if (onPartialReady != null && !ct.IsCancellationRequested)
            {
                try { onPartialReady(CloneMetadata(result)); } catch { }
            }

            // 续补或并行拉取横幅与最多 4 张 eShop 官方截图
            ct.ThrowIfCancellationRequested();
            var dirPath = Path.Combine(CacheRoot, hitTid);
            byte[] existingBanner = TryReadValidImageFile(Path.Combine(dirPath, "banner.jpg"));
            var bannerTask = existingBanner != null
                ? Task.FromResult(existingBanner)
                : DownloadBytesAsync($"https://api.nlib.cc/nx/{hitTid}/banner", ct);

            int wantScreens = Math.Min(MaxScreenshots, screenCount > 0 ? screenCount : 0);
            var screenTasks = new List<Task<byte[]>>();
            for (int i = 1; i <= wantScreens; i++)
            {
                var existingScreen = TryReadValidImageFile(Path.Combine(dirPath, $"screen_{i}.jpg"));
                screenTasks.Add(existingScreen != null
                    ? Task.FromResult(existingScreen)
                    : DownloadBytesAsync($"https://api.nlib.cc/nx/{hitTid}/screen/{i}", ct));
            }

            var allArtTasks = new List<Task> { bannerTask };
            allArtTasks.AddRange(screenTasks);
            await Task.WhenAll(allArtTasks).ConfigureAwait(false);
            ct.ThrowIfCancellationRequested();

            if (IsValidImageBytes(bannerTask.Result))
            {
                AddImageIfValid(result.Images, "banner.jpg", bannerTask.Result);
                if (existingBanner == null) SaveFileQuietly(hitTid, "banner.jpg", bannerTask.Result);
            }
            for (int i = 0; i < screenTasks.Count; i++)
            {
                var sb = screenTasks[i].Result;
                if (IsValidImageBytes(sb))
                {
                    var fname = $"screen_{i + 1}.jpg";
                    AddImageIfValid(result.Images, fname, sb);
                    if (!File.Exists(Path.Combine(dirPath, fname)))
                        SaveFileQuietly(hitTid, fname, sb);
                }
            }

            // 写入完整落盘标记，下次打开直接 0 联网秒出全套图集
            SaveFileQuietly(hitTid, ".complete", Encoding.UTF8.GetBytes("1"));
            result.IsComplete = true;
            return result;
        }

        /// <summary>
        /// 批量扫描目录中的 Switch .xci / .nsp 文件并并发预缓存官方封面，同时通知资源管理器刷新图标
        /// 返回成功命中或新缓存的文件数量
        /// </summary>
        public static async Task<int> PreCacheDirectoryAsync(
            string folderPath,
            CancellationToken ct,
            Action<int, int, string> onProgress = null)
        {
            if (string.IsNullOrWhiteSpace(folderPath) || !Directory.Exists(folderPath))
                return 0;

            var files = new List<string>();
            try
            {
                foreach (var p in Directory.EnumerateFiles(folderPath, "*.*", SearchOption.AllDirectories))
                {
                    var ext = Path.GetExtension(p);
                    if (string.Equals(ext, ".xci", StringComparison.OrdinalIgnoreCase)
                        || string.Equals(ext, ".nsp", StringComparison.OrdinalIgnoreCase))
                    {
                        files.Add(p);
                    }
                }
            }
            catch { }

            int total = files.Count;
            if (total == 0) return 0;

            int done = 0;
            int hitCount = 0;
            using var gate = new SemaphoreSlim(4, 4);
            var tasks = files.Select(async file =>
            {
                await gate.WaitAsync(ct).ConfigureAwait(false);
                try
                {
                    ct.ThrowIfCancellationRequested();
                    var tid = ExtractTitleIdFromPath(file);
                    if (IsValidSwitchTitleId(tid))
                    {
                        var meta = await FetchAsync(tid, ct).ConfigureAwait(false);
                        if (meta != null && meta.IconBytes != null)
                        {
                            Interlocked.Increment(ref hitCount);
                            NotifyShellThumbnailUpdated(file);
                        }
                    }
                }
                catch (OperationCanceledException) { throw; }
                catch { }
                finally
                {
                    gate.Release();
                    int cur = Interlocked.Increment(ref done);
                    try { onProgress?.Invoke(cur, total, Path.GetFileName(file)); } catch { }
                }
            }).ToList();

            await Task.WhenAll(tasks).ConfigureAwait(false);
            return hitCount;
        }

        private static SwitchOnlineMetadata CloneMetadata(SwitchOnlineMetadata src)
        {
            return new SwitchOnlineMetadata
            {
                BaseTitleId = src.BaseTitleId,
                Name = src.Name,
                Publisher = src.Publisher,
                ReleaseDate = src.ReleaseDate,
                Intro = src.Intro,
                Description = src.Description,
                Categories = new List<string>(src.Categories),
                Languages = new List<string>(src.Languages),
                Players = src.Players,
                NsuId = src.NsuId,
                IconBytes = src.IconBytes,
                Images = new List<SwitchCachedImage>(src.Images),
                FromCache = src.FromCache,
                IsComplete = src.IsComplete
            };
        }

        /// <summary>
        /// 使用唯一随机临时文件名原子写入缓存，避免多进程并发打开同一游戏时发生文件争用冲突
        /// </summary>
        private static void SaveFileQuietly(string baseTid, string fileName, byte[] data)
        {
            if (data == null || data.Length == 0) return;
            string tmp = null;
            try
            {
                EnsureCacheDirAccessibleToAppContainer();
                var dir = Path.Combine(CacheRoot, baseTid);
                Directory.CreateDirectory(dir);
                var target = Path.Combine(dir, fileName);
                tmp = $"{target}.{Guid.NewGuid():N}.tmp";
                File.WriteAllBytes(tmp, data);
                if (File.Exists(target))
                {
                    try { File.Replace(tmp, target, null); tmp = null; }
                    catch
                    {
                        File.Copy(tmp, target, overwrite: true);
                    }
                }
                else
                {
                    File.Move(tmp, target);
                    tmp = null;
                }
            }
            catch { }
            finally
            {
                if (!string.IsNullOrEmpty(tmp))
                {
                    try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
                }
            }
        }

        private static byte[] TryReadValidImageFile(string path)
        {
            try
            {
                if (!File.Exists(path)) return null;
                var bytes = File.ReadAllBytes(path);
                return IsValidImageBytes(bytes) ? bytes : null;
            }
            catch
            {
                return null;
            }
        }

        private static Task<byte[]> DownloadBytesAsync(string url, CancellationToken ct)
        {
            return Task.Run(() =>
            {
                if (ct.IsCancellationRequested) return null;
                HttpWebRequest req = null;
                try
                {
                    req = (HttpWebRequest)WebRequest.Create(url);
                    req.Method = "GET";
                    req.Timeout = HttpTimeoutMs;
                    req.ReadWriteTimeout = HttpTimeoutMs;
                    req.AllowAutoRedirect = true;
                    req.UserAgent = UserAgentString;
                    using (ct.Register(() => { try { req.Abort(); } catch { } }))
                    using (var resp = (HttpWebResponse)req.GetResponse())
                    {
                        if (resp.StatusCode != HttpStatusCode.OK) return null;
                        using var stream = resp.GetResponseStream();
                        if (stream == null) return null;
                        using var ms = new MemoryStream();
                        var buf = new byte[16384];
                        int total = 0;
                        int n;
                        while ((n = stream.Read(buf, 0, buf.Length)) > 0)
                        {
                            if (ct.IsCancellationRequested) return null;
                            total += n;
                            if (total > MaxImageBytes) return null;
                            ms.Write(buf, 0, n);
                        }
                        return ms.ToArray();
                    }
                }
                catch
                {
                    return null;
                }
            }, ct);
        }

        private static int ParseNlibMetadata(byte[] utf8Json, SwitchOnlineMetadata target)
        {
            using var reader = JsonReaderWriterFactory.CreateJsonReader(
                utf8Json, 0, utf8Json.Length, Encoding.UTF8, System.Xml.XmlDictionaryReaderQuotas.Max, null);
            var root = XElement.Load(reader);

            var name = root.Element("name")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(name)) target.Name = name;

            var pub = root.Element("publisher")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(pub)) target.Publisher = pub;

            var rel = root.Element("releaseDate")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(rel)) target.ReleaseDate = rel;

            var intro = root.Element("intro")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(intro)) target.Intro = intro;

            var desc = root.Element("description")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(desc)) target.Description = desc;

            var nsu = root.Element("nsuId")?.Value?.Trim();
            if (!string.IsNullOrWhiteSpace(nsu)) target.NsuId = nsu;

            if (int.TryParse(root.Element("numberOfPlayers")?.Value, NumberStyles.Integer, CultureInfo.InvariantCulture, out int pl) && pl > 0)
                target.Players = pl;

            var catEl = root.Element("category");
            if (catEl != null)
            {
                foreach (var it in catEl.Elements("item"))
                {
                    var v = it.Value?.Trim();
                    if (!string.IsNullOrWhiteSpace(v) && !target.Categories.Contains(v))
                        target.Categories.Add(v);
                }
            }

            var langEl = root.Element("languages");
            if (langEl != null)
            {
                foreach (var it in langEl.Elements("item"))
                {
                    var v = it.Value?.Trim();
                    if (!string.IsNullOrWhiteSpace(v) && !target.Languages.Any(x => string.Equals(x, v, StringComparison.OrdinalIgnoreCase)))
                        target.Languages.Add(v);
                }
            }

            int sc = 0;
            var screensEl = root.Element("screens");
            if (screensEl != null)
            {
                int.TryParse(screensEl.Element("count")?.Value, NumberStyles.Integer, CultureInfo.InvariantCulture, out sc);
                if (sc == 0)
                    sc = screensEl.Element("screenshots")?.Elements("item").Count() ?? 0;
            }
            return sc;
        }

        private static bool IsValidImageBytes(byte[] data)
        {
            if (data == null || data.Length < 128) return false;
            // 校验 JPEG (FF D8 FF) 与 PNG (89 50 4E 47) 文件魔数，防止误缓存错误页 HTML
            if (data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF) return true;
            if (data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47) return true;
            return false;
        }

        private static void AddImageIfValid(List<SwitchCachedImage> list, string name, byte[] bytes)
        {
            if (!IsValidImageBytes(bytes)) return;
            if (list.Any(x => string.Equals(x.Name, name, StringComparison.OrdinalIgnoreCase))) return;
            TryReadImageDimensions(bytes, out int w, out int h);
            bool isPng = bytes[0] == 0x89 && bytes[1] == 0x50;
            list.Add(new SwitchCachedImage
            {
                Name = isPng ? Path.ChangeExtension(name, ".png") : name,
                Bytes = bytes,
                Width = w,
                Height = h,
                MimeType = isPng ? "image/png" : "image/jpeg",
                SizeHuman = FormatBytes(bytes.Length),
                Base64 = Convert.ToBase64String(bytes)
            });
        }

        /// <summary>
        /// 零依赖纯字节读取 PNG / JPEG 分辨率宽高
        /// </summary>
        public static bool TryReadImageDimensions(byte[] data, out int width, out int height)
        {
            width = 0;
            height = 0;
            if (data == null || data.Length < 24) return false;

            // 读取 PNG IHDR 宽高字段（偏移 16..24）
            if (data[0] == 0x89 && data[1] == 0x50 && data[2] == 0x4E && data[3] == 0x47)
            {
                width = (data[16] << 24) | (data[17] << 16) | (data[18] << 8) | data[19];
                height = (data[20] << 24) | (data[21] << 16) | (data[22] << 8) | data[23];
                return width > 0 && height > 0;
            }

            // 扫描 JPEG SOF0..SOF15 帧头获取宽高
            if (data[0] == 0xFF && data[1] == 0xD8)
            {
                int i = 2;
                while (i + 9 < data.Length)
                {
                    if (data[i] != 0xFF) { i++; continue; }
                    while (i < data.Length && data[i] == 0xFF) i++;
                    if (i >= data.Length) break;
                    byte marker = data[i++];
                    if (marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (marker >= 0xD0 && marker <= 0xD7))
                        continue;
                    if (i + 2 > data.Length) break;
                    int segLen = (data[i] << 8) | data[i + 1];
                    if (segLen < 2 || i + segLen > data.Length) break;

                    bool isSof = (marker >= 0xC0 && marker <= 0xC3)
                              || (marker >= 0xC5 && marker <= 0xC7)
                              || (marker >= 0xC9 && marker <= 0xCB)
                              || (marker >= 0xCD && marker <= 0xCF);
                    if (isSof && segLen >= 7)
                    {
                        height = (data[i + 3] << 8) | data[i + 4];
                        width = (data[i + 5] << 8) | data[i + 6];
                        return width > 0 && height > 0;
                    }
                    i += segLen;
                }
            }
            return false;
        }

        private static string FormatBytes(long bytes)
        {
            if (bytes < 1024) return $"{bytes} B";
            double kb = bytes / 1024.0;
            if (kb < 1024) return $"{kb:0.#} KB";
            double mb = kb / 1024.0;
            if (mb < 1024) return $"{mb:0.##} MB";
            return $"{mb / 1024.0:0.##} GB";
        }
    }
}
