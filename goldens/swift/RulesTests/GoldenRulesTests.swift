import CoreGraphics
import CourseModel
import Foundation
import OCADKit
import XCTest
@testable import Rules

final class GoldenRulesTests: XCTestCase {
    func outputRoot() throws -> URL {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("rules", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        return root
    }

    func write(_ value: RulesGoldenJSON, _ name: String) throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        try encoder.encode(value).write(to: try outputRoot().appendingPathComponent(name))
    }

    func testGoldenWriteRules() throws {
        let root = try outputRoot()
        let rulesMap = RulesGoldenMaps.rulesMap()
        let crossingMap = RulesGoldenMaps.crossingMap()
        try Data(rulesMap).write(to: root.appendingPathComponent(RulesGoldenMaps.rulesMapFile))
        try Data(crossingMap).write(to: root.appendingPathComponent(RulesGoldenMaps.crossingMapFile))
        let maps = try RulesGoldenMaps(rulesMap: rulesMap, crossingMap: crossingMap)

        try write(.object([
            "maps": .array(try maps.featureEntries().map { try $0.featuresRecord() }),
            "rings": .array(RulesGoldenRings.all().map { RulesGoldenRings.record($0.0, $0.1) }),
        ]), "features.json")

        var scenes: [RulesGoldenJSON] = []
        for scene in try RulesGoldenScenes.crossing(maps) + RulesGoldenScenes.control() + RulesGoldenScenes.forking()
            + RulesGoldenScenes.sample(maps) {
            scenes.append(try RulesGoldenScenes.record(scene))
        }
        try write(.object(["scenes": .array(scenes)]), "findings.json")

        try write(try RulesGoldenRuleSets.record(), "rule-sets.json")
        try write(RulesGoldenNumbers.record(), "number-formats.json")
    }
}

indirect enum RulesGoldenJSON: Codable, Equatable {
    case null
    case bool(Bool)
    case int(Int)
    case double(Double)
    case string(String)
    case array([RulesGoldenJSON])
    case object([String: RulesGoldenJSON])

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        if container.decodeNil() {
            self = .null
        } else if let value = try? container.decode(Bool.self) {
            self = .bool(value)
        } else if let value = try? container.decode(Int.self) {
            self = .int(value)
        } else if let value = try? container.decode(Double.self) {
            self = .double(value)
        } else if let value = try? container.decode(String.self) {
            self = .string(value)
        } else if let value = try? container.decode([RulesGoldenJSON].self) {
            self = .array(value)
        } else {
            self = .object(try container.decode([String: RulesGoldenJSON].self))
        }
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        switch self {
        case .null: try container.encodeNil()
        case .bool(let value): try container.encode(value)
        case .int(let value): try container.encode(value)
        case .double(let value): try container.encode(value)
        case .string(let value): try container.encode(value)
        case .array(let value): try container.encode(value)
        case .object(let value): try container.encode(value)
        }
    }

    static func of<T: Encodable>(_ value: T) throws -> RulesGoldenJSON {
        try JSONDecoder().decode(RulesGoldenJSON.self, from: JSONEncoder().encode(value))
    }

    static func point(_ p: CGPoint) -> RulesGoldenJSON { .object(["x": .double(p.x), "y": .double(p.y)]) }
    static func point(_ p: MapPoint) -> RulesGoldenJSON { .object(["x": .double(p.x), "y": .double(p.y)]) }

    static func reference(_ r: RuleSetReference) -> RulesGoldenJSON { .object(["id": .string(r.id), "version": .int(r.version)]) }

    static func transform(_ t: AffineTransform2D) -> RulesGoldenJSON {
        .object(["a": .double(t.a), "b": .double(t.b), "c": .double(t.c), "d": .double(t.d), "tx": .double(t.tx), "ty": .double(t.ty)])
    }
}

enum RulesGoldenMaps {
    static let rulesMapFile = "rules-map.ocd"
    static let crossingMapFile = "crossing-map.ocd"

    static func mm(_ value: Double) -> Int32 { Int32((value * 100).rounded()) }
    static func at(_ x: Double, _ y: Double, xFlags: Int32 = 0, yFlags: Int32 = 0) -> OcadCoordinate {
        OcadCoordinate(xHundredthsMm: mm(x), yHundredthsMm: mm(y), xFlags: xFlags, yFlags: yFlags)
    }
    static func first(_ x: Double, _ y: Double) -> OcadCoordinate { at(x, y, xFlags: 1) }
    static func second(_ x: Double, _ y: Double) -> OcadCoordinate { at(x, y, xFlags: 2) }
    static func hole(_ x: Double, _ y: Double) -> OcadCoordinate { at(x, y, yFlags: 2) }

    static func square(_ x: Double, _ y: Double, _ width: Double, _ height: Double) -> [OcadCoordinate] {
        [at(x, y), at(x + width, y), at(x + width, y + height), at(x, y + height), at(x, y)]
    }

    static func line(_ number: Int, _ name: String) -> OcadSymbol {
        OcadSymbol(number: number, description: name, kind: .line(.plain(color: 0, width: 20)))
    }

    static func area(_ number: Int, _ name: String) -> OcadSymbol {
        OcadSymbol(number: number, description: name, kind: .area(.filled(color: 0)))
    }

    static func writer(_ symbols: [OcadSymbol], _ objects: [OcadObject]) -> [UInt8] {
        var writer = OcadMapWriter()
        writer.colors = [OcadColor(number: 0, name: "黒", cmyk: CMYK(c: 0, m: 0, y: 0, k: 100))]
        writer.symbols = symbols
        for object in objects { writer.add(object) }
        writer.parameterStrings = [OcadParameterString(type: OcadParameterType.scaleParameters, firstField: "", fields: [("m", "10000")])]
        return writer.bytes()
    }

