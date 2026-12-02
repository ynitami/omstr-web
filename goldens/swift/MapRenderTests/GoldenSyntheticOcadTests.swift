import CoreGraphics
import Foundation
import XCTest
@testable import MapRender
@testable import OCADKit

enum GoldenSyntheticMap {
    static let withText = "synthetic-with-text"
    static let withoutText = "synthetic-without-text"
    static let dpi = 200
    static let region = "-0.8,-0.8,100.8,100.8"
    static let sizeHundredths: Int32 = 10_000

    enum Color {
        static let black = 0
        static let brown = 1
        static let blue = 2
        static let olive = 3
        static let green = 4
        static let yellow = 5
    }

    enum Symbol {
        static let contour = 101_000
        static let cliff = 201_000
        static let water = 301_000
        static let structure = 412_000
        static let hatch = 415_000
        static let road = 502_000
        static let path = 505_000
        static let forbidden = 520_000
        static let point = 531_000
        static let latinText = 950_000
        static let japaneseText = 951_000
    }

    static let latinFont = "Arial"
    static let japaneseFont = "Hiragino Sans"

    static let colors = [
        OcadColor(number: Color.black, name: "黒", cmyk: CMYK(c: 0, m: 0, y: 0, k: 100)),
        OcadColor(number: Color.brown, name: "茶", cmyk: CMYK(c: 0, m: 56, y: 100, k: 18)),
        OcadColor(number: Color.blue, name: "青", cmyk: CMYK(c: 100, m: 0, y: 0, k: 0)),
        OcadColor(number: Color.olive, name: "オリーブ", cmyk: CMYK(c: 35, m: 0, y: 100, k: 50)),
        OcadColor(number: Color.green, name: "緑", cmyk: CMYK(c: 76, m: 0, y: 91, k: 0)),
        OcadColor(number: Color.yellow, name: "黄", cmyk: CMYK(c: 0, m: 27, y: 79, k: 0)),
    ]

    static func at(_ x: Int32, _ y: Int32, xFlags: Int32 = 0, yFlags: Int32 = 0) -> OcadCoordinate {
        OcadCoordinate(xHundredthsMm: x, yHundredthsMm: y, xFlags: xFlags, yFlags: yFlags)
    }

    static func firstControl(_ x: Int32, _ y: Int32) -> OcadCoordinate { at(x, y, xFlags: 1) }
    static func secondControl(_ x: Int32, _ y: Int32) -> OcadCoordinate { at(x, y, xFlags: 2) }
    static func holeStart(_ x: Int32, _ y: Int32) -> OcadCoordinate { at(x, y, yFlags: 2) }

    static func doubleLine() -> OcadLineSymbol {
        var road = OcadLineSymbol.plain(color: Color.black, width: 0)
        road.dblMode = 1
        road.dblFlags = 1
        road.dblFillColor = Color.yellow
        road.dblLeftColor = Color.black
        road.dblRightColor = Color.black
        road.dblWidth = 60
        road.dblLeftWidth = 14
        road.dblRightWidth = 14
        return road
    }

    static func hatchedArea() -> OcadAreaSymbol {
        var area = OcadAreaSymbol.filled(color: Color.yellow)
        area.hatchMode = 2
        area.hatchColor = Color.brown
        area.hatchLineWidth = 12
        area.hatchDistance = 80
        area.hatchAngle1 = 450
        area.hatchAngle2 = -450
        return area
    }

    static func structuredArea() -> OcadAreaSymbol {
        var area = OcadAreaSymbol.filled(color: Color.yellow)
        area.structureMode = 2
        area.structureDraw = 0
        area.structureWidth = 200
        area.structureHeight = 150
        area.structureAngle = 0
        area.structureElements = [OcadSymbolElement(kind: .dot, color: Color.green, diameter: 70, coordinates: [at(0, 0)])]
        return area
    }

    static func pointElements() -> [OcadSymbolElement] {
        [
            OcadSymbolElement(kind: .circle, color: Color.black, lineWidth: 18, diameter: 160, coordinates: [at(0, 0)]),
            OcadSymbolElement(kind: .dot, color: Color.blue, diameter: 50, coordinates: [at(0, 0)]),
            OcadSymbolElement(kind: .line, color: Color.black, lineWidth: 15, coordinates: [at(-120, 0), at(120, 0)]),
            OcadSymbolElement(kind: .area, color: Color.brown, coordinates: [at(-40, 100), at(40, 100), at(0, 170)]),
        ]
    }

