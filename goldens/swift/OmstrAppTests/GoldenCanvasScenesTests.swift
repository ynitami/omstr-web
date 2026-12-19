import AppKit
import CourseEditor
import CourseModel
import Foundation
import XCTest
@testable import OmstrApp

@MainActor
final class GoldenCanvasScenesTests: XCTestCase {
    typealias Scene = GoldenCoursePaintTests.Scene

    struct Capture {
        var suffix: String
        var pixelsPerMm: CGFloat
        var size: CGSize
    }

    static let standard = Capture(suffix: "", pixelsPerMm: CanvasPictures.pixelsPerMm, size: CanvasPictures.size)
    static let fine = Capture(suffix: "-8px", pixelsPerMm: 8, size: CGSize(width: 1040, height: 1040))
    static let fineScenes = ["image-course-A", "ocad-insert-course-A", "ocad-multiply-course-A", "custom-insert"]
    static let tagPointsPerMm: [CGFloat] = [3, 6, 12]
    static let paperPointsPerMm: [CGFloat] = [0.5, 1, 2, 4]
    static let paperWindows: [(x: Double, y: Double, degrees: Double)] = [(70, 75, 0), (150, 80, 90), (75, 215, 180), (145, 220, 270)]

    static var unmaskedNames: Set<String> {
        Set(SyntheticUnderlay.allCases.flatMap { underlay in CanvasPictures.View.allCases.map { "\(underlay.rawValue)-\($0.rawValue)" } })
    }

    static func courseIndex(_ event: Event, _ name: String) -> Int {
        event.courses.firstIndex { $0.name == name }!
    }

    static func addWhite(_ event: inout Event) {
        GoldenCoursePaintTests.mask(&event, "A", .window, 100)
        let index = courseIndex(event, "A")
        event.courses[index].mask?.edits.append(MaskEdit(operation: .addWhite, shape: .rectangle(MapRect(minX: 82, minY: -118, maxX: 112, maxY: -92))))
        event.courses[index].printArea = MapRect(minX: -250, minY: -420, maxX: 400, maxY: 260)
    }

    static func addMapWindows(_ event: inout Event) {
        let sheet = event.addSheet()
        try! event.renameSheet(sheet, to: "練習")
        for index in 0..<4 {
            _ = try! event.addWindow(to: sheet, course: CourseID("A"), at: PaperPoint(x: 70 + Double(index) * 2, y: 100))
        }
    }

    static func addSplits(_ event: inout Event) {
        let index = courseIndex(event, "A")
        let controls = event.courses[index].elements.compactMap(\.control)
        try! event.insertSplit(at: controls[2].id, course: CourseID("A"))
        try! event.insertSplit(at: controls[4].id, course: CourseID("A"))
    }

    static func addPaperWindows(_ event: inout Event) {
        let sheet = event.addSheet()
        try! event.renameSheet(sheet, to: "注意")
        for spot in paperWindows {
            let window = try! event.addWindow(to: sheet, course: CourseID("A"), at: PaperPoint(x: spot.x, y: spot.y))
            try! event.rotateWindow(window, in: sheet, to: spot.degrees)
        }
    }

    static func addOwnMarksWindow(_ event: inout Event) {
        let sheet = event.addSheet()
        try! event.renameSheet(sheet, to: "印")
        try! event.setDrawsTitle(false, of: sheet)
        let window = try! event.addWindow(to: sheet, course: CourseID("A"), at: PaperPoint(x: 100, y: 140))
        try! event.rotateWindow(window, in: sheet, to: 45)
    }

    static var ownMarks: Scene {
        Scene(name: "tags-paper-own-marks", underlay: .image, view: .courseA, stage: .output, edit: addOwnMarksWindow)
    }

    static var added: [Scene] {
        [
            Scene(name: "white-add-edit", underlay: .ocadInsert, view: .courseA, stage: .whiteAndSpecial, edit: addWhite),
            Scene(name: "tags-map-windows", underlay: .image, view: .courseA, stage: .output, edit: addMapWindows),
            Scene(name: "tags-splits", underlay: .image, view: .courseA, stage: .course, edit: addSplits),
            Scene(name: "tags-paper-notices", underlay: .image, view: .courseA, stage: .output, edit: addPaperWindows),
        ]
    }