    static let ruleSymbols = [
        area(520_000, "立入禁止区域"), line(201_000, "通行不能な崖"), area(301_000, "通行不能な水域"), area(307_000, "通行不能な湿地"),
        line(515_000, "通行不能な壁"), line(518_000, "通行不能な柵"), line(529_000, "目立つ通行不能な線状の地物"),
        area(410_000, "植生（規則の外）"), area(412_000, "耕作地（規則の外）"),
    ]

    static let rulesMapStatusIndices: [(Int, OcadObjectStatus)] = [(18, .hidden), (19, .deleted), (20, .deletedForUndo)]

    static func rulesMap() -> [UInt8] {
        let symbols = ruleSymbols + [
            area(515_000, "同じ番号の二つ目の記号"),
            OcadSymbol(number: 301_002, description: "点の記号", kind: .point([OcadSymbolElement(kind: .dot, color: 0, diameter: 50, coordinates: [at(0, 0)])])),
            line(520_001, "立入禁止の線"),
        ]
        let objects = [
            OcadObject(symbol: 520_000, type: .area, coordinates: square(0, 0, 10, 10)),
            OcadObject(symbol: 201_000, type: .line, coordinates: [at(0, 20), at(10, 25), at(20, 20)]),
            OcadObject(symbol: 301_000, type: .area, coordinates: [at(30, 0), at(50, 0), at(50, 20), at(30, 20), hole(35, 5), at(45, 5), at(45, 15), at(35, 15)]),
            OcadObject(symbol: 307_000, type: .area, coordinates: [at(60, 0), first(65, -5), second(70, -5), at(75, 0), at(75, 10), at(60, 10)]),
            OcadObject(symbol: 515_000, type: .line, coordinates: [at(0, 40), at(20, 40)]),
            OcadObject(symbol: 518_000, type: .line, coordinates: [first(0, 50), second(5, 55), at(10, 50), at(20, 50), first(25, 55), second(30, 55), at(35, 50)]),
            OcadObject(symbol: 529_000, type: .line, coordinates: [at(0, 60), at(10, 60), hole(0, 62), at(10, 62)]),
            OcadObject(symbol: 410_000, type: .area, coordinates: square(60, 40, 10, 10)),
            OcadObject(symbol: 412_000, type: .area, coordinates: square(80, 40, 10, 10)),
            OcadObject(symbol: 529_000, type: .line, coordinates: [at(40, 60)]),
            OcadObject(symbol: 301_000, type: .area, coordinates: square(60, 60, 20, 20) + [at(65, 65, xFlags: 1, yFlags: 2), second(70, 70)]),
            OcadObject(symbol: 307_000, type: .area, coordinates: square(90, 60, 20, 20) + [hole(95, 65)]),
            OcadObject(symbol: 518_005, type: .line, coordinates: [at(0, 80), at(10, 80)]),
            OcadObject(symbol: 301_002, type: .point, coordinates: [at(20, 80)]),
            OcadObject(symbol: 520_001, type: .line, coordinates: [at(0, 90), at(30, 95)]),
            OcadObject(symbol: 201_000, type: .line, coordinates: [at(0, 70), at(10, 70), first(15, 75)]),
            OcadObject(symbol: 520_000, type: .area, coordinates: [at(40, 90)]),
            OcadObject(symbol: 201_000, type: .line, coordinates: [second(40, 70), at(45, 72), first(50, 76), second(55, 76), at(60, 70)]),
            OcadObject(symbol: 520_000, type: .area, coordinates: square(0, 100, 5, 5)),
            OcadObject(symbol: 201_000, type: .line, coordinates: [at(10, 100), at(20, 105)]),
            OcadObject(symbol: 301_000, type: .area, coordinates: square(30, 100, 5, 5)),
            OcadObject(symbol: 307_000, type: .area, coordinates: [hole(120, 0), at(130, 0), at(130, 10), hole(122, 2), hole(124, 2), at(126, 2), at(126, 4)]),
        ]
        return writer(symbols, objects)
    }

    static func vertical(_ number: Int, x: Double, from y0: Double, to y1: Double) -> OcadObject {
        OcadObject(symbol: number, type: .line, coordinates: [at(x, y0), at(x, y1)])
    }

    static func crossingMap() -> [UInt8] {
        let objects = [
            OcadObject(symbol: 520_000, type: .area, coordinates: square(40, 195, 10, 10)),
            vertical(201_000, x: 50, from: 230, to: 250),
            OcadObject(symbol: 301_000, type: .area, coordinates: square(40, 275, 10, 10)),
            OcadObject(symbol: 307_000, type: .area, coordinates: square(20, 316, 6, 8)),
            vertical(515_000, x: 40, from: 310, to: 330),
            vertical(518_000, x: 60, from: 310, to: 330),
            vertical(529_000, x: 80, from: 310, to: 330),
            vertical(201_000, x: 0.3, from: 350, to: 370),
            vertical(201_000, x: 100, from: 350, to: 370),
            vertical(201_000, x: 99.6, from: 350, to: 370),
            vertical(201_000, x: 99.4, from: 352, to: 368),
            OcadObject(symbol: 410_000, type: .area, coordinates: square(40, 395, 10, 10)),
            OcadObject(symbol: 412_000, type: .area, coordinates: square(60, 395, 10, 10)),
            vertical(201_000, x: 50, from: 435, to: 445),
            OcadObject(symbol: 520_000, type: .area, coordinates: square(48, 458, 4, 6)),
            OcadObject(symbol: 301_000, type: .area, coordinates: [at(20, 475), at(30, 475), at(30, 485), at(20, 485), hole(23, 478), at(27, 478), at(27, 482), at(23, 482)]),
            OcadObject(symbol: 529_000, type: .line, coordinates: [at(60, 470), first(65, 490), second(75, 470), at(80, 490)]),
            vertical(201_000, x: 0.5, from: 995, to: 1005),
            vertical(201_000, x: 63.5, from: 1095, to: 1105),
            OcadObject(symbol: 520_000, type: .area, coordinates: square(495, 1263.5, 10, 10)),
            vertical(201_000, x: 130, from: -160, to: -100),
            OcadObject(symbol: 520_000, type: .area, coordinates: square(155, -130, 10, 12)),
            OcadObject(symbol: 301_000, type: .area, coordinates: square(185, -125, 10, 10)),
            OcadObject(symbol: 518_000, type: .line, coordinates: [at(110, -175), at(115, -95)]),
        ]
        return writer(ruleSymbols, objects)
    }

