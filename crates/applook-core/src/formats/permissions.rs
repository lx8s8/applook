//! 跨平台权限风险分级与双语说明库（支持 Android / HarmonyOS / iOS）
//! 100% 纯离线静态匹配，按 High / Medium / Normal 分级并附简明用途解释。

use crate::model::PermissionInfo;

struct PermRule {
    suffix: &'static str,
    risk: &'static str,
    category: &'static str,
    zh: &'static str,
    en: &'static str,
}

const RULES: &[PermRule] = &[
    // ---------------- Android 高危 / 特殊权限 ----------------
    PermRule { suffix: "BIND_ACCESSIBILITY_SERVICE", risk: "high", category: "Accessibility", zh: "无障碍服务（可读取屏幕内容并模拟点击）", en: "Accessibility service (read screen & simulate taps)" },
    PermRule { suffix: "SYSTEM_ALERT_WINDOW", risk: "high", category: "Overlay", zh: "悬浮窗权限（在其他应用上层绘制窗口）", en: "Draw overlay windows over other apps" },
    PermRule { suffix: "REQUEST_INSTALL_PACKAGES", risk: "high", category: "Install", zh: "请求安装未知来源应用包", en: "Request installing third-party APK packages" },
    PermRule { suffix: "REQUEST_DELETE_PACKAGES", risk: "high", category: "Install", zh: "请求卸载其他应用", en: "Request uninstalling other packages" },
    PermRule { suffix: "QUERY_ALL_PACKAGES", risk: "high", category: "Device", zh: "读取设备上所有已安装应用列表", en: "Query all installed applications on device" },
    PermRule { suffix: "MANAGE_EXTERNAL_STORAGE", risk: "high", category: "Storage", zh: "管理设备全部共享存储文件（所有文件访问权）", en: "Broad read/write access to all shared storage files" },
    PermRule { suffix: "PACKAGE_USAGE_STATS", risk: "high", category: "Usage", zh: "读取其他应用使用时长与前台状态", en: "Read app usage history and foreground stats" },
    PermRule { suffix: "WRITE_SETTINGS", risk: "high", category: "System", zh: "修改系统全局设置", en: "Modify global system settings" },
    PermRule { suffix: "BIND_DEVICE_ADMIN", risk: "high", category: "Admin", zh: "设备管理器权限（锁屏/擦除数据等）", en: "Device administrator capabilities" },
    PermRule { suffix: "READ_SMS", risk: "high", category: "SMS", zh: "读取短信内容（含验证码）", en: "Read SMS messages" },
    PermRule { suffix: "SEND_SMS", risk: "high", category: "SMS", zh: "直接发送短信（可能产生资费）", en: "Send SMS messages directly" },
    PermRule { suffix: "RECEIVE_SMS", risk: "high", category: "SMS", zh: "拦截或监听收到的短信", en: "Receive and inspect incoming SMS" },
    PermRule { suffix: "CALL_PHONE", risk: "high", category: "Phone", zh: "不经确认直接拨打电话", en: "Directly initiate phone calls" },
    PermRule { suffix: "READ_CALL_LOG", risk: "high", category: "Phone", zh: "读取通话记录", en: "Read call history log" },
    PermRule { suffix: "WRITE_CALL_LOG", risk: "high", category: "Phone", zh: "写入或修改通话记录", en: "Modify call history log" },
    PermRule { suffix: "PROCESS_OUTGOING_CALLS", risk: "high", category: "Phone", zh: "监听或重定向呼出电话", en: "Monitor or redirect outgoing calls" },
    PermRule { suffix: "READ_CONTACTS", risk: "high", category: "Contacts", zh: "读取手机通讯录联系人", en: "Read contacts address book" },
    PermRule { suffix: "WRITE_CONTACTS", risk: "high", category: "Contacts", zh: "修改或删除通讯录联系人", en: "Modify contacts address book" },
    PermRule { suffix: "ACCESS_BACKGROUND_LOCATION", risk: "high", category: "Location", zh: "后台持续获取精确位置", en: "Access location continuously in the background" },
    PermRule { suffix: "CAMERA", risk: "high", category: "Camera", zh: "使用摄像头拍照或录像", en: "Access camera for photos and video" },
    PermRule { suffix: "RECORD_AUDIO", risk: "high", category: "Microphone", zh: "使用麦克风录音", en: "Record audio via microphone" },
    PermRule { suffix: "READ_PHONE_STATE", risk: "high", category: "Phone", zh: "读取手机状态、SIM 卡及设备标识", en: "Read phone state, SIM info and device identifiers" },
    PermRule { suffix: "READ_PHONE_NUMBERS", risk: "high", category: "Phone", zh: "读取本机手机号码", en: "Read device phone numbers" },
    PermRule { suffix: "GET_ACCOUNTS", risk: "high", category: "Accounts", zh: "访问设备已登录账号列表", en: "Access list of accounts on device" },
    PermRule { suffix: "READ_LOGS", risk: "high", category: "System", zh: "读取系统底层日志", en: "Read low-level system log files" },
    // ---------------- Android 中危权限 ----------------
    PermRule { suffix: "ACCESS_FINE_LOCATION", risk: "medium", category: "Location", zh: "获取 GPS 精确位置", en: "Access precise GPS location" },
    PermRule { suffix: "ACCESS_COARSE_LOCATION", risk: "medium", category: "Location", zh: "获取基站/Wi-Fi 大致位置", en: "Access approximate network location" },
    PermRule { suffix: "READ_EXTERNAL_STORAGE", risk: "medium", category: "Storage", zh: "读取外部存储中的媒体与文件", en: "Read files from external storage" },
    PermRule { suffix: "WRITE_EXTERNAL_STORAGE", risk: "medium", category: "Storage", zh: "向外部存储写入或删除文件", en: "Write or delete files on external storage" },
    PermRule { suffix: "READ_MEDIA_IMAGES", risk: "medium", category: "Media", zh: "读取相册图片", en: "Read photo library images" },
    PermRule { suffix: "READ_MEDIA_VIDEO", risk: "medium", category: "Media", zh: "读取相册视频", en: "Read photo library videos" },
    PermRule { suffix: "READ_MEDIA_AUDIO", risk: "medium", category: "Media", zh: "读取本地音频文件", en: "Read local audio files" },
    PermRule { suffix: "READ_CALENDAR", risk: "medium", category: "Calendar", zh: "读取日历日程", en: "Read calendar events" },
    PermRule { suffix: "WRITE_CALENDAR", risk: "medium", category: "Calendar", zh: "创建或修改日历日程", en: "Create or modify calendar events" },
    PermRule { suffix: "BODY_SENSORS", risk: "medium", category: "Sensors", zh: "访问心率等健康传感器数据", en: "Access body and health sensors" },
    PermRule { suffix: "ACTIVITY_RECOGNITION", risk: "medium", category: "Sensors", zh: "识别步行/驾车等运动状态", en: "Recognize physical activity" },
    PermRule { suffix: "BLUETOOTH_SCAN", risk: "medium", category: "Bluetooth", zh: "扫描附近蓝牙设备", en: "Scan for nearby Bluetooth devices" },
    PermRule { suffix: "BLUETOOTH_CONNECT", risk: "medium", category: "Bluetooth", zh: "连接已配对的蓝牙设备", en: "Connect to paired Bluetooth devices" },
    PermRule { suffix: "NEARBY_WIFI_DEVICES", risk: "medium", category: "Network", zh: "发现并连接附近 Wi-Fi 设备", en: "Discover nearby Wi-Fi devices" },
    PermRule { suffix: "POST_NOTIFICATIONS", risk: "medium", category: "Notifications", zh: "发送系统通知栏消息", en: "Post system notifications" },
    PermRule { suffix: "USE_BIOMETRIC", risk: "medium", category: "Biometric", zh: "调用指纹/人脸生物识别", en: "Use biometric hardware authentication" },
    PermRule { suffix: "USE_FINGERPRINT", risk: "medium", category: "Biometric", zh: "调用指纹识别", en: "Use fingerprint hardware" },
    PermRule { suffix: "GET_TASKS", risk: "medium", category: "Usage", zh: "查询当前运行的任务栈", en: "Retrieve running tasks info" },
    // ---------------- HarmonyOS 敏感权限 ----------------
    PermRule { suffix: "ohos.permission.MICROPHONE", risk: "high", category: "Microphone", zh: "鸿蒙麦克风录音权限", en: "HarmonyOS microphone recording access" },
    PermRule { suffix: "ohos.permission.LOCATION_IN_BACKGROUND", risk: "high", category: "Location", zh: "鸿蒙后台持续定位权限", en: "HarmonyOS background location access" },
    PermRule { suffix: "ohos.permission.GET_INSTALLED_BUNDLE_LIST", risk: "high", category: "Device", zh: "读取已安装鸿蒙应用列表", en: "Query installed HarmonyOS bundles" },
    PermRule { suffix: "ohos.permission.SYSTEM_FLOAT_WINDOW", risk: "high", category: "Overlay", zh: "鸿蒙全局悬浮窗权限", en: "HarmonyOS system floating window" },
    PermRule { suffix: "ohos.permission.INSTALL_BUNDLE", risk: "high", category: "Install", zh: "安装鸿蒙应用包权限", en: "Install HarmonyOS application bundles" },
    PermRule { suffix: "ohos.permission.LOCATION", risk: "medium", category: "Location", zh: "获取设备地理位置", en: "Access device location" },
    PermRule { suffix: "ohos.permission.APPROXIMATELY_LOCATION", risk: "medium", category: "Location", zh: "获取模糊地理位置", en: "Access approximate location" },
    PermRule { suffix: "ohos.permission.READ_IMAGEVIDEO", risk: "medium", category: "Media", zh: "读取图库图片和视频", en: "Read gallery images and videos" },
    PermRule { suffix: "ohos.permission.WRITE_IMAGEVIDEO", risk: "medium", category: "Media", zh: "保存图片和视频到图库", en: "Save images and videos to gallery" },
    PermRule { suffix: "ohos.permission.ACCESS_BLUETOOTH", risk: "medium", category: "Bluetooth", zh: "访问和连接蓝牙设备", en: "Access and connect Bluetooth devices" },
    // ---------------- iOS Privacy UsageDescription ----------------
    PermRule { suffix: "NSUserTrackingUsageDescription", risk: "high", category: "Tracking", zh: "请求跨应用广告追踪 (IDFA / ATT)", en: "Request cross-app tracking (IDFA / ATT)" },
    PermRule { suffix: "NSLocationAlwaysAndWhenInUseUsageDescription", risk: "high", category: "Location", zh: "请求始终定位（含后台定位）", en: "Always access location including background" },
    PermRule { suffix: "NSLocationAlwaysUsageDescription", risk: "high", category: "Location", zh: "请求始终后台定位", en: "Always access background location" },
    PermRule { suffix: "NSCameraUsageDescription", risk: "high", category: "Camera", zh: "访问摄像头", en: "Access camera" },
    PermRule { suffix: "NSMicrophoneUsageDescription", risk: "high", category: "Microphone", zh: "访问麦克风", en: "Access microphone" },
    PermRule { suffix: "NSContactsUsageDescription", risk: "high", category: "Contacts", zh: "访问通讯录联系人", en: "Access contacts address book" },
    PermRule { suffix: "NSHealthShareUsageDescription", risk: "high", category: "Health", zh: "读取 Apple 健康数据", en: "Read Apple HealthKit data" },
    PermRule { suffix: "NSHealthUpdateUsageDescription", risk: "high", category: "Health", zh: "写入 Apple 健康数据", en: "Write Apple HealthKit data" },
    PermRule { suffix: "NSLocationWhenInUseUsageDescription", risk: "medium", category: "Location", zh: "使用应用期间获取定位", en: "Access location while using the app" },
    PermRule { suffix: "NSPhotoLibraryUsageDescription", risk: "medium", category: "Media", zh: "访问系统相册", en: "Access photo library" },
    PermRule { suffix: "NSPhotoLibraryAddUsageDescription", risk: "medium", category: "Media", zh: "保存照片到相册", en: "Add photos to library" },
    PermRule { suffix: "NSFaceIDUsageDescription", risk: "medium", category: "Biometric", zh: "调用面容 ID 验证", en: "Use Face ID authentication" },
    PermRule { suffix: "NSBluetoothAlwaysUsageDescription", risk: "medium", category: "Bluetooth", zh: "访问蓝牙设备", en: "Use Bluetooth access" },
    PermRule { suffix: "NSLocalNetworkUsageDescription", risk: "medium", category: "Network", zh: "发现并连接局域网设备", en: "Discover and connect local network devices" },
    PermRule { suffix: "NSCalendarsUsageDescription", risk: "medium", category: "Calendar", zh: "访问日历", en: "Access calendars" },
    PermRule { suffix: "NSMotionUsageDescription", risk: "medium", category: "Sensors", zh: "访问运动与健身数据", en: "Access motion and fitness activity" },
    PermRule { suffix: "NSSpeechRecognitionUsageDescription", risk: "medium", category: "Speech", zh: "使用语音识别", en: "Use speech recognition" },
];

