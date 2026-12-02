import Foundation
import XCTest
@testable import OCADKit

enum GoldenOcadRead {
    static let folder = "ocad-read"
    static let queryCodes: [Character] = ["m", "x", "K", ";", "`"]

    static let scaleValues = [
        " 5 ", "5\n", "\n5", "\u{A0}5\u{A0}", "\u{3000}5\u{3000}", "0x10", "1e400", "0X10", "0x1.8p1", "1e-400",
        "00012", "1.e3", "+5", "-0",
    ]

    static let scaleTexts = [
        "\tm\u{301}15000", "x\t\tm5", "\t\u{212A}7", "\tm\u{200D}5", "\tm\u{FE0F}5",
        "\tm1\tr1\tx 530000\ty0x1p3\ta-0\td\u{A0}250\tg1.e3\tb+5\tc00012\ti 6005\te12",
    ]

    static let otherTexts: [(type: Int, text: String)] = [
        (OcadParameterType.printParameters, "\tL -10\tB-20\tR\u{A0}30\tT40 "),
        (OcadParameterType.template, "a.ocd\t;3\t`4\tx\u{20DD}9\tK\u{301}1"),
        (OcadParameterType.color, "Odd\tn 7\tc0x10\tm1e400\ty 5\tk\u{3000}5\t t3\tb"),
    ]

    static let singleByteInputs: [[UInt8]] = (0x80...0xFF).map { [UInt8($0)] } + [
        [0xC3, 0xA4], [0x41, 0xE9, 0x42], [0x63, 0xE9, 0x81],
        [0xEF, 0xBB, 0xBF, 0x41], [0xEF, 0xBB, 0xBF], [0x41, 0xEF, 0xBB, 0xBF], [0xEF, 0xBB, 0xBF, 0xEF, 0xBB, 0xBF, 0x41],
        [0xED, 0xA0, 0x80], [0xC0, 0x80], [0xF4, 0x90, 0x80, 0x80], [0xE3, 0x81, 0x82], [0xF0, 0x9F, 0x98, 0x80],
        [0x00, 0x41], [0xC3], [0x80, 0x81], [],
    ]

    static func number(_ v: Double) -> Any {
        if v.isNaN { return "nan" }
        if v.isInfinite { return v > 0 ? "inf" : "-inf" }
        return v
    }

    static func encode(_ value: Any) -> Any {
        switch value {
        case let v as Bool: return v
        case let v as Int: return v
        case let v as Int32: return Int(v)
        case let v as Int16: return Int(v)
        case let v as UInt8: return Int(v)
        case let v as UInt16: return Int(v)
        case let v as UInt32: return Int(v)
        case let v as Double: return number(v)
        case let v as String: return v
        case let v as Character: return v.unicodeScalars.map { Int($0.value) }
        default: break
        }
        let mirror = Mirror(reflecting: value)
        switch mirror.displayStyle {
        case .optional:
            guard let child = mirror.children.first else { return NSNull() }
            return encode(child.value)
        case .collection:
            return mirror.children.map { encode($0.value) }
        case .enum:
            guard let child = mirror.children.first else { return String(describing: value) }
            return [child.label!: encode(child.value)]
        case .struct, .tuple:
            var fields: [String: Any] = [:]
            for child in mirror.children { fields[child.label!] = encode(child.value) }
            return fields
        default:
            preconditionFailure("no JSON form for \(type(of: value))")
        }
    }

    static func readings(_ string: OcadParameterString) -> [String: Any] {
        let fields = string.fields.map { field -> [String: Any] in
            let trimmed = field.value.trimmingCharacters(in: .whitespaces)
            return ["double": encode(Double(trimmed) as Any), "int": encode(Int(trimmed) as Any)]
        }
        var lookups: [String: Any] = [:]
        for code in queryCodes {
            lookups[String(code)] = [
                "value": encode(string.value(code) as Any),
                "double": encode(string.double(code) as Any),
                "int": encode(string.int(code) as Any),
            ]
        }
        return ["fields": fields, "lookups": lookups]
    }

    static func derived(_ file: OcadFile) -> [String: Any] {
        var symbolPositions: [String: Any] = [:]
        for (number, symbol) in file.symbolsByNumber {
            symbolPositions[String(number)] = file.symbols.firstIndex(of: symbol)!
        }
        let visible = file.visibleObjects.map { object in
            file.objects.firstIndex { $0.objectIndex == object.objectIndex }!
        }
        return [
            "mapScale": encode(file.mapScale as Any),
            "printArea": encode(file.printArea as Any),
            "scaleParameters": encode(file.scaleParameters),
            "realWorldScaleParameters": encode(file.realWorldScaleParameters as Any),
            "symbolsByNumber": symbolPositions,
            "visibleObjects": visible,
            "extent": encode(file.extent(of: file.visibleObjects) as Any),
        ]
    }