    struct Use {
        var name: String
        var fileName: String
        var file: OcadFile
        var isomNumbers: Set<Int>
        var toReference: AffineTransform2D
        var statusChanges: [(Int, OcadObjectStatus)]

        var features: [MapFeature] {
            UnderlayFeatures.extract(from: file, isomNumbers: isomNumbers, toReference: toReference)
        }

        static func status(_ value: OcadObjectStatus) -> String {
            switch value {
            case .deleted: return "deleted"
            case .normal: return "normal"
            case .hidden: return "hidden"
            case .deletedForUndo: return "deletedForUndo"
            case .other(let raw): return "other-\(raw)"
            }
        }

        var record: RulesGoldenJSON {
            .object([
                "name": .string(name),
                "file": .string(fileName),
                "isomNumbers": .array(isomNumbers.sorted().map { .int($0) }),
                "toReference": .transform(toReference),
                "statusChanges": .array(statusChanges.map { .object(["index": .int($0.0), "status": .string(Self.status($0.1))]) }),
            ])
        }

        func featuresRecord() throws -> RulesGoldenJSON {
            guard case .object(var fields) = record else { throw CocoaError(.coderInvalidValue) }
            fields["features"] = .array(features.map(Self.feature))
            return .object(fields)
        }

        static func feature(_ feature: MapFeature) -> RulesGoldenJSON {
            var fields: [String: RulesGoldenJSON] = [:]
            if case .underlay(let isom, let symbol) = feature.origin {
                fields["isom"] = .int(isom)
                fields["symbol"] = .string(symbol)
            }
            switch feature.shape {
            case .line(let line):
                fields["kind"] = .string("line")
                fields["rings"] = .array([.array(line.points.map(RulesGoldenJSON.point))])
            case .area(let rings):
                fields["kind"] = .string("area")
                fields["rings"] = .array(rings.map { .array($0.points.map(RulesGoldenJSON.point)) })
            }
            return .object(fields)
        }
    }

    case loaded(rules: OcadFile, crossing: OcadFile)

    init(rulesMap: [UInt8], crossingMap: [UInt8]) throws {
        self = .loaded(rules: try OcadFile(bytes: rulesMap), crossing: try OcadFile(bytes: crossingMap))
    }

    var rulesFile: OcadFile { if case .loaded(let rules, _) = self { return rules }; fatalError() }
    var crossingFile: OcadFile { if case .loaded(_, let crossing) = self { return crossing }; fatalError() }

    static let versionTwoSymbols: Set<Int> = [201, 301, 307, 515, 518, 520, 529]

    static let turned = AffineTransform2D(CGAffineTransform(a: 1.5 * cos(0.3), b: 1.5 * sin(0.3), c: -1.5 * sin(0.3), d: 1.5 * cos(0.3), tx: 12.25, ty: -7.5))

    func featureEntries() throws -> [Use] {
        var changed = rulesFile
        for (index, status) in Self.rulesMapStatusIndices { changed.objects[index].status = status }
        return [
            Use(name: "rules-map/identity", fileName: Self.rulesMapFile, file: rulesFile, isomNumbers: Self.versionTwoSymbols, toReference: .identity, statusChanges: []),
            Use(name: "rules-map/turned", fileName: Self.rulesMapFile, file: rulesFile, isomNumbers: Self.versionTwoSymbols, toReference: Self.turned, statusChanges: []),
            Use(name: "rules-map/other-symbols", fileName: Self.rulesMapFile, file: rulesFile, isomNumbers: Self.versionTwoSymbols.union([410, 412, 999]),
                toReference: .identity, statusChanges: []),
            Use(name: "rules-map/only-520", fileName: Self.rulesMapFile, file: rulesFile, isomNumbers: [520], toReference: .identity, statusChanges: []),
            Use(name: "rules-map/status", fileName: Self.rulesMapFile, file: changed, isomNumbers: Self.versionTwoSymbols, toReference: .identity,
                statusChanges: Self.rulesMapStatusIndices),
            crossingUse(Self.versionTwoSymbols.union([410, 412])),
        ]
    }

    func crossingUse(_ isomNumbers: Set<Int>, toReference: AffineTransform2D = .identity, name: String = "crossing-map") -> Use {
        Use(name: name, fileName: Self.crossingMapFile, file: crossingFile, isomNumbers: isomNumbers, toReference: toReference, statusChanges: [])
    }
}

enum RulesGoldenRings {
    typealias C = RulesGoldenMaps

