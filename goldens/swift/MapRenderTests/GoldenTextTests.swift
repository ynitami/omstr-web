import CoreGraphics
import CoreText
import Foundation
import XCTest
@testable import MapRender
@testable import OCADKit

enum GoldenTextMap {
    static let folder = "text"
    static let points = "text-points"
    static let lines = "text-lines"
    static let dpi = 200
    static let pointsRegion = "-0.8,-0.8,200.8,150.8"
    static let linesRegion = "-0.8,-0.8,80.8,40.8"
    static let missingFont = "Omstr Missing Font"
    static let windowsFont = "MS Gothic"

    enum Color {
        static let black = 0
        static let blue = 1
        static let white = 2
    }

    static let colors = [
        OcadColor(number: Color.black, name: "黒", cmyk: CMYK(c: 0, m: 0, y: 0, k: 100)),
        OcadColor(number: Color.blue, name: "青", cmyk: CMYK(c: 100, m: 0, y: 0, k: 0)),
        OcadColor(number: Color.white, name: "白", cmyk: CMYK(c: 0, m: 0, y: 0, k: 0)),
    ]

    struct Case {
        var label: String
        var font: String
        var tenthsPoint: Int = 100
        var bold = false
        var italic = false
        var alignment = 0
        var lineSpacePercent = 120
        var framingMode: UInt8 = 0
        var framingWidth = 0
        var type: OcadObjectType = .unformattedText
        var coordinates: [OcadCoordinate]
        var text: String
        var angleTenthsDegree = 0
    }

    static func at(_ x: Int32, _ y: Int32) -> OcadCoordinate {
        OcadCoordinate(xHundredthsMm: x, yHundredthsMm: y)
    }

    static func box(_ x: Int32, _ y: Int32, width: Int32, height: Int32) -> [OcadCoordinate] {
        [at(x, y - height), at(x + width, y - height), at(x + width, y), at(x, y)]
    }

    static let latin = "Arial"
    static let japanese = "Hiragino Sans"

    static func cases() -> [Case] {
        var cases: [Case] = []
        for alignment in 0...10 {
            cases.append(Case(label: "alignment \(alignment)", font: latin, alignment: alignment,
                              coordinates: [at(Int32(800 + alignment * 1_750), 14_200)], text: "Ag\(alignment)"))
        }
        let sized: [(String, Int, Bool, Bool)] = [("6pt", 60, false, false), ("10pt", 100, false, false), ("20pt", 200, false, false),
                                                  ("bold", 100, true, false), ("italic", 100, false, true), ("bold italic", 100, true, true)]
        for (index, item) in sized.enumerated() {
            cases.append(Case(label: "latin \(item.0)", font: latin, tenthsPoint: item.1, bold: item.2, italic: item.3,
                              coordinates: [at(Int32(800 + index * 3_200), 12_800)], text: "Omstr Hill"))
        }
        let words: [(String, String, String)] = [
            ("kerning", latin, "AV To 11 Wa Ty"),
            ("accents", latin, "Välimäki Ñandú Øre"),
            ("japanese", japanese, "合成の池"),
            ("mixed", japanese, "Aコース（上級）・Elite 2026"),
            ("brackets", japanese, "（全角）(half)「括弧」、。！？"),
        ]
        for (index, item) in words.enumerated() {
            let place = index < 3 ? at(Int32(800 + index * 3_900), 11_400) : at(Int32(800 + (index - 3) * 7_200), 10_700)
            cases.append(Case(label: item.0, font: item.1, coordinates: [place], text: item.2))
        }
        let names: [(String, String)] = [
            ("ArialMT", "ArialMT name"), ("arial", "lower case arial"), ("HiraginoSans-W3", "PostScript 名の池"),
            ("Hiragino Sans", "ファミリー名の池"), (missingFont, "Missing 無い書体"), (windowsFont, "Windows の書体"),
        ]
        for (index, item) in names.enumerated() {
            cases.append(Case(label: "font name \(item.0)", font: item.0, coordinates: [at(Int32(800 + index * 3_200), 9_900)], text: item.1))
        }
        cases.append(Case(label: "japanese bold", font: japanese, bold: true, coordinates: [at(800, 8_800)], text: "太字の池"))
        cases.append(Case(label: "japanese italic", font: japanese, italic: true, coordinates: [at(4_800, 8_800)], text: "斜体の池"))
        cases.append(Case(label: "lines crlf", font: latin, coordinates: [at(8_800, 8_800)], text: "First\r\nSecond line"))
        cases.append(Case(label: "lines lf spaced", font: japanese, lineSpacePercent: 150, coordinates: [at(12_800, 8_800)], text: "一行目\n二行目の池"))
        cases.append(Case(label: "lines leading empty", font: latin, alignment: 9, coordinates: [at(17_000, 8_800)], text: "\nAfter empty"))
        for mode in 0...3 {
            cases.append(Case(label: "framing \(mode)", font: latin, framingMode: UInt8(mode), framingWidth: 30,
                              coordinates: [at(Int32(800 + mode * 4_000), 6_600)], text: "Framed \(mode)"))
        }
        let angles = [300, 900, -450, 1_800]
        for (index, angle) in angles.enumerated() {
            cases.append(Case(label: "angle \(angle)", font: index % 2 == 0 ? latin : japanese, alignment: 5,
                              coordinates: [at(Int32(12_000 + index * 2_200), 3_000)],
                              text: index % 2 == 0 ? "Turned" : "回した池", angleTenthsDegree: angle))
        }
        for alignment in 0...3 {
            cases.append(Case(label: "formatted \(alignment)", font: alignment == 1 ? japanese : latin, alignment: alignment, type: .formattedText,
                              coordinates: box(Int32(800 + alignment * 4_000), 4_600, width: 3_400, height: 1_200),
                              text: alignment == 1 ? "枠の中の池" : "Boxed text"))
        }
        cases.append(Case(label: "formatted two points", font: latin, alignment: 8, type: .formattedText,
                          coordinates: [at(16_800, 4_600), at(19_000, 4_600)], text: "Two points"))
        cases.append(Case(label: "long japanese", font: japanese, coordinates: [at(800, 2_000)],
                          text: "第三十回記念オリエンテーリング大会 男子21歳以上エリートクラス 決勝コース"))
        cases.append(Case(label: "long japanese bold 6pt", font: japanese, tenthsPoint: 60, bold: true, coordinates: [at(800, 800)],
                          text: "女子二十歳以下（W20A）・全長 5.2 km・登距離 180 m"))
        return cases
    }

