// Makes the icon of the program out of the title picture: `swift tools/make_icon.swift`
// from the project folder, on a Mac. Needs `assets/hd/title.jpeg`.
import AppKit

/// Squares of the title picture: left, top, side.
let rider = (x: 420.0, y: 85.0, side: 740.0)
/// The rider with his horse is a blot in the small sizes, so there it is only his head.
let head = (x: 418.0, y: 92.0, side: 300.0)
let folder = "assets/icon"

let space = CGColorSpace(name: CGColorSpace.sRGB)!
let file = NSImage(contentsOfFile: "assets/hd/title.jpeg")!
let title = file.cgImage(forProposedRect: nil, context: nil, hints: nil)!

/// `margin`: a Mac wants empty space around the icon, the other systems do not.
func icon(_ size: Int, margin: Bool) -> CGContext {
    let c = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: size * 4,
                      space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let full = Double(size), edge = margin ? full * 100 / 1024 : 0, box = full - 2 * edge
    let part = size <= 32 ? head : rider, scale = box / part.side
    let frame = max(1, box * 0.027), radius = box * 0.2245
    let place = CGRect(x: edge, y: edge, width: box, height: box)
    c.saveGState()
    c.addPath(CGPath(roundedRect: place, cornerWidth: radius, cornerHeight: radius, transform: nil))
    c.clip()
    c.interpolationQuality = .high
    let height = Double(title.height) * scale
    c.draw(title, in: CGRect(x: edge - part.x * scale, y: full - edge + part.y * scale - height,
                             width: Double(title.width) * scale, height: height))
    c.restoreGState()
    c.addPath(CGPath(roundedRect: place.insetBy(dx: frame / 2, dy: frame / 2),
                     cornerWidth: radius - frame / 2, cornerHeight: radius - frame / 2, transform: nil))
    c.setStrokeColor(CGColor(srgbRed: 0.85, green: 0.64, blue: 0.25, alpha: 1))
    c.setLineWidth(frame)
    c.strokePath()
    return c
}

func png(_ c: CGContext) -> Data {
    NSBitmapImageRep(cgImage: c.makeImage()!).representation(using: .png, properties: [:])!
}

func bytes(_ n: Int, _ count: Int) -> Data {
    Data((0..<count).map { UInt8(n >> ($0 * 8) & 255) })
}

/// The old form of a picture in an .ico: from the bottom up, BGRA, then an empty mask.
func bitmap(_ c: CGContext) -> Data {
    let size = c.width, p = c.data!.assumingMemoryBound(to: UInt8.self)
    var out = bytes(40, 4) + bytes(size, 4) + bytes(size * 2, 4) + bytes(1, 2) + bytes(32, 2) + bytes(0, 24)
    for y in (0..<size).reversed() {
        for x in 0..<size {
            let at = (y * size + x) * 4, alpha = Int(p[at + 3])
            for k in [2, 1, 0] {
                out.append(alpha == 0 ? 0 : UInt8(min(255, Int(p[at + k]) * 255 / alpha)))
            }
            out.append(UInt8(alpha))
        }
    }
    return out + Data(count: (size + 31) / 32 * 4 * size)
}

let files = FileManager.default
try files.createDirectory(atPath: folder, withIntermediateDirectories: true)

// The window on Windows and Linux.
for size in [16, 32, 64] {
    try png(icon(size, margin: false)).write(to: URL(fileURLWithPath: "\(folder)/\(size).png"))
}

// The file of the program on Windows.
let sizes = [16, 20, 24, 32, 40, 48, 64, 256]
let pictures = sizes.map { $0 == 256 ? png(icon($0, margin: false)) : bitmap(icon($0, margin: false)) }
var ico = bytes(0, 2) + bytes(1, 2) + bytes(sizes.count, 2), at = 6 + 16 * sizes.count
for (size, picture) in zip(sizes, pictures) {
    ico += bytes(size & 255, 1) + bytes(size & 255, 1) + bytes(0, 2) + bytes(1, 2) + bytes(32, 2)
    ico += bytes(picture.count, 4) + bytes(at, 4)
    at += picture.count
}
for picture in pictures { ico += picture }
try ico.write(to: URL(fileURLWithPath: "\(folder)/kb2remake.ico"))

// The application on a Mac.
let set = files.temporaryDirectory.appendingPathComponent("kb2remake-\(UUID().uuidString).iconset")
try files.createDirectory(at: set, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    try png(icon(size, margin: true)).write(to: set.appendingPathComponent("icon_\(size)x\(size).png"))
    try png(icon(size * 2, margin: true)).write(to: set.appendingPathComponent("icon_\(size)x\(size)@2x.png"))
}
let make = Process()
make.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
make.arguments = ["-c", "icns", set.path, "-o", "\(folder)/kb2remake.icns"]
try make.run()
make.waitUntilExit()
try files.removeItem(at: set)
exit(make.terminationStatus)
