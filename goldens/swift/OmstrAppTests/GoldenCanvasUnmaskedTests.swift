import CourseModel
import CryptoKit
import XCTest
@testable import OmstrApp

@MainActor
final class GoldenCanvasUnmaskedTests: XCTestCase {
    static func sha256(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    static func projectJSON(_ url: URL) throws -> Data {
        try ProjectFormat.encode(ProjectFormat.read(from: url)) + Data("\n".utf8)
    }

    func testGoldenWriteCanvasUnmasked() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("canvas-unmasked", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let recordedFolder = Bundle.module.resourceURL!.appendingPathComponent("Fixtures/canvas-unmasked")
        var scenes: [[String: Any]] = []
        for underlay in SyntheticUnderlay.allCases {
            for view in CanvasPictures.View.allCases {
                let name = "\(underlay.rawValue)-\(view.rawValue)"
                let directory = try TestFiles.directory()
                defer { try? FileManager.default.removeItem(at: directory) }
                let (_, url) = try CanvasPictures.project(underlay, in: directory) { event in
                    event = try GoldenCoursePaintTests.deterministic(event)
                }
                let project = try Self.projectJSON(url)
                let app = try CanvasPictures.open(url)
                defer { app.close() }
                CanvasPictures.show(view, in: app)
                let image = try XCTUnwrap(CanvasPictures.capture(app.canvas), name)

                let recorded = try XCTUnwrap(PDFRaster.readPNG(recordedFolder.appendingPathComponent("\(name).png")), name)
                let difference = try XCTUnwrap(RGBAImage(image).difference(from: RGBAImage(recorded), tolerance: CanvasUnmaskedPictureTests.tolerance), name)
                print("golden canvas \(name): \(difference.overTolerance) of \(difference.pixels) pixels differ by more than \(CanvasUnmaskedPictureTests.tolerance), largest \(difference.largest)")
                XCTAssertLessThanOrEqual(difference.share, CanvasUnmaskedPictureTests.allowedShare,
                                         "\(name): \(difference.overTolerance) pixels differ by more than \(CanvasUnmaskedPictureTests.tolerance), largest \(difference.largest)")

                try PDFRaster.writePNG(image, to: dir.appendingPathComponent("\(name).png"))
                scenes.append([
                    "name": name,
                    "underlay": underlay.rawValue,
                    "view": view.rawValue,
                    "centre": [Double(CanvasPictures.centre.x), Double(CanvasPictures.centre.y)],
                    "pixelsPerMm": Double(CanvasPictures.pixelsPerMm),
                    "size": [Int(CanvasPictures.size.width), Int(CanvasPictures.size.height)],
                    "projectSHA256": Self.sha256(project),
                ])
            }
        }
        XCTAssertEqual(scenes.count, 9)
        let data = try JSONSerialization.data(withJSONObject: ["scenes": scenes], options: [.prettyPrinted, .sortedKeys])
        try (data + Data("\n".utf8)).write(to: dir.appendingPathComponent("scenes.json"))
    }
}