    static let symbols = [
        OcadSymbol(number: Symbol.contour, description: "等高線", kind: .line(.plain(color: Color.brown, width: 14))),
        OcadSymbol(number: Symbol.cliff, description: "通行不能な崖", kind: .line(.plain(color: Color.black, width: 35))),
        OcadSymbol(number: Symbol.water, description: "通行不能な水域", kind: .area(.filled(color: Color.blue))),
        OcadSymbol(number: Symbol.structure, description: "果樹園（模様）", kind: .area(structuredArea())),
        OcadSymbol(number: Symbol.hatch, description: "耕作地（ハッチ）", kind: .area(hatchedArea())),
        OcadSymbol(number: Symbol.road, description: "広い道（二重線）", kind: .line(doubleLine())),
        OcadSymbol(number: Symbol.path, description: "小径（破線）", kind: .line(.dashed(color: Color.black, width: 25, dash: 200, gap: 40))),
        OcadSymbol(number: Symbol.forbidden, description: "立入禁止区域", kind: .area(.filled(color: Color.olive))),
        OcadSymbol(number: Symbol.point, description: "合成の点記号", kind: .point(pointElements())),
        OcadSymbol(number: Symbol.latinText, description: "地名（欧文）", kind: .text(OcadTextSymbol(fontName: latinFont, color: Color.black, sizeTenthsPoint: 100))),
        OcadSymbol(number: Symbol.japaneseText, description: "地名（日本語）", kind: .text(OcadTextSymbol(fontName: japaneseFont, color: Color.black, sizeTenthsPoint: 100))),
    ]

    static func objects() -> [OcadObject] {
        [
            OcadObject(symbol: Symbol.hatch, type: .area, coordinates: [at(500, 500), at(4_500, 500), at(4_500, 4_500), at(500, 4_500)]),
            OcadObject(symbol: Symbol.structure, type: .area, coordinates: [at(5_500, 500), at(9_500, 500), at(9_500, 4_500), at(5_500, 4_500)]),
            OcadObject(symbol: Symbol.forbidden, type: .area, coordinates: [at(500, 6_500), at(3_500, 6_500), at(3_500, 9_500), at(500, 9_500)]),
            OcadObject(symbol: Symbol.water, type: .area, coordinates: [
                at(6_000, 6_000), at(9_000, 6_000),
                firstControl(9_800, 7_000), secondControl(9_800, 8_500), at(9_000, 9_500),
                at(6_000, 9_500),
                holeStart(7_000, 7_000), at(8_000, 7_000), at(8_000, 8_000), at(7_000, 8_000),
            ]),
            OcadObject(symbol: Symbol.contour, type: .line, coordinates: [
                at(500, 5_000), firstControl(2_500, 6_200), secondControl(4_000, 3_800), at(6_000, 5_000),
                firstControl(7_500, 5_900), secondControl(8_500, 5_600), at(9_500, 4_900),
            ]),
            OcadObject(symbol: Symbol.cliff, type: .line, coordinates: [at(4_200, 6_200), at(4_700, 7_600), at(4_400, 9_200)]),
            OcadObject(symbol: Symbol.path, type: .line, coordinates: [at(500, 5_800), at(3_000, 5_600), at(5_500, 6_400), at(9_500, 5_700)]),
            OcadObject(symbol: Symbol.road, type: .line, coordinates: [at(5_000, 300), at(5_000, 3_000), at(6_500, 4_700)]),
            OcadObject(symbol: Symbol.point, type: .point, coordinates: [at(5_200, 8_200)]),
            OcadObject(symbol: Symbol.point, type: .point, coordinates: [at(2_000, 5_200)], angleTenthsDegree: 450),
            OcadObject(symbol: Symbol.latinText, type: .unformattedText, coordinates: [at(800, 7_800)], text: "Omstr Hill"),
            OcadObject(symbol: Symbol.japaneseText, type: .unformattedText, coordinates: [at(5_600, 9_700)], text: "合成の池"),
        ]
    }

    static func bytes(includingText: Bool) -> [UInt8] {
        var writer = OcadMapWriter()
        writer.colors = colors
        writer.symbols = symbols
        let textTypes: Set<Int> = [OcadObjectType.unformattedText.rawValue, OcadObjectType.formattedText.rawValue]
        for object in objects() where includingText || !textTypes.contains(object.objectType) {
            writer.add(object)
        }
        writer.parameterStrings = [OcadParameterString(type: OcadParameterType.scaleParameters, firstField: "", fields: [("m", "10000")])]
        return writer.bytes()
    }

    static func renderList() throws -> Data {
        let renders = [withText, withoutText].map { name -> [String: Any] in
            ["input": "\(name).ocd", "output": "\(name).png", "dpi": dpi, "region": region]
        }
        let checks: [[String: Any]] = [
            ["kind": "differ", "images": ["\(withText).png", "\(withoutText).png"]],
            ["kind": "non-white", "images": ["\(withText).png"]],
            ["kind": "non-white", "images": ["\(withoutText).png"]],
        ]
        var data = try JSONSerialization.data(withJSONObject: ["renders": renders, "checks": checks],
                                              options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes])
        data.append(0x0A)
        return data
    }
}

final class GoldenSyntheticOcadTests: XCTestCase {
    func lineSymbols(_ file: OcadFile) -> [OcadLineSymbol] {
        file.symbols.compactMap { if case .line(let line) = $0.kind { return line } else { return nil } }
    }

    func areaSymbols(_ file: OcadFile) -> [OcadAreaSymbol] {
        file.symbols.compactMap { if case .area(let area) = $0.kind { return area } else { return nil } }
    }

