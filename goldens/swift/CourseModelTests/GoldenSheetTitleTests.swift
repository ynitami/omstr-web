import CoreGraphics
import CoreText
import Foundation
import Symbology
import XCTest
@testable import CourseModel

final class GoldenSheetTitleTests: XCTestCase {
    func testGoldenWriteSheetTitles() throws {
        let root = try GoldenCourseLayouts.folder("sheet-title")
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        var fonts = GoldenTitleFonts()
        let scenes = try GoldenSheetTitles.scenes().map { try GoldenSheetTitles.record($0, fonts: &fonts) }
        let file = GoldenJSON.object([
            "regularFont": .string(SheetTitle.regularFontName),
            "boldFont": .string(SheetTitle.boldFontName),
            "scenes": .array(scenes),
            "fonts": fonts.record(),
        ])
        try encoder.encode(file).write(to: root.appendingPathComponent("layouts.json"))
    }

    func testGoldenWriteNumberOutlines() throws {
        let root = try GoldenCourseLayouts.folder("sheet-title")
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let texts = GoldenSheetTitles.numberCharacters + GoldenSheetTitles.numberStrings
        let file = GoldenJSON.object([
            "font": .string(NumberGlyphs.fontName),
            "digitHeightPerEm": .double(Double(NumberGlyphs.digitHeightPerEm)),
            "digitHeight": .double(1),
            "outlines": .array(texts.map { text in
                let path = NumberGlyphs.path(text, digitHeight: 1, center: .zero)
                return GoldenJSON.object([
                    "text": .string(text),
                    "width": .double(Double(NumberGlyphs.size(of: text, digitHeight: 1).width)),
                    "box": path.isEmpty ? .null : .rect(path.boundingBoxOfPath),
                    "path": .pathElements(path),
                ])
            }),
        ])
        try encoder.encode(file).write(to: root.appendingPathComponent("number-outlines.json"))
    }
}

struct GoldenTitleScene {
    var name: String
    var event: Event
}

struct GoldenTitleFonts {
    var used: [String: CTFont] = [:]

    static func key(_ font: CTFont) -> String {
        "\(CTFontCopyPostScriptName(font) as String)@\(Double(CTFontGetSize(font)))"
    }

    mutating func add(_ font: CTFont) -> String {
        let key = Self.key(font)
        used[key] = font
        return key
    }

    func record() -> GoldenJSON {
        .object(used.mapValues(GoldenTextMetrics.metrics))
    }
}

enum GoldenTextMetrics {
    static func metrics(_ font: CTFont) -> GoldenJSON {
        .object([
            "postScriptName": .string(CTFontCopyPostScriptName(font) as String),
            "familyName": .string(CTFontCopyFamilyName(font) as String),
            "size": .double(Double(CTFontGetSize(font))),
            "unitsPerEm": .int(Int(CTFontGetUnitsPerEm(font))),
            "ascent": .double(Double(CTFontGetAscent(font))),
            "descent": .double(Double(CTFontGetDescent(font))),
            "leading": .double(Double(CTFontGetLeading(font))),
            "capHeight": .double(Double(CTFontGetCapHeight(font))),
            "xHeight": .double(Double(CTFontGetXHeight(font))),
        ])
    }

    static func runs(_ line: CTLine, register: (CTFont) -> String) -> GoldenJSON {
        let runs = CTLineGetGlyphRuns(line) as? [CTRun] ?? []
        return .array(runs.map { run in
            let count = CTRunGetGlyphCount(run)
            let range = CFRange(location: 0, length: count)
            var indices = [CFIndex](repeating: 0, count: count)
            var positions = [CGPoint](repeating: .zero, count: count)
            var advances = [CGSize](repeating: .zero, count: count)
            var glyphs = [CGGlyph](repeating: 0, count: count)
            CTRunGetStringIndices(run, range, &indices)
            CTRunGetPositions(run, range, &positions)
            CTRunGetAdvances(run, range, &advances)
            CTRunGetGlyphs(run, range, &glyphs)
            let attributes = CTRunGetAttributes(run) as NSDictionary
            let font = attributes[kCTFontAttributeName as String] as! CTFont
            return GoldenJSON.object([
                "font": .string(register(font)),
                "glyphs": .array((0..<count).map { i in
                    GoldenJSON.object([
                        "glyph": .int(Int(glyphs[i])),
                        "stringIndex": .int(indices[i]),
                        "position": .array([.double(Double(positions[i].x)), .double(Double(positions[i].y))]),
                        "advance": .array([.double(Double(advances[i].width)), .double(Double(advances[i].height))]),
                    ])
                }),
            ])
        })
    }

    static func bounds(_ line: CTLine) -> GoldenJSON {
        var ascent: CGFloat = 0, descent: CGFloat = 0, leading: CGFloat = 0
        let width = CTLineGetTypographicBounds(line, &ascent, &descent, &leading)
        return .object([
            "width": .double(width),
            "ascent": .double(Double(ascent)),
            "descent": .double(Double(descent)),
            "leading": .double(Double(leading)),
        ])
    }
}

enum GoldenSheetTitles {
    static let numberCharacters = "0123456789/".map { String($0) } + ["A", "a", "S", "-", ".", " "]
    static let numberStrings = ["11", "10", "47", "1/3", "12/34", "S1"]

