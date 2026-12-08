// Renders Top Frame's app icons on the macOS icon grid (1024 canvas, 824 px body, 100 px margin),
// so macOS 26+ shows them as they are instead of shrinking them onto a grey plate.
// The glyph comes from src-tauri/icons/source.png (white glyph on a black tile).
//
//   swiftc -O scripts/make-icons.swift -o /tmp/make-icons
//   /tmp/make-icons src-tauri/icons/source.png <out dir>
//   -> dark.png / light.png (with drop shadow, app icons) and dark-flat.png / light-flat.png (UI)
import AppKit
let args = CommandLine.arguments
let src = NSImage(contentsOfFile: args[1])!
let srcRep = NSBitmapImageRep(data: src.tiffRepresentation!)!
let N = 1024
// Glyph coverage = white-ness inside the old tile (white glyph on black tile).
var cov = [UInt8](repeating: 0, count: N * N)
for y in 0..<N { for x in 0..<N {
  let c = srcRep.colorAt(x: x, y: y)!
  let dx = Double(x - 512), dy = Double(y - 512)
  if dx*dx + dy*dy > 330*330 { continue } // only the glyph, never the old tile edge
  cov[y * N + x] = UInt8(max(0, min(255, c.redComponent * c.alphaComponent * 255)))
}}
let cs = CGColorSpaceCreateDeviceGray()
let maskProvider = CGDataProvider(data: Data(cov) as CFData)!
let mask = CGImage(maskWidth: N, height: N, bitsPerComponent: 8, bitsPerPixel: 8, bytesPerRow: N, provider: maskProvider, decode: nil, shouldInterpolate: true)!
// glyph as image with alpha = coverage (CGImage mask is inverted: 255 = masked out)
let inv = cov.map { 255 - $0 }
let invMask = CGImage(maskWidth: N, height: N, bitsPerComponent: 8, bitsPerPixel: 8, bytesPerRow: N, provider: CGDataProvider(data: Data(inv) as CFData)!, decode: nil, shouldInterpolate: true)!
_ = mask

func squircle(_ r: CGRect) -> CGPath {
  // Superellipse |x|^n + |y|^n = 1, n = 5: close to Apple's continuous-corner icon shape.
  let p = CGMutablePath(); let n = 5.0; let steps = 720
  for i in 0...steps {
    let t = Double(i) / Double(steps) * 2 * .pi
    let c = cos(t), s = sin(t)
    let x = pow(abs(c), 2 / n) * (c < 0 ? -1 : 1), y = pow(abs(s), 2 / n) * (s < 0 ? -1 : 1)
    let pt = CGPoint(x: r.midX + x * r.width / 2, y: r.midY + y * r.height / 2)
    i == 0 ? p.move(to: pt) : p.addLine(to: pt)
  }
  p.closeSubpath(); return p
}

func render(dark: Bool, out: String, shadow: Bool) {
  let ctx = CGContext(data: nil, width: N, height: N, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
  let body = CGRect(x: 100, y: 100, width: 824, height: 824)
  let path = squircle(body)
  if shadow {
    ctx.saveGState()
    ctx.setShadow(offset: CGSize(width: 0, height: -10), blur: 22, color: CGColor(gray: 0, alpha: 0.30))
    ctx.addPath(path); ctx.setFillColor(CGColor(gray: dark ? 0.08 : 0.97, alpha: 1)); ctx.fillPath()
    ctx.restoreGState()
  }
  ctx.saveGState(); ctx.addPath(path); ctx.clip()
  let top: CGFloat = dark ? 0.20 : 1.00, bot: CGFloat = dark ? 0.04 : 0.90
  let grad = CGGradient(colorsSpace: CGColorSpaceCreateDeviceGray(), colors: [CGColor(gray: top, alpha: 1), CGColor(gray: bot, alpha: 1)] as CFArray, locations: [0, 1])!
  ctx.drawLinearGradient(grad, start: CGPoint(x: 512, y: 924), end: CGPoint(x: 512, y: 100), options: [])
  // glyph (source rows are top-down; CG is bottom-up, so flip)
  ctx.saveGState()

  ctx.clip(to: CGRect(x: 0, y: 0, width: N, height: N), mask: invMask)
  ctx.setFillColor(CGColor(gray: dark ? 1 : 0.07, alpha: 1)); ctx.fill(CGRect(x: 0, y: 0, width: N, height: N))
  ctx.restoreGState()
  ctx.restoreGState()
  // hairline edge so the tile reads on a background of its own colour
  ctx.addPath(path); ctx.setLineWidth(4)
  ctx.setStrokeColor(CGColor(gray: dark ? 1 : 0, alpha: dark ? 0.14 : 0.12)); ctx.strokePath()
  let img = ctx.makeImage()!
  let rep = NSBitmapImageRep(cgImage: img)
  try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
}
let dir = args[2]
render(dark: true, out: dir + "/dark.png", shadow: true)
render(dark: false, out: dir + "/light.png", shadow: true)
render(dark: true, out: dir + "/dark-flat.png", shadow: false)
render(dark: false, out: dir + "/light-flat.png", shadow: false)