    static func textSymbol(_ c: Case) -> OcadTextSymbol {
        var symbol = OcadTextSymbol(fontName: c.font, color: Color.black, sizeTenthsPoint: c.tenthsPoint, bold: c.bold, italic: c.italic,
                                    alignment: c.alignment, lineSpacePercent: c.lineSpacePercent)
        symbol.framingMode = c.framingMode
        symbol.framingColor = Color.blue
        symbol.framingWidth = c.framingMode == 0 ? 0 : c.framingWidth
        return symbol
    }

    static func pointsBytes() -> [UInt8] {
        var writer = OcadMapWriter()
        writer.colors = colors
        let all = cases()
        writer.symbols = all.enumerated().map { index, c in
            OcadSymbol(number: 900_000 + index * 1_000, description: c.label, kind: .text(textSymbol(c)))
        }
        for (index, c) in all.enumerated() {
            writer.add(OcadObject(symbol: 900_000 + index * 1_000, type: c.type, coordinates: c.coordinates, text: c.text,
                                  angleTenthsDegree: c.angleTenthsDegree))
        }
        writer.parameterStrings = [OcadParameterString(type: OcadParameterType.scaleParameters, firstField: "", fields: [("m", "10000")])]
        return writer.bytes()
    }

    static func lineTextSymbol(number: Int, font: String, tenthsPoint: Int, weight: Int) -> FixtureSymbol {
        FixtureSymbol(number: number, otp: 6, description: "Line text \(font)") { w in
            GoldenOcadRead.shortString(&w, Array(font.utf8), capacity: 31)
            w.i16(1)
            w.i16(tenthsPoint)
            w.i16(weight)
            w.u8(0)
            w.u8(0)
            w.zeros(4)
            w.i16(0)
            w.zeros(2)
            GoldenOcadRead.shortString(&w, Array("unused".utf8), capacity: 31)
            w.zeros(2 * 6)
        }
    }

    static func linesBytes() -> [UInt8] {
        OcadFixture.build(
            symbols: [
                lineTextSymbol(number: 970_000, font: latin, tenthsPoint: 100, weight: 400),
                lineTextSymbol(number: 971_000, font: japanese, tenthsPoint: 120, weight: 700),
            ],
            objects: [
                FixtureObject(symbol: 970_000, type: .lineText, coordinates: [at(500, 500), at(7_000, 2_500), at(7_500, 3_500)], text: "Along the path"),
                FixtureObject(symbol: 971_000, type: .lineText, coordinates: [at(500, 3_500), at(4_000, 2_000)], text: "道に沿う池"),
            ],
            scale: 10000)
    }

