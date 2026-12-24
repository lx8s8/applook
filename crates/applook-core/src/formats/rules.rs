//! 离线 LibChecker-Rules 全量规则引擎（3,053 条精确+正则规则 + 961 套中英文详情）
//! 同时融合内置加固壳补充规则与 iOS Frameworks 知识库，确保 macOS Quick Look 沙箱内 100% 离线可用。

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use flate2::read::DeflateDecoder;
use regex::RegexSet;
use serde::Deserialize;

use crate::model::RuleDetail;

/// 内置压缩的 LibChecker-Rules (Apache-2.0) 离线快照
const LCR_DEFLATE_BYTES: &[u8] = include_bytes!("../../assets/libchecker_rules.json.deflate");

// 规则类型编号（与 LibChecker-Rules v5 规范一致）
const TYPE_NATIVE: u8 = 0;
const TYPE_SERVICE: u8 = 1;
const TYPE_ACTIVITY: u8 = 2;
const TYPE_RECEIVER: u8 = 3;
const TYPE_PROVIDER: u8 = 4;
const TYPE_DEX: u8 = 5;

#[derive(Deserialize)]
struct RawBundle {
    version: u32,
    libraries: Vec<RawLibrary>,
    matchers: Vec<RawMatcher>,
}

#[derive(Deserialize)]
struct RawLibrary {
    id: String,
    label: String,
    #[serde(default)]
    team: Option<String>,
    #[serde(default)]
    desc_zh: Option<String>,
    #[serde(default)]
    desc_en: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    contributors: Vec<String>,
}

#[derive(Deserialize)]
struct RawMatcher {
    t: u8,
    m: u8,
    n: String,
    lib: usize,
    #[serde(default)]
    l: Option<String>,
}

#[derive(Clone)]
struct MatcherTarget {
    lib_idx: usize,
    label_override: Option<String>,
}

struct TypeBucket {
    exact: HashMap<String, MatcherTarget>,
    exact_lower: HashMap<String, MatcherTarget>,
    regex_set: Option<RegexSet>,
    regex_targets: Vec<MatcherTarget>,
}

impl TypeBucket {
    fn new() -> Self {
        Self {
            exact: HashMap::new(),
            exact_lower: HashMap::new(),
            regex_set: None,
            regex_targets: Vec::new(),
        }
    }

    fn lookup(&self, key: &str, case_insensitive_exact: bool) -> Option<&MatcherTarget> {
        if let Some(hit) = self.exact.get(key) {
            return Some(hit);
        }
        if case_insensitive_exact {
            let lower = key.to_ascii_lowercase();
            if let Some(hit) = self.exact_lower.get(&lower) {
                return Some(hit);
            }
        }
        if let Some(rs) = &self.regex_set {
            if let Some(idx) = rs.matches(key).into_iter().next() {
                return self.regex_targets.get(idx);
            }
        }
        None
    }
}

struct LcrEngine {
    version_label: String,
    libraries: Vec<RawLibrary>,
    buckets: HashMap<u8, TypeBucket>,
    label_lookup: HashMap<String, usize>,
}

impl LcrEngine {
    fn load() -> Self {
        let mut decoder = DeflateDecoder::new(LCR_DEFLATE_BYTES);
        let mut json_buf = Vec::with_capacity(700 * 1024);
        if decoder.read_to_end(&mut json_buf).is_err() {
            return Self::empty();
        }
        let Ok(bundle) = serde_json::from_slice::<RawBundle>(&json_buf) else {
            return Self::empty();
        };

        let mut buckets: HashMap<u8, TypeBucket> = HashMap::new();
        let mut regex_patterns_by_type: HashMap<u8, (Vec<String>, Vec<MatcherTarget>)> =
            HashMap::new();

        for m in bundle.matchers {
            if m.lib >= bundle.libraries.len() {
                continue;
            }
            let target = MatcherTarget {
                lib_idx: m.lib,
                label_override: m.l,
            };
            if m.m == 0 {
                let bucket = buckets.entry(m.t).or_insert_with(TypeBucket::new);
                if m.t == TYPE_NATIVE {
                    bucket
                        .exact_lower
                        .entry(m.n.to_ascii_lowercase())
                        .or_insert_with(|| target.clone());
                }
                bucket.exact.entry(m.n).or_insert(target);
            } else {
                // 使用锚定全串正则，避免短模式误命中无关子串
                let anchored = format!("^(?:{})$", m.n);
                if regex::Regex::new(&anchored).is_ok() {
                    let entry = regex_patterns_by_type.entry(m.t).or_default();
                    entry.0.push(anchored);
                    entry.1.push(target);
                }
            }
        }

        for (t, (patterns, targets)) in regex_patterns_by_type {
            if let Ok(rs) = RegexSet::new(&patterns) {
                let bucket = buckets.entry(t).or_insert_with(TypeBucket::new);
                bucket.regex_set = Some(rs);
                bucket.regex_targets = targets;
            }
        }

        let mut label_lookup = HashMap::new();
        for (idx, lib) in bundle.libraries.iter().enumerate() {
            let key = lib.label.to_ascii_lowercase();
            if !key.is_empty() {
                label_lookup.entry(key).or_insert(idx);
            }
        }

        Self {
            version_label: format!("LibChecker-Rules v{}", bundle.version),
            libraries: bundle.libraries,
            buckets,
            label_lookup,
        }
    }

    fn empty() -> Self {
        Self {
            version_label: "AppLook Built-in".to_string(),
            libraries: Vec::new(),
            buckets: HashMap::new(),
            label_lookup: HashMap::new(),
        }
    }

    fn build_detail(&self, target: &MatcherTarget, rule_type: u8) -> RuleDetail {
        let lib = &self.libraries[target.lib_idx];
        let label = target
            .label_override
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(&lib.label)
            .to_string();
        let category = infer_category(
            &label,
            lib.desc_zh.as_deref(),
            lib.desc_en.as_deref(),
            rule_type,
        );
        RuleDetail {
            id: lib.id.clone(),
            label,
            category: category.to_string(),
            dev_team: lib.team.clone(),
            description_zh: lib.desc_zh.clone(),
            description_en: lib.desc_en.clone(),
            source_link: lib.url.clone(),
            contributors: lib.contributors.clone(),
            rule_source: self.version_label.clone(),
            matched_sources: Vec::new(),
        }
    }