    static func all() -> [(String, [OcadCoordinate])] {
        [
            ("curve", [C.at(0, 0), C.at(0, 10, xFlags: 1), C.at(10, 10, xFlags: 2), C.at(10, 0)]),
            ("holes", [C.at(0, 0), C.at(10, 0), C.at(10, 10), C.at(2, 2, yFlags: 2), C.at(4, 2), C.at(4, 4)]),
            ("controls-first", [C.first(0, 0), C.second(1, 1), C.at(2, 0), C.at(5, 0)]),
            ("only-controls", [C.first(0, 0), C.second(1, 1)]),
            ("single-point", [C.at(3, 3)]),
            ("incomplete-curve", [C.at(0, 0), C.at(5, 0), C.first(6, 1), C.second(7, 1)]),
            ("second-without-first", [C.at(0, 0), C.second(2, 2), C.at(4, 0)]),
            ("first-then-point", [C.at(0, 0), C.first(2, 2), C.at(4, 0), C.at(6, 0)]),
            ("hole-first", [C.hole(0, 0), C.at(5, 0), C.at(5, 5)]),
            ("hole-twice", [C.at(0, 0), C.at(5, 0), C.hole(1, 1), C.hole(2, 1), C.at(3, 1)]),
            ("hole-single-point", [C.at(0, 0), C.at(5, 0), C.hole(1, 1), C.at(0, 5), C.at(9, 9)]),
            ("two-curves", [C.at(0, 0), C.first(0, 4), C.second(4, 4), C.at(4, 0), C.first(4, -4), C.second(8, -4), C.at(8, 0)]),
            ("empty", []),
        ]
    }

    static func record(_ name: String, _ coordinates: [OcadCoordinate]) -> RulesGoldenJSON {
        .object([
            "name": .string(name),
            "coordinates": .array(coordinates.map { c in
                .object(["x": .int(Int(c.xHundredths)), "y": .int(Int(c.yHundredths)), "xFlags": .int(Int(c.rawX & 0xFF)), "yFlags": .int(Int(c.rawY & 0xFF))])
            }),
            "rings": .array(OcadOutline.rings(coordinates).map { .array($0.map(RulesGoldenJSON.point)) }),
        ])
    }
}

struct RulesGoldenScene {
    var name: String
    var group: String
    var event: Event
    var maps: [RulesGoldenMaps.Use]
}

struct CrossingBuilder {
    var event: Event
    var courseControls = 0
    var legs = 0

    init(_ ruleSet: RuleSetReference = .current) {
        event = Event(name: "Crossing", mapScale: 10000, ruleSet: ruleSet)
    }

    mutating func control(_ x: Double, _ y: Double) -> ControlID {
        let index = event.controls.count
        var control = Control(id: ControlID("control-\(index)"), code: "\(31 + index)", kind: .control, position: MapPoint(x: x, y: y))
        control.description = ControlDescription(feature: "1.3")
        event.controls.append(control)
        return control.id
    }

    mutating func leg(_ from: ControlID, _ to: ControlID, shape: [LegSegment], measure: LengthMeasure = .straight) -> Leg {
        var leg = Leg(id: LegID("leg-\(legs)"), from: from, to: to)
        legs += 1
        leg.shape = shape
        leg.lengthMeasure = measure
        return leg
    }

    @discardableResult
    mutating func course(_ controls: [ControlID], legs: [Leg] = []) -> CourseID {
        let index = event.courses.count
        var course = Course(id: CourseID("course-\(index)"), name: "C\(index)", printScale: 10000)
        course.elements = controls.map { id in
            defer { courseControls += 1 }
            return .control(CourseControl(id: CourseControlID("course-control-\(courseControls)"), controlID: id))
        }
        course.legs = legs
        event.courses.append(course)
        return course.id
    }

    @discardableResult
    mutating func straight(_ x0: Double, _ y0: Double, _ x1: Double, _ y1: Double) -> CourseID {
        course([control(x0, y0), control(x1, y1)])
    }

    mutating func special(_ special: SpecialSymbol) {
        var special = special
        special.id = SpecialSymbolID("special-\(event.specialSymbols.count)")
        event.specialSymbols.append(special)
    }

    static func p(_ x: Double, _ y: Double) -> MapPoint { MapPoint(x: x, y: y) }
}

