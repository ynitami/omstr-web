import CoreGraphics
import CoreText
import CourseEditor
import CourseModel
@testable import Export
import Foundation
import MapRender
import OCADKit
import XCTest
@testable import OmstrApp

@MainActor
final class GoldenCoursePaintTests: XCTestCase {
    struct Scene {
        var name: String
        var underlay: SyntheticUnderlay
        var view: CanvasPictures.View
        var stage: Stage? = nil
        var addsHiddenAndUnusedSymbols = false
        var edit: (inout Event) -> Void = { _ in }
    }

    static let hiddenInOcadSymbol = 998_000
    static let unusedSymbol = 997_000

    static let missingFont = "OmstrNoSuchFont"
    static let japanese = "給水所はこちら"
    static let measured = ["A: M21", "RA: Relay", "M21E, W21E", "123 456", "給水所", "Course 1: 男子 21", "H35・D35", "Ω µ ǅ", "Relay チーム 2・3 走: ABC"]

    static var scenes: [Scene] {
        var scenes: [Scene] = []
        for underlay in SyntheticUnderlay.allCases {
            for view in CanvasPictures.View.allCases {
                scenes.append(Scene(name: "\(underlay.rawValue)-\(view.rawValue)", underlay: underlay, view: view))
            }
        }
        for stage in Stage.allCases {
            scenes.append(Scene(name: "stage-\(stage.rawValue)", underlay: .ocadInsert, view: .courseA, stage: stage, edit: addCustomObjects))
        }
        for underlay in [SyntheticUnderlay.ocadInsert, .image] {
            scenes.append(Scene(name: "white-window-100-\(underlay.rawValue)", underlay: underlay, view: .courseA) { mask(&$0, "A", .window, 100) })
            scenes.append(Scene(name: "white-corridor-100-\(underlay.rawValue)", underlay: underlay, view: .courseA) { mask(&$0, "A", .corridor, 100) })
            scenes.append(Scene(name: "white-corridor-50-\(underlay.rawValue)", underlay: underlay, view: .courseA) { mask(&$0, "A", .corridor, 50) })
        }
        scenes.append(Scene(name: "white-variation-RA", underlay: .ocadInsert, view: .variationRA) { mask(&$0, "RA", .corridor, 100) })
        let hidden: [(String, [String], [String], WhiteContent)] = [
            ("hide-everywhere", ["505.0"], [], .white),
            ("hide-in-white", [], ["505.0", "403.0"], .white),
            ("hide-reduced-map", ["601.2"], ["505.0"], .mapWithoutHiddenSymbols),
            ("hide-north-lines", [], ["601.0", "601.1"], .white),
        ]
        for (name, everywhere, inWhite, content) in hidden {
            scenes.append(Scene(name: name, underlay: .ocadInsert, view: .courseA, stage: .whiteAndSpecial, addsHiddenAndUnusedSymbols: true) {
                hide(&$0, everywhere: everywhere, inWhite: inWhite, content: content)
            })
        }
        let drawn: [(String, DrawnNorthLineExtent, PurpleSide, NorthAngleReference, Double)] = [
            ("drawn-whole-below-map-up", .wholeMap, .belowPurple, .mapUp, 0),
            ("drawn-white-above-map-up", .whiteArea, .abovePurple, .mapUp, 12),
            ("drawn-whole-above-true-north", .wholeMap, .abovePurple, .trueNorth, -7),
            ("drawn-white-below-true-north", .whiteArea, .belowPurple, .trueNorth, 30),
        ]
        for (name, extent, side, reference, angle) in drawn {
            scenes.append(Scene(name: name, underlay: .image, view: .courseA, stage: .whiteAndSpecial) {
                drawNorthLines(&$0, extent: extent, side: side, reference: reference, angle: angle)
            })
        }
        scenes.append(Scene(name: "custom-insert", underlay: .ocadInsert, view: .courseA, stage: .map, edit: addCustomObjects))
        scenes.append(Scene(name: "custom-multiply", underlay: .ocadMultiply, view: .courseA, stage: .map, edit: addCustomObjects))
        scenes.append(Scene(name: "special-objects", underlay: .ocadInsert, view: .courseA, edit: addSpecialObjects))
        scenes.append(Scene(name: "no-course", underlay: .ocadInsert, view: .courseA, stage: .map, edit: addCustomObjects))
        return scenes
    }