    fn lookup_type(&self, rule_type: u8, name: &str, ci: bool) -> Option<RuleDetail> {
        let bucket = self.buckets.get(&rule_type)?;
        let target = bucket.lookup(name, ci)?;
        Some(self.build_detail(target, rule_type))
    }

    fn lookup_by_label(&self, label: &str) -> Option<RuleDetail> {
        let idx = *self.label_lookup.get(&label.to_ascii_lowercase())?;
        let target = MatcherTarget {
            lib_idx: idx,
            label_override: None,
        };
        Some(self.build_detail(&target, TYPE_NATIVE))
    }
}

static LCR_ENGINE: OnceLock<LcrEngine> = OnceLock::new();

fn engine() -> &'static LcrEngine {
    LCR_ENGINE.get_or_init(LcrEngine::load)
}

/// 返回当前内置离线规则库版本标识
pub fn rules_version_label() -> &'static str {
    &engine().version_label
}

/// 按标签、简介关键词自动归纳分类色标（兼容 LibChecker 多维度徽章风格）
fn infer_category(
    label: &str,
    desc_zh: Option<&str>,
    desc_en: Option<&str>,
    _rule_type: u8,
) -> &'static str {
    let hay = format!(
        "{} {} {}",
        label.to_ascii_lowercase(),
        desc_zh.unwrap_or("").to_ascii_lowercase(),
        desc_en.unwrap_or("").to_ascii_lowercase()
    );

    if hay.contains("加固")
        || hay.contains("乐固")
        || hay.contains("聚安全")
        || hay.contains("packer")
        || hay.contains("obfuscat")
        || hay.contains("bangcle")
        || hay.contains("ijiami")
        || hay.contains("jiagu")
        || hay.contains("virbox")
    {
        return "Packer";
    }
    if hay.contains("推送")
        || hay.contains(" push")
        || hay.starts_with("push")
        || hay.contains("mipush")
        || hay.contains("jpush")
        || hay.contains("fcm")
        || hay.contains("getui")
        || hay.contains("unifiedpush")
    {
        return "Push";
    }
    if hay.contains("广告")
        || hay.contains("admob")
        || hay.contains("pangle")
        || hay.contains("ads sdk")
        || hay.contains("ads kit")
        || hay.contains("穿山甲")
        || hay.contains("优量汇")
    {
        return "Ads";
    }
    if hay.contains("flutter")
        || hay.contains("react native")
        || hay.contains("jetpack")
        || hay.contains("androidx")
        || hay.contains("unity")
        || hay.contains("unreal")
        || hay.contains("cocos")
        || hay.contains("weex")
        || hay.contains("uniapp")
        || hay.contains("xamarin")
        || hay.contains("godot")
        || hay.contains("kotlin")
        || hay.contains("xposed")
        || hay.contains("compose")
        || hay.contains("qt6")
        || hay.contains("qt5")
        || hay.contains("avalonia")
        || hay.contains("hippy")
        || hay.contains("lynx")
    {
        return "Framework";
    }
    if hay.contains("crash")
        || hay.contains("崩溃")
        || hay.contains("统计")
        || hay.contains("埋点")
        || hay.contains("analytics")
        || hay.contains("bugly")
        || hay.contains("sentry")
        || hay.contains("umeng")
        || hay.contains("友盟")
        || hay.contains("leakcanary")
        || hay.contains("appsflyer")
        || hay.contains("adjust")
    {
        return "Analytics";
    }
    if hay.contains("支付") || hay.contains("alipay") || hay.contains("payment") {
        return "Payment";
    }
    if hay.contains("frida")
        || hay.contains("ssl")
        || hay.contains("crypto")
        || hay.contains("sqlcipher")
        || hay.contains("加密")
        || hay.contains("hook")
        || hay.contains("安全")
    {
        return "Security";
    }
    "SDK"
}

/// 内置静态补充规则条目
struct BuiltinRule {
    id: &'static str,
    pattern: &'static str,
    label: &'static str,
    category: &'static str,
    team: &'static str,
    desc_zh: &'static str,
    desc_en: &'static str,
    url: &'static str,
}

impl BuiltinRule {
    fn to_detail(&self) -> RuleDetail {
        RuleDetail {
            id: self.id.to_string(),
            label: self.label.to_string(),
            category: self.category.to_string(),
            dev_team: (!self.team.is_empty()).then(|| self.team.to_string()),
            description_zh: (!self.desc_zh.is_empty()).then(|| self.desc_zh.to_string()),
            description_en: (!self.desc_en.is_empty()).then(|| self.desc_en.to_string()),
            source_link: (!self.url.is_empty()).then(|| self.url.to_string()),
            contributors: Vec::new(),
            rule_source: "AppLook Built-in".to_string(),
            matched_sources: Vec::new(),
        }
    }
}

/// 匹配 Android / HarmonyOS 原生库 (.so) 规则
/// 优先查询完整 1,636 条离线 LibChecker-Rules，未命中时回退内置加固壳与框架补充规则。
pub fn match_android_native_lib(so_name: &str) -> Option<RuleDetail> {
    if let Some(detail) = engine().lookup_type(TYPE_NATIVE, so_name, true) {
        return Some(detail);
    }

    let lower = so_name.to_ascii_lowercase();
    for rule in BUILTIN_ANDROID_NATIVE {
        if lower.contains(rule.pattern) {
            return Some(rule.to_detail());
        }
    }
    None
}