enum RulesGoldenScenes {
    static func crossing(_ maps: RulesGoldenMaps) throws -> [RulesGoldenScene] {
        var scenes: [RulesGoldenScene] = []
        let p = CrossingBuilder.p

        for (suffix, version) in [("v2", RuleSetReference.current), ("v1", RuleSetReference.courseChecksVersionOne)] {
            var rows = CrossingBuilder(version)
            for y in [200.0, 240, 280, 320, 360, 400] { rows.straight(0, y, 100, y) }
            rows.straight(100, 360, 0, 360)
            scenes.append(RulesGoldenScene(name: "crossing/underlay-\(suffix)", group: "crossing", event: rows.event,
                                           maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols.union([410, 412]))]))
        }

        var bent = CrossingBuilder()
        let a = bent.control(0, 440), b = bent.control(100, 440)
        let bend = [LegSegment(bend: p(50, 461)), LegSegment()]
        bent.course([a, b], legs: [bent.leg(a, b, shape: bend)])
        bent.course([a, b], legs: [bent.leg(a, b, shape: bend, measure: .alongPath)])
        bent.course([a, b])
        bent.course([a, b], legs: [bent.leg(a, b, shape: [LegSegment(control1: p(30, 470), control2: p(70, 470))])])
        bent.course([a, b], legs: [bent.leg(a, b, shape: [LegSegment(control1: p(30, 470), control2: p(70, 470))], measure: .alongPath)])
        var marked = bent.leg(a, b, shape: bend)
        marked.markedRoute = MarkedSpan()
        bent.course([a, b], legs: [marked])
        let c = bent.control(0, 480), d = bent.control(100, 480)
        bent.course([c, d])
        bent.course([c, d], legs: [bent.leg(c, d, shape: [LegSegment(bend: p(25, 480)), LegSegment(bend: p(70, 480)), LegSegment()])])
        bent.course([b, a, c, b])
        scenes.append(RulesGoldenScene(name: "crossing/bent", group: "crossing", event: bent.event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)]))

        for (suffix, version) in [("v2", RuleSetReference.current), ("v1", RuleSetReference.courseChecksVersionOne)] {
            var specials = CrossingBuilder(version)
            let shown = specials.straight(0, 0, 100, 0)
            let hidden = specials.straight(0, 0.5, 100, 0.5)
            specials.special(SpecialSymbol(symbol: .outOfBoundsBoundary, points: [p(30, -10), p(30, 10)]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsBoundary, points: [p(35, -10), p(35, 10)], courses: [hidden]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsArea, points: [p(40, -5), p(50, -5), p(50, 5), p(40, 5)]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsArea, points: [p(52, -5), p(56, -5), p(56, 5)], courses: [shown]))
            specials.special(SpecialSymbol(symbol: .temporaryConstruction, points: [p(60, -5), p(70, -5), p(70, 5), p(60, 5)]))
            specials.special(SpecialSymbol(symbol: .firstAidPost, points: [p(75, 0)]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsRoute, points: [p(80, -10), p(80, 10)]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsBoundary, points: [p(85, -10)]))
            specials.special(SpecialSymbol(symbol: .outOfBoundsBoundary, points: [p(90, -10), p(90, 10)], courses: []))
            specials.special(SpecialSymbol(symbol: .crossingPoint, points: [p(95, -10), p(95, 10)]))
            scenes.append(RulesGoldenScene(name: "crossing/specials-\(suffix)", group: "crossing", event: specials.event, maps: []))
        }

        var angles = CrossingBuilder()
        angles.straight(0, 0, 400, 0)
        let degrees: [Double] = [90, 75, 60.5, 60, 59.5, 45, 44.5, 27, 20, 10, 5]
        for (index, value) in degrees.enumerated() {
            let x = 20 + 35 * Double(index), r = value * .pi / 180
            angles.special(SpecialSymbol(symbol: .outOfBoundsRoute, points: [p(x - 5 * cos(r), -5 * sin(r)), p(x + 5 * cos(r), 5 * sin(r))]))
        }
        angles.special(SpecialSymbol(symbol: .outOfBoundsRoute, points: [p(395, -10), p(395.2, -0.15)]))
        scenes.append(RulesGoldenScene(name: "crossing/right-angle", group: "crossing", event: angles.event, maps: []))

        var along = CrossingBuilder()
        let runs: [(Double, Double, Double)] = [(0.1, 20, 60), (0.1, 20, 22.1), (0.1, 20, 21.9), (0.29, 20, 30), (0.31, 20, 30), (-0.2, 40, 42.05), (0.1, 99.6, 120)]
        for (offset, x0, x1) in runs {
            let course = along.straight(0, 0, 100, 0)
            along.special(SpecialSymbol(symbol: .outOfBoundsRoute, points: [p(x0, offset), p(x1, offset)], courses: [course]))
        }
        let bentAlong = along.straight(0, 10, 100, 10)
        along.special(SpecialSymbol(symbol: .outOfBoundsRoute, points: [p(30, 9.9), p(40, 10.1), p(50, 9.9)], courses: [bentAlong]))
        scenes.append(RulesGoldenScene(name: "crossing/run-along", group: "crossing", event: along.event, maps: []))

        var start = CrossingBuilder()
        start.straight(0, 1000, 64, 1000)
        scenes.append(RulesGoldenScene(name: "crossing/edge-start", group: "crossing", event: start.event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)]))
        var end = CrossingBuilder()
        end.straight(0, 1100, 64, 1100)
        scenes.append(RulesGoldenScene(name: "crossing/edge-end", group: "crossing", event: end.event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)]))
        var maxY = CrossingBuilder()
        maxY.straight(500, 1200, 500, 1264)
        scenes.append(RulesGoldenScene(name: "crossing/edge-maxy", group: "crossing", event: maxY.event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)]))

        var shifted = CrossingBuilder()
        shifted.straight(10, 200, 110, 200)
        shifted.straight(10, 240, 110, 240)
        scenes.append(RulesGoldenScene(name: "crossing/shifted-map", group: "crossing", event: shifted.event,
                                       maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols, toReference: AffineTransform2D(CGAffineTransform(translationX: 10, y: 0)),
                                                               name: "crossing-map/shifted")]))

        var empty = CrossingBuilder()
        empty.straight(0, 200, 0.8, 200)
        empty.straight(40, 200, 40, 200)
        let lone = empty.control(45, 200)
        empty.course([lone])
        empty.course([])
        var missing = Course(id: CourseID("course-missing"), name: "missing", printScale: 10000)
        missing.elements = [.control(CourseControl(id: CourseControlID("course-control-missing-0"), controlID: lone)),
                            .control(CourseControl(id: CourseControlID("course-control-missing-1"), controlID: ControlID("control-none")))]
        empty.event.courses.append(missing)
        scenes.append(RulesGoldenScene(name: "crossing/degenerate", group: "crossing", event: empty.event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)]))
        return scenes
    }

    static func control() -> [RulesGoldenScene] {
        let codes = ["", " ", "31", " 31 ", "+31", "-5", "030", "031", "３１", "\u{200B}31", "99999999999999999999", "60", "69", "66", "86", "A1",
                     "30", "161", "61", "88", "100", "45", "45", "3\u{00E9}", "3e\u{0301}", "", "6\u{0301}", "\t66", "9223372036854775807", "0"]
        return [("v2", RuleSetReference.current), ("v1", RuleSetReference.courseChecksVersionOne)].map { suffix, version in
            var event = Event(name: "Codes", mapScale: 10000, ruleSet: version)
            var controls = [Control(id: ControlID("control-start"), code: "S1", kind: .start, position: MapPoint(x: 0, y: 0))]
            for (index, code) in codes.enumerated() {
                var control = Control(id: ControlID("control-\(index)"), code: code, kind: .control, position: MapPoint(x: Double(index) * 10, y: 5))
                control.description = ControlDescription(feature: "1.3")
                controls.append(control)
            }
            var empty = Control(id: ControlID("control-empty-description"), code: "50", kind: .control, position: MapPoint(x: 0, y: 20))
            empty.description = ControlDescription()
            var location = Control(id: ControlID("control-location-only"), code: "51", kind: .control, position: MapPoint(x: 10, y: 20))
            location.description = ControlDescription(location: "11.1")
            var blank = Control(id: ControlID("control-blank-feature"), code: "52", kind: .control, position: MapPoint(x: 20, y: 20))
            blank.description = ControlDescription(feature: "")
            var startCode = Control(id: ControlID("control-start-short"), code: "5", kind: .start, position: MapPoint(x: 30, y: 20))
            startCode.description = ControlDescription()
            let finish = Control(id: ControlID("control-finish"), code: "F1", kind: .finish, position: MapPoint(x: 40, y: 20))
            let offCourse = Control(id: ControlID("control-off-course"), code: "45", kind: .control, position: MapPoint(x: 50, y: 20))
            controls += [empty, location, blank, startCode, finish, offCourse]
            event.controls = controls
            var course = Course(id: CourseID("course-0"), name: "Codes", printScale: 10000)
            let onCourse = controls.filter { $0.id != offCourse.id }
            course.elements = onCourse.enumerated().map { index, control in
                .control(CourseControl(id: CourseControlID("course-control-\(index)"), controlID: control.id))
            }
            course.elements.append(.control(CourseControl(id: CourseControlID("course-control-\(onCourse.count)"), controlID: ControlID("control-17"))))
            course.elements.append(.control(CourseControl(id: CourseControlID("course-control-\(onCourse.count + 1)"), controlID: ControlID("control-unknown"))))
            var second = Course(id: CourseID("course-1"), name: "Short", printScale: 10000)
            second.elements = [.control(CourseControl(id: CourseControlID("course-control-short-0"), controlID: ControlID("control-start-short"))),
                               .control(CourseControl(id: CourseControlID("course-control-short-1"), controlID: ControlID("control-16")))]
            event.courses = [course, second, Course(id: CourseID("course-2"), name: "Empty", printScale: 10000)]
            return RulesGoldenScene(name: "control/codes-\(suffix)", group: "control", event: event, maps: [])
        }
    }

    static func forkingScene(_ name: String, _ event: Event) -> RulesGoldenScene {
        RulesGoldenScene(name: "forking/\(name)", group: "forking", event: event, maps: [])
    }

    static func branchScene(scale s: Double, eastX: Double) throws -> Event {
        var f = ForkingEvent()
        let split = try f.fork("x", [[f.c("31", x: 10 * s, y: 10 * s)], [f.c("32", x: eastX * s, y: -10 * s)]])
        let course = f.course("Leg", [f.c("S1", x: 0), split, f.c("33", x: 30 * s), f.c("F1", x: 40 * s)])
        _ = f.relay("Relay", legs: [course, course], teams: 2)
        return f.event
    }

    static func forking() throws -> [RulesGoldenScene] {
        var scenes: [RulesGoldenScene] = []

        var (fair, _, fairRelay) = try ForkingEvent.balancedRelay()
        try fair.event.assignRelay(fairRelay)
        scenes.append(forkingScene("fair", fair.event))

        scenes.append(forkingScene("no-assignments", try ForkingEvent.balancedRelay().0.event))

        var indivisible = ForkingEvent()
        let three = try indivisible.fork("x", [[indivisible.c("31", x: 10, y: 10)], [indivisible.c("32", x: 20, y: -10)], [indivisible.c("34", x: 15, y: 0)]])
        let indivisibleCourse = indivisible.course("Leg", [indivisible.c("S1", x: 0), three, indivisible.c("33", x: 30), indivisible.c("F1", x: 40)])
        _ = indivisible.relay("Relay", legs: [indivisibleCourse, indivisibleCourse], teams: 2)
        scenes.append(forkingScene("indivisible", indivisible.event))

        var shape = ForkingEvent()
        let shapeSplit = try shape.fork("x", [[shape.c("31", x: 10, y: 10)], [shape.c("32", x: 20, y: -10)]])
        let shapeFirst = shape.course("Leg1", [shape.c("S1", x: 0), shapeSplit, shape.c("33", x: 30), shape.c("F1", x: 40)])
        let shapeSecond = shape.course("Leg2", [shape.c("S1", x: 0), shapeSplit, shape.c("35", x: 35), shape.c("F1", x: 40)])
        _ = shape.relay("Relay", legs: [shapeFirst, shapeSecond], teams: 2)
        scenes.append(forkingScene("shape-violation", shape.event))

        var (order, orderCourse, orderRelay) = try ForkingEvent.balancedRelay()
        try order.event.assignRelay(orderRelay)
        let other = order.course("Other", [order.c("S1", x: 0), .fork(ForkID("x")), order.c("33", x: 30), order.c("F1", x: 40)])
        let orderIndex = try XCTUnwrap(order.event.classes.firstIndex { $0.id == orderRelay })
        order.event.classes[orderIndex].relayLegs = [RelayLeg(courseID: orderCourse.id), RelayLeg(courseID: other.id)]
        scenes.append(forkingScene("leg-order", order.event))

        var (twice, _, twiceRelay) = try ForkingEvent.balancedRelay()
        try twice.event.assignRelay(twiceRelay)
        let legs = twice.event.assignments.teamLegs
        let secondLeg = try XCTUnwrap(legs.firstIndex { $0.team == TeamID("Relay-2") && $0.leg == 2 })
        let firstLeg = try XCTUnwrap(legs.first { $0.team == TeamID("Relay-2") && $0.leg == 1 })
        twice.event.assignments.teamLegs[secondLeg].variation = firstLeg.variation
        scenes.append(forkingScene("branch-twice", twice.event))

        var finish = ForkingEvent()
        let finishSplit = try finish.fork("x", [[finish.c("31", x: 10, y: 10)], [finish.c("32", x: 20, y: -10)]])
        let finishFirst = finish.course("Leg1", [finish.c("S1", x: 0), finishSplit, finish.c("33", x: 30), finish.c("F1", x: 40)])
        let finishLast = finish.course("Leg2", [finish.c("S1", x: 0), finish.c("33", x: 30), finishSplit, finish.c("F1", x: 40)])
        _ = finish.relay("Relay", legs: [finishFirst, finishLast], teams: 2)
        scenes.append(forkingScene("common-finish/last-is-fork", finish.event))

        var short = ForkingEvent()
        let shortSplit = try short.fork("x", [[short.c("31", x: 10, y: 10)], [short.c("32", x: 20, y: -10)]])
        let shortFirst = short.course("Leg1", [short.c("S1", x: 0), shortSplit, short.c("33", x: 30), short.c("F1", x: 40)])
        let shortLast = short.course("Short", [short.c("F1", x: 40)])
        _ = short.relay("Relay", legs: [shortFirst, shortLast], teams: 2)
        _ = short.relay("Solo", legs: [shortFirst], teams: 1)
        scenes.append(forkingScene("common-finish/short", short.event))

        for (name, scale, x) in [("x10", 1.0, 10.0), ("x29", 1, 29), ("x30", 1, 30), ("x90", 1, 90), ("scaled-x25", 10, 25), ("scaled-x26", 10, 26), ("x15", 1, 15)] {
            scenes.append(forkingScene("branch-length/\(name)", try branchScene(scale: scale, eastX: x)))
        }

        var zero = ForkingEvent()
        let zeroSplit = try zero.fork("x", [[zero.c("31", x: 0)], [zero.c("32", x: 30)]])
        let zeroCourse = zero.course("Leg", [zero.c("S1", x: 0), zeroSplit, zero.c("33", x: 0), zero.c("F1", x: 40)])
        _ = zero.relay("Relay", legs: [zeroCourse, zeroCourse], teams: 2)
        scenes.append(forkingScene("branch-length/zero", zero.event))

        var nested = ForkingEvent()
        let inner = try nested.fork("y", [[nested.c("41", x: 20, y: 20)], [nested.c("42", x: 60, y: 20)]])
        let outer = try nested.fork("x", [[nested.c("31", x: 10, y: 10), inner, nested.c("43", x: 30, y: 10)], [nested.c("32", x: 20, y: -10)]])
        let nestedCourse = nested.course("Nested", [nested.c("S1", x: 0), outer, nested.c("33", x: 30), nested.c("34", x: 35), nested.c("F1", x: 40)])
        _ = nested.relay("Relay", legs: [nestedCourse, nestedCourse], teams: 2)
        scenes.append(forkingScene("branch-length/nested", nested.event))

        var first = ForkingEvent()
        let firstSplit = try first.fork("x", [[first.c("31", x: 10, y: 10)], [first.c("32", x: 90, y: -10)]])
        let firstCourse = first.course("Leg", [firstSplit, first.c("33", x: 30), first.c("F1", x: 40)])
        _ = first.relay("Relay", legs: [firstCourse, firstCourse], teams: 2)
        scenes.append(forkingScene("branch-length/fork-first", first.event))

        var individual = ForkingEvent()
        let indSplit = try individual.fork("x", [[individual.c("31", x: 10, y: 10)], [individual.c("32", x: 20, y: -10)]])
        _ = individual.course("Mass", [individual.c("S1", x: 0), indSplit, individual.c("33", x: 30), individual.c("F1", x: 40)])
        let butterfly = Loop(id: LoopID("l"), center: CourseControl(id: CourseControlID("33@loop"), controlID: ControlID("33")), branches: [
            Branch(id: BranchID("l-1"), elements: [individual.c("31", x: 10, y: 10)]), Branch(id: BranchID("l-2"), elements: [individual.c("32", x: 20, y: -10)]),
        ])
        _ = individual.course("Butterfly", [individual.c("S1", x: 0), .loop(butterfly), individual.c("F1", x: 40)])
        let innerSplit = try individual.fork("z", [[individual.c("36", x: 50, y: 10)], [individual.c("37", x: 50, y: -10)]])
        let forkInLoop = Loop(id: LoopID("m"), center: CourseControl(id: CourseControlID("33@loop-m"), controlID: ControlID("33")), branches: [
            Branch(id: BranchID("m-1"), elements: [individual.c("31", x: 10, y: 10), innerSplit]), Branch(id: BranchID("m-2"), elements: [individual.c("32", x: 20, y: -10)]),
        ])
        _ = individual.course("LoopFork", [individual.c("S1", x: 0), .loop(forkInLoop), indSplit, individual.c("F1", x: 40)])
        scenes.append(forkingScene("individual", individual.event))

        var versionOne = try ForkingEvent.balancedRelay(eastBranchX: 90).0
        versionOne.event.ruleSet = .courseChecksVersionOne
        scenes.append(forkingScene("v1", versionOne.event))
        return scenes
    }

    static func sample(_ maps: RulesGoldenMaps) throws -> [RulesGoldenScene] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../CourseModelTests/Fixtures/format-v9/sample.omstr/project.json").standardizedFileURL
        let event = try ProjectFormat.decode(try Data(contentsOf: url))
        return [RulesGoldenScene(name: "sample/format-v9", group: "sample", event: event, maps: [maps.crossingUse(RulesGoldenMaps.versionTwoSymbols)])]
    }

    static func record(_ scene: RulesGoldenScene) throws -> RulesGoldenJSON {
        let data = try ProjectFormat.encode(scene.event)
        let event = try ProjectFormat.decode(data)
        let ruleSet = try RuleSet.bundled(event.ruleSet)
        let crossing = CrossingChecker(ruleSet: ruleSet, underlayFeatures: scene.maps.flatMap(\.features))
        let control = ControlChecker(ruleSet: ruleSet)
        let forking = ForkingChecker(ruleSet: ruleSet)
        var courses: [RulesGoldenJSON] = []
        for course in event.courses {
            courses.append(.object([
                "course": .string(course.id.rawValue),
                "checker": .string("crossing"),
                "findings": .array(crossing.check(event, course: course).map(finding)),
                "legs": .array(legs(event, course)),
            ]))
            courses.append(.object([
                "course": .string(course.id.rawValue),
                "checker": .string("control"),
                "findings": .array(control.check(event, course: course).map(finding)),
            ]))
            if let forking {
                courses.append(.object([
                    "course": .string(course.id.rawValue),
                    "checker": .string("forking"),
                    "findings": .array(forking.check(event, course: course).map(finding)),
                    "branchLengths": .array(event.forksInTree(of: course).map { fork in
                        .object([
                            "fork": .string(fork.rawValue),
                            "branches": event.branchLengths(of: fork, in: course).map { lengths in
                                .array(lengths.map { .object(["branch": .string($0.branch.rawValue), "millimetres": .double($0.length.millimetres),
                                                              "metres": .double($0.length.metres)]) })
                            } ?? .null,
                        ])
                    }),
                ]))
            }
        }
        return .object([
            "name": .string(scene.name),
            "group": .string(scene.group),
            "ruleSet": .reference(event.ruleSet),
            "event": try JSONDecoder().decode(RulesGoldenJSON.self, from: data),
            "roundTrips": .bool(event == scene.event),
            "features": scene.maps.isEmpty ? .null : .array(scene.maps.map(\.record)),
            "hasForkingChecker": .bool(forking != nil),
            "courses": .array(courses),
        ])
    }

    static func legs(_ event: Event, _ course: Course) -> [RulesGoldenJSON] {
        event.legsInOrder(of: course).map { a, b in
            var fields: [String: RulesGoldenJSON] = ["from": .string(a.id.rawValue), "to": .string(b.id.rawValue)]
            if let from = event.control(a.controlID), let to = event.control(b.controlID),
               let drawn = event.legPath(from: a.controlID, to: b.controlID, in: course.id) {
                let alongPath = event.leg(from: a.controlID, to: b.controlID, in: course.id)?.measuresAlongPath ?? false
                fields["drawnLength"] = .double(Double(drawn.length))
                fields["measuredLength"] = .double(alongPath ? Double(drawn.length) : hypot(to.position.x - from.position.x, to.position.y - from.position.y))
                fields["alongPath"] = .bool(alongPath)
            } else {
                fields["drawnLength"] = .null
                fields["measuredLength"] = .null
                fields["alongPath"] = .null
            }
            return .object(fields)
        }
    }

    static func finding(_ f: RuleFinding) -> RulesGoldenJSON {
        .object([
            "ruleID": .string(f.ruleID),
            "severity": .string(f.severity.rawValue),
            "course": .string(f.course.rawValue),
            "subject": subject(f.subject),
            "location": .point(f.location),
            "message": .string(f.message),
        ])
    }

    static func subject(_ subject: FindingSubject) -> RulesGoldenJSON {
        switch subject {
        case .leg(let from, let to, let feature, let kind):
            return .object(["leg": .object(["from": .string(from.rawValue), "to": .string(to.rawValue), "feature": origin(feature), "kind": .string(kind.rawValue)])])
        case .control(let id):
            return .object(["control": .string(id.rawValue)])
        case .relayClass(let id):
            return .object(["relayClass": .string(id.rawValue)])
        case .fork(let id):
            return .object(["fork": .string(id.rawValue)])
        }
    }

    static func origin(_ origin: FeatureOrigin) -> RulesGoldenJSON {
        switch origin {
        case .underlay(let isom, let symbol):
            return .object(["underlay": .object(["isom": .int(isom), "symbol": .string(symbol)])])
        case .special(let id, let code):
            return .object(["special": .object(["id": .string(id.rawValue), "code": .string(code)])])
        }
    }
}

