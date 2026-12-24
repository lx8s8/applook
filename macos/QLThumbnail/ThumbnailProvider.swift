import AppKit
import QuickLookThumbnailing

/// Quick Look 缩略图扩展：在 Finder 与 RustyFiles 文件列表中直接渲染应用真实图标
final class ThumbnailProvider: QLThumbnailProvider {
    override func provideThumbnail(
        for request: QLFileThumbnailRequest,
        _ handler: @escaping (QLThumbnailReply?, Error?) -> Void
    ) {
        let maxSide = UInt32(max(request.maximumSize.width, request.maximumSize.height) * request.scale)
        let targetPx = max(64, min(512, maxSide))

        guard let image = AppLookBridge.extractIconImage(for: request.fileURL, maxSize: targetPx) else {
            handler(nil, nil)
            return
        }

        let contextSize = request.maximumSize
        let reply = QLThumbnailReply(contextSize: contextSize, currentContextDrawing: { () -> Bool in
            let rect = CGRect(origin: .zero, size: contextSize)
            let radius = min(rect.width, rect.height) * 0.22
            NSGraphicsContext.saveGraphicsState()
            let clipPath = NSBezierPath(roundedRect: rect, xRadius: radius, yRadius: radius)
            clipPath.addClip()
            image.draw(in: rect, from: .zero, operation: .sourceOver, fraction: 1.0)
            NSGraphicsContext.restoreGraphicsState()
            return true
        })

        handler(reply, nil)
    }
}