/// 匹配 Android 四大组件类名规则（activity / service / receiver / provider）
/// 优先查询完整 1,214 条离线 LibChecker-Rules 组件规则，其次查 DEX 包名规则，最后回退内置前缀知识库。
pub fn match_android_component(kind: &str, class_name: &str) -> Option<RuleDetail> {
    let lcr_type = match kind {
        "service" => TYPE_SERVICE,
        "activity" => TYPE_ACTIVITY,
        "receiver" => TYPE_RECEIVER,
        "provider" => TYPE_PROVIDER,
        _ => TYPE_ACTIVITY,
    };

    // 1. 精确/正则匹配对应组件类型
    if let Some(detail) = engine().lookup_type(lcr_type, class_name, false) {
        return Some(detail);
    }

    // 2. 尝试通过包名前缀匹配 LibChecker-Rules 的 DEX 包规则（type = 5）
    let parts: Vec<&str> = class_name.split('.').collect();
    for take_n in [4usize, 3, 2] {
        if parts.len() > take_n {
            let prefix = parts[..take_n].join(".");
            if let Some(detail) = engine().lookup_type(TYPE_DEX, &prefix, false) {
                return Some(detail);
            }
        }
    }

    // 3. 回退内置高命中前缀知识库
    for rule in BUILTIN_ANDROID_COMPONENTS {
        if class_name.starts_with(rule.pattern) || class_name.contains(rule.pattern) {
            return Some(rule.to_detail());
        }
    }
    None
}

/// 匹配已知静态包特征（例如 Jetpack Compose、Flutter、React Native、Xposed 模块）
pub fn match_well_known_feature(feature_key: &str) -> Option<RuleDetail> {
    let (lcr_label, fallback) = match feature_key {
        "jetpack_compose" => (Some("Jetpack Compose"), &BUILTIN_FEATURES[0]),
        "flutter" => (Some("Flutter"), &BUILTIN_FEATURES[1]),
        "react_native" => (Some("React Native"), &BUILTIN_FEATURES[2]),
        "xposed" => (None, &BUILTIN_FEATURES[3]),
        _ => return None,
    };

    let fb = fallback.to_detail();
    if let Some(lbl) = lcr_label {
        if let Some(mut detail) = engine().lookup_by_label(lbl) {
            // 上游若缺少团队、简介或官网链接，自动用内置高质量说明补全
            if detail.dev_team.is_none() {
                detail.dev_team = fb.dev_team;
            }
            if detail.description_zh.is_none() {
                detail.description_zh = fb.description_zh;
            }
            if detail.description_en.is_none() {
                detail.description_en = fb.description_en;
            }
            if detail.source_link.is_none() {
                detail.source_link = fb.source_link;
            }
            return Some(detail);
        }
    }
    Some(fb)
}

/// 匹配 iOS Frameworks / Dylib 规则（附带完整中英文介绍、开发团队与官网）
pub fn match_ios_framework(name: &str) -> Option<RuleDetail> {
    let clean = name
        .trim_end_matches(".framework")
        .trim_end_matches(".dylib")
        .to_ascii_lowercase();

    for rule in BUILTIN_IOS_FRAMEWORKS {
        if clean == rule.pattern || clean.contains(rule.pattern) {
            return Some(rule.to_detail());
        }
    }
    None
}

const BUILTIN_FEATURES: &[BuiltinRule] = &[
    BuiltinRule {
        id: "builtin-jetpack-compose",
        pattern: "androidx.compose",
        label: "Jetpack Compose",
        category: "Framework",
        team: "Google",
        desc_zh: "Jetpack Compose 是 Google 推出的 Android 现代声明式 UI 工具包，使用 Kotlin 代码直接构建响应式原生界面。",
        desc_en: "Jetpack Compose is Android's recommended modern toolkit for building native UI declaratively in Kotlin.",
        url: "https://developer.android.com/compose",
    },
    BuiltinRule {
        id: "builtin-flutter",
        pattern: "flutter",
        label: "Flutter",
        category: "Framework",
        team: "Google",
        desc_zh: "Flutter 是 Google 开源的跨平台 UI 框架，基于 Dart 语言与自绘渲染引擎（Skia/Impeller）构建高性能原生应用。",
        desc_en: "Flutter is Google's open-source UI toolkit for building natively compiled multi-platform applications from a single codebase.",
        url: "https://flutter.dev/",
    },
    BuiltinRule {
        id: "builtin-react-native",
        pattern: "react-native",
        label: "React Native",
        category: "Framework",
        team: "Meta",
        desc_zh: "React Native 是 Meta 开源的跨平台移动开发框架，使用 JavaScript/TypeScript 与 React 驱动原生平台组件。",
        desc_en: "React Native is Meta's open-source framework for building native apps for Android and iOS using React.",
        url: "https://reactnative.dev/",
    },
    BuiltinRule {
        id: "builtin-xposed",
        pattern: "xposed",
        label: "Xposed / LSPosed Module",
        category: "Framework",
        team: "Xposed / LSPosed Community",
        desc_zh: "该应用声明了 Xposed / LSPosed 模块元数据，可在运行时 Hook Android 系统或其他应用的方法行为。",
        desc_en: "Declares Xposed/LSPosed module metadata for runtime method hooking on Android.",
        url: "https://github.com/LSPosed/LSPosed",
    },
];