    func checkSymbolKinds(_ file: OcadFile) throws {
        XCTAssertEqual(file.diagnostics, [])
        let byNumber = file.symbolsByNumber
        guard case .area = byNumber[GoldenSyntheticMap.Symbol.forbidden]?.kind,
              case .line = byNumber[GoldenSyntheticMap.Symbol.cliff]?.kind,
              case .area = byNumber[GoldenSyntheticMap.Symbol.water]?.kind
        else { return XCTFail("520 area, 201 line and 301 area are required") }

        let pointKinds = file.symbols.flatMap { symbol -> [OcadElementKind] in
            if case .point(let elements) = symbol.kind { return elements.map(\.kind) } else { return [] }
        }
        for kind in [OcadElementKind.line, .area, .circle, .dot] {
            XCTAssertTrue(pointKinds.contains(kind), "point element \(kind)")
        }

        let lines = lineSymbols(file)
        XCTAssertTrue(lines.contains { $0.lineWidth > 0 && $0.mainLength == 0 && $0.mainGap == 0 && $0.dblMode == 0 }, "plain line")
        XCTAssertTrue(lines.contains { $0.lineWidth > 0 && $0.mainLength > 0 && $0.mainGap > 0 }, "dashed line")
        XCTAssertTrue(lines.contains {
            $0.dblMode != 0 && $0.dblMode != 4 && $0.dblFlags & 1 != 0 && $0.dblWidth > 0 && $0.dblLeftWidth > 0 && $0.dblRightWidth > 0
        }, "double line with sides and fill")

        let areas = areaSymbols(file)
        XCTAssertTrue(areas.contains { $0.fillOn && $0.hatchMode == 0 && $0.structureMode == 0 }, "filled area")
        XCTAssertTrue(areas.contains { $0.hatchMode > 0 && $0.hatchDistance > 0 && $0.hatchLineWidth > 0 }, "hatched area")
        XCTAssertTrue(areas.contains {
            $0.structureMode > 0 && $0.structureWidth > 0 && $0.structureHeight > 0 && !$0.structureElements.isEmpty
                && $0.structureDraw == 0 && $0.structureIrregularVarX == 0 && $0.structureIrregularVarY == 0
        }, "regular clipped structure")

        let fonts = file.symbols.compactMap { symbol -> String? in
            if case .text(let text) = symbol.kind { return text.fontName } else { return nil }
        }
        XCTAssertEqual(Set(fonts), [GoldenSyntheticMap.latinFont, GoldenSyntheticMap.japaneseFont])

        XCTAssertTrue(file.objects.contains { $0.coordinates.contains(where: \.isBezierControl) }, "curve")
        XCTAssertTrue(file.objects.contains { $0.objectType == OcadObjectType.area.rawValue && $0.coordinates.contains(where: \.startsHole) }, "area with a hole")
        let limit = GoldenSyntheticMap.sizeHundredths
        for object in file.objects {
            for c in object.coordinates {
                XCTAssertTrue((0...limit).contains(c.xHundredths) && (0...limit).contains(c.yHundredths), "symbol \(object.symbol) outside the map")
            }
        }
        XCTAssertEqual(file.parameterStrings(ofType: OcadParameterType.scaleParameters).first?.value("m"), "10000")
    }

    func checkDrawnWithoutApproximation(_ file: OcadFile) -> MapScene {
        let scene = Symbolizer.scene(for: file)
        XCTAssertEqual(scene.notes, [:])
        return scene
    }

    func testGoldenWriteSyntheticOcad() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("ocad", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

        let withText = GoldenSyntheticMap.bytes(includingText: true)
        let withoutText = GoldenSyntheticMap.bytes(includingText: false)
        let textFile = try OcadFile(bytes: withText)
        let plainFile = try OcadFile(bytes: withoutText)
        try checkSymbolKinds(textFile)
        try checkSymbolKinds(plainFile)

        let texts = textFile.objects.filter { $0.objectType == OcadObjectType.unformattedText.rawValue }.map(\.text)
        XCTAssertEqual(texts, ["Omstr Hill", "合成の池"])
        XCTAssertFalse(plainFile.objects.contains { $0.objectType == OcadObjectType.unformattedText.rawValue })
        XCTAssertEqual(textFile.objects.filter { $0.objectType != OcadObjectType.unformattedText.rawValue }.map(\.coordinates),
                       plainFile.objects.map(\.coordinates))

        let textScene = checkDrawnWithoutApproximation(textFile)
        _ = checkDrawnWithoutApproximation(plainFile)
        print("golden synthetic ocad: substituted fonts \(textScene.substitutedFonts.sorted { $0.key < $1.key })")

        try Data(withText).write(to: dir.appendingPathComponent("\(GoldenSyntheticMap.withText).ocd"))
        try Data(withoutText).write(to: dir.appendingPathComponent("\(GoldenSyntheticMap.withoutText).ocd"))
        try GoldenSyntheticMap.renderList().write(to: dir.appendingPathComponent("render.json"))
    }
}
