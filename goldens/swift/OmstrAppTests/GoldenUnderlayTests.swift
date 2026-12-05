import CoreGraphics
import CourseModel
import Export
import Foundation
import ImageIO
import MapRender
import UniformTypeIdentifiers
import XCTest

final class GoldenUnderlayTests: XCTestCase {
    static let region = CGRect(x: -0.8, y: -0.8, width: 101.6, height: 101.6)
    static let pixels = 800
    static let ocadPath = "../ocad/synthetic-without-text.ocd"

    struct Placement {
        var file: String
        var kind: UnderlayKind
        var degrees: Double
        var scale: Double
        var centre: CGPoint
        var display = UnderlayDisplay()
        var pdfPage: Int?
        var pixelsPerMillimetre: Double?
        var purpleBlend: PurpleBlend?
    }

    struct Sample {
        var name: String
        var placements: [Placement]
    }

    var folder: URL!

    func testGoldenWriteUnderlays() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true)
        folder = root.appendingPathComponent("underlay", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let ocad = folder.appendingPathComponent(Self.ocadPath).standardizedFileURL
        guard FileManager.default.fileExists(atPath: ocad.path) else {
            return XCTFail("\(ocad.path) is missing: MapRenderTests must write the synthetic OCAD map before OmstrAppTests")
        }

        let inputs = try Self.inputs()
        let again = try Self.inputs()
        for (name, data) in inputs {
            XCTAssertEqual(data, again[name], "\(name) differs between two runs")
            try data.write(to: folder.appendingPathComponent(name))
        }

        var dpi: [String: Double?] = [:]
        for name in inputs.keys where !name.hasSuffix(".pdf") {
            dpi[name] = UnderlayRendering.pixelsPerMillimetre(at: folder.appendingPathComponent(name))
        }
        try writeJSON(["read_pixels_per_millimetre": dpi], to: "dpi.json")
        try writeJSON(["pages": try pdfBoxes()], to: "pdf-boxes.json")

        var pictures: [String: [UInt8]] = [:]
        for sample in Self.samples {
            let (image, record) = try render(sample)
            try writeJSON(record, to: "\(sample.name).json")
            try Raster.writePNG(image, to: folder.appendingPathComponent("\(sample.name).png"))
            let bytes = RGBAPixels(image).bytes
            XCTAssertGreaterThanOrEqual(Self.share(of: bytes, where: { $0 != [255, 255, 255] }), 0.05, "\(sample.name) is nearly blank")
            pictures[sample.name] = bytes
        }

        for (adjusted, plain) in [("jpeg-gray-dim", Self.withoutDisplay("jpeg-gray-dim")), ("pdf-gray-dim", Self.withoutDisplay("pdf-gray-dim"))] {
            let other = RGBAPixels(try render(plain).0).bytes
            XCTAssertGreaterThan(Self.differingShare(pictures[adjusted]!, other), 0.05, "\(adjusted) looks like the plain display")
        }
        let firstPage = Sample(name: "pdf-first-page", placements: Self.samples.first { $0.name == "pdf-second-page" }!.placements.map {
            var p = $0
            p.pdfPage = 0
            return p
        })
        XCTAssertGreaterThan(Self.differingShare(pictures["pdf-second-page"]!, RGBAPixels(try render(firstPage).0).bytes), 0.05)
        XCTAssertGreaterThan(Self.differingShare(pictures["ocad-insert"]!, pictures["ocad-multiply"]!), 0.01)

        let rec709 = try rec709Grayscale(Self.samples.first { $0.name == "jpeg-gray-dim" }!)
        let swiftGray = pictures["jpeg-gray-dim"]!
        XCTAssertGreaterThanOrEqual(Self.differingShare(swiftGray, rec709), 0.05, "the grayscale sample does not tell the luminance weights apart")
    }

    static let samples: [Sample] = [
        Sample(name: "png-default", placements: [
            Placement(file: "image-a.png", kind: .image, degrees: 12, scale: 1.5, centre: CGPoint(x: 52, y: 48)),
        ]),
        Sample(name: "jpeg-gray-dim", placements: [
            Placement(file: "image-b.jpg", kind: .image, degrees: -20, scale: 1.2, centre: CGPoint(x: 50, y: 52),
                      display: UnderlayDisplay(dimPercent: 40, grayscale: true), pixelsPerMillimetre: 200 / 25.4),
        ]),
        Sample(name: "tiff-field", placements: [
            Placement(file: "image-c.tif", kind: .image, degrees: 30, scale: 1.1, centre: CGPoint(x: 48, y: 50), pixelsPerMillimetre: 4),
        ]),
        Sample(name: "pdf-second-page", placements: [
            Placement(file: "pages.pdf", kind: .pdf, degrees: 8, scale: 0.9, centre: CGPoint(x: 50, y: 50), pdfPage: 1),
        ]),
        Sample(name: "pdf-gray-dim", placements: [
            Placement(file: "pages.pdf", kind: .pdf, degrees: -15, scale: 0.8, centre: CGPoint(x: 50, y: 48),
                      display: UnderlayDisplay(dimPercent: 30, grayscale: true), pdfPage: 0),
        ]),
        Sample(name: "pdf-rotate", placements: [
            Placement(file: "pages.pdf", kind: .pdf, degrees: 5, scale: 1.0, centre: CGPoint(x: 52, y: 50), pdfPage: 2),
        ]),
        Sample(name: "ocad-insert", placements: [
            Placement(file: ocadPath, kind: .ocad, degrees: 0, scale: 1, centre: .zero, purpleBlend: .insert),
            Placement(file: "pages.pdf", kind: .pdf, degrees: 10, scale: 1.0, centre: CGPoint(x: 50, y: 50),
                      display: UnderlayDisplay(dimPercent: 0, grayscale: true), pdfPage: 0),
        ]),
        Sample(name: "ocad-multiply", placements: [
            Placement(file: ocadPath, kind: .ocad, degrees: 0, scale: 1, centre: .zero, purpleBlend: .multiply),
            Placement(file: "pages.pdf", kind: .pdf, degrees: 10, scale: 1.0, centre: CGPoint(x: 50, y: 50),
                      display: UnderlayDisplay(dimPercent: 50, grayscale: false), pdfPage: 0),
        ]),
    ]

    static func withoutDisplay(_ name: String) -> Sample {
        var sample = samples.first { $0.name == name }!
        sample.name += "-plain"
        sample.placements = sample.placements.map {
            var p = $0
            p.display = UnderlayDisplay()
            return p
        }
        return sample
    }

    func underlay(_ placement: Placement, index: Int) throws -> UnderlayRendering {
        var underlay = Underlay(id: UnderlayID("u\(index)"), kind: placement.kind, relativePath: placement.file)
        underlay.display = placement.display
        underlay.pdfPage = placement.pdfPage
        underlay.pixelsPerMillimetre = placement.pixelsPerMillimetre
        if let blend = placement.purpleBlend { underlay.purpleBlend = blend }
        let url = folder.appendingPathComponent(placement.file).standardizedFileURL
        var rendering = try UnderlayRendering.load(underlay, from: url)
        if placement.kind != .ocad {
            let native = rendering.nativeBounds
            let radians = placement.degrees * .pi / 180
            let t = CGAffineTransform(translationX: placement.centre.x, y: placement.centre.y)
                .rotated(by: radians)
                .scaledBy(x: placement.scale, y: placement.scale)
                .translatedBy(x: -native.midX, y: -native.midY)
            rendering.underlay.toReference = AffineTransform2D(t)
        }
        return rendering
    }

    func render(_ sample: Sample) throws -> (CGImage, [String: Any]) {
        let renderings = try sample.placements.enumerated().map { try underlay($1, index: $0) }
        let ordered: [UnderlayRendering]
        let mode: String
        switch CourseMapComposer(underlays: renderings, layout: nil).purpleMode {
        case .insert:
            ordered = renderings.filter { !$0.supportsPurpleInsertion } + renderings.filter(\.supportsPurpleInsertion)
            mode = "insert"
        case .multiplyOnTop:
            ordered = renderings
            mode = "multiply_on_top"
        }
        let frame = RasterFrame(region: Self.region, pixelsPerMm: CGFloat(Self.pixels) / Self.region.width)
        let canvas = try Raster.makeContext(width: Self.pixels, height: Self.pixels)
        canvas.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1))
        canvas.fill(CGRect(x: 0, y: 0, width: Self.pixels, height: Self.pixels))
        canvas.interpolationQuality = .none
        for rendering in ordered {
            let layer = try Raster.render(frame, background: nil) { rendering.draw(in: $0, visible: frame.region) }
            canvas.draw(layer, in: CGRect(x: 0, y: 0, width: Self.pixels, height: Self.pixels))
        }
        let image = try XCTUnwrap(canvas.makeImage())
        let record: [String: Any] = [
            "name": sample.name,
            "png": "\(sample.name).png",
            "width": Self.pixels,
            "height": Self.pixels,
            "region": Self.rect(Self.region),
            "pixels_per_mm": frame.pixelsPerMm,
            "purple_mode": mode,
            "order": ordered.map { $0.underlay.id.rawValue },
            "underlays": zip(sample.placements, renderings).map { try! record(of: $1, placement: $0) },
        ]
        return (image, record)
    }

    func record(of rendering: UnderlayRendering, placement: Placement) throws -> [String: Any] {
        let u = rendering.underlay
        let t = u.toReference
        var entry: [String: Any] = [
            "id": u.id.rawValue,
            "kind": u.kind.rawValue,
            "file": placement.file,
            "to_reference": ["a": t.a, "b": t.b, "c": t.c, "d": t.d, "tx": t.tx, "ty": t.ty],
            "display": ["dim_percent": u.display.dimPercent, "grayscale": u.display.grayscale],
            "purple_blend": u.purpleBlend.rawValue,
            "native_bounds": Self.rect(rendering.nativeBounds),
            "reference_bounds": Self.rect(rendering.referenceBounds),
        ]
        entry["pdf_page"] = u.pdfPage.map { $0 as Any } ?? NSNull()
        entry["pixels_per_millimetre"] = u.pixelsPerMillimetre.map { $0 as Any } ?? NSNull()
        entry["read_pixels_per_millimetre"] = NSNull()
        entry["media_box_pt"] = NSNull()
        entry["image_size"] = NSNull()
        switch rendering.content {
        case .pdf(let page):
            entry["media_box_pt"] = Self.rect(page.getBoxRect(.mediaBox))
        case .image(let image):
            entry["image_size"] = ["width": image.width, "height": image.height]
            let read = UnderlayRendering.pixelsPerMillimetre(at: folder.appendingPathComponent(placement.file))
            entry["read_pixels_per_millimetre"] = read.map { $0 as Any } ?? NSNull()
        case .ocad:
            break
        }
        return entry
    }

    func pdfBoxes() throws -> [[String: Any]] {
        let document = try XCTUnwrap(CGPDFDocument(folder.appendingPathComponent("pages.pdf") as CFURL))
        return (1...document.numberOfPages).map { index in
            let page = document.page(at: index)!
            return [
                "index": index - 1,
                "media_box_pt": Self.rect(page.getBoxRect(.mediaBox)),
                "crop_box_pt": Self.rect(page.getBoxRect(.cropBox)),
                "rotation_angle": Int(page.rotationAngle),
            ]
        }
    }

    func rec709Grayscale(_ sample: Sample) throws -> [UInt8] {
        let placement = sample.placements[0]
        var plain = placement
        plain.display = UnderlayDisplay()
        let rendering = try underlay(plain, index: 0)
        let frame = RasterFrame(region: Self.region, pixelsPerMm: CGFloat(Self.pixels) / Self.region.width)
        let layer = RGBAPixels(try Raster.render(frame, background: nil) { rendering.draw(in: $0, visible: frame.region) }).bytes
        let k = min(1, placement.display.dimPercent / 100)
        var out = [UInt8](repeating: 255, count: layer.count)
        for i in stride(from: 0, to: layer.count, by: 4) where layer[i + 3] > 0 {
            let alpha = Double(layer[i + 3]) / 255
            let luma = (0.2126 * Double(layer[i]) + 0.7152 * Double(layer[i + 1]) + 0.0722 * Double(layer[i + 2])) / 255
            let gray = 0.5 * (1 - alpha) + luma
            let dimmed = k + (1 - k) * gray
            let value = UInt8(max(0, min(255, (dimmed * 255).rounded())))
            out[i] = value
            out[i + 1] = value
            out[i + 2] = value
        }
        return out
    }

    static func share(of bytes: [UInt8], where test: ([UInt8]) -> Bool) -> Double {
        var count = 0
        for i in stride(from: 0, to: bytes.count, by: 4) where test(Array(bytes[i..<i + 3])) { count += 1 }
        return Double(count) / Double(bytes.count / 4)
    }

    static func differingShare(_ a: [UInt8], _ b: [UInt8]) -> Double {
        var count = 0
        for i in stride(from: 0, to: a.count, by: 4) where (0..<3).contains(where: { abs(Int(a[i + $0]) - Int(b[i + $0])) > 16 }) { count += 1 }
        return Double(count) / Double(a.count / 4)
    }

    static func rect(_ r: CGRect) -> [String: Double] {
        ["min_x": r.minX, "min_y": r.minY, "max_x": r.maxX, "max_y": r.maxY]
    }

    func writeJSON(_ value: Any, to name: String) throws {
        let data = try JSONSerialization.data(withJSONObject: value, options: [.sortedKeys, .prettyPrinted])
        try (data + Data("\n".utf8)).write(to: folder.appendingPathComponent(name))
    }

    static func inputs() throws -> [String: Data] {
        let pictureA = picture(width: 480, height: 360, transparentBand: true)
        let pictureB = picture(width: 480, height: 360, transparentBand: false)
        let pictureC = picture(width: 240, height: 180, transparentBand: false)
        let small = picture(width: 16, height: 16, transparentBand: false)
        return [
            "image-a.png": try encode(pictureA, type: .png, properties: [kCGImagePropertyDPIWidth: 150, kCGImagePropertyDPIHeight: 150]),
            "image-b.jpg": try jpeg(pictureB, jfif: (unit: 1, density: 100), exif: (resolution: 200, unit: 2, orientation: 6)),
            "image-c.tif": tiff(pictureC, resolution: 50, unit: 3),
            "dpi-png-unit0.png": try pngWithoutExif(small, perMetre: 10000, unit: 0),
            "dpi-png-phys-only.png": try pngWithoutExif(small, perMetre: 5906, unit: 1),
            "dpi-png-phys-4000.png": try pngWithoutExif(small, perMetre: 4000, unit: 1),
            "dpi-jfif-dpcm.jpg": try jpeg(small, jfif: (unit: 2, density: 40), exif: nil),
            "dpi-jfif-unit0.jpg": try jpeg(small, jfif: (unit: 0, density: 72), exif: nil),
            "dpi-tiff-unit1.tif": tiff(small, resolution: 120, unit: 1),
            "dpi-tiff-no-unit.tif": tiff(small, resolution: 96, unit: nil),
            "dpi-tiff-dpcm.tif": tiff(small, resolution: 40, unit: 3),
            "dpi-tiff-fraction.tif": tiff(small, resolution: 1501, denominator: 10, unit: 2),
            "pages.pdf": pdf(),
        ]
    }

    static func picture(width: Int, height: Int, transparentBand: Bool) -> CGImage {
        let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        let w = CGFloat(width), h = CGFloat(height)
        ctx.setFillColor(CGColor(red: 0.95, green: 0.92, blue: 0.85, alpha: 1))
        ctx.fill(CGRect(x: 0, y: 0, width: w, height: h))
        ctx.setFillColor(CGColor(red: 0, green: 1, blue: 0, alpha: 1))
        ctx.fill(CGRect(x: w * 0.25, y: h * 0.08, width: w * 0.47, height: h * 0.47))
        ctx.setFillColor(CGColor(red: 1, green: 0, blue: 0, alpha: 1))
        ctx.fill(CGRect(x: w * 0.05, y: h * 0.55, width: w * 0.3, height: h * 0.35))
        ctx.setFillColor(CGColor(red: 0.1, green: 0.2, blue: 0.6, alpha: 1))
        ctx.move(to: CGPoint(x: w * 0.4, y: h * 0.95))
        ctx.addLine(to: CGPoint(x: w * 0.72, y: h * 0.95))
        ctx.addLine(to: CGPoint(x: w * 0.72, y: h * 0.6))
        ctx.closePath()
        ctx.fillPath()
        ctx.setFillColor(CGColor(red: 1, green: 0.55, blue: 0.1, alpha: 1))
        ctx.fillEllipse(in: CGRect(x: w * 0.08, y: h * 0.1, width: w * 0.12, height: w * 0.12))
        ctx.setStrokeColor(CGColor(red: 0, green: 0, blue: 0, alpha: 1))
        ctx.setLineWidth(1)
        for f in [0.15, 0.5, 0.8] {
            ctx.move(to: CGPoint(x: 0, y: (h * f).rounded() + 0.5))
            ctx.addLine(to: CGPoint(x: w * 0.74, y: (h * f).rounded() + 0.5))
        }
        for f in [0.1, 0.6] {
            ctx.move(to: CGPoint(x: (w * f).rounded() + 0.5, y: 0))
            ctx.addLine(to: CGPoint(x: (w * f).rounded() + 0.5, y: h))
        }
        ctx.strokePath()
        if transparentBand {
            ctx.clear(CGRect(x: w * 0.76, y: 0, width: w * 0.24, height: h))
            ctx.setFillColor(CGColor(red: 0.2, green: 0.4, blue: 1, alpha: 0.5))
            ctx.fill(CGRect(x: w * 0.8, y: h * 0.2, width: w * 0.15, height: h * 0.6))
        }
        return ctx.makeImage()!
    }

    static func encode(_ image: CGImage, type: UTType, properties: [CFString: Any] = [:]) throws -> Data {
        let data = NSMutableData()
        let destination = try XCTUnwrap(CGImageDestinationCreateWithData(data as CFMutableData, type.identifier as CFString, 1, nil))
        CGImageDestinationAddImage(destination, image, properties as CFDictionary)
        XCTAssertTrue(CGImageDestinationFinalize(destination))
        return data as Data
    }

    static func be16(_ v: Int) -> [UInt8] { [UInt8(v >> 8 & 0xFF), UInt8(v & 0xFF)] }
    static func be32(_ v: Int) -> [UInt8] { [UInt8(v >> 24 & 0xFF), UInt8(v >> 16 & 0xFF), UInt8(v >> 8 & 0xFF), UInt8(v & 0xFF)] }
    static func le16(_ v: Int) -> [UInt8] { [UInt8(v & 0xFF), UInt8(v >> 8 & 0xFF)] }
    static func le32(_ v: Int) -> [UInt8] { [UInt8(v & 0xFF), UInt8(v >> 8 & 0xFF), UInt8(v >> 16 & 0xFF), UInt8(v >> 24 & 0xFF)] }

    static func jpeg(_ image: CGImage, jfif: (unit: UInt8, density: Int)?, exif: (resolution: Int, unit: Int, orientation: Int)?) throws -> Data {
        let opaque = CGContext(data: nil, width: image.width, height: image.height, bitsPerComponent: 8, bytesPerRow: 0,
                               space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
        opaque.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        let encoded = [UInt8](try encode(opaque.makeImage()!, type: .jpeg, properties: [kCGImageDestinationLossyCompressionQuality: 0.95]))
        var body: [UInt8] = []
        var at = 2
        while at + 4 <= encoded.count, encoded[at] == 0xFF {
            let marker = encoded[at + 1]
            if marker == 0xDA { break }
            let length = Int(encoded[at + 2]) << 8 | Int(encoded[at + 3])
            if !(0xE0...0xEF).contains(marker) { body += encoded[at..<at + 2 + length] }
            at += 2 + length
        }
        body += encoded[at...]
        var out: [UInt8] = [0xFF, 0xD8]
        if let jfif {
            let payload: [UInt8] = Array("JFIF".utf8) + [0, 1, 2, jfif.unit] + be16(jfif.density) + be16(jfif.density) + [0, 0]
            out += [0xFF, 0xE0] + be16(payload.count + 2) + payload
        }
        if let exif {
            var tiff: [UInt8] = Array("MM".utf8) + [0, 42] + be32(8)
            let entries = 4
            let dataStart = 8 + 2 + entries * 12 + 4
            func entry(_ tag: Int, _ type: Int, _ value: [UInt8]) -> [UInt8] { be16(tag) + be16(type) + be32(1) + value }
            tiff += be16(entries)
            tiff += entry(0x0112, 3, be16(exif.orientation) + [0, 0])
            tiff += entry(0x011A, 5, be32(dataStart))
            tiff += entry(0x011B, 5, be32(dataStart + 8))
            tiff += entry(0x0128, 3, be16(exif.unit) + [0, 0])
            tiff += be32(0)
            tiff += be32(exif.resolution) + be32(1) + be32(exif.resolution) + be32(1)
            let payload: [UInt8] = Array("Exif".utf8) + [0, 0] + tiff
            out += [0xFF, 0xE1] + be16(payload.count + 2) + payload
        }
        return Data(out + body)
    }

    static func crc32(_ bytes: [UInt8]) -> UInt32 {
        var crc: UInt32 = 0xFFFF_FFFF
        for byte in bytes {
            crc ^= UInt32(byte)
            for _ in 0..<8 { crc = crc & 1 == 1 ? (crc >> 1) ^ 0xEDB8_8320 : crc >> 1 }
        }
        return ~crc
    }

    static func pngWithoutExif(_ image: CGImage, perMetre: Int, unit: UInt8) throws -> Data {
        let bytes = [UInt8](try encode(image, type: .png, properties: [kCGImagePropertyDPIWidth: 72, kCGImagePropertyDPIHeight: 72]))
        var out = Array(bytes[0..<8])
        var at = 8
        var sawPhysical = false
        while at + 8 <= bytes.count {
            let length = Int(bytes[at]) << 24 | Int(bytes[at + 1]) << 16 | Int(bytes[at + 2]) << 8 | Int(bytes[at + 3])
            var chunk = Array(bytes[at..<at + 12 + length])
            let kind = String(decoding: chunk[4..<8], as: UTF8.self)
            at += 12 + length
            if kind == "eXIf" { continue }
            if kind == "pHYs" {
                sawPhysical = true
                chunk.replaceSubrange(8..<17, with: be32(perMetre) + be32(perMetre) + [unit])
                chunk.replaceSubrange(8 + length..<12 + length, with: be32(Int(crc32(Array(chunk[4..<8 + length])))))
            }
            out += chunk
        }
        XCTAssertTrue(sawPhysical, "no pHYs chunk")
        return Data(out)
    }

    static func tiff(_ image: CGImage, resolution: Int, denominator: Int = 1, unit: Int?) -> Data {
        let pixels = RGBAPixels(image).bytes
        var rgb: [UInt8] = []
        for i in stride(from: 0, to: pixels.count, by: 4) { rgb += pixels[i..<i + 3] }
        var tags: [(Int, Int, Int, [UInt8])] = []
        let entries = 11 + (unit == nil ? 0 : 1)
        let ifdStart = 8
        let extra = ifdStart + 2 + entries * 12 + 4
        let bits = extra, xres = extra + 6, yres = extra + 14, strip = extra + 22
        tags.append((256, 3, 1, le16(image.width) + [0, 0]))
        tags.append((257, 3, 1, le16(image.height) + [0, 0]))
        tags.append((258, 3, 3, le32(bits)))
        tags.append((259, 3, 1, le16(1) + [0, 0]))
        tags.append((262, 3, 1, le16(2) + [0, 0]))
        tags.append((273, 4, 1, le32(strip)))
        tags.append((277, 3, 1, le16(3) + [0, 0]))
        tags.append((278, 4, 1, le32(image.height)))
        tags.append((279, 4, 1, le32(rgb.count)))
        tags.append((282, 5, 1, le32(xres)))
        tags.append((283, 5, 1, le32(yres)))
        if let unit { tags.append((296, 3, 1, le16(unit) + [0, 0])) }
        var out: [UInt8] = Array("II".utf8) + le16(42) + le32(ifdStart)
        out += le16(entries)
        for (tag, type, count, value) in tags { out += le16(tag) + le16(type) + le32(count) + value }
        out += le32(0)
        out += le16(8) + le16(8) + le16(8)
        out += le32(resolution) + le32(denominator) + le32(resolution) + le32(denominator)
        out += rgb
        return Data(out)
    }

    static func pdf() -> Data {
        let pages: [(media: String, crop: String?, rotate: Int?, content: String)] = [
            ("40 60 340 300", "60 80 300 280", nil, """
            1 0 0 rg 50 200 120 80 re f
            0 1 0 rg 120 150 100 90 re f
            0.9 0.6 0.1 rg 200 220 m 330 290 l 330 220 l h f
            0 0 1 RG 0.4 w 45 70 m 330 290 l S
            0 0 0 RG 0.3 w 50 100 m 150 260 250 60 330 180 c S
            0 0 0 RG 1.2 w 48 66 m 48 290 l S
            """),
            ("0 0 200 150", nil, nil, """
            0 0 1 rg 90 80 m 90 99.33 74.33 115 55 115 c 35.67 115 20 99.33 20 80 c 20 60.67 35.67 45 55 45 c 74.33 45 90 60.67 90 80 c f
            0.2 0.7 0.3 rg 100 20 90 40 re f
            0 0 0 RG 0.3 w 0 140 m 200 140 l 180 0 m 180 150 l S
            1 0 1 rg 120 90 m 190 130 l 150 70 l h f
            """),
            ("0 0 220 160", nil, 90, """
            0.8 0 0 rg 10 10 40 40 re f
            0 0 0 rg 60 20 20 120 re f 60 20 140 20 re f
            0 0.4 1 RG 2 w 100 60 m 200 150 l S
            """),
        ]
        var objects: [String] = []
        var kids: [String] = []
        for (i, page) in pages.enumerated() {
            let pageNumber = 3 + i * 2
            kids.append("\(pageNumber) 0 R")
            var dict = "<< /Type /Page /Parent 2 0 R /MediaBox [\(page.media)]"
            if let crop = page.crop { dict += " /CropBox [\(crop)]" }
            if let rotate = page.rotate { dict += " /Rotate \(rotate)" }
            dict += " /Resources << >> /Contents \(pageNumber + 1) 0 R >>"
            let content = page.content + "\n"
            objects.append(dict)
            objects.append("<< /Length \(content.utf8.count) >>\nstream\n\(content)endstream")
        }
        let all = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [\(kids.joined(separator: " "))] /Count \(pages.count) >>"] + objects
        var out = "%PDF-1.4\n"
        var offsets: [Int] = []
        for (i, object) in all.enumerated() {
            offsets.append(out.utf8.count)
            out += "\(i + 1) 0 obj\n\(object)\nendobj\n"
        }
        let xref = out.utf8.count
        out += "xref\n0 \(all.count + 1)\n0000000000 65535 f \n"
        for offset in offsets { out += String(format: "%010d 00000 n \n", offset) }
        out += "trailer\n<< /Size \(all.count + 1) /Root 1 0 R >>\nstartxref\n\(xref)\n%%EOF\n"
        return Data(out.utf8)
    }
}

struct RGBAPixels {
    var bytes: [UInt8]

    init(_ image: CGImage) {
        let ctx = CGContext(data: nil, width: image.width, height: image.height, bitsPerComponent: 8, bytesPerRow: image.width * 4,
                            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        ctx.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        bytes = [UInt8](UnsafeBufferPointer(start: ctx.data!.assumingMemoryBound(to: UInt8.self), count: image.width * image.height * 4))
    }
}