/// 内置补充 Android 加固壳与高频原生库（作为 LibChecker-Rules 的补充兜底）
const BUILTIN_ANDROID_NATIVE: &[BuiltinRule] = &[
    BuiltinRule {
        id: "builtin-packer-360",
        pattern: "libjiagu",
        label: "360 加固保",
        category: "Packer",
        team: "360 移动安全",
        desc_zh: "360 加固保通过 DEX 加壳、SO 加密与反调试机制保护 Android 应用免遭逆向分析与二次打包。",
        desc_en: "Qihoo 360 Jiagu Android app packer and anti-tampering protection suite.",
        url: "https://jiagu.360.cn/",
    },
    BuiltinRule {
        id: "builtin-packer-legu",
        pattern: "libshella",
        label: "腾讯乐固 (Legu)",
        category: "Packer",
        team: "Tencent",
        desc_zh: "腾讯乐固（应用加固）提供 DEX VMP、SO 加壳与防篡改保护，常见于微信生态及商业 Android 应用。",
        desc_en: "Tencent Legu Android application hardening and DEX/SO protection packer.",
        url: "https://cloud.tencent.com/product/ms",
    },
    BuiltinRule {
        id: "builtin-packer-legu-x",
        pattern: "libshellx",
        label: "腾讯乐固 (Legu)",
        category: "Packer",
        team: "Tencent",
        desc_zh: "腾讯乐固新一代加固组件，提供代码虚拟化保护与运行时防注入检测。",
        desc_en: "Tencent Legu next-generation Android app protection library.",
        url: "https://cloud.tencent.com/product/ms",
    },
    BuiltinRule {
        id: "builtin-packer-aliguard",
        pattern: "libsgmain",
        label: "阿里聚安全 (AliGuard)",
        category: "Packer",
        team: "Alibaba",
        desc_zh: "阿里巴巴无线安全组件与加固壳，提供密钥白盒存储、签名校验与反逆向保护。",
        desc_en: "Alibaba Security Guard native protection and app hardening framework.",
        url: "https://www.aliyun.com/",
    },
    BuiltinRule {
        id: "builtin-packer-bangcle",
        pattern: "libsecexe",
        label: "梆梆加固 (Bangcle)",
        category: "Packer",
        team: "梆梆安全 (Bangcle)",
        desc_zh: "梆梆安全移动应用加固保护引擎，常用于金融与政企 Android 应用防破解。",
        desc_en: "Bangcle mobile application security hardening and packing engine.",
        url: "https://www.bangcle.com/",
    },
    BuiltinRule {
        id: "builtin-packer-ijiami",
        pattern: "libexec.so",
        label: "爱加密 (Ijiami)",
        category: "Packer",
        team: "爱加密",
        desc_zh: "爱加密 Android 应用加固壳，对 DEX/SO/资源文件进行加密与防调试保护。",
        desc_en: "Ijiami Android application packer and runtime protection.",
        url: "https://www.ijiami.cn/",
    },
    BuiltinRule {
        id: "builtin-packer-baidu",
        pattern: "libbaiduprotect",
        label: "百度加固",
        category: "Packer",
        team: "Baidu",
        desc_zh: "百度移动应用安全加固保护模块，提供 DEX 加密与防二次打包保护。",
        desc_en: "Baidu Android app hardening and anti-repackaging protection.",
        url: "https://anquan.baidu.com/",
    },
    BuiltinRule {
        id: "builtin-packer-naga",
        pattern: "libchaosvmp",
        label: "娜迦加固 (Naga)",
        category: "Packer",
        team: "娜迦信息",
        desc_zh: "娜迦安全 VMP 虚拟机代码保护与 Android 应用加固组件。",
        desc_en: "Naga ChaosVMP virtual machine code protection for Android.",
        url: "https://www.nagain.com/",
    },
    BuiltinRule {
        id: "builtin-packer-virbox",
        pattern: "libvirbox",
        label: "深思数盾 (Virbox)",
        category: "Packer",
        team: "深思数盾 (SenseShield)",
        desc_zh: "Virbox Protector 移动应用加壳与虚拟化加密保护模块。",
        desc_en: "Virbox Protector native binary and DEX virtualization protection.",
        url: "https://shell.virbox.com/",
    },
    BuiltinRule {
        id: "builtin-frida",
        pattern: "libfrida",
        label: "Frida Gadget",
        category: "Security",
        team: "Frida",
        desc_zh: "Frida 动态插桩工具的嵌入式 Gadget 动态库，通常用于逆向调试、安全测试或非 Root 环境注入。",
        desc_en: "Frida Gadget embedded dynamic instrumentation library for runtime hooking and security analysis.",
        url: "https://frida.re/",
    },
    BuiltinRule {
        id: "builtin-dobby",
        pattern: "libdobby",
        label: "Dobby Hook",
        category: "Security",
        team: "jmpews",
        desc_zh: "轻量级多平台 Inline Hook 框架，支持 ARM/ARM64/x86/x86_64 指令级函数拦截。",
        desc_en: "Lightweight multi-platform inline hook framework for native binaries.",
        url: "https://github.com/jmpews/Dobby",
    },
    BuiltinRule {
        id: "builtin-shadowhook",
        pattern: "libshadowhook",
        label: "ShadowHook",
        category: "Security",
        team: "ByteDance",
        desc_zh: "字节跳动开源的 Android Inline Hook 库，支持 ARM32/ARM64，广泛用于性能监控与崩溃捕获。",
        desc_en: "ByteDance's open-source Android inline hook library supporting ARM32 and ARM64.",
        url: "https://github.com/bytedance/android-inline-hook",
    },
    BuiltinRule {
        id: "builtin-bytehook",
        pattern: "libbytehook",
        label: "ByteHook (bHook)",
        category: "Security",
        team: "ByteDance",
        desc_zh: "字节跳动开源的 Android PLT/GOT Hook 库，用于在动态库边界安全拦截 C/C++ 函数调用。",
        desc_en: "ByteDance's open-source Android PLT/GOT hook library.",
        url: "https://github.com/bytedance/bhook",
    },
    BuiltinRule {
        id: "builtin-androidx-graphics-path",
        pattern: "libandroidx.graphics.path",
        label: "AndroidX Graphics Path",
        category: "Framework",
        team: "Google",
        desc_zh: "AndroidX 图形路径兼容原生库，为旧版 Android 系统提供现代 Path 迭代与矢量操作能力。",
        desc_en: "AndroidX native helper library for querying and iterating Android Path segments across API levels.",
        url: "https://developer.android.com/jetpack/androidx/releases/graphics",
    },
    BuiltinRule {
        id: "builtin-androidx-datastore",
        pattern: "libdatastore_shared_counter",
        label: "Jetpack DataStore",
        category: "Framework",
        team: "Google",
        desc_zh: "Jetpack DataStore 的多进程共享计数器原生组件，用于跨进程安全持久化键值对与 Proto 数据。",
        desc_en: "Native shared counter component used by Jetpack DataStore for multi-process data storage.",
        url: "https://developer.android.com/topic/libraries/architecture/datastore",
    },
    BuiltinRule {
        id: "builtin-flutter-aot",
        pattern: "libapp.so",
        label: "Flutter AOT App",
        category: "Framework",
        team: "Google",
        desc_zh: "Flutter Release 模式编译生成的 Dart AOT 业务机器码库，包含应用的核心 Dart 业务逻辑与快照。",
        desc_en: "Compiled Dart AOT application snapshot containing the Flutter app's business logic.",
        url: "https://flutter.dev/",
    },
];

