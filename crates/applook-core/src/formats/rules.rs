//! 内置轻量版 LibChecker 风格规则引擎（同时覆盖 Android .so / 组件 / 加固壳 与 iOS Frameworks / SDK）

/// 规则匹配结果：(显示名称, 分类)
pub type RuleMatch = (&'static str, &'static str);

/// 匹配 Android 原生库 (.so) 规则（参考 LibChecker-Rules）
pub fn match_android_native_lib(so_name: &str) -> Option<RuleMatch> {
    let lower = so_name.to_ascii_lowercase();

    // 1. 常见加固 / 保护壳检测
    const PACKERS: &[(&str, &str)] = &[
        ("libjiagu", "360 加固"),
        ("libshella", "腾讯乐固 (Legu)"),
        ("libshellx", "腾讯乐固 (Legu)"),
        ("libtup.so", "腾讯乐固 (Legu)"),
        ("libsgmain", "阿里聚安全 (AliGuard)"),
        ("libmobisec", "阿里聚安全 (AliGuard)"),
        ("libsecexe", "梆梆加固 (Bangcle)"),
        ("libdexhelper", "梆梆加固 (Bangcle)"),
        ("libexec.so", "爱加密 (Ijiami)"),
        ("libexecmain", "爱加密 (Ijiami)"),
        ("libbaiduprotect", "百度加固"),
        ("libchaosvmp", "娜迦加固 (Naga)"),
        ("libkwscmm", "几维安全 (KiwiSec)"),
        ("libdxbase", "顶象加固"),
        ("libnqshield", "网秦加固"),
        ("libvirbox", "深思数盾 (Virbox)"),
    ];
    for &(pat, label) in PACKERS {
        if lower.contains(pat) {
            return Some((label, "Packer"));
        }
    }

    // 2. 跨平台与游戏引擎框架
    const FRAMEWORKS: &[(&str, &str)] = &[
        ("libflutter.so", "Flutter"),
        ("libapp.so", "Flutter AOT App"),
        ("libreactnative", "React Native"),
        ("libhermes", "Hermes JS Engine (React Native)"),
        ("libjsc.so", "JavaScriptCore"),
        ("libfabricjni", "React Native Fabric"),
        ("libunity.so", "Unity Engine"),
        ("libil2cpp.so", "Unity IL2CPP"),
        ("libmain.so", "Unity / Native Main"),
        ("libue4.so", "Unreal Engine 4"),
        ("libunreal.so", "Unreal Engine 5"),
        ("libcocos", "Cocos Engine"),
        ("libweex", "Weex / UniApp"),
        ("libdcloud", "DCloud UniApp"),
        ("libmonosgen", "Xamarin / .NET MAUI"),
        ("libgodot", "Godot Engine"),
        ("libhippy", "Tencent Hippy"),
        ("liblynx", "ByteDance Lynx"),
        ("libkrn", "Kuikly / KRN"),
        ("libandroidx.graphics.path", "AndroidX Graphics Path"),
        ("libdatastore_shared_counter", "AndroidX DataStore"),
    ];
    for &(pat, label) in FRAMEWORKS {
        if lower.contains(pat) {
            return Some((label, "Framework"));
        }
    }

    // 3. 常见原生 SDK / 多媒体 / AI / 数据库 / 网络库
    const SDKS: &[(&str, &str)] = &[
        ("libmmkv.so", "Tencent MMKV"),
        ("libwcdb", "Tencent WCDB"),
        ("libmarsxlog", "Tencent Mars XLog"),
        ("libbugly", "Tencent Bugly"),
        ("libtbs", "Tencent TBS X5"),
        ("libcronet", "Chromium Cronet"),
        ("libconscrypt", "Conscrypt TLS"),
        ("libboringssl", "BoringSSL"),
        ("libssl.so", "OpenSSL"),
        ("libcrypto.so", "OpenSSL Crypto"),
        ("libsqlcipher", "SQLCipher"),
        ("librealm", "Realm Database"),
        ("libobjectbox", "ObjectBox"),
        ("libffmpeg", "FFmpeg"),
        ("libavcodec", "FFmpeg (libavcodec)"),
        ("libavformat", "FFmpeg (libavformat)"),
        ("libijkffmpeg", "Bilibili ijkplayer"),
        ("libijkplayer", "Bilibili ijkplayer"),
        ("libpag.so", "Tencent PAG"),
        ("libopencv", "OpenCV"),
        ("libncnn", "Tencent NCNN"),
        ("libmnn", "Alibaba MNN"),
        ("libtensorflowlite", "TensorFlow Lite"),
        ("libonnxruntime", "ONNX Runtime"),
        ("libmediapipe", "Google MediaPipe"),
        ("libwebrtc", "WebRTC"),
        ("libagora", "Agora RTC"),
        ("libtrtc", "Tencent TRTC"),
        ("libsentry", "Sentry Crash Reporting"),
        ("libcrashlytics", "Firebase Crashlytics"),
        ("libjcore", "JPush (极光推送)"),
        ("libamap", "高德地图 (AMap)"),
        ("libbaidumap", "百度地图 (Baidu Map)"),
        ("liblocsdk", "百度定位 SDK"),
        ("libumeng", "友盟 (Umeng)"),
        ("libxcrash", "xCrash"),
        ("libshadowhook", "ByteDance ShadowHook"),
        ("libbytehook", "ByteDance ByteHook"),
        ("libdobby", "Dobby Hook"),
        ("libfrida", "Frida Gadget"),
        ("libyoga", "Meta Yoga Layout"),
        ("libimagepipeline", "Meta Fresco"),
        ("libgifimage", "Meta Fresco GIF"),
        ("libwebp", "libwebp"),
        ("libskia", "Skia Graphics"),
        ("libv8", "V8 JS Engine"),
        ("libquickjs", "QuickJS"),
        ("liblua", "Lua Runtime"),
        ("libpython", "Python Runtime"),
    ];
    for &(pat, label) in SDKS {
        if lower.contains(pat) {
            return Some((label, "SDK"));
        }
    }

    None
}