    static func renderList() throws -> Data {
        let renders: [[String: Any]] = [
            ["input": "\(points).ocd", "output": "\(points).png", "dpi": dpi, "region": pointsRegion],
            ["input": "\(lines).ocd", "output": "\(lines).png", "dpi": dpi, "region": linesRegion],
        ]
        let checks: [[String: Any]] = [
            ["kind": "non-white", "images": ["\(points).png"]],
            ["kind": "non-white", "images": ["\(lines).png"]],
        ]
        var data = try JSONSerialization.data(withJSONObject: ["renders": renders, "checks": checks],
                                              options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes])
        data.append(0x0A)
        return data
    }
}

struct GoldenTextFonts {
    var used: [String: CTFont] = [:]

    mutating func add(_ font: CTFont) -> String {
        let key = "\(CTFontCopyPostScriptName(font) as String)@\(Double(CTFontGetSize(font)))"
        used[key] = font
        return key
    }

    func record() -> [String: Any] {
        used.mapValues { font in
            [
                "postScriptName": CTFontCopyPostScriptName(font) as String,
                "familyName": CTFontCopyFamilyName(font) as String,
                "size": Double(CTFontGetSize(font)),
                "unitsPerEm": Int(CTFontGetUnitsPerEm(font)),
                "ascent": Double(CTFontGetAscent(font)),
                "descent": Double(CTFontGetDescent(font)),
                "leading": Double(CTFontGetLeading(font)),
                "capHeight": Double(CTFontGetCapHeight(font)),
                "xHeight": Double(CTFontGetXHeight(font)),
            ] as [String: Any]
        }
    }
}

enum GoldenTextRecord {
    static func point(_ p: CGPoint) -> [Double] { [Double(p.x), Double(p.y)] }

    static func line(_ text: String, font: CTFont, fonts: inout GoldenTextFonts) -> [String: Any] {
        let attributed = CFAttributedStringCreate(nil, text as CFString, [kCTFontAttributeName: font] as CFDictionary)!
        let line = CTLineCreateWithAttributedString(attributed)
        var ascent: CGFloat = 0, descent: CGFloat = 0, leading: CGFloat = 0
        let width = CTLineGetTypographicBounds(line, &ascent, &descent, &leading)
        let runs = (CTLineGetGlyphRuns(line) as? [CTRun] ?? []).map { run -> [String: Any] in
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
            let runFont = attributes[kCTFontAttributeName as String] as! CTFont
            return [
                "font": fonts.add(runFont),
                "glyphs": (0..<count).map { i -> [String: Any] in
                    [
                        "glyph": Int(glyphs[i]),
                        "stringIndex": indices[i],
                        "position": point(positions[i]),
                        "advance": [Double(advances[i].width), Double(advances[i].height)],
                    ]
                },
            ]
        }
        return [
            "text": text,
            "width": width,
            "ascent": Double(ascent),
            "descent": Double(descent),
            "leading": Double(leading),
            "runs": runs,
        ]
    }

    static func run(_ run: TextRun, color: Int, fonts: inout GoldenTextFonts) -> [String: Any] {
        let traits = CTFontGetSymbolicTraits(run.font)
        return [
            "color": color,
            "font": fonts.add(run.font),
            "postScriptName": CTFontCopyPostScriptName(run.font) as String,
            "familyName": CTFontCopyFamilyName(run.font) as String,
            "sizeMm": Double(CTFontGetSize(run.font)),
            "bold": traits.contains(.traitBold),
            "italic": traits.contains(.traitItalic),
            "anchor": point(run.anchor),
            "angleDegrees": Double(run.angleDegrees),
            "horizontalAlignment": run.horizontalAlignment,
            "origin": point(run.origin),
            "lineSpacing": Double(run.lineSpacing),
            "outlineWidth": Double(run.outlineWidth),
            "lines": run.lines.map { line($0, font: run.font, fonts: &fonts) },
        ]
    }