    static func point(_ p: CGPoint) -> GoldenJSON {
        .array([.double(Double(p.x)), .double(Double(p.y))])
    }

    static func sample() throws -> Event {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("Fixtures/format-v9/sample.omstr/project.json")
        return try ProjectFormat.decode(try Data(contentsOf: url))
    }

    static func course(_ base: Course, id: String, name: String, printScale: Int) -> Course {
        var course = base
        course.id = CourseID(id)
        course.name = name
        course.printScale = printScale
        return course
    }

    static func window(_ course: CourseID, x: Double, rotation: Double = 0, range: SplitRangeReference? = nil) -> SheetWindow {
        var window = SheetWindow(course: course, shape: .rectangle, paperCenter: PaperPoint(x: x, y: 120), rotationDegrees: rotation)
        window.range = range
        return window
    }

    static func built() -> Event {
        var event = SheetSubject.event()
        let base = event.courses[0]
        var split = course(base, id: "course-split", name: "分割するコース", printScale: 10000)
        if case .control(var control) = split.elements[2] {
            control.split = CourseSplit(startMark: .start, numbering: .continuing)
            split.elements[2] = .control(control)
        }
        let latin = course(base, id: "course-latin", name: "Long Course A", printScale: 10000)
        let japanese = course(base, id: "course-japanese", name: "上級コース", printScale: 10000)
        let mixed = course(base, id: "course-mixed", name: "Aコース（上級）・Elite", printScale: 15000)
        let long = course(base, id: "course-long", name: "第三十回記念大会 男子二十一歳以上エリートクラス決勝", printScale: 10000)
        event.courses = [base, latin, japanese, mixed, split, long]
        let secondRange = SplitRangeReference(after: CourseControlID("cc-42"))
        event.sheets = [
            PrintSheet(name: "Latin Sheet", paper: .a4Landscape, windows: [window(latin.id, x: 140)]),
            PrintSheet(name: "日本語の用紙", paper: SheetPaper(size: .a4, orientation: .portrait), windows: [window(japanese.id, x: 100)]),
            PrintSheet(name: "Mixed 用紙 (A)", paper: SheetPaper(size: .a3, orientation: .landscape),
                       titlePosition: PaperPoint(x: 20, y: 15),
                       windows: [window(mixed.id, x: 100, rotation: 30), window(latin.id, x: 300)]),
            PrintSheet(name: "同じ縮尺の二つ", paper: SheetPaper(size: .a3, orientation: .portrait),
                       windows: [window(japanese.id, x: 100, rotation: 135), window(latin.id, x: 200, rotation: 359.6)]),
            PrintSheet(name: "分割範囲", paper: .a4Landscape,
                       windows: [window(split.id, x: 100, range: .first), window(split.id, x: 200, range: secondRange)]),
            PrintSheet(name: "長い名前", paper: SheetPaper(size: .a4, orientation: .portrait), titlePosition: PaperPoint(x: 12, y: 30),
                       windows: [window(long.id, x: 100, rotation: 90)]),
        ]
        return event
    }

    static func scenes() throws -> [GoldenTitleScene] {
        [
            GoldenTitleScene(name: "sample", event: GoldenSheetLayouts.renumbered(try sample())),
            GoldenTitleScene(name: "built", event: GoldenSheetLayouts.renumbered(built())),
        ]
    }

    static func record(_ scene: GoldenTitleScene, fonts: inout GoldenTitleFonts) throws -> GoldenJSON {
        let sheets: [GoldenJSON] = scene.event.sheets.enumerated().map { index, sheet in
            let layout = SheetTitle.layout(event: scene.event, sheet: sheet)
            let lines: [GoldenJSON] = layout.lines.map { line in
                let font = SheetTitle.font(size: line.fontSize, bold: line.bold)
                let key = fonts.add(font)
                let ctLine = NumberGlyphs.makeLine(line.text, font: font)
                var fields: [String: GoldenJSON] = [
                    "text": .string(line.text),
                    "fontSize": .double(Double(line.fontSize)),
                    "bold": .bool(line.bold),
                    "font": .string(key),
                    "baselineOrigin": point(line.baselineOrigin),
                    "width": .double(Double(line.width)),
                    "typographicBounds": GoldenTextMetrics.bounds(ctLine),
                    "runs": GoldenTextMetrics.runs(ctLine) { fonts.add($0) },
                    "badge": .null,
                ]
                if let badge = line.badge {
                    fields["badge"] = .object([
                        "number": .int(badge.number),
                        "center": point(badge.center),
                        "diameter": .double(Double(badge.diameter)),
                    ])
                }
                return .object(fields)
            }
            return GoldenJSON.object([
                "index": .int(index),
                "name": .string(sheet.name),
                "paper": .array([.double(Double(sheet.paper.millimetres.width)), .double(Double(sheet.paper.millimetres.height))]),
                "titlePosition": sheet.titlePosition.map { .array([.double($0.x), .double($0.y)]) } ?? .null,
                "lines": .array(lines),
                "bounds": .rect(layout.bounds),
            ])
        }
        return .object([
            "name": .string(scene.name),
            "event": try JSONDecoder().decode(GoldenJSON.self, from: try ProjectFormat.encode(scene.event)),
            "sheets": .array(sheets),
        ])
    }
}