    static func writeHiddenAndUnusedSymbols(into event: inout Event, in directory: URL) throws {
        let symbols = SyntheticMap.symbols + [
            OcadFixture.lineSymbol(number: hiddenInOcadSymbol, color: 1, width: 40),
            OcadFixture.areaSymbol(number: unusedSymbol, color: 2),
        ]
        let objects = SyntheticMap.objects + [SyntheticMap.line(hiddenInOcadSymbol, [(20, -20), (40, -30)])]
        var bytes = OcadFixture.build(colors: SyntheticMap.colors, symbols: symbols, objects: objects, scale: 10000)
        let number = withUnsafeBytes(of: Int32(hiddenInOcadSymbol).littleEndian, Array.init)
        let header = try XCTUnwrap((0..<(bytes.count - 8)).first { Array(bytes[$0..<($0 + 4)]) == number && bytes[$0 + 4] == 2 })
        bytes[header + 7] = 2
        let url = directory.appendingPathComponent("synthetic.ocd")
        try Data(bytes).write(to: url)
        XCTAssertEqual(try OcadFile(bytes: bytes).symbols.filter(\.isHidden).map(\.number), [hiddenInOcadSymbol])
        let index = event.underlays.firstIndex { $0.id == UnderlayID("synthetic-ocad") }!
        event.underlays[index] = try SyntheticUnderlay.underlay(event.underlays[index], at: url, relativePath: "synthetic.ocd")
    }

    static func mask(_ event: inout Event, _ name: String, _ style: MaskStyle, _ opacity: Double) {
        let index = event.courses.firstIndex { $0.name == name }!
        let tops = event.courses[index].elements.compactMap { $0.control?.id }
        event.courses[index].mask = CourseMask(sections: [MaskSection.sizedLikeTheRecordedPictures(first: tops.first!, last: tops.last!, style: style)],
                                               whiteOpacityPercent: opacity)
    }

    static func hide(_ event: inout Event, everywhere: [String], inWhite: [String], content: WhiteContent) {
        let index = event.courses.firstIndex { $0.name == "A" }!
        let tops = event.courses[index].elements.compactMap { $0.control?.id }
        event.courses[index].mask = CourseMask(sections: [MaskSection.sizedLikeTheRecordedPictures(first: tops.first!, last: tops.last!, style: .window)],
                                               whiteOpacityPercent: 100, whiteContent: content)
        event.courses[index].symbolHiding = [UnderlaySymbolHiding(underlay: UnderlayID("synthetic-ocad"), hiddenEverywhere: everywhere, hiddenInWhite: inWhite)]
    }

    static func drawNorthLines(_ event: inout Event, extent: DrawnNorthLineExtent, side: PurpleSide, reference: NorthAngleReference, angle: Double) {
        mask(&event, "A", .corridor, 80)
        event.drawnNorthLines = DrawnNorthLines(extent: extent, angleDegrees: angle, angleReference: reference, spacing: MapLength(20, .mapMillimetres),
                                                lineWidth: MapLength(0.35, .printMillimetres), color: RGBColor(red: 0.1, green: 0.3, blue: 0.9), purpleSide: side)
        event.georeferencing = Georeferencing(mode: .manual, manualPoints: [
            GeoreferencePoint(id: GeoreferencePointID("geo-1"), map: MapPoint(x: 10, y: -110), latitude: 62.85, longitude: 27.6),
            GeoreferencePoint(id: GeoreferencePointID("geo-2"), map: MapPoint(x: 110, y: -10), latitude: 62.8512, longitude: 27.6031),
        ])
    }