/// 内置 Android 组件包名前缀兜底规则（补充未逐类录入的常见 SDK 前缀）
const BUILTIN_ANDROID_COMPONENTS: &[BuiltinRule] = &[
    BuiltinRule {
        id: "builtin-comp-fcm",
        pattern: "com.google.firebase.messaging",
        label: "Firebase Cloud Messaging (FCM)",
        category: "Push",
        team: "Google",
        desc_zh: "Google Firebase 云消息传递服务，用于跨平台可靠推送通知与数据消息。",
        desc_en: "Google's cross-platform messaging solution for reliably delivering push notifications and messages.",
        url: "https://firebase.google.com/products/cloud-messaging",
    },
    BuiltinRule {
        id: "builtin-comp-firebase",
        pattern: "com.google.firebase",
        label: "Firebase SDK",
        category: "SDK",
        team: "Google",
        desc_zh: "Google Firebase 移动开发平台核心组件，涵盖分析、认证、崩溃统计、远程配置等云服务。",
        desc_en: "Google Firebase app development platform SDK.",
        url: "https://firebase.google.com/",
    },
    BuiltinRule {
        id: "builtin-comp-admob",
        pattern: "com.google.android.gms.ads",
        label: "Google AdMob",
        category: "Ads",
        team: "Google",
        desc_zh: "Google 移动广告变现 SDK，支持横幅、插屏、激励视频及原生广告展示。",
        desc_en: "Google Mobile Ads (AdMob) monetization SDK.",
        url: "https://admob.google.com/",
    },
    BuiltinRule {
        id: "builtin-comp-gms",
        pattern: "com.google.android.gms",
        label: "Google Play Services",
        category: "SDK",
        team: "Google",
        desc_zh: "Google Play 服务客户端组件，提供定位、登录、支付、安全校验等系统级服务接入。",
        desc_en: "Google Play Services client SDK for Android.",
        url: "https://developers.google.com/android/guides/overview",
    },
    BuiltinRule {
        id: "builtin-comp-workmanager",
        pattern: "androidx.work.impl",
        label: "Jetpack WorkManager",
        category: "Framework",
        team: "Google",
        desc_zh: "Android Jetpack 官方后台任务调度库，支持带网络/电量约束的可靠持久化异步任务。",
        desc_en: "Jetpack WorkManager library for deferrable, guaranteed background work.",
        url: "https://developer.android.com/topic/libraries/architecture/workmanager",
    },
    BuiltinRule {
        id: "builtin-comp-fileprovider",
        pattern: "androidx.core.content.FileProvider",
        label: "AndroidX FileProvider",
        category: "Framework",
        team: "Google",
        desc_zh: "AndroidX 提供的安全文件共享 ContentProvider，通过 content:// URI 向外部应用临时授权访问文件。",
        desc_en: "AndroidX ContentProvider subclass for secure file sharing via content:// URIs.",
        url: "https://developer.android.com/reference/androidx/core/content/FileProvider",
    },
    BuiltinRule {
        id: "builtin-comp-profileinstaller",
        pattern: "androidx.profileinstaller",
        label: "Jetpack ProfileInstaller",
        category: "Framework",
        team: "Google",
        desc_zh: "用于在安装或首次启动阶段向 ART 运行时写入 Baseline Profile，显著加速应用冷启动与滑动流畅度。",
        desc_en: "Installs Baseline Profiles into ART to improve app startup and runtime performance.",
        url: "https://developer.android.com/topic/performance/baselineprofiles/overview",
    },
    BuiltinRule {
        id: "builtin-comp-startup",
        pattern: "androidx.startup",
        label: "Jetpack App Startup",
        category: "Framework",
        team: "Google",
        desc_zh: "AndroidX 统一初始化框架，通过单个共享 ContentProvider 管理各组件初始化顺序，减少启动开销。",
        desc_en: "AndroidX library that provides a straightforward, performant way to initialize components at app startup.",
        url: "https://developer.android.com/topic/libraries/app-startup",
    },
    BuiltinRule {
        id: "builtin-comp-jpush",
        pattern: "cn.jpush.android",
        label: "极光推送 (JPush)",
        category: "Push",
        team: "极光 (Aurora Mobile)",
        desc_zh: "国内常用的第三方移动消息推送 SDK，集成多厂商系统级推送通道。",
        desc_en: "Aurora Mobile JPush notification SDK for Android.",
        url: "https://www.jiguang.cn/push",
    },
    BuiltinRule {
        id: "builtin-comp-getui",
        pattern: "com.igexin",
        label: "个推 (GeTui)",
        category: "Push",
        team: "每日互动 (GeTui)",
        desc_zh: "个推消息推送与用户画像服务 SDK。",
        desc_en: "GeTui push notification and messaging SDK.",
        url: "https://www.getui.com/",
    },
    BuiltinRule {
        id: "builtin-comp-mipush",
        pattern: "com.xiaomi.mipush",
        label: "小米推送 (MiPush)",
        category: "Push",
        team: "Xiaomi",
        desc_zh: "小米开放平台提供的系统级消息推送通道 SDK。",
        desc_en: "Xiaomi MiPush system-level push notification SDK.",
        url: "https://dev.mi.com/console/appservice/push.html",
    },
    BuiltinRule {
        id: "builtin-comp-hms-push",
        pattern: "com.huawei.hms.push",
        label: "华为推送 (HMS Push)",
        category: "Push",
        team: "Huawei",
        desc_zh: "华为 HMS Core 推送服务，提供面向华为与荣耀设备的系统级长连接推送。",
        desc_en: "Huawei HMS Push Kit messaging service.",
        url: "https://developer.huawei.com/consumer/cn/hms/huawei-pushkit",
    },
    BuiltinRule {
        id: "builtin-comp-hms",
        pattern: "com.huawei.hms",
        label: "华为 HMS Core",
        category: "SDK",
        team: "Huawei",
        desc_zh: "华为移动服务核心能力套件，涵盖账号、地图、定位、支付与分析等服务。",
        desc_en: "Huawei Mobile Services (HMS) Core SDK.",
        url: "https://developer.huawei.com/consumer/cn/hms",
    },
    BuiltinRule {
        id: "builtin-comp-umeng",
        pattern: "com.umeng",
        label: "友盟+ (Umeng)",
        category: "Analytics",
        team: "友盟+ (Alibaba)",
        desc_zh: "友盟移动应用统计分析、性能监控与社交分享 SDK。",
        desc_en: "Umeng mobile analytics, APM, and sharing SDK.",
        url: "https://www.umeng.com/",
    },
    BuiltinRule {
        id: "builtin-comp-wechat",
        pattern: "com.tencent.mm.opensdk",
        label: "微信 OpenSDK",
        category: "SDK",
        team: "Tencent",
        desc_zh: "微信开放平台 SDK，用于接入微信登录、朋友圈/好友分享、小程序跳转与微信支付。",
        desc_en: "WeChat Open Platform SDK for login, sharing, Mini Program launch, and payment.",
        url: "https://open.weixin.qq.com/",
    },
    BuiltinRule {
        id: "builtin-comp-alipay",
        pattern: "com.alipay.sdk",
        label: "支付宝 SDK (Alipay)",
        category: "Payment",
        team: "Ant Group",
        desc_zh: "支付宝开放平台移动支付与授权登录 SDK。",
        desc_en: "Alipay mobile payment and authorization SDK.",
        url: "https://open.alipay.com/",
    },
    BuiltinRule {
        id: "builtin-comp-pangle",
        pattern: "com.bytedance.sdk.openadsdk",
        label: "穿山甲广告 (Pangle)",
        category: "Ads",
        team: "ByteDance",
        desc_zh: "字节跳动旗下穿山甲移动广告变现 SDK，支持开屏、信息流与激励视频广告。",
        desc_en: "ByteDance Pangle mobile advertising and monetization SDK.",
        url: "https://www.csjplatform.com/",
    },
    BuiltinRule {
        id: "builtin-comp-gdt",
        pattern: "com.qq.e.ads",
        label: "腾讯优量汇广告",
        category: "Ads",
        team: "Tencent",
        desc_zh: "腾讯广告（原广点通）移动应用流量变现 SDK。",
        desc_en: "Tencent Advertising (Youlianghui / GDT) mobile ads SDK.",
        url: "https://adnet.qq.com/",
    },
    BuiltinRule {
        id: "builtin-comp-amap",
        pattern: "com.amap.api",
        label: "高德地图 (AMap)",
        category: "SDK",
        team: "高德 (Alibaba)",
        desc_zh: "高德开放平台 Android 地图渲染、精准定位、导航与 POI 检索 SDK。",
        desc_en: "AMap (AutoNavi) mapping, geolocation, and navigation SDK.",
        url: "https://lbs.amap.com/",
    },
    BuiltinRule {
        id: "builtin-comp-flutter",
        pattern: "io.flutter.embedding",
        label: "Flutter Embedding",
        category: "Framework",
        team: "Google",
        desc_zh: "Flutter Android 宿主嵌入层（FlutterActivity / FlutterFragment），负责承载引擎生命周期与平台通道。",
        desc_en: "Flutter Android embedding layer hosting the Dart/Skia engine and platform channels.",
        url: "https://flutter.dev/",
    },
    BuiltinRule {
        id: "builtin-comp-sentry",
        pattern: "io.sentry",
        label: "Sentry",
        category: "Analytics",
        team: "Sentry",
        desc_zh: "开源应用性能监控（APM）与异常崩溃追踪平台客户端 SDK。",
        desc_en: "Open-source error tracking and performance monitoring SDK.",
        url: "https://sentry.io/",
    },
    BuiltinRule {
        id: "builtin-comp-leakcanary",
        pattern: "leakcanary",
        label: "LeakCanary",
        category: "Analytics",
        team: "Square",
        desc_zh: "Square 开源的 Android 内存泄漏自动检测工具（一般仅应出现在 Debug 构建中）。",
        desc_en: "Square's memory leak detection library for Android (typically for debug builds).",
        url: "https://square.github.io/leakcanary/",
    },
];