    var folder: URL!
    var coursePaint: URL!
    var records: [[String: Any]] = []

    func testGoldenWriteCanvasScenes() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        folder = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("canvas-scenes", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        coursePaint = try Self.repositoryCoursePaint()

        let earlier = GoldenCoursePaintTests.scenes.filter { !Self.unmaskedNames.contains($0.name) }
        XCTAssertEqual(earlier.count, 23)
        for scene in earlier {
            try write(scene, captures: [Self.standard] + (Self.fineScenes.contains(scene.name) ? [Self.fine] : []), isNew: false)
        }
        for name in Self.fineScenes where Self.unmaskedNames.contains(name) {
            let scene = try XCTUnwrap(GoldenCoursePaintTests.scenes.first { $0.name == name })
            try write(scene, captures: [Self.fine], isNew: false)
        }
        for scene in Self.added {
            try write(scene, captures: [Self.standard], isNew: true)
        }
        XCTAssertEqual(records.count, 23 + 4 + Self.added.count)
        try writeJSON(["scenes": records], to: "scenes.json")
    }

    func testGoldenWritePaperNoticeOwnMarks() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        folder = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("canvas-scenes", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let scene = Self.ownMarks
        let directory = try TestFiles.directory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let (app, project) = try open(scene, in: directory)
        defer { app.close() }
        let sceneFolder = folder.appendingPathComponent(scene.name, isDirectory: true)
        try FileManager.default.createDirectory(at: sceneFolder, withIntermediateDirectories: true)
        try project.write(to: sceneFolder.appendingPathComponent("project.json"))
        try writePaperNoticeTags(app, scene: scene.name, sheetName: "印", placementsSeen: ["leftTop", "rightTop"])
    }

    static func repositoryCoursePaint() throws -> URL {
        var directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        while directory.path != "/" {
            let candidate = directory.appendingPathComponent("fixtures/course-paint", isDirectory: true)
            if FileManager.default.fileExists(atPath: candidate.appendingPathComponent("scenes.json").path) { return candidate }
            directory = directory.deletingLastPathComponent()
        }
        throw CocoaError(.fileNoSuchFile, userInfo: [NSFilePathErrorKey: "fixtures/course-paint above \(#filePath)"])
    }

    func open(_ scene: Scene, in directory: URL) throws -> (AppHarness, Data) {
        let (_, url) = try CanvasPictures.project(scene.underlay, in: directory) { event in
            if scene.addsHiddenAndUnusedSymbols {
                try GoldenCoursePaintTests.writeHiddenAndUnusedSymbols(into: &event, in: directory)
            }
            scene.edit(&event)
            event = try GoldenCoursePaintTests.deterministic(event)
        }
        let project = try GoldenCanvasUnmaskedTests.projectJSON(url)
        let app = try CanvasPictures.open(url)
        CanvasPictures.show(scene.view, in: app)
        if scene.name == "no-course" {
            app.model.courseID = nil
            app.settle()
        }
        if let stage = scene.stage {
            app.model.stage = stage
            app.settle()
        }
        let model = app.model
        model.updateCanvasMask()
        _ = CanvasScene.layers(for: model)
        model.waitForHiddenSymbols(until: Date(timeIntervalSinceNow: 120))
        XCTAssertFalse(model.isBuildingHiddenSymbols, scene.name)
        XCTAssertFalse(CanvasScene.layers(for: model).isEmpty, scene.name)
        return (app, project)
    }

