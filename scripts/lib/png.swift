import CoreGraphics
import Foundation
import ImageIO

struct RGBAImage {
    var width: Int
    var height: Int
    var bytes: [UInt8]

    init(path: String) throws {
        guard let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: path) as CFURL, nil),
              let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
        else { throw Failure("cannot read \(path)") }
        width = image.width
        height = image.height
        bytes = [UInt8](repeating: 0, count: width * height * 4)
        let (w, h) = (width, height)
        try bytes.withUnsafeMutableBytes { buffer in
            guard let ctx = CGContext(data: buffer.baseAddress, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                      space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            else { throw Failure("cannot decode \(path)") }
            ctx.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
        }
    }

    var pixels: Int { width * height }

    func largestChannelDifferences(from other: RGBAImage) -> [Int] {
        stride(from: 0, to: bytes.count, by: 4).map { p in
            (0..<3).map { abs(Int(bytes[p + $0]) - Int(other.bytes[p + $0])) }.max()!
        }
    }

    var nonWhitePixels: Int {
        stride(from: 0, to: bytes.count, by: 4).filter { p in (0..<3).contains { bytes[p + $0] != 255 } }.count
    }
}

struct Failure: Error, CustomStringConvertible {
    var description: String
    init(_ description: String) { self.description = description }
}

func same(_ a: String, _ b: String, tolerance: Int, allowedShare: Double) throws -> Bool {
    let first = try RGBAImage(path: a), second = try RGBAImage(path: b)
    guard first.width == second.width, first.height == second.height else {
        print("size \(first.width)x\(first.height) vs \(second.width)x\(second.height)")
        return false
    }
    let differences = first.largestChannelDifferences(from: second)
    let over = differences.filter { $0 > tolerance }.count
    let share = Double(over) / Double(first.pixels)
    let summary = "\(over) of \(first.pixels) pixels differ by more than \(tolerance) (share \(share), allowed \(allowedShare)), largest \(differences.max() ?? 0)"
    print(summary)
    return share <= allowedShare
}

func run(_ args: [String]) throws -> Bool {
    switch (args.first, args.count) {
    case ("same", 5):
        guard let tolerance = Int(args[3]), let share = Double(args[4]) else { throw Failure("bad tolerance") }
        return try same(args[1], args[2], tolerance: tolerance, allowedShare: share)
    case ("differ", 3):
        let identical = try same(args[1], args[2], tolerance: 0, allowedShare: 0)
        return !identical
    case ("non-white", 2):
        let count = try RGBAImage(path: args[1]).nonWhitePixels
        print("\(count) non-white pixels")
        return count > 0
    default:
        throw Failure("usage: png.swift same A B TOLERANCE SHARE | differ A B | non-white A")
    }
}

do {
    exit(try run(Array(CommandLine.arguments.dropFirst())) ? 0 : 1)
} catch {
    FileHandle.standardError.write("\(error)\n".data(using: .utf8)!)
    exit(2)
}