/// 匹配 Android 四大组件类名规则（参考 LibChecker-Rules components）
pub fn match_android_component(class_name: &str) -> Option<RuleMatch> {
    const COMPONENT_RULES: &[(&str, &str, &str)] = &[
        ("com.google.firebase.messaging", "Firebase Cloud Messaging (FCM)", "Push"),
        ("com.google.firebase", "Firebase SDK", "SDK"),
        ("com.google.android.gms.ads", "Google AdMob", "Ads"),
        ("com.google.android.gms", "Google Play Services", "SDK"),
        ("androidx.work.impl", "AndroidX WorkManager", "Framework"),
        ("androidx.core.content.FileProvider", "AndroidX FileProvider", "Framework"),
        ("androidx.profileinstaller", "AndroidX ProfileInstaller", "Framework"),
        ("androidx.startup", "AndroidX App Startup", "Framework"),
        ("cn.jpush.android", "极光推送 (JPush)", "Push"),
        ("com.igexin", "个推 (GeTui)", "Push"),
        ("com.xiaomi.mipush", "小米推送 (MiPush)", "Push"),
        ("com.huawei.hms.push", "华为推送 (HMS Push)", "Push"),
        ("com.huawei.hms", "华为 HMS Core", "SDK"),
        ("com.heytap.msp.push", "OPPO 推送 (OPush)", "Push"),
        ("com.vivo.push", "VIVO 推送 (VPush)", "Push"),
        ("com.meizu.cloud.pushsdk", "魅族推送", "Push"),
        ("com.umeng", "友盟统计 (Umeng)", "Analytics"),
        ("com.tencent.mm.opensdk", "微信 OpenSDK", "SDK"),
        ("com.tencent.tauth", "QQ 互联 SDK", "SDK"),
        ("com.tencent.bugly", "Tencent Bugly", "Analytics"),
        ("com.tencent.smtt", "Tencent TBS X5", "SDK"),
        ("com.alipay.sdk", "支付宝 SDK (Alipay)", "Payment"),
        ("com.bytedance.sdk.openadsdk", "穿山甲广告 (Pangle)", "Ads"),
        ("com.qq.e.ads", "腾讯优量汇广告", "Ads"),
        ("com.amap.api", "高德地图 (AMap)", "SDK"),
        ("com.baidu.location", "百度定位 SDK", "SDK"),
        ("com.baidu.mapapi", "百度地图 SDK", "SDK"),
        ("io.flutter.embedding", "Flutter Embedding", "Framework"),
        ("com.facebook.react", "React Native", "Framework"),
        ("com.unity3d.player", "Unity Player", "Framework"),
        ("io.dcloud", "DCloud UniApp", "Framework"),
        ("leakcanary", "LeakCanary (Debug)", "Debug"),
        ("io.sentry", "Sentry", "Analytics"),
        ("com.appsflyer", "AppsFlyer", "Analytics"),
        ("com.adjust.sdk", "Adjust Analytics", "Analytics"),
        ("com.sensorsdata", "神策数据 (SensorsData)", "Analytics"),
        ("com.talkingdata", "TalkingData", "Analytics"),
    ];

    for &(prefix, label, cat) in COMPONENT_RULES {
        if class_name.starts_with(prefix) || class_name.contains(prefix) {
            return Some((label, cat));
        }
    }
    None
}

