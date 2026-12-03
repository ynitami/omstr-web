import Foundation
import XCTest
@testable import CourseModel

final class GoldenProjectFormatTests: XCTestCase {
    func testGoldenWriteProjectFormat() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("project-format", isDirectory: true)
        let fixtures = try XCTUnwrap(Bundle.module.resourceURL).appendingPathComponent("Fixtures", isDirectory: true)
        let fm = FileManager.default
        let input = root.appendingPathComponent("input", isDirectory: true)
        let decoded = root.appendingPathComponent("decoded", isDirectory: true)
        let refused = root.appendingPathComponent("refused", isDirectory: true)
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        try fm.copyItem(at: fixtures, to: input)
        try fm.createDirectory(at: decoded, withIntermediateDirectories: true)
        try fm.createDirectory(at: refused, withIntermediateDirectories: true)

        let folders = try fm.contentsOfDirectory(atPath: fixtures.path).filter { !$0.hasPrefix(".") }.sorted()
        XCTAssertFalse(folders.isEmpty)
        for folder in folders {
            let direct = fixtures.appendingPathComponent(folder).appendingPathComponent(ProjectFormat.fileName)
            let packaged = fixtures.appendingPathComponent(folder).appendingPathComponent("sample.\(ProjectFormat.packageExtension)")
                .appendingPathComponent(ProjectFormat.fileName)
            let data = try Data(contentsOf: fm.fileExists(atPath: direct.path) ? direct : packaged)
            do {
                let event = try ProjectFormat.decode(data)
                try ProjectFormat.encode(event).write(to: decoded.appendingPathComponent("\(folder).json"))
            } catch {
                try Data(String(describing: error).utf8).write(to: refused.appendingPathComponent("\(folder).txt"))
            }
        }
    }
}