    static func map(name: String, bytes: [UInt8], fonts: inout GoldenTextFonts, names: inout Set<String>) throws -> [String: Any] {
        let file = try OcadFile(bytes: bytes)
        XCTAssertEqual(file.diagnostics, [], name)
        var objects: [[String: Any]] = []
        for (index, object) in file.visibleObjects.enumerated() {
            let symbolizer = Symbolizer(file: file)
            guard let symbol = symbolizer.symbols[object.symbol], !symbol.isHidden, !object.coordinates.isEmpty else { continue }
            let textSymbol: [String: Any]
            switch symbol.kind {
            case .text(let text):
                names.insert(text.fontName)
                textSymbol = [
                    "kind": "text", "fontName": text.fontName, "fontColor": text.fontColor, "fontSizeTenthsPoint": text.fontSizeTenthsPoint,
                    "weight": text.weight, "italic": text.italic, "alignment": text.alignment, "lineSpacePercent": text.lineSpacePercent,
                    "framingMode": Int(text.framingMode), "framingColor": text.framingColor, "framingWidth": text.framingWidth,
                ]
                symbolizer.addText(text, object: object)
            case .lineText(let text):
                names.insert(text.fontName)
                textSymbol = [
                    "kind": "lineText", "fontName": text.fontName, "fontColor": text.fontColor, "fontSizeTenthsPoint": text.fontSizeTenthsPoint,
                    "weight": text.weight, "italic": text.italic, "alignment": text.alignment,
                ]
                symbolizer.addLineText(text, object: object)
            default:
                continue
            }
            var runs: [[String: Any]] = []
            for layer in symbolizer.layers {
                for op in layer.ops {
                    if case .text(let textRun) = op {
                        runs.append(run(textRun, color: layer.color.number, fonts: &fonts))
                    }
                }
            }
            objects.append([
                "index": index,
                "symbol": object.symbol,
                "textSymbol": textSymbol,
                "description": symbol.description,
                "objectType": object.objectType,
                "text": object.text,
                "coordinates": object.coordinates.map { [Double($0.xHundredths) / 100, Double($0.yHundredths) / 100] },
                "angleTenthsDegree": object.angleTenthsDegree,
                "runs": runs,
                "notes": symbolizer.notes,
                "substitutedFonts": symbolizer.fonts.substitutions,
            ])
        }
        let scene = Symbolizer.scene(for: file)
        return [
            "name": name,
            "map": "\(name).ocd",
            "objects": objects,
            "notes": scene.notes,
            "substitutedFonts": scene.substitutedFonts,
        ]
    }

    static func macFonts(names: Set<String>) -> [String: Any] {
        let families = (CTFontManagerCopyAvailableFontFamilyNames() as? [String] ?? []).sorted()
        let postScriptNames = (CTFontManagerCopyAvailablePostScriptNames() as? [String] ?? []).sorted()
        let checked = names.union(FontResolver.fallbackFamilies)
        return [
            "macOS": ProcessInfo.processInfo.operatingSystemVersionString,
            "families": families,
            "postScriptNames": postScriptNames,
            "isInstalled": Dictionary(uniqueKeysWithValues: checked.sorted().map { ($0, FontResolver.isInstalled($0)) }),
        ]
    }
}

final class GoldenTextTests: XCTestCase {
    func testGoldenWriteText() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent(GoldenTextMap.folder, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

        XCTAssertFalse(FontResolver.isInstalled(GoldenTextMap.missingFont))
        XCTAssertTrue(FontResolver.isInstalled(GoldenTextMap.latin))
        XCTAssertTrue(FontResolver.isInstalled(GoldenTextMap.japanese))

        var fonts = GoldenTextFonts()
        var names: Set<String> = []
        let maps = [(GoldenTextMap.points, GoldenTextMap.pointsBytes()), (GoldenTextMap.lines, GoldenTextMap.linesBytes())]
        var records: [[String: Any]] = []
        for (name, bytes) in maps {
            records.append(try GoldenTextRecord.map(name: name, bytes: bytes, fonts: &fonts, names: &names))
            try Data(bytes).write(to: dir.appendingPathComponent("\(name).ocd"))
        }
        let pointsObjects = records[0]["objects"] as? [[String: Any]] ?? []
        XCTAssertEqual(pointsObjects.count, GoldenTextMap.cases().count)
        XCTAssertTrue(pointsObjects.allSatisfy { !($0["runs"] as? [Any] ?? []).isEmpty })

        try GoldenOcadRead.write(["maps": records, "fonts": fonts.record()], to: dir.appendingPathComponent("runs.json"))
        try GoldenOcadRead.write(GoldenTextRecord.macFonts(names: names), to: dir.appendingPathComponent("mac-fonts.json"))
        try GoldenTextMap.renderList().write(to: dir.appendingPathComponent("render.json"))
    }
}