    func write(_ scene: Scene, captures: [Capture], isNew: Bool) throws {
        let directory = try TestFiles.directory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let (app, project) = try open(scene, in: directory)
        defer { app.close() }
        let sha = GoldenCanvasUnmaskedTests.sha256(project)

        if isNew {
            let sceneFolder = folder.appendingPathComponent(scene.name, isDirectory: true)
            try FileManager.default.createDirectory(at: sceneFolder, withIntermediateDirectories: true)
            try project.write(to: sceneFolder.appendingPathComponent("project.json"))
            let underlayName = scene.underlay == .image ? "synthetic.png" : "synthetic.ocd"
            try Data(contentsOf: directory.appendingPathComponent(underlayName)).write(to: sceneFolder.appendingPathComponent(underlayName))
        } else {
            let earlier = try Data(contentsOf: coursePaint.appendingPathComponent("\(scene.name)/project.json"))
            XCTAssertEqual(sha, GoldenCanvasUnmaskedTests.sha256(earlier), "\(scene.name): project.json differs from fixtures/course-paint")
        }

        for capture in captures {
            let name = scene.name + capture.suffix
            let image = try XCTUnwrap(CanvasPictures.capture(app.canvas, pixelsPerMm: capture.pixelsPerMm, size: capture.size), name)
            try PDFRaster.writePNG(image, to: folder.appendingPathComponent("\(name).png"))
            records.append([
                "name": name,
                "scene": scene.name,
                "input": isNew ? "canvas-scenes" : "course-paint",
                "centre": [Double(CanvasPictures.centre.x), Double(CanvasPictures.centre.y)],
                "pixelsPerMm": Double(capture.pixelsPerMm),
                "size": [Int(capture.size.width), Int(capture.size.height)],
                "projectSHA256": sha,
            ])
        }

        switch scene.name {
        case "tags-map-windows": try writeMapWindowTags(app.model, scene: scene.name)
        case "tags-splits": try writeSplitTags(app.model, scene: scene.name)
        case "tags-paper-notices": try writePaperNoticeTags(app, scene: scene.name)
        default: break
        }
    }

    static func rect(_ r: CGRect) -> [Double] {
        [Double(r.minX), Double(r.minY), Double(r.width), Double(r.height)]
    }

    static func point(_ p: CGPoint) -> [Double] {
        [Double(p.x), Double(p.y)]
    }

    static func textSizes(_ texts: [String], font: NSFont) -> [[String: Any]] {
        Array(Set(texts)).sorted().map { text in
            let size = NSAttributedString(string: text, attributes: [.font: font]).size()
            return ["text": text, "width": Double(size.width), "height": Double(size.height)]
        }
    }

    func writeMapWindowTags(_ model: DocumentModel, scene: String) throws {
        XCTAssertEqual(model.mapWindowMarks.count, 4, scene)
        var texts: [String] = []
        func tags(_ pointsPerMm: CGFloat) -> [[String: Any]] {
            model.mapWindowTags(pointsPerMm: pointsPerMm).map { tag in
                texts.append(tag.text)
                return ["text": tag.text, "rect": Self.rect(tag.rect), "sheet": tag.sheet.rawValue, "window": tag.window.rawValue, "selected": tag.selected]
            }
        }
        let unselected = Self.tagPointsPerMm.map { ["pointsPerMm": Double($0), "tags": tags($0)] }
        XCTAssertTrue(model.mapWindowTags(pointsPerMm: 3).contains { $0.text == "練習・窓 1〜4" }, scene)
        let second = try XCTUnwrap(model.mapWindowMarks.first { $0.number == 2 })
        model.selectWindowOnMap(MapWindowHit(sheet: second.sheet, window: second.window))
        XCTAssertEqual(model.selectedWindow, second.window, scene)
        let selected = Self.tagPointsPerMm.map { ["pointsPerMm": Double($0), "tags": tags($0)] }
        try writeJSON([
            "scene": scene,
            "unselected": unselected,
            "selectedWindow": second.window.rawValue,
            "selected": selected,
            "textSizes": Self.textSizes(texts, font: DocumentModel.mapWindowTagFont),
        ], to: "\(scene).json")
    }

    func writeSplitTags(_ model: DocumentModel, scene: String) throws {
        XCTAssertTrue(model.showsSplitTags, scene)
        var texts: [String] = []
        let records = Self.tagPointsPerMm.map { pointsPerMm -> [String: Any] in
            let tags = model.splitTags(pointsPerMm: pointsPerMm)
            XCTAssertGreaterThanOrEqual(tags.count, 2, scene)
            return ["pointsPerMm": Double(pointsPerMm), "tags": tags.map { tag -> [String: Any] in
                texts.append(tag.text)
                return ["text": tag.text, "rect": Self.rect(tag.rect), "courseControl": tag.courseControl.rawValue, "number": tag.number]
            }]
        }
        try writeJSON([
            "scene": scene,
            "splitTagDotPoints": Double(DocumentModel.splitTagDotPoints),
            "byPointsPerMm": records,
            "textSizes": Self.textSizes(texts, font: DocumentModel.mapWindowTagFont),
        ], to: "\(scene).json")
    }