    static func mapJSON(_ bytes: [UInt8]) throws -> [String: Any] {
        let file = try OcadFile(bytes: bytes)
        return [
            "byteCount": bytes.count,
            "header": encode(file.header),
            "colors": encode(file.colors),
            "symbols": encode(file.symbols),
            "indexEntries": encode(file.indexEntries),
            "objects": encode(file.objects),
            "parameterStrings": encode(file.parameterStrings),
            "parameterStringReadings": file.parameterStrings.map(readings),
            "diagnostics": encode(file.diagnostics),
            "derived": derived(file),
        ]
    }

    static func rewrite(_ bytes: [UInt8]) throws -> [UInt8] {
        let file = try OcadFile(bytes: bytes)
        var writer = OcadMapWriter()
        writer.colors = file.colors
        writer.symbols = file.symbols
        for object in file.objects { writer.add(object) }
        writer.parameterStrings = file.parameterStrings.filter { $0.type != OcadParameterType.color }
        return writer.bytes()
    }

    static func comparison(original: [UInt8], rewritten: [UInt8]) -> [String: Any] {
        let common = min(original.count, rewritten.count)
        let differing = (0..<common).filter { original[$0] != rewritten[$0] }
        let lengthDifference = abs(original.count - rewritten.count)
        let first = differing.first ?? (lengthDifference == 0 ? nil : common)
        return [
            "identical": original == rewritten,
            "firstDifference": first.map { $0 as Any } ?? NSNull(),
            "differingBytes": differing.count + lengthDifference,
            "length": rewritten.count,
        ]
    }

    static func parameterStringsBytes() -> [UInt8] {
        var writer = OcadMapWriter()
        let scale = scaleValues.map { "\tm\($0)" } + scaleTexts
        writer.parameterStrings = scale.map {
            OcadParameterString(type: OcadParameterType.scaleParameters, firstField: $0, fields: [])
        } + otherTexts.map { OcadParameterString(type: $0.type, firstField: $0.text, fields: []) }
        return writer.bytes()
    }

    static func singleByteJSON() -> [String: Any] {
        let entries = singleByteInputs.map { bytes -> [String: Any] in
            ["bytes": bytes.map(Int.init), "scalars": ByteReader.decodeSingleByte(bytes[...]).unicodeScalars.map { Int($0.value) }]
        }
        return ["entries": entries]
    }

    static func shortString(_ w: inout ByteWriter, _ body: [UInt8], capacity: Int) {
        w.u8(UInt8(body.count))
        w.bytes += body
        w.zeros(capacity - body.count)
    }

    static func lineTextSymbol() -> FixtureSymbol {
        FixtureSymbol(number: 950_000, otp: 6, description: "Line text") { w in
            shortString(&w, [0x43, 0x61, 0x66, 0xE9], capacity: 31)
            w.i16(1)
            w.i16(120)
            w.i16(700)
            w.u8(1)
            w.u8(0)
            w.zeros(4)
            w.i16(2)
            w.zeros(2)
            shortString(&w, Array("unused".utf8), capacity: 31)
            w.zeros(2 * 6)
        }
    }

    static func rectangleSymbol() -> FixtureSymbol {
        FixtureSymbol(number: 960_000, otp: 7, description: "Frame") { w in
            w.i16(50)
            w.i16(30)
            w.i16(100)
            w.zeros(2 * 6)
            shortString(&w, Array("ab".utf8), capacity: 3)
            w.zeros(2)
            shortString(&w, Array("unused".utf8), capacity: 31)
            w.zeros(2 * 6)
            w.zeros(4)
        }
    }

    typealias RichElement = (kind: Int, flags: UInt16, color: Int, lineWidth: Int, diameter: Int, coords: [OcadCoordinate])

    static let richLineElements: [RichElement] = [
        (1, 0x0001, 8, 31, 37, [origin(0, 0), origin(150, 60), origin(300, 0)]),
        (2, 0x0002, 9, 32, 38, [origin(-40, -30), origin(40, -30), origin(40, 30), origin(-40, 30)]),
        (3, 0x0004, 10, 33, 39, [origin(10, 20)]),
        (4, 0x0008, 11, 34, 41, [origin(-20, 5), origin(-60, 5)]),
        (1, 0x0101, 12, 36, 42, [origin(0, -70), origin(90, 0), origin(0, 70), origin(-90, 0), origin(0, -70)]),
    ]

