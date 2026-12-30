import AppKit
import QuickLookThumbnailing

extension QLThumbnailReply {
    /// 安全调用苹果私有方法 `setIconFlavor:`，传入 0 (Plain Transparent) 去除系统默认强加的直角纸张白边与外框
    fileprivate func setPlainTransparentFlavor() {
        let selector = NSSelectorFromString("setIconFlavor:")
        guard responds(to: selector) else { return }
        typealias SetIconFlavorFn = @convention(c) (NSObject, Selector, NSInteger) -> Bool
        let imp = method(for: selector)
        let fn = unsafeBitCast(imp, to: SetIconFlavorFn.self)
        _ = fn(self, selector, 0)
    }
}

/// Quick Look 缩略图扩展：透明圆角渲染应用真实图标，并在右下角叠加格式角标（APK / AAB / IPA / HAP / MSIX 等）
final class ThumbnailProvider: QLThumbnailProvider {
    private struct BadgeStyle {
        let text: String
        let color: NSColor
    }

    override func provideThumbnail(
        for request: QLFileThumbnailRequest,
        _ handler: @escaping (QLThumbnailReply?, Error?) -> Void
    ) {
        let fileURL = request.fileURL
        // 对 .iso 仅接管魔数确认为 PS2 / PS3 / Xbox 360 的主机游戏光盘，普通系统 ISO 交回系统原生光盘图标
        if fileURL.pathExtension.lowercased() == "iso" {
            let detected = AppLookBridge.detectBadge(for: fileURL)
            if detected != "PS3" && detected != "PS2" && detected != "X360" {
                handler(nil, NSError(domain: "com.applook.thumbnail", code: 1))
                return
            }
        }
        let badge = badgeStyle(for: fileURL)
        let maxSide = UInt32(max(request.maximumSize.width, request.maximumSize.height) * request.scale)
        let targetPx = max(128, min(512, maxSide))
        let appIcon = AppLookBridge.extractIconImage(for: fileURL, maxSize: targetPx)

        // 按正方形主图标画布绘制，彻底消除非正方形拉伸与直角白边
        let side = min(request.maximumSize.width, request.maximumSize.height)
        let canvasSize = CGSize(width: side, height: side)

        let reply = QLThumbnailReply(contextSize: canvasSize, currentContextDrawing: { () -> Bool in
            guard let ctx = NSGraphicsContext.current?.cgContext else { return false }
            ctx.clear(CGRect(origin: .zero, size: canvasSize))
            ctx.interpolationQuality = .high
            ctx.setAllowsAntialiasing(true)
            ctx.setShouldAntialias(true)

            // 预留约 6.5% 外边距用于柔和底部阴影，确保圆角边缘 100% 透明不出现直角裁切边
            let margin = side * 0.065
            let iconRect = CGRect(x: margin, y: margin, width: side - margin * 2, height: side - margin * 2)
            let cornerRadius = iconRect.width * 0.2237
            let clipPath = NSBezierPath(roundedRect: iconRect, xRadius: cornerRadius, yRadius: cornerRadius)

            // 1. 使用 TransparencyLayer 仅对最终透明圆角轮廓投射柔和阴影（保留图标自身透明度且零直角白边）
            NSGraphicsContext.saveGraphicsState()
            let shadow = NSShadow()
            shadow.shadowOffset = NSSize(width: 0, height: -side * 0.016)
            shadow.shadowBlurRadius = side * 0.036
            shadow.shadowColor = NSColor.black.withAlphaComponent(0.30)
            shadow.set()

            ctx.beginTransparencyLayer(auxiliaryInfo: nil)
            if let appIcon {
                NSGraphicsContext.saveGraphicsState()
                clipPath.addClip()
                appIcon.draw(in: iconRect, from: .zero, operation: .sourceOver, fraction: 1.0)
                NSGraphicsContext.restoreGraphicsState()
            } else {
                // 无内嵌图标时（如特殊包/描述文件），绘制精致平台渐变圆角卡 + 大号居中格式文字
                let gradient = NSGradient(
                    starting: badge.color.blended(withFraction: 0.18, of: .white) ?? badge.color,
                    ending: badge.color.blended(withFraction: 0.28, of: .black) ?? badge.color
                )
                gradient?.draw(in: clipPath, angle: -55)

                let fallbackAttrs: [NSAttributedString.Key: Any] = [
                    .font: NSFont.systemFont(ofSize: iconRect.width * 0.24, weight: .heavy),
                    .foregroundColor: NSColor.white,
                ]
                let labelStr = NSAttributedString(string: badge.text, attributes: fallbackAttrs)
                let textSize = labelStr.size()
                let textPoint = CGPoint(
                    x: iconRect.midX - textSize.width / 2,
                    y: iconRect.midY - textSize.height / 2
                )
                labelStr.draw(at: textPoint)
            }
            ctx.endTransparencyLayer()
            NSGraphicsContext.restoreGraphicsState()

            // 2. 当缩略图尺寸 >= 40pt 且成功绘制出 App 真实图标时，在右下角叠加精致格式胶囊角标，一眼区分 APK / AAB / IPA 等
            if appIcon != nil && side >= 40 {
                self.drawFormatBadge(badge, in: iconRect, canvasSide: side)
            }

            return true
        })

        reply.setPlainTransparentFlavor()
        handler(reply, nil)
    }

