// Draws the DMG window background (app on the left, arrow, Applications on
// the right). Run by scripts/build-macos.sh:
//   swift make-background.swift <out.png> <scale>
import AppKit

let args = CommandLine.arguments
let out = args[1]
let scale = CGFloat(Double(args[2]) ?? 1)
let W: CGFloat = 660, H: CGFloat = 400

let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: Int(W * scale), pixelsHigh: Int(H * scale),
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
rep.size = NSSize(width: W, height: H)
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

// Soft light gradient so Finder's dark icon labels stay readable.
NSGradient(colors: [
    NSColor(srgbRed: 0.93, green: 0.95, blue: 0.99, alpha: 1),
    NSColor(srgbRed: 0.99, green: 0.99, blue: 1.00, alpha: 1),
])!.draw(in: NSRect(x: 0, y: 0, width: W, height: H), angle: 90)

// Arrow between the two icons (icons sit at y = 190 from the top).
let midY = H - 190
let arrow = NSBezierPath()
arrow.move(to: NSPoint(x: 265, y: midY))
arrow.line(to: NSPoint(x: 380, y: midY))
arrow.lineWidth = 6
arrow.lineCapStyle = .round
let head = NSBezierPath()
head.move(to: NSPoint(x: 400, y: midY))
head.line(to: NSPoint(x: 372, y: midY + 18))
head.line(to: NSPoint(x: 372, y: midY - 18))
head.close()
let arrowColor = NSColor(srgbRed: 0.25, green: 0.45, blue: 0.85, alpha: 0.85)
arrowColor.setStroke(); arrowColor.setFill()
arrow.stroke(); head.fill()

// Caption.
let style = NSMutableParagraphStyle(); style.alignment = .center
let text = "Drag Driftwall to Applications to install"
text.draw(in: NSRect(x: 0, y: 48, width: W, height: 24), withAttributes: [
    .font: NSFont.systemFont(ofSize: 15, weight: .medium),
    .foregroundColor: NSColor(white: 0.3, alpha: 1),
    .paragraphStyle: style,
])

NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