/// 对权限字符串列表进行离线风险分级，并按 high -> medium -> normal 排序
pub fn classify_permissions(perms: &[String]) -> Vec<PermissionInfo> {
    let mut details: Vec<PermissionInfo> = perms.iter().map(|p| classify_one(p)).collect();
    details.sort_by(|a, b| {
        risk_rank(&a.risk)
            .cmp(&risk_rank(&b.risk))
            .then_with(|| a.name.cmp(&b.name))
    });
    details
}

fn classify_one(raw: &str) -> PermissionInfo {
    // 兼容 iOS "NSCameraUsageDescription: 用于扫码" 格式，取冒号前键名匹配
    let key = raw.split(':').next().unwrap_or(raw).trim();
    for r in RULES {
        let hit = if r.suffix.contains('.') || r.suffix.starts_with("NS") {
            key == r.suffix
        } else {
            key == r.suffix || key.ends_with(&format!(".{}", r.suffix))
        };
        if hit {
            return PermissionInfo {
                name: raw.to_string(),
                risk: r.risk.to_string(),
                category: Some(r.category.to_string()),
                desc_zh: Some(r.zh.to_string()),
                desc_en: Some(r.en.to_string()),
            };
        }
    }
    PermissionInfo {
        name: raw.to_string(),
        risk: "normal".to_string(),
        category: None,
        desc_zh: None,
        desc_en: None,
    }
}

fn risk_rank(risk: &str) -> u8 {
    match risk {
        "high" => 0,
        "medium" => 1,
        _ => 2,
    }
}
