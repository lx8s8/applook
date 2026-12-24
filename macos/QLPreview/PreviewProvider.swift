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

        let reply = QLPreviewReply(
            dataOfContentType: .html,
            contentSize: CGSize(width: 740, height: 680)
        ) { _ in
            data
        }
        reply.stringEncoding = .utf8
        reply.title = fileURL.lastPathComponent
        return reply
    }
}