/// 匹配 iOS Frameworks / Dylib 规则（对标 LibChecker 的 iOS 规则库）
pub fn match_ios_framework(name: &str) -> Option<RuleMatch> {
    let clean = name
        .trim_end_matches(".framework")
        .trim_end_matches(".dylib")
        .to_ascii_lowercase();

    const IOS_RULES: &[(&str, &str, &str)] = &[
        ("flutter", "Flutter Engine", "Framework"),
        ("app", "Flutter Dart AOT (App.framework)", "Framework"),
        ("unityframework", "Unity Engine", "Framework"),
        ("hermes", "Hermes JS Engine (React Native)", "Framework"),
        ("react", "React Native", "Framework"),
        ("capacitor", "Capacitor", "Framework"),
        ("cordova", "Apache Cordova", "Framework"),
        ("weexsdk", "Weex", "Framework"),
        ("dcloud", "DCloud UniApp", "Framework"),
        ("alamofire", "Alamofire Networking", "SDK"),
        ("afnetworking", "AFNetworking", "SDK"),
        ("sdwebimage", "SDWebImage", "SDK"),
        ("kingfisher", "Kingfisher Image", "SDK"),
        ("lottie", "Airbnb Lottie", "SDK"),
        ("snapkit", "SnapKit AutoLayout", "SDK"),
        ("masonry", "Masonry AutoLayout", "SDK"),
        ("realm", "Realm Database", "SDK"),
        ("wcdb", "Tencent WCDB", "SDK"),
        ("mmkv", "Tencent MMKV", "SDK"),
        ("fmdb", "FMDB SQLite", "SDK"),
        ("firebase", "Firebase SDK", "SDK"),
        ("googlemobileads", "Google AdMob", "Ads"),
        ("googlesignin", "Google Sign-In", "SDK"),
        ("sentry", "Sentry Crash Reporting", "Analytics"),
        ("bugly", "Tencent Bugly", "Analytics"),
        ("crashlytics", "Firebase Crashlytics", "Analytics"),
        ("appsflyer", "AppsFlyer", "Analytics"),
        ("umeng", "友盟 (Umeng)", "Analytics"),
        ("amap", "高德地图 (AMap)", "SDK"),
        ("baidumap", "百度地图 (Baidu Map)", "SDK"),
        ("webrtc", "WebRTC", "SDK"),
        ("agora", "Agora RTC", "SDK"),
        ("txliteavsdk", "Tencent LiteAV / TRTC", "SDK"),
        ("openssl", "OpenSSL", "Security"),
        ("boringssl", "BoringSSL", "Security"),
        ("sqlcipher", "SQLCipher", "Security"),
        ("libpag", "Tencent PAG", "SDK"),
        ("ffmpeg", "FFmpeg", "SDK"),
        ("rxswift", "RxSwift", "Framework"),
        ("protobuf", "Protocol Buffers", "SDK"),
        ("grpc", "gRPC", "SDK"),
        ("frida", "Frida Gadget", "Security"),
        ("substrate", "Cydia Substrate / Substitute", "Security"),
        ("ellekit", "ElleKit Tweak Injector", "Security"),
    ];

    for &(pat, label, cat) in IOS_RULES {
        if clean == pat || clean.contains(pat) {
            return Some((label, cat));
        }
    }
    None
}
