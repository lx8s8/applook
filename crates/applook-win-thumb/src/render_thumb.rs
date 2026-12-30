//! 复用 applook-core 跨平台缩略图渲染引擎（保持 Windows COM 调用方接口兼容）

pub use applook_core::thumb::{
    badge_for_kind, badge_for_name_and_head, badge_for_path, compose_thumbnail_bgra,
    compose_thumbnail_png, compose_thumbnail_rgba,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compose_fallback_and_bgra_layout() {
        let buf = compose_thumbnail_bgra(None, "APK", [0x16, 0xA3, 0x4A], 128);
        assert_eq!(buf.len(), 128 * 128 * 4);
        // 四角应完全透明（alpha = 0）
        assert_eq!(buf[3], 0);
        // 中心区域应非透明
        let mid = (64 * 128 + 64) * 4;
        assert!(buf[mid + 3] > 200);
    }

    #[test]
    fn test_badge_for_name_and_head_stream_disambiguation() {
        assert_eq!(badge_for_name_and_head("installer.pkg", b"xar!\x00\x1c").0, "PKG");
        assert_eq!(badge_for_name_and_head("game.pkg", b"\x7fFIH\x00\x00").0, "PS5");
        assert_eq!(badge_for_name_and_head("game.pkg", b"\x7fCNT\x00\x00").0, "PS4");
        assert_eq!(badge_for_name_and_head("game.pkg", b"\x7fPKG\x80\x00").0, "PS3");
        assert_eq!(badge_for_name_and_head("title.nsp", b"PFS0").0, "NSP");
        assert_eq!(badge_for_name_and_head("4D530AA4", b"LIVE\x00\x00").0, "X360");
    }
}