enum RulesGoldenRuleSets {
    static func record() throws -> RulesGoldenJSON {
        let missing = [RuleSetReference.crossingOnly, RuleSetReference(id: "omstr.course-checks", version: 3), RuleSetReference(id: "omstr.course-checks", version: 0)]
        let replacing = [RuleSetReference.courseChecksVersionOne, .current, RuleSetReference(id: "omstr.course-checks", version: 0),
                         RuleSetReference(id: "omstr.course-checks", version: 3), .crossingOnly, RuleSetReference(id: "other", version: 1)]
        return .object([
            "bundled": .array(try RuleSet.bundledReferences.map { try RulesGoldenJSON.of(try RuleSet.bundled($0)) }),
            "missing": .array(try missing.map { reference in
                do {
                    _ = try RuleSet.bundled(reference)
                    throw CocoaError(.fileReadNoSuchFile)
                } catch let error as RuleSetError {
                    return .object(["reference": .reference(reference), "message": .string(error.message)])
                }
            }),
            "newest": .array(replacing.map { reference in
                .object(["replacing": .reference(reference), "newest": RuleSet.newestBundled(replacing: reference).map(RulesGoldenJSON.reference) ?? .null])
            }),
        ])
    }
}

enum RulesGoldenNumbers {
    static let values: [Double] = [0, -0.0, 0.5, 1.5, 2.5, 3.5, -0.5, -1.5, -2.5, 49.5, 50.5, 89.5, 1e15 + 0.5, 0.49999999999999994,
                                   2.4999999999999996, 59.5, 60.5, 27.3, 365.0333, 4.999, 100, 1234.5, -1234.5, 9007199254740991]

    static func record() -> RulesGoldenJSON {
        .object(["formats": .array(values.map { value in
            .object(["value": .double(value), "percentZero": .string(String(format: "%.0f", value)), "rounded": .int(Int(value.rounded()))])
        })])
    }
}
