// Draws the "V" icons: swift macos/icon.swift FOLDER writes menu.tiff and icon.iconset there.
import AppKit

/// A rounded square with a V. For the menu, the V is cut out, so macOS can recolor the shape for light and dark.
func draw(pixels: Int, points: Int, margin: CGFloat, isTemplate: Bool) -> NSBitmapImageRep {
    let image = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    let context = NSGraphicsContext(bitmapImageRep: image)!
    NSGraphicsContext.current = context
    let size = CGFloat(pixels)
    let square = CGRect(x: 0, y: 0, width: size, height: size).insetBy(dx: size * margin, dy: size * margin)
    NSColor.black.setFill()
    NSBezierPath(roundedRect: square, xRadius: square.width * 0.22, yRadius: square.width * 0.22).fill()

    let font = NSFont.systemFont(ofSize: square.width * 0.8, weight: .semibold)
    let letter = NSAttributedString(string: "V", attributes: [.font: font, .foregroundColor: NSColor.white])
    context.compositingOperation = isTemplate ? .destinationOut : .sourceOver
    context.cgContext.setBlendMode(isTemplate ? .destinationOut : .normal)
    // Center the capital itself, not its line box.
    context.cgContext.textPosition = CGPoint(x: (size - letter.size().width) / 2, y: (size - font.capHeight) / 2)
    CTLineDraw(CTLineCreateWithAttributedString(letter), context.cgContext)
    context.flushGraphics()
    image.size = NSSize(width: points, height: points)
    return image
}

let folder = URL(fileURLWithPath: CommandLine.arguments[1])
let menu = [1, 2].map { draw(pixels: 16 * $0, points: 16, margin: 0, isTemplate: true) }
try NSBitmapImageRep.representationOfImageReps(in: menu, using: .tiff, properties: [:])!
    .write(to: folder.appendingPathComponent("menu.tiff"))

let iconset = folder.appendingPathComponent("icon.iconset")
try FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let name = "icon_\(points)x\(points)\(scale == 2 ? "@2x" : "").png"
        try draw(pixels: points * scale, points: points, margin: 0.1, isTemplate: false)
            .representation(using: .png, properties: [:])!.write(to: iconset.appendingPathComponent(name))
    }
}