    static func addCustomObjects(_ event: inout Event) {
        var custom = CustomLayers()
        let below = CustomColorID("below"), between = CustomColorID("between"), above = CustomColorID("above"), top = CustomColorID("top"), second = CustomColorID("top-second")
        custom.colors = [
            CustomColor(id: below, name: "下の青", rgb: RGBColor(red: 0, green: 0, blue: 1), layer: LayerOrder(tier: .belowUnderlay, position: 0)),
            CustomColor(id: between, name: "帯の間の水色", rgb: RGBColor(red: 0, green: 0.9, blue: 0.9), layer: LayerOrder(tier: .betweenUnderlayBands, position: 0)),
            CustomColor(id: above, name: "上の赤", rgb: RGBColor(red: 1, green: 0, blue: 0), layer: LayerOrder(tier: .aboveUnderlayBelowUpperPurple, position: 0)),
            CustomColor(id: second, name: "上の二番", rgb: RGBColor(red: 0.5, green: 0.25, blue: 0.125), layer: LayerOrder(tier: .top, position: 1)),
            CustomColor(id: top, name: "文字の緑", rgb: RGBColor(red: 0, green: 0.4, blue: 0), layer: LayerOrder(tier: .top, position: 0)),
        ]
        custom.symbols = [
            CustomSymbol(id: CustomSymbolID("area"), name: "面", kind: .area(fill: below, border: above, borderWidth: 0.3)),
            CustomSymbol(id: CustomSymbolID("band"), name: "帯の間の線", kind: .line(color: between, width: 1, dash: .dashed(dash: 2, gap: 1))),
            CustomSymbol(id: CustomSymbolID("line"), name: "線", kind: .line(color: above, width: 0.5, dash: .solid)),
            CustomSymbol(id: CustomSymbolID("dot"), name: "点", kind: .point(color: second, diameter: 1.5)),
            CustomSymbol(id: CustomSymbolID("japanese"), name: "日本語", kind: .text(color: top, fontName: missingFont, size: 4, bold: false, italic: false)),
            CustomSymbol(id: CustomSymbolID("arial"), name: "欧文", kind: .text(color: top, fontName: "Arial", size: 3, bold: true, italic: false)),
        ]
        custom.objects = [
            CustomObject(id: CustomObjectID("area"), symbol: CustomSymbolID("area"),
                         geometry: .path([MapPoint(x: 5, y: -50), MapPoint(x: 28, y: -50), MapPoint(x: 28, y: -40), MapPoint(x: 5, y: -40)], closed: true)),
            CustomObject(id: CustomObjectID("band"), symbol: CustomSymbolID("band"),
                         geometry: .path([MapPoint(x: 5, y: -90), MapPoint(x: 30, y: -90), MapPoint(x: 55, y: -80)], closed: false)),
            CustomObject(id: CustomObjectID("line"), symbol: CustomSymbolID("line"),
                         geometry: .path([MapPoint(x: 5, y: -60), MapPoint(x: 55, y: -60), MapPoint(x: 55, y: -70)], closed: false)),
            CustomObject(id: CustomObjectID("dots"), symbol: CustomSymbolID("dot"),
                         geometry: .path([MapPoint(x: 70, y: -20), MapPoint(x: 80, y: -25)], closed: false)),
            CustomObject(id: CustomObjectID("japanese"), symbol: CustomSymbolID("japanese"), geometry: .point(MapPoint(x: 8, y: -78)),
                         rotationDegrees: 15, text: CustomText(string: japanese, alignment: .left)),
            CustomObject(id: CustomObjectID("arial"), symbol: CustomSymbolID("arial"), geometry: .point(MapPoint(x: 90, y: -50)),
                         text: CustomText(string: "Water\r\nPoint", alignment: .centre)),
            CustomObject(id: CustomObjectID("other-course"), symbol: CustomSymbolID("line"),
                         geometry: .path([MapPoint(x: 5, y: -105), MapPoint(x: 55, y: -105)], closed: false), courses: [CourseID("RA")]),
        ]
        event.custom = custom
    }

    static func addSpecialObjects(_ event: inout Event) {
        var leg = Leg(id: LegID("leg-31-33"), from: ControlID("31"), to: ControlID("33"))
        leg.markedRoute = .wholeLeg
        leg.gaps = [LegGap(start: 8, length: 3)]
        let index = event.courses.firstIndex { $0.name == "A" }!
        event.courses[index].legs.removeAll { $0.from == leg.from && $0.to == leg.to }
        event.courses[index].legs.append(leg)
        event.specialSymbols.append(SpecialSymbol(id: SpecialSymbolID("out-of-bounds"), symbol: .outOfBoundsArea,
                                                  points: [MapPoint(x: 20, y: -60), MapPoint(x: 45, y: -58), MapPoint(x: 40, y: -75), MapPoint(x: 22, y: -72)]))
    }