    static let richStructureElement: RichElement = (4, 0x8002, 15, 48, 49, [origin(30, -25)])

    static let richColors: [(name: String, number: Int, cmyk: (Int, Int, Int, Int))] = [
        ("Purple", 50, (35, 85, 0, 0)), ("Black", 1, (0, 0, 0, 100)), ("Yellow", 2, (0, 27, 79, 0)),
    ] + (3...17).map { n in ("Rich \(n)", n, (n, 2 * n, 3 * n, 4 * n)) }

    static func write(_ element: RichElement, to w: inout ByteWriter) -> Int {
        w.i16(element.kind)
        w.u16(element.flags)
        w.i16(element.color)
        w.i16(element.lineWidth)
        w.i16(element.diameter)
        w.i16(element.coords.count)
        w.zeros(4)
        for c in element.coords { w.coordinate(c) }
        return 2 + element.coords.count
    }

    static func richLineSymbol() -> FixtureSymbol {
        FixtureSymbol(number: 801_000, otp: 2, description: "Rich line") { w in
            w.i16(3)
            w.i16(35)
            w.u16(2)
            w.i16(120)
            w.i16(130)
            w.i16(600)
            w.i16(300)
            w.i16(80)
            w.i16(45)
            w.i16(55)
            w.i16(22)
            w.i16(23)
            w.i16(140)
            w.u16(1)
            w.u16(19)
            w.i16(4)
            w.i16(5)
            w.i16(6)
            w.i16(90)
            w.i16(24)
            w.i16(26)
            w.i16(700)
            w.i16(60)
            w.zeros(6)
            w.u16(20)
            w.i16(27)
            w.zeros(2)
            w.i16(7)
            w.i16(28)
            w.i16(29)
            var elements = ByteWriter()
            let units = richLineElements.map { write($0, to: &elements) }
            for u in units { w.i16(u) }
            w.u8(15)
            w.u8(0)
            w.bytes += elements.bytes
        }
    }

    static func richAreaSymbol() -> FixtureSymbol {
        FixtureSymbol(number: 802_000, otp: 3, description: "Rich area") { w in
            w.i32(801_000)
            w.i16(13)
            w.i16(2)
            w.i16(14)
            w.i16(43)
            w.i16(250)
            w.i16(450)
            w.i16(-300)
            w.u8(1)
            w.u8(1)
            w.u8(3)
            w.u8(4)
            w.i16(400)
            w.i16(350)
            w.i16(150)
            w.u8(44)
            w.u8(46)
            w.i16(47)
            w.zeros(2)
            var elements = ByteWriter()
            let units = write(richStructureElement, to: &elements)
            w.u16(UInt16(units))
            w.bytes += elements.bytes
        }
    }

    static func richTextSymbol() -> FixtureSymbol {
        FixtureSymbol(number: 803_000, otp: 4, description: "Rich text") { w in
            shortString(&w, Array("Rich Sans".utf8), capacity: 31)
            w.i16(16)
            w.i16(115)
            w.i16(700)
            w.u8(1)
            w.u8(238)
            w.i16(51)
            w.i16(105)
            w.i16(2)
            w.i16(125)
            w.zeros(2 * 4)
            w.zeros(4 * 32)
            w.zeros(2 * 5)
            w.u8(2)
            w.u8(0)
            w.u8(1)
            w.i32(109_000)
            shortString(&w, [], capacity: 18)
            w.zeros(2 * 4)
            w.i16(17)
            w.i16(52)
            w.zeros(2 * 4)
        }
    }

    static func richSymbolsMap() -> [UInt8] {
        OcadFixture.build(
            colors: richColors,
            symbols: [
                OcadFixture.pointSymbol(number: 109_000, color: 1, diameter: 50),
                richLineSymbol(), richAreaSymbol(), richTextSymbol(),
            ],
            objects: [
                FixtureObject(symbol: 801_000, type: .line, coordinates: [origin(0, 0), origin(1500, 0), origin(1500, 1200)]),
                FixtureObject(symbol: 802_000, type: .area, coordinates: [
                    origin(2000, 0), origin(4000, 0), origin(4000, 2000), origin(2000, 2000),
                ]),
                FixtureObject(symbol: 803_000, type: .unformattedText, coordinates: [origin(500, 3000)], text: "Rich"),
            ])
    }

