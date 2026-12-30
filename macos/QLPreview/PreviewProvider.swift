import Foundation
import Quartz
import UniformTypeIdentifiers

/// 现代数据驱动 Quick Look 预览扩展（兼容 macOS 15+ / 26 / 27 及 RustyFiles macOS 端）
final class PreviewProvider: QLPreviewProvider, QLPreviewingController {
    func providePreview(for request: QLFilePreviewRequest) async throws -> QLPreviewReply {
        let fileURL = request.fileURL
        let customCSS = AppLookBridge.loadCustomCSS()

        guard let html = AppLookBridge.renderHTML(for: fileURL, customCSS: customCSS),
              let data = html.data(using: .utf8)
        else {
            throw NSError(
                domain: "com.applook.preview",
                code: 1,
                userInfo: [NSLocalizedDescriptionKey: "AppLook 无法解析该应用包，交由系统或其它预览扩展处理。"]
            )
        }

        // 主机游戏包使用宽屏双栏（需 > 740px 避开窄屏折叠断点），普通移动/桌面包保持紧凑高密度尺寸
        let gameBadges: Set<String> = ["PS5", "PS4", "PS3", "PS2", "PFSC", "NSP", "XCI", "WIIU", "X360"]
        let isGame = AppLookBridge.detectBadge(for: fileURL).map { gameBadges.contains($0) } ?? false
        let preferredSize = isGame ? CGSize(width: 920, height: 640) : CGSize(width: 760, height: 680)

        let reply = QLPreviewReply(
            dataOfContentType: .html,
            contentSize: preferredSize
        ) { _ in
            data
        }
        reply.stringEncoding = .utf8
        reply.title = fileURL.lastPathComponent
        return reply
    }
}
