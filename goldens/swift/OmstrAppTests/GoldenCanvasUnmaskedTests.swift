import CourseModel
import XCTest
@testable import OmstrApp

@MainActor
final class GoldenCanvasUnmaskedTests: XCTestCase {
    static let underlay = SyntheticUnderlay.image
    static let view = CanvasPictures.View.courseA

    func testGoldenWriteCanvasUnmasked() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("canvas-unmasked", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let name = "\(Self.underlay.rawValue)-\(Self.view.rawValue)"

        let directory = try TestFiles.directory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let (_, url) = try CanvasPictures.project(Self.underlay, in: directory)
        let app = try CanvasPictures.open(url)
        defer { app.close() }
        CanvasPictures.show(Self.view, in: app)
        let image = try XCTUnwrap(CanvasPictures.capture(app.canvas), name)

        let recordedFolder = Bundle.module.resourceURL!.appendingPathComponent("Fixtures/canvas-unmasked")
        let recorded = try XCTUnwrap(PDFRaster.readPNG(recordedFolder.appendingPathComponent("\(name).png")), name)
        let difference = try XCTUnwrap(RGBAImage(image).difference(from: RGBAImage(recorded), tolerance: CanvasUnmaskedPictureTests.tolerance), name)
        print("golden canvas \(name): \(difference.overTolerance) of \(difference.pixels) pixels differ by more than \(CanvasUnmaskedPictureTests.tolerance), largest \(difference.largest)")
        XCTAssertLessThanOrEqual(difference.share, CanvasUnmaskedPictureTests.allowedShare,
                                 "\(name): \(difference.overTolerance) pixels differ by more than \(CanvasUnmaskedPictureTests.tolerance), largest \(difference.largest)")

        try PDFRaster.writePNG(image, to: dir.appendingPathComponent("\(name).png"))
    }
}