    func writePaperNoticeTags(_ app: AppHarness, scene: String, sheetName: String = "注意", placementsSeen: [String] = ["leftTop", "below"]) throws {
        let model = app.model
        let sheet = try XCTUnwrap(model.event.sheets.first { $0.name == sheetName })
        model.openSheetPage(sheet.id)
        app.settle()
        model.selectedWindow = nil
        app.settle()
        XCTAssertNil(model.selectedWindow, scene)
        let open = try XCTUnwrap(model.openSheet, scene)
        let notices = model.event.sheetNotices(for: open, northLines: nil)
        let geometry = SheetGeometry(paper: open.paper)
        let layouts = model.event.windowLayouts(of: open)
        var texts: [String] = []
        var placements: Set<String> = []
        let records = Self.paperPointsPerMm.map { pointsPerMm -> [String: Any] in
            let fromPaper = geometry.pdfFromPaper.concatenating(CGAffineTransform(scaleX: pointsPerMm, y: pointsPerMm))
            let badges = layouts.map { $0.badgeOutline(drawsCutLines: open.drawsCutLines).bounds.applying(fromPaper) }
            let title = open.drawsTitle ? [SheetTitle.layout(event: model.event, sheet: open).bounds.applying(fromPaper)] : []
            var tags: [[String: Any]] = []
            for layout in layouts {
                let kinds = notices.filter { $0.window == layout.window.id }.map(\.kind.tag)
                guard !kinds.isEmpty else { continue }
                let text = Array(Set(kinds)).sorted().joined(separator: "・")
                let window = layout.outline.bounds.applying(fromPaper)
                let size = CanvasOverlay.tagSize(text)
                let marks = app.canvas.overlay.selectedWindowMarks(layout, sheet: open, fromPaper: fromPaper, pointsPerMm: pointsPerMm, model: model)
                let placement = NoticeTagPlacement.choose(window: window, size: size, obstacles: title + badges + marks.rects)
                placements.insert("\(placement)")
                texts += [text, marks.angleText, marks.sizeText]
                tags.append([
                    "window": layout.window.id.rawValue,
                    "number": layout.number,
                    "text": text,
                    "windowRect": Self.rect(window),
                    "size": [Double(size.width), Double(size.height)],
                    "marks": [
                        "dial": Self.point(marks.dial),
                        "angleText": marks.angleText,
                        "angleTopLeft": Self.point(marks.angleTopLeft),
                        "sizeText": marks.sizeText,
                        "sizeTopLeft": Self.point(marks.sizeTopLeft),
                        "rects": marks.rects.map(Self.rect),
                    ],
                    "placement": "\(placement)",
                    "rect": Self.rect(placement.rect(window: window, size: size)),
                ])
            }
            return ["pointsPerMm": Double(pointsPerMm), "badges": badges.map(Self.rect), "title": title.map(Self.rect), "tags": tags]
        }
        for placement in placementsSeen {
            XCTAssertTrue(placements.contains(placement), "\(scene): \(placements)")
        }
        try writeJSON([
            "scene": scene,
            "sheet": open.id.rawValue,
            "selectedWindow": NSNull(),
            "notices": notices.map { notice -> [String: Any] in
                ["window": notice.window?.rawValue ?? NSNull(), "kind": notice.kind.rawValue, "tag": notice.kind.tag]
            },
            "byPointsPerMm": records,
            "textSizes": Self.textSizes(texts, font: NSFont.boldSystemFont(ofSize: 11)),
        ], to: "\(scene).json")
    }

    func writeJSON(_ value: Any, to name: String) throws {
        let data = try JSONSerialization.data(withJSONObject: value, options: [.sortedKeys, .prettyPrinted])
        try (data + Data("\n".utf8)).write(to: folder.appendingPathComponent(name))
    }
}