/// 内置 iOS Frameworks / Dylibs 知识库（让 iOS 预览也能像 LibChecker 一样点击查详情）
const BUILTIN_IOS_FRAMEWORKS: &[BuiltinRule] = &[
    BuiltinRule {
        id: "ios-flutter",
        pattern: "flutter",
        label: "Flutter Engine",
        category: "Framework",
        team: "Google",
        desc_zh: "Flutter iOS 核心渲染引擎框架（Flutter.framework），内置 Impeller/Skia 图形引擎与 Dart VM。",
        desc_en: "Flutter iOS core rendering engine framework with Impeller/Skia and Dart runtime.",
        url: "https://flutter.dev/",
    },
    BuiltinRule {
        id: "ios-flutter-app",
        pattern: "app",
        label: "Flutter Dart AOT (App.framework)",
        category: "Framework",
        team: "Google",
        desc_zh: "Flutter Release 构建编译出的 iOS Dart AOT 业务框架，承载应用的全部 Dart 业务代码。",
        desc_en: "Compiled Dart AOT application framework for Flutter iOS release builds.",
        url: "https://flutter.dev/",
    },
    BuiltinRule {
        id: "ios-unity",
        pattern: "unityframework",
        label: "Unity Engine",
        category: "Framework",
        team: "Unity Technologies",
        desc_zh: "Unity 跨平台 2D/3D 游戏与实时交互渲染引擎 iOS 核心框架。",
        desc_en: "Unity cross-platform 2D/3D game and real-time rendering engine framework.",
        url: "https://unity.com/",
    },
    BuiltinRule {
        id: "ios-hermes",
        pattern: "hermes",
        label: "Hermes JS Engine",
        category: "Framework",
        team: "Meta",
        desc_zh: "Meta 专为 React Native 打造的轻量级 JavaScript 字节码引擎，优化冷启动与内存占用。",
        desc_en: "Open-source JavaScript engine optimized for running React Native apps.",
        url: "https://hermesengine.dev/",
    },
    BuiltinRule {
        id: "ios-react",
        pattern: "react",
        label: "React Native",
        category: "Framework",
        team: "Meta",
        desc_zh: "Meta 开源跨平台移动应用框架，通过桥接或 JSI 将 React 组件映射为 iOS 原生视图。",
        desc_en: "Meta's cross-platform native mobile framework powered by React.",
        url: "https://reactnative.dev/",
    },
    BuiltinRule {
        id: "ios-capacitor",
        pattern: "capacitor",
        label: "Capacitor",
        category: "Framework",
        team: "Ionic",
        desc_zh: "Ionic 推出的现代跨平台混合应用运行时，通过 WKWebView 与原生插件桥接 Web 应用。",
        desc_en: "Cross-platform native runtime for building Web Native iOS and Android apps.",
        url: "https://capacitorjs.com/",
    },
    BuiltinRule {
        id: "ios-cordova",
        pattern: "cordova",
        label: "Apache Cordova",
        category: "Framework",
        team: "Apache Software Foundation",
        desc_zh: "经典混合应用开发框架，允许使用 HTML/CSS/JS 访问 iOS 原生设备能力。",
        desc_en: "Open-source hybrid mobile framework wrapping web apps in a native WebView shell.",
        url: "https://cordova.apache.org/",
    },
    BuiltinRule {
        id: "ios-alamofire",
        pattern: "alamofire",
        label: "Alamofire",
        category: "SDK",
        team: "Alamofire Software Foundation",
        desc_zh: "Swift 生态最流行的 HTTP 网络请求库，封装 URLSession 并提供链式 API、自动校验与拦截器。",
        desc_en: "Elegant HTTP networking library written in Swift.",
        url: "https://github.com/Alamofire/Alamofire",
    },
    BuiltinRule {
        id: "ios-afnetworking",
        pattern: "afnetworking",
        label: "AFNetworking",
        category: "SDK",
        team: "AFNetworking",
        desc_zh: "经典 Objective-C 网络请求框架，广泛存在于传统 iOS/macOS 项目中。",
        desc_en: "A delightful networking framework for iOS, macOS, watchOS, and tvOS in Objective-C.",
        url: "https://github.com/AFNetworking/AFNetworking",
    },
    BuiltinRule {
        id: "ios-sdwebimage",
        pattern: "sdwebimage",
        label: "SDWebImage",
        category: "SDK",
        team: "SDWebImage",
        desc_zh: "iOS 异步网络图片加载与多级内存/磁盘缓存框架，支持 WebP/AVIF/GIF 解码。",
        desc_en: "Asynchronous image downloader with memory and disk cache support for Apple platforms.",
        url: "https://github.com/SDWebImage/SDWebImage",
    },
    BuiltinRule {
        id: "ios-kingfisher",
        pattern: "kingfisher",
        label: "Kingfisher",
        category: "SDK",
        team: "Wei Wang (onevcat)",
        desc_zh: "纯 Swift 编写的轻量级异步图片下载与缓存库，广泛用于现代 Swift/SwiftUI 应用。",
        desc_en: "Lightweight, pure-Swift library for downloading and caching images from the web.",
        url: "https://github.com/onevcat/Kingfisher",
    },
    BuiltinRule {
        id: "ios-lottie",
        pattern: "lottie",
        label: "Airbnb Lottie",
        category: "SDK",
        team: "Airbnb",
        desc_zh: "矢量动画实时渲染引擎，可直接解析并播放 After Effects 导出的 JSON/dotLottie 动画。",
        desc_en: "Natively renders After Effects vector animations in real time on iOS.",
        url: "https://github.com/airbnb/lottie-ios",
    },
    BuiltinRule {
        id: "ios-snapkit",
        pattern: "snapkit",
        label: "SnapKit",
        category: "SDK",
        team: "SnapKit",
        desc_zh: "Swift DSL 自动布局库，用简洁可读的链式语法替代冗长的 NSLayoutConstraint。",
        desc_en: "A Swift Autolayout DSL for iOS and macOS.",
        url: "https://github.com/SnapKit/SnapKit",
    },
    BuiltinRule {
        id: "ios-realm",
        pattern: "realm",
        label: "Realm Database",
        category: "SDK",
        team: "MongoDB",
        desc_zh: "面向移动端的高性能面向对象嵌入式数据库，零拷贝读取并支持响应式数据观察。",
        desc_en: "Mobile-first object database designed as a fast alternative to SQLite and Core Data.",
        url: "https://github.com/realm/realm-swift",
    },
    BuiltinRule {
        id: "ios-wcdb",
        pattern: "wcdb",
        label: "Tencent WCDB",
        category: "SDK",
        team: "Tencent (WeChat)",
        desc_zh: "微信团队开源的高效易用移动端 SQLite 封装框架，支持 SQLCipher 加密、损坏修复与多线程并发。",
        desc_en: "WeChat's cross-platform SQLite database framework with encryption and corruption recovery.",
        url: "https://github.com/Tencent/wcdb",
    },
    BuiltinRule {
        id: "ios-mmkv",
        pattern: "mmkv",
        label: "Tencent MMKV",
        category: "SDK",
        team: "Tencent (WeChat)",
        desc_zh: "基于 mmap 内存映射与 Protobuf 编码的高性能通用键值存储组件，读写性能远超 UserDefaults。",
        desc_en: "Efficient, small mobile key-value storage framework based on mmap and Protobuf.",
        url: "https://github.com/Tencent/MMKV",
    },
    BuiltinRule {
        id: "ios-fmdb",
        pattern: "fmdb",
        label: "FMDB",
        category: "SDK",
        team: "Gus Mueller",
        desc_zh: "Objective-C 封装的 SQLite 数据库操作库，提供线程安全的 FMDatabaseQueue 接口。",
        desc_en: "A Cocoa / Objective-C wrapper around SQLite.",
        url: "https://github.com/ccgus/fmdb",
    },
    BuiltinRule {
        id: "ios-firebase",
        pattern: "firebase",
        label: "Firebase SDK",
        category: "SDK",
        team: "Google",
        desc_zh: "Google Firebase Apple 平台套件，涵盖云消息、崩溃上报、统计分析与远程配置。",
        desc_en: "Google Firebase SDK for Apple platforms.",
        url: "https://github.com/firebase/firebase-ios-sdk",
    },
    BuiltinRule {
        id: "ios-admob",
        pattern: "googlemobileads",
        label: "Google AdMob",
        category: "Ads",
        team: "Google",
        desc_zh: "Google iOS 移动广告 SDK，支持原生、插屏、横幅及激励视频广告。",
        desc_en: "Google Mobile Ads SDK for iOS.",
        url: "https://developers.google.com/admob/ios/quick-start",
    },
    BuiltinRule {
        id: "ios-sentry",
        pattern: "sentry",
        label: "Sentry",
        category: "Analytics",
        team: "Sentry",
        desc_zh: "开源崩溃报告与性能追踪 SDK，自动捕获 Mach 异常、Swift/ObjC 崩溃和卡顿堆栈。",
        desc_en: "Open-source crash reporting and performance monitoring SDK for Apple platforms.",
        url: "https://github.com/getsentry/sentry-cocoa",
    },
    BuiltinRule {
        id: "ios-bugly",
        pattern: "bugly",
        label: "Tencent Bugly",
        category: "Analytics",
        team: "Tencent",
        desc_zh: "腾讯异常上报与线上质量监控平台 iOS SDK。",
        desc_en: "Tencent Bugly crash reporting and quality monitoring SDK.",
        url: "https://bugly.qq.com/",
    },
    BuiltinRule {
        id: "ios-webrtc",
        pattern: "webrtc",
        label: "WebRTC",
        category: "SDK",
        team: "Google / WebRTC",
        desc_zh: "开源实时音视频通信框架，提供低延迟点对点音频、视频与 DataChannel 传输。",
        desc_en: "Open-source real-time voice, video, and data communication framework.",
        url: "https://webrtc.org/",
    },
    BuiltinRule {
        id: "ios-openssl",
        pattern: "openssl",
        label: "OpenSSL",
        category: "Security",
        team: "OpenSSL Project",
        desc_zh: "广泛使用的开源 TLS/SSL 通信协议与密码学算法库（常见于证书签发、加解密与网络工具）。",
        desc_en: "Robust commercial-grade toolkit for TLS/SSL protocols and general-purpose cryptography.",
        url: "https://www.openssl.org/",
    },
    BuiltinRule {
        id: "ios-boringssl",
        pattern: "boringssl",
        label: "BoringSSL",
        category: "Security",
        team: "Google",
        desc_zh: "Google 维护的 OpenSSL 分支，常作为 gRPC、Cronet 或 Firebase 网络层的底层加密引擎。",
        desc_en: "Google's fork of OpenSSL used by Chrome, gRPC, and Firebase.",
        url: "https://boringssl.googlesource.com/boringssl/",
    },
    BuiltinRule {
        id: "ios-sqlcipher",
        pattern: "sqlcipher",
        label: "SQLCipher",
        category: "Security",
        team: "Zetetic",
        desc_zh: "为 SQLite 提供透明 256 位 AES 全库加密的开源安全扩展。",
        desc_en: "Open-source extension providing transparent 256-bit AES encryption of SQLite databases.",
        url: "https://www.zetetic.net/sqlcipher/",
    },
    BuiltinRule {
        id: "ios-libpag",
        pattern: "libpag",
        label: "Tencent PAG",
        category: "SDK",
        team: "Tencent",
        desc_zh: "腾讯开源的便携式动效渲染引擎，支持硬件加速播放 AE 动效与动态文本/图片替换。",
        desc_en: "Tencent's Portable Animated Graphics rendering engine for After Effects animations.",
        url: "https://pag.io/",
    },
    BuiltinRule {
        id: "ios-ffmpeg",
        pattern: "ffmpeg",
        label: "FFmpeg",
        category: "SDK",
        team: "FFmpeg Team",
        desc_zh: "业界标准的开源音视频编解码、转码与流媒体处理多媒体框架。",
        desc_en: "Leading open-source multimedia framework for decoding, encoding, and streaming audio/video.",
        url: "https://ffmpeg.org/",
    },
    BuiltinRule {
        id: "ios-rxswift",
        pattern: "rxswift",
        label: "RxSwift",
        category: "Framework",
        team: "ReactiveX",
        desc_zh: "ReactiveX 响应式编程范式的 Swift 实现，用于异步事件流编排与数据绑定。",
        desc_en: "Reactive Programming in Swift (ReactiveX).",
        url: "https://github.com/ReactiveX/RxSwift",
    },
    BuiltinRule {
        id: "ios-frida",
        pattern: "frida",
        label: "Frida Gadget",
        category: "Security",
        team: "Frida",
        desc_zh: "嵌入式 Frida 动态分析与运行时 Hook 注入库，用于非越狱设备动态调试或逆向研究。",
        desc_en: "Embedded Frida dynamic instrumentation gadget for runtime hooking on iOS.",
        url: "https://frida.re/",
    },
    BuiltinRule {
        id: "ios-substrate",
        pattern: "substrate",
        label: "Cydia Substrate / Substitute",
        category: "Security",
        team: "Jay Freeman (saurik)",
        desc_zh: "iOS 越狱/注入生态经典 Hook 运行时库，用于 Objective-C/C 函数替换与插件加载。",
        desc_en: "Classic iOS tweak injection and method hooking runtime.",
        url: "https://www.cydiasubstrate.com/",
    },
    BuiltinRule {
        id: "ios-ellekit",
        pattern: "ellekit",
        label: "ElleKit Tweak Injector",
        category: "Security",
        team: "Evelyn (evelyneee)",
        desc_zh: "面向现代 arm64e / Rootless iOS 的开源函数 Hook 与插件注入框架。",
        desc_en: "Modern open-source tweak injection and hooking framework for arm64e iOS.",
        url: "https://github.com/tealbathingsuit/ellekit",
    },
    BuiltinRule {
        id: "ios-zsign",
        pattern: "zsign",
        label: "ZSign",
        category: "Security",
        team: "zhlynn",
        desc_zh: "开源跨平台 iOS IPA 重签名核心库，常用于自签工具与侧载签名器。",
        desc_en: "Open-source cross-platform iOS code signing library for IPA resigning.",
        url: "https://github.com/zhlynn/zsign",
    },
    BuiltinRule {
        id: "ios-openssl-alt",
        pattern: "libcrypto",
        label: "OpenSSL Crypto",
        category: "Security",
        team: "OpenSSL Project",
        desc_zh: "OpenSSL 核心密码学动态库，提供哈希、对称/非对称加密及 X.509 证书处理能力。",
        desc_en: "OpenSSL core cryptography library (hashes, ciphers, X.509 certificates).",
        url: "https://www.openssl.org/",
    },
];