    /// 在主图标右下角绘制高对比度圆角胶囊角标（带白色描边与轻投影）
    private func drawFormatBadge(_ badge: BadgeStyle, in iconRect: CGRect, canvasSide: CGFloat) {
        let fontSize = max(9.0, min(26.0, iconRect.width * 0.195))
        let attrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: fontSize, weight: .bold),
            .foregroundColor: NSColor.white,
        ]
        let attrText = NSAttributedString(string: badge.text, attributes: attrs)
        let textSize = attrText.size()

        let padX = fontSize * 0.42
        let padY = fontSize * 0.16
        let badgeW = min(iconRect.width * 0.78, textSize.width + padX * 2)
        let badgeH = textSize.height + padY * 2
        let inset = max(2.0, iconRect.width * 0.035)

        // 右下角定位（Cocoa 坐标系原点在左下角，因此 y 在底部）
        let badgeRect = CGRect(
            x: iconRect.maxX - badgeW - inset,
            y: iconRect.minY + inset,
            width: badgeW,
            height: badgeH
        )
        let badgeRadius = badgeH * 0.42
        let badgePath = NSBezierPath(roundedRect: badgeRect, xRadius: badgeRadius, yRadius: badgeRadius)

        NSGraphicsContext.saveGraphicsState()
        let shadow = NSShadow()
        shadow.shadowOffset = NSSize(width: 0, height: -max(1.0, canvasSide * 0.01))
        shadow.shadowBlurRadius = max(2.0, canvasSide * 0.025)
        shadow.shadowColor = NSColor.black.withAlphaComponent(0.45)
        shadow.set()

        badge.color.setFill()
        badgePath.fill()
        NSGraphicsContext.restoreGraphicsState()

        // 精细白色高对比描边，保证在深色或同色系图标上依然一眼清晰
        NSColor.white.withAlphaComponent(0.92).setStroke()
        badgePath.lineWidth = max(1.0, canvasSide * 0.014)
        badgePath.stroke()

        let drawPoint = CGPoint(
            x: badgeRect.midX - textSize.width / 2,
            y: badgeRect.midY - textSize.height / 2 + fontSize * 0.03
        )
        attrText.draw(at: drawPoint)
    }

    private func badgeStyle(for url: URL) -> BadgeStyle {
        let lowerName = url.lastPathComponent.lowercased()
        if lowerName.hasSuffix(".apk.1") {
            return BadgeStyle(text: "APK", color: colorFromHex(0x16A34A))
        }
        if lowerName.hasSuffix(".hap.1") {
            return BadgeStyle(text: "HAP", color: colorFromHex(0x4338CA))
        }
        switch url.pathExtension.lowercased() {
        case "apk":
            return BadgeStyle(text: "APK", color: colorFromHex(0x16A34A))
        case "aab":
            return BadgeStyle(text: "AAB", color: colorFromHex(0x0D9488))
        case "apkm":
            return BadgeStyle(text: "APKM", color: colorFromHex(0x15803D))
        case "apks":
            return BadgeStyle(text: "APKS", color: colorFromHex(0x15803D))
        case "xapk":
            return BadgeStyle(text: "XAPK", color: colorFromHex(0x15803D))
        case "ipa":
            return BadgeStyle(text: "IPA", color: colorFromHex(0x2563EB))
        case "tipa":
            return BadgeStyle(text: "TIPA", color: colorFromHex(0x4F46E5))
        case "xcarchive":
            return BadgeStyle(text: "ARC", color: colorFromHex(0x7C3AED))
        case "appex":
            return BadgeStyle(text: "EXT", color: colorFromHex(0x6366F1))
        case "mobileprovision", "provisionprofile":
            return BadgeStyle(text: "PROV", color: colorFromHex(0x0284C7))
        case "hap":
            return BadgeStyle(text: "HAP", color: colorFromHex(0x4338CA))
        case "hsp":
            return BadgeStyle(text: "HSP", color: colorFromHex(0x4F46E5))
        case "aar":
            return BadgeStyle(text: "AAR", color: colorFromHex(0x059669))
        case "deb":
            return BadgeStyle(text: "DEB", color: colorFromHex(0xBE123C))
        case "pkg":
            if let badge = AppLookBridge.detectBadge(for: url) {
                switch badge {
                case "PS5": return BadgeStyle(text: "PS5", color: colorFromHex(0x1D4ED8))
                case "PS4": return BadgeStyle(text: "PS4", color: colorFromHex(0x2563EB))
                case "PS3": return BadgeStyle(text: "PS3", color: colorFromHex(0x4F46E5))
                default: break
                }
            }
            return BadgeStyle(text: "PKG", color: colorFromHex(0x6D28D9))
        case "nsp":
            return BadgeStyle(text: "NSP", color: colorFromHex(0xE11D48))
        case "xci":
            return BadgeStyle(text: "XCI", color: colorFromHex(0xBE123C))
        case "exfat":
            return BadgeStyle(text: "PS5", color: colorFromHex(0x1D4ED8))
        case "ffpfsc":
            return BadgeStyle(text: "PFSC", color: colorFromHex(0x1D4ED8))
        case "xex":
            return BadgeStyle(text: "X360", color: colorFromHex(0x16A34A))
        case "iso":
            if let badge = AppLookBridge.detectBadge(for: url) {
                switch badge {
                case "PS3": return BadgeStyle(text: "PS3", color: colorFromHex(0x4F46E5))
                case "PS2": return BadgeStyle(text: "PS2", color: colorFromHex(0x1E40AF))
                case "X360": return BadgeStyle(text: "X360", color: colorFromHex(0x16A34A))
                default: break
                }
            }
            return BadgeStyle(text: "ISO", color: colorFromHex(0x475569))
        case "msix", "msixbundle":
            return BadgeStyle(text: "MSIX", color: colorFromHex(0x0284C7))
        case "appx", "appxbundle":
            return BadgeStyle(text: "APPX", color: colorFromHex(0x0369A1))
        case "nupkg", "snupkg":
            return BadgeStyle(text: "PKG", color: colorFromHex(0xD97706))
        default:
            return BadgeStyle(text: "APP", color: colorFromHex(0x475569))
        }
    }

    private func colorFromHex(_ rgb: UInt32) -> NSColor {
        let r = CGFloat((rgb >> 16) & 0xFF) / 255.0
        let g = CGFloat((rgb >> 8) & 0xFF) / 255.0
        let b = CGFloat(rgb & 0xFF) / 255.0
        return NSColor(srgbRed: r, green: g, blue: b, alpha: 1.0)
    }
}