    static func deterministic(_ event: Event) throws -> Event {
        let data = try ProjectFormat.encode(event)
        var text = String(decoding: data, as: UTF8.self)
        let pattern = try NSRegularExpression(pattern: "[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}")
        var names: [String: String] = [:]
        for match in pattern.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
            let found = String(text[Range(match.range, in: text)!])
            if names[found] == nil { names[found] = "id-\(names.count + 1)" }
        }
        for (found, name) in names { text = text.replacingOccurrences(of: found, with: name) }
        return try ProjectFormat.decode(Data(text.utf8))
    }

    var folder: URL!

    func testGoldenWriteCoursePaint() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        folder = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("course-paint", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        var names: [String] = []
        for scene in Self.scenes {
            try write(scene)
            names.append(scene.name)
        }
        try writeJSON(["classLabelMeasures": Self.measured.map { text -> [String: Any] in
            let size = ClassLabel.measure(text)
            return ["text": text, "width": Double(size.width), "height": Double(size.height)]
        }], to: "class-label-measures.json")
        try writeDetector()
        try writeJSON(["scenes": names], to: "scenes.json")
    }

    func write(_ scene: Scene) throws {
        let directory = try TestFiles.directory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let (_, url) = try CanvasPictures.project(scene.underlay, in: directory) { event in
            if scene.addsHiddenAndUnusedSymbols {
                try Self.writeHiddenAndUnusedSymbols(into: &event, in: directory)
            }
            scene.edit(&event)
            event = try Self.deterministic(event)
        }
        let sceneFolder = folder.appendingPathComponent(scene.name, isDirectory: true)
        try FileManager.default.createDirectory(at: sceneFolder, withIntermediateDirectories: true)
        let event = try ProjectFormat.read(from: url)
        try (ProjectFormat.encode(event) + Data("\n".utf8)).write(to: sceneFolder.appendingPathComponent("project.json"))
        let underlayName = scene.underlay == .image ? "synthetic.png" : "synthetic.ocd"
        try Data(contentsOf: directory.appendingPathComponent(underlayName)).write(to: sceneFolder.appendingPathComponent(underlayName))

        let app = try CanvasPictures.open(url)
        defer { app.close() }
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
        let layers = CanvasScene.layers(for: model)
        XCTAssertFalse(layers.isEmpty, scene.name)

        var record: [String: Any] = [
            "scene": scene.name,
            "underlay": scene.underlay.rawValue,
            "view": scene.view.rawValue,
            "course": model.course?.id.rawValue ?? NSNull(),
            "courseDisplay": model.courseDisplay == .overview ? "overview" : "variation",
            "stage": model.stage.rawValue,
            "layers": layers.map { layer -> [String: Any] in
                [
                    "id": layer.id,
                    "generation": layer.generation,
                    "content": model.layerGenerations[layer.id]?.content ?? NSNull(),
                    "extent": Self.rect(layer.extent),
                    "opacity": Double(layer.opacity),
                    "blend": "\(layer.blend)",
                    "whitening": "\(layer.whitening)",
                ]
            },
            "hiddenScenesShown": model.hiddenScenes.shown.values.sorted { "\($0.underlay.rawValue) \($0.kind.rawValue)" < "\($1.underlay.rawValue) \($1.kind.rawValue)" }.map {
                ["underlay": $0.underlay.rawValue, "kind": $0.kind.rawValue, "codes": $0.codes]
            },
        ]
        let renderings = model.event.underlays.compactMap { model.loaded[$0.id]?.rendering }
        let base = renderings.filter { $0.underlay.id != model.registration?.underlayID }
        switch CourseMapComposer(underlays: base, layout: model.view.layout).purpleMode {
        case .insert(let split): record["purpleMode"] = ["insert": split]
        case .multiplyOnTop: record["purpleMode"] = "multiplyOnTop"
        }
        if let white = CanvasScene.white(for: model) {
            record["canvasWhite"] = ["area": Self.elements(white.area), "opacity": Double(white.opacity)]
        }
        if let mask = model.canvasMask {
            record["canvasMask"] = ["white": Self.elements(mask.white), "opacity": Double(mask.opacity), "hides": mask.hides]
        }
        record["canvasMaskCourse"] = model.canvasMaskCourse?.id.rawValue ?? NSNull()
        record["canvasPrintArea"] = model.canvasPrintArea.map(Self.rect) ?? NSNull()
        if let layout = model.view.layout {
            record["courseItems"] = layout.items.map(Self.item)
            record["courseItemsLower"] = layout.items(in: .lower).count
            record["courseItemsUpper"] = layout.items(in: .upper).count
        }
        let whitens = model.canvasMask?.hides == true
        let underlaysHaveNorthLines = whitens && base.contains { model.northLineScene(for: $0) != nil }
        if let drawn = CanvasScene.drawnNorthLines(for: model, underlaysHaveNorthLines: underlaysHaveNorthLines) {
            let painting = drawn.painting
            record["drawnNorthLines"] = [
                "lines": Self.elements(painting.lines),
                "clipped": painting.clip != nil,
                "width": Double(painting.width),
                "color": Self.components(painting.color),
                "purpleSide": painting.purpleSide.rawValue,
                "underlaysHaveNorthLines": underlaysHaveNorthLines,
            ]
        }
        record["custom"] = Self.custom(CanvasScene.customPainting(for: model))
        record["symbolHiding"] = base.compactMap { rendering -> [String: Any]? in
            guard let entries = model.symbolEntries(for: rendering) else { return nil }
            var plans: [String: Any] = [:]
            if let course = model.canvasHidingCourse {
                for stage in Stage.allCases {
                    let plan = SymbolHidingRules.plan(stage: stage, drawsHiddenSymbols: model.drawsHiddenSymbols, course: course, underlay: rendering.underlay.id,
                                                      symbols: entries.symbols, northLineCodes: entries.northLineCodes, isOverview: model.canvasMaskCourse == nil)
                    plans["\(stage.rawValue)"] = Self.plan(plan)
                }
            }
            return [
                "underlay": rendering.underlay.id.rawValue,
                "symbolEntries": entries.symbols.map(Self.entry),
                "northLineCodes": entries.northLineCodes.sorted(),
                "plans": plans,
            ]
        }
        record["canvasHiddenEverywhere"] = model.canvasHiddenEverywhere.mapValues { $0.sorted() }.reduce(into: [String: Any]()) { $0[$1.key.rawValue] = $1.value }
        record["pdfHiding"] = Self.pdfHiding(model.event, renderings: base)
        record["classLabels"] = try model.event.courses.compactMap { course -> [String: Any]? in
            guard let text = ClassLabel.text(event: model.event, course: course), let page = model.pageGeometry(of: course) else { return nil }
            let layout = try model.event.layout(of: course)
            let label = ClassLabel.make(text: text, layout: layout, page: page)
            let size = ClassLabel.measure(text)
            let t = page.canonicalToPaper
            return [
                "course": course.id.rawValue,
                "text": text,
                "measure": ["width": Double(size.width), "height": Double(size.height)],
                "page": ["paperSize": [Double(page.paperSize.width), Double(page.paperSize.height)], "printArea": Self.rect(page.printArea),
                         "canonicalToPaper": [t.a, t.b, t.c, t.d, t.tx, t.ty].map(Double.init)],
                "origin": [Double(label.origin.x), Double(label.origin.y)],
                "size": [Double(label.size.width), Double(label.size.height)],
            ]
        }
        try writeJSON(record, to: "\(scene.name).json")
    }

    static func pdfHiding(_ event: Event, renderings: [UnderlayRendering]) -> [String: Any] {
        let scenes = HiddenSymbolScenes(underlays: renderings)
        var courses: [(String, Course)] = []
        if let a = event.course(CourseID("A")) { courses.append(("A", a)) }
        if let ra = event.course(CourseID("RA")) {
            courses.append(("RA", ra))
            if let flat = (try? event.variations(of: ra))?.variations.first.flatMap({ event.flattened(ra, following: $0) }) {
                courses.append(("RA-flattened", flat))
            }
        }
        var found: [String: Any] = [:]
        for (name, course) in courses {
            let painting = scenes.painting(for: course, whitens: true)
            found[name] = [
                "isOverview": course.hasForkingElements,
                "plans": renderings.filter { $0.ocadFile != nil }.reduce(into: [String: Any]()) { $0[$1.underlay.id.rawValue] = plan(scenes.plan(for: course, rendering: $1)) },
                "hiddenEverywhere": scenes.hiddenEverywhere(for: course).reduce(into: [String: Any]()) { $0[$1.key.rawValue] = $1.value.sorted() },
                "painting": ["outside": painting.outside.keys.map(\.rawValue).sorted(), "reduced": painting.reduced.keys.map(\.rawValue).sorted(),
                             "northLines": painting.northLines.keys.map(\.rawValue).sorted()],
            ]
        }
        return found
    }

    func writeDetector() throws {
        let file = try SyntheticMap.ocadFile()
        let rendering = try SyntheticMap.ocadRendering(blend: .insert)
        let detector = NorthLineDetector()
        try writeJSON([
            "northLineSymbols": detector.northLineSymbols(in: file).sorted(),
            "options": NorthLineSymbolChoice.options(for: rendering).map { ["code": $0.code, "description": $0.description, "detected": $0.detected] },
        ], to: "north-line-detector.json")
    }

    static func custom(_ painting: CustomObjectPainting) -> [String: Any] {
        var extents: [String: Any] = [:]
        for tier in LayerTier.allCases {
            let extent = painting.extent(of: tier)
            extents[tier.rawValue] = extent.isNull ? NSNull() : rect(extent)
        }
        return [
            "pieces": painting.pieces.map(piece),
            "extents": extents,
            "substitutedFonts": painting.substitutedFonts.mapValues { $0 },
            "missingGlyphs": painting.missingGlyphs,
        ]
    }

    static func piece(_ piece: CustomObjectPainting.Piece) -> [String: Any] {
        var record: [String: Any] = [
            "object": piece.object.rawValue,
            "color": components(piece.color),
            "tier": piece.layer.tier.rawValue,
            "position": piece.layer.position,
            "bounds": rect(piece.bounds),
        ]
        switch piece.shape {
        case .fill(let path):
            record["kind"] = "fill"
            record["path"] = elements(path)
            record["ink"] = elements(path.normalized(using: .winding))
        case .stroke(let path, let width, let dash):
            record["kind"] = "stroke"
            record["path"] = elements(path)
            record["width"] = Double(width)
            record["dash"] = dash.map(Double.init)
            record["ink"] = elements(Self.stroked(path, width: width, dash: dash, join: .round))
        case .text(let lines, let anchor, let alignmentFactor, let lineSpacing, let rotationDegrees):
            record["kind"] = "text"
            record["anchor"] = [Double(anchor.x), Double(anchor.y)]
            record["alignmentFactor"] = Double(alignmentFactor)
            record["lineSpacing"] = Double(lineSpacing)
            record["rotationDegrees"] = Double(rotationDegrees)
            record["lines"] = lines.map { line -> [String: Any] in
                var ascent: CGFloat = 0, descent: CGFloat = 0, leading: CGFloat = 0
                let width = CTLineGetTypographicBounds(line, &ascent, &descent, &leading)
                let range = CTLineGetStringRange(line)
                let runs = CTLineGetGlyphRuns(line) as? [CTRun] ?? []
                let fonts = runs.compactMap { run -> String? in
                    let attributes = CTRunGetAttributes(run) as NSDictionary
                    guard let font = attributes[kCTFontAttributeName as String] else { return nil }
                    return CTFontCopyPostScriptName(font as! CTFont) as String
                }
                return ["width": Double(width), "ascent": Double(ascent), "descent": Double(descent), "location": range.location, "length": range.length,
                        "fonts": fonts]
            }
        }
        return record
    }

    static let strokingScale: CGFloat = 100

    static func stroked(_ path: CGPath, width: CGFloat, dash: [CGFloat], join: CGLineJoin) -> CGPath {
        var up = CGAffineTransform(scaleX: strokingScale, y: strokingScale)
        var down = up.inverted()
        let large = path.copy(using: &up)!
        let dashed = dash.isEmpty ? large : large.copy(dashingWithPhase: 0, lengths: dash.map { $0 * strokingScale })
        return dashed.copy(strokingWithWidth: width * strokingScale, lineCap: .butt, lineJoin: join, miterLimit: 10).copy(using: &down)!
    }

    static func item(_ item: LayoutItem) -> [String: Any] {
        var shape: [String: Any]
        let ink: CGPath
        switch item.shape {
        case .stroke(let stroke):
            shape = ["kind": "stroke", "path": elements(stroke.path), "width": Double(stroke.width), "dash": stroke.dash.map(Double.init),
                     "clip": stroke.clip.map(elements) ?? NSNull()]
            var stroked = Self.stroked(stroke.path, width: stroke.width, dash: stroke.dash, join: .miter)
            if let clip = stroke.clip { stroked = stroked.intersection(clip, using: .winding) }
            ink = stroked
        case .fill(let path):
            shape = ["kind": "fill", "path": elements(path), "boundingBox": rect(path.boundingBoxOfPath)]
            ink = path.normalized(using: .winding)
        }
        return ["symbol": item.symbol.rawValue, "layer": item.layer.rawValue, "owner": owner(item.owner), "shape": shape, "ink": elements(ink),
                "boundingBox": rect(item.boundingBox)]
    }

    static func owner(_ owner: LayoutOwner) -> [String: Any] {
        switch owner {
        case .control(let id): return ["kind": "control", "courseControl": id.rawValue]
        case .number(let id): return ["kind": "number", "courseControl": id.rawValue]
        case .leg(let from, let to): return ["kind": "leg", "from": from.rawValue, "to": to.rawValue]
        case .special(let id): return ["kind": "special", "special": id.rawValue]
        case .corridorEdge(let id): return ["kind": "corridorEdge", "section": id.rawValue]
        }
    }

    static func plan(_ plan: SymbolHidingPlan) -> [String: Any] {
        ["outsideWhite": plan.outsideWhite.sorted(), "insideWhite": plan.insideWhite.sorted(), "redrawnNorthLines": plan.redrawnNorthLines.sorted(),
         "drawsReducedMapInWhite": plan.drawsReducedMapInWhite]
    }

    static func entry(_ entry: MapSymbolEntry) -> [String: Any] {
        [
            "number": entry.number,
            "code": entry.code,
            "name": entry.name,
            "isHiddenInOcad": entry.isHiddenInOcad,
            "isUsed": entry.isUsed,
            "shape": entry.shape.rawValue,
            "color": entry.color.map { [$0.red, $0.green, $0.blue] } ?? NSNull(),
        ]
    }

    static func components(_ color: CGColor) -> [Double] {
        let converted = color.converted(to: CGColorSpace(name: CGColorSpace.sRGB)!, intent: .relativeColorimetric, options: nil) ?? color
        return (converted.components ?? []).map(Double.init)
    }

    static func rect(_ r: CGRect) -> Any {
        r.isNull ? NSNull() : [Double(r.minX), Double(r.minY), Double(r.width), Double(r.height)]
    }

    static func elements(_ path: CGPath) -> [[String: Any]] {
        var items: [[String: Any]] = []
        path.applyWithBlock { pointer in
            let e = pointer.pointee
            func point(_ index: Int) -> [Double] { [Double(e.points[index].x), Double(e.points[index].y)] }
            switch e.type {
            case .moveToPoint: items.append(["type": "move", "points": [point(0)]])
            case .addLineToPoint: items.append(["type": "line", "points": [point(0)]])
            case .addQuadCurveToPoint: items.append(["type": "quad", "points": [point(0), point(1)]])
            case .addCurveToPoint: items.append(["type": "cubic", "points": [point(0), point(1), point(2)]])
            case .closeSubpath: items.append(["type": "close"])
            @unknown default: break
            }
        }
        return items
    }

    func writeJSON(_ value: Any, to name: String) throws {
        let data = try JSONSerialization.data(withJSONObject: value, options: [.sortedKeys, .prettyPrinted])
        try (data + Data("\n".utf8)).write(to: folder.appendingPathComponent(name))
    }
}