    static func origin(_ x: Int32, _ y: Int32) -> OcadCoordinate {
        OcadCoordinate(xHundredthsMm: x, yHundredthsMm: y)
    }

    static func fixtureMaps() -> [(name: String, bytes: [UInt8])] {
        let at = [origin(500, 700)]
        return [
            ("fixture-default", OcadFixture.build()),
            ("fixture-object-states", OcadFixture.build(
                objects: [
                    FixtureObject(symbol: 109_000, type: .point, coordinates: at, status: 1),
                    FixtureObject(symbol: 109_000, type: .point, coordinates: [origin(-300, 900)], status: 2),
                    FixtureObject(symbol: 109_000, type: .point, coordinates: [origin(4000, 4000)], status: 0),
                    FixtureObject(symbol: 109_000, type: .point, coordinates: [origin(5000, 5000)], status: 3),
                    FixtureObject(symbol: 109_000, type: .point, coordinates: at, text: "Välimäki", status: 1),
                ],
                opacity: [1: 66])),
            ("fixture-duplicate-symbol-numbers", OcadFixture.build(symbols: [
                OcadFixture.pointSymbol(number: 109_000, color: 1, diameter: 50),
                OcadFixture.lineSymbol(number: 505_000, color: 1, width: 25),
                OcadFixture.lineSymbol(number: 505_000, color: 2, width: 40),
                OcadFixture.areaSymbol(number: 403_000, color: 2),
            ])),
            ("fixture-line-text-and-rectangle", OcadFixture.build(
                symbols: [lineTextSymbol(), rectangleSymbol()],
                objects: [
                    FixtureObject(symbol: 950_000, type: .lineText, coordinates: [origin(0, 0), origin(2000, 500)], text: "Path"),
                    FixtureObject(symbol: 960_000, type: .rectangle, coordinates: [
                        origin(0, 0), origin(3000, 0), origin(3000, 2000), origin(0, 2000),
                    ]),
                ])),
            ("fixture-rich-symbols", richSymbolsMap()),
        ]
    }

    static func write(_ object: Any, to url: URL) throws {
        var data = try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes])
        data.append(0x0A)
        try data.write(to: url)
    }
}

final class GoldenOcadReadTests: XCTestCase {
    func testGoldenWriteOcadRead() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent(GoldenOcadRead.folder, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

        for includingText in [true, false] {
            let name = includingText ? GoldenSyntheticMap.withText : GoldenSyntheticMap.withoutText
            let bytes = GoldenSyntheticMap.bytes(includingText: includingText)
            let rewritten = try GoldenOcadRead.rewrite(bytes)
            var json = try GoldenOcadRead.mapJSON(bytes)
            json["rewrite"] = GoldenOcadRead.comparison(original: bytes, rewritten: rewritten)
            try GoldenOcadRead.write(json, to: dir.appendingPathComponent("\(name).json"))
            try Data(rewritten).write(to: dir.appendingPathComponent("rewrite-\(name).ocd"))
        }

        let parameterStrings = GoldenOcadRead.parameterStringsBytes()
        let parameterFile = try OcadFile(bytes: parameterStrings)
        XCTAssertEqual(parameterFile.diagnostics, [])
        try GoldenOcadRead.write(try GoldenOcadRead.mapJSON(parameterStrings), to: dir.appendingPathComponent("parameter-strings.json"))
        try Data(parameterStrings).write(to: dir.appendingPathComponent("parameter-strings.ocd"))

        try GoldenOcadRead.write(GoldenOcadRead.singleByteJSON(), to: dir.appendingPathComponent("single-byte.json"))

        for map in GoldenOcadRead.fixtureMaps() {
            try GoldenOcadRead.write(try GoldenOcadRead.mapJSON(map.bytes), to: dir.appendingPathComponent("\(map.name).json"))
            try Data(map.bytes).write(to: dir.appendingPathComponent("\(map.name).ocd"))
        }

        let rich = GoldenOcadRead.richSymbolsMap()
        let richRewritten = try GoldenOcadRead.rewrite(rich)
        XCTAssertEqual(try OcadFile(bytes: richRewritten).symbols.map(\.kind), try OcadFile(bytes: rich).symbols.map(\.kind))
        try Data(richRewritten).write(to: dir.appendingPathComponent("rewrite-fixture-rich-symbols.ocd"))
    }
}
