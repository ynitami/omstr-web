import CoreGraphics
import CourseModel
import CryptoKit
@testable import Export
import Foundation
import XCTest

final class GoldenCoursePDFTests: XCTestCase {
    enum Base: String {
        case image
        case ocadInsert = "ocad-insert"
        case ocadMultiply = "ocad-multiply"
    }

    enum Pages: Equatable {
        case course(String)
        case variations(String, limit: Int)
        case team(index: Int)
    }

    struct Frame {
        var name: String
        var width: Double
        var height: Double
    }

    struct Scene {
        var name: String
        var base: Base
        var bundle: Pages
        var frame = GoldenCoursePDFTests.a4Portrait
        var groups: [String]
        var edit: (inout Event) -> Void = { _ in }
    }

    static let a5Portrait = Frame(name: "a5-portrait", width: 148, height: 210)
    static let a5Landscape = Frame(name: "a5-landscape", width: 210, height: 148)
    static let a4Portrait = Frame(name: "a4-portrait", width: 210, height: 297)
    static let a4Landscape = Frame(name: "a4-landscape", width: 297, height: 210)
    static let a3Portrait = Frame(name: "a3-portrait", width: 297, height: 420)
    static let a3Landscape = Frame(name: "a3-landscape", width: 420, height: 297)
    static let frames = [a5Portrait, a5Landscape, a4Portrait, a4Landscape, a3Portrait, a3Landscape]

    static let pixelsPerMillimetre: CGFloat = 200 / 25.4
    static let mapCentre = CGPoint(x: SyntheticMap.size / 2, y: -SyntheticMap.size / 2)
    static let missingFont = "OmstrNoSuchFont"
    static let japanese = "給水所はこちら"
    static let japaneseClass = "男子 21・女子 21"

    static var scenes: [Scene] {
        var scenes: [Scene] = []
        let bundles: [(String, Pages)] = [
            ("course-A", .course("A")), ("overview-RA", .course("RA")), ("variations-RA", .variations("RA", limit: 2)), ("team-1", .team(index: 0)),
        ]
        for base in [Base.image, .ocadInsert, .ocadMultiply] {
            for (kind, bundle) in bundles {
                scenes.append(Scene(name: "unmasked-\(base.rawValue)-\(kind)", base: base, bundle: bundle, groups: ["unmasked-\(base.rawValue)-\(kind)"]))
            }
        }
        scenes.append(Scene(name: "masked-window-100-ocad-insert", base: .ocadInsert, bundle: .course("A"), groups: ["masked"]) { mask(&$0, "A", .window, 100) })
        scenes.append(Scene(name: "masked-window-50-ocad-insert", base: .ocadInsert, bundle: .course("A"), groups: ["masked"]) { mask(&$0, "A", .window, 50) })
        scenes.append(Scene(name: "masked-corridor-50-image", base: .image, bundle: .course("A"), groups: ["masked"]) { mask(&$0, "A", .corridor, 50) })
        scenes.append(Scene(name: "masked-variations-RA", base: .ocadInsert, bundle: .variations("RA", limit: 2), groups: ["masked"]) { mask(&$0, "RA", .window, 100) })
        scenes.append(Scene(name: "before-hiding-corridor-50-ocad-multiply", base: .ocadMultiply, bundle: .course("A"), groups: ["before-hiding"]) {
            mask(&$0, "A", .corridor, 50)
        })
        let hidden: [(String, [String], [String], WhiteContent)] = [
            ("hide-everywhere", ["505.0"], [], .white),
            ("hide-in-white", [], ["505.0", "403.0"], .white),
            ("hide-reduced-map", ["601.2"], ["505.0"], .mapWithoutHiddenSymbols),
            ("hide-north-lines", [], ["601.0", "601.1"], .white),
        ]
        for (name, everywhere, inWhite, content) in hidden {
            scenes.append(Scene(name: name, base: .ocadInsert, bundle: .course("A"), groups: ["symbol-hiding"]) {
                hide(&$0, everywhere: everywhere, inWhite: inWhite, content: content)
            })
        }
        scenes.append(Scene(name: "circles-A", base: .ocadInsert, bundle: .course("A"), groups: ["whole-map-in-circles"]) { circles(&$0, "A", white: nil) })
        scenes.append(Scene(name: "circles-white-A", base: .ocadInsert, bundle: .course("A"), groups: ["whole-map-in-circles"]) {
            circles(&$0, "A", white: .mapWithoutHiddenSymbols)
        })
        scenes.append(Scene(name: "circles-overview-RA", base: .ocadInsert, bundle: .course("RA"), groups: ["whole-map-in-circles"]) { circles(&$0, "RA", white: nil) })
        scenes.append(Scene(name: "custom-ocad-insert", base: .ocadInsert, bundle: .course("A"), groups: ["custom"], edit: addCustomObjects))
        scenes.append(Scene(name: "custom-image", base: .image, bundle: .course("A"), groups: ["custom"], edit: addCustomObjects))
        scenes.append(Scene(name: "label-japanese", base: .ocadInsert, bundle: .course("A"), groups: ["japanese-label"]) { event in
            event.classes[0].name = japaneseClass
        })
        for frame in frames {
            scenes.append(Scene(name: "frame-\(frame.name)", base: .ocadInsert, bundle: .course("A"), frame: frame, groups: ["frame-\(frame.name)"]))
        }
        scenes.append(Scene(name: "print-scale-4000", base: .ocadInsert, bundle: .course("A"), groups: ["print-scale"]) { event in
            let index = event.courses.firstIndex { $0.name == "A" }!
            event.courses[index].printScale = 4000
        })
        scenes.append(Scene(name: "symbol-size-150", base: .ocadInsert, bundle: .course("A"), groups: ["symbol-size"]) { event in
            let index = event.courses.firstIndex { $0.name == "A" }!
            event.courses[index].symbolSizePercent = 150
        })
        let drawn: [(String, DrawnNorthLineExtent, PurpleSide, NorthAngleReference, Double)] = [
            ("drawn-whole-below-map-up", .wholeMap, .belowPurple, .mapUp, 0),
            ("drawn-white-above-map-up", .whiteArea, .abovePurple, .mapUp, 12),
            ("drawn-whole-above-true-north", .wholeMap, .abovePurple, .trueNorth, -7),
            ("drawn-white-below-true-north", .whiteArea, .belowPurple, .trueNorth, 30),
        ]
        for (name, extent, side, reference, angle) in drawn {
            scenes.append(Scene(name: name, base: .image, bundle: .course("A"), groups: ["drawn-north-lines"]) {
                drawNorthLines(&$0, extent: extent, side: side, reference: reference, angle: angle)
            })
        }
        scenes.append(Scene(name: "omit-north-lines-ocad-insert", base: .ocadInsert, bundle: .course("A"), groups: ["north-line-omission"]) { event in
            drawNorthLines(&event, extent: .wholeMap, side: .abovePurple, reference: .mapUp, angle: 0)
            let index = event.courses.firstIndex { $0.name == "A" }!
            event.courses[index].omitsNorthLines = true
        })
        scenes.append(Scene(name: "keep-north-lines-ocad-insert", base: .ocadInsert, bundle: .course("A"), groups: ["north-line-omission"]) { event in
            drawNorthLines(&event, extent: .wholeMap, side: .abovePurple, reference: .mapUp, angle: 0)
        })
        return scenes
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

    static func circles(_ event: inout Event, _ name: String, white: WhiteContent?) {
        let index = event.courses.firstIndex { $0.name == name }!
        event.courses[index].symbolHiding = [UnderlaySymbolHiding(underlay: UnderlayID("synthetic-ocad"), hiddenEverywhere: ["403.0"])]
        event.courses[index].drawsWholeMapInCircles = true
        if let white {
            let tops = event.courses[index].elements.compactMap { $0.control?.id }
            let overControl31 = MaskEdit(operation: .addWhite, shape: .circle(center: MapPoint(x: 40, y: -20), radius: 6))
            event.courses[index].mask = CourseMask(sections: [MaskSection.sizedLikeTheRecordedPictures(first: tops[1], last: tops[2], style: .window)],
                                                   edits: [overControl31], whiteContent: white)
        }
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
        let below = CustomColorID("below"), between = CustomColorID("between"), above = CustomColorID("above"), text = CustomColorID("text")
        custom.colors = [
            CustomColor(id: below, name: "下の青", rgb: RGBColor(red: 0, green: 0, blue: 1), layer: LayerOrder(tier: .belowUnderlay, position: 0)),
            CustomColor(id: between, name: "帯の間の水色", rgb: RGBColor(red: 0, green: 0.9, blue: 0.9), layer: LayerOrder(tier: .betweenUnderlayBands, position: 0)),
            CustomColor(id: above, name: "上の赤", rgb: RGBColor(red: 1, green: 0, blue: 0), layer: LayerOrder(tier: .aboveUnderlayBelowUpperPurple, position: 0)),
            CustomColor(id: text, name: "文字の緑", rgb: RGBColor(red: 0, green: 0.4, blue: 0), layer: LayerOrder(tier: .top, position: 0)),
        ]
        custom.symbols = [
            CustomSymbol(id: CustomSymbolID("area"), name: "面", kind: .area(fill: below, border: nil, borderWidth: 0)),
            CustomSymbol(id: CustomSymbolID("band"), name: "帯の間の線", kind: .line(color: between, width: 1, dash: .solid)),
            CustomSymbol(id: CustomSymbolID("line"), name: "線", kind: .line(color: above, width: 1, dash: .solid)),
            CustomSymbol(id: CustomSymbolID("text"), name: "文字", kind: .text(color: text, fontName: missingFont, size: 4, bold: false, italic: false)),
        ]
        custom.objects = [
            CustomObject(id: CustomObjectID("area"), symbol: CustomSymbolID("area"),
                         geometry: .path([MapPoint(x: 5, y: -50), MapPoint(x: 28, y: -50), MapPoint(x: 28, y: -40), MapPoint(x: 5, y: -40)], closed: true)),
            CustomObject(id: CustomObjectID("band"), symbol: CustomSymbolID("band"), geometry: .path([MapPoint(x: 5, y: -90), MapPoint(x: 55, y: -90)], closed: false)),
            CustomObject(id: CustomObjectID("line"), symbol: CustomSymbolID("line"), geometry: .path([MapPoint(x: 5, y: -60), MapPoint(x: 55, y: -60)], closed: false)),
            CustomObject(id: CustomObjectID("text"), symbol: CustomSymbolID("text"), geometry: .point(MapPoint(x: 8, y: -78)), text: CustomText(string: japanese)),
            CustomObject(id: CustomObjectID("other-course"), symbol: CustomSymbolID("line"),
                         geometry: .path([MapPoint(x: 5, y: -105), MapPoint(x: 55, y: -105)], closed: false), courses: [CourseID("RA")]),
        ]
        event.custom = custom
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

    static func rendering(_ base: Base) throws -> UnderlayRendering {
        switch base {
        case .image: return SyntheticMap.imageRendering()
        case .ocadInsert: return try SyntheticMap.ocadRendering(blend: .insert)
        case .ocadMultiply: return try SyntheticMap.ocadRendering(blend: .multiply)
        }
    }

    static func underlayBytes(_ base: Base) throws -> (name: String, data: Data) {
        switch base {
        case .image:
            let url = FileManager.default.temporaryDirectory.appendingPathComponent("golden-course-pdf-\(UUID().uuidString).png")
            defer { try? FileManager.default.removeItem(at: url) }
            try PDFRaster.writePNG(SyntheticMap.image(), to: url)
            return ("synthetic.png", try Data(contentsOf: url))
        case .ocadInsert, .ocadMultiply:
            return ("synthetic.ocd", SyntheticProject.mapBytes())
        }
    }

    static func framed(_ event: inout Event, _ frame: Frame) {
        for index in event.courses.indices {
            let scale = Double(event.mapScale) / Double(event.courses[index].printScale)
            let width = frame.width / scale, height = frame.height / scale
            event.courses[index].printArea = MapRect(minX: mapCentre.x - width / 2, minY: mapCentre.y - height / 2,
                                                     maxX: mapCentre.x + width / 2, maxY: mapCentre.y + height / 2)
        }
    }

    static func sheets(_ event: Event, _ bundle: Pages, relay: CompetitionClassID) throws -> [MapSheet] {
        switch bundle {
        case .course(let name):
            return [try MapSheets.course(event, try XCTUnwrap(event.course(CourseID(name))))]
        case .variations(let name, let limit):
            return Array(try MapSheets.variations(event, try XCTUnwrap(event.course(CourseID(name)))).sheets.prefix(limit))
        case .team(let index):
            let team = event.teams(of: relay)[index]
            return try MapSheets.teamLegs(event, relay).pages.filter { $0.team.id == team.id }.map(\.sheet)
        }
    }

    static func bundleRecord(_ bundle: Pages) -> [String: Any] {
        switch bundle {
        case .course(let name): return ["kind": "course", "course": name]
        case .variations(let name, let limit): return ["kind": "variations", "course": name, "limit": limit]
        case .team(let index): return ["kind": "team", "class": "relay", "team": index]
        }
    }

    var folder: URL!

    func testGoldenWriteCoursePDF() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        folder = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("course-pdf", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        XCTAssertEqual(try SyntheticMap.ocadRendering(blend: .insert).northLineCodes, ["601.0", "601.1"])
        XCTAssertTrue(Set(SyntheticMap.colors.map { $0.number }).isSuperset(of: [50, 51]))
        var names: [String] = []
        var groups: [String: [String]] = [:]
        for scene in Self.scenes {
            try write(scene)
            names.append(scene.name)
            for group in scene.groups { groups[group, default: []].append(scene.name) }
        }
        try writeJSON(["scenes": names, "groups": groups, "pixelsPerMillimetre": Double(Self.pixelsPerMillimetre)], to: folder.appendingPathComponent("scenes.json"))
    }

    func write(_ scene: Scene) throws {
        let rendering = try Self.rendering(scene.base)
        var project = SyntheticProject.make(underlay: rendering.underlay)
        scene.edit(&project.event)
        Self.framed(&project.event, scene.frame)
        let event = try Self.deterministic(project.event)
        XCTAssertTrue(event.courses.allSatisfy { $0.descriptionPlacement == nil }, scene.name)

        let sceneFolder = folder.appendingPathComponent(scene.name, isDirectory: true)
        try FileManager.default.createDirectory(at: sceneFolder, withIntermediateDirectories: true)
        try (ProjectFormat.encode(event) + Data("\n".utf8)).write(to: sceneFolder.appendingPathComponent("project.json"))
        let underlay = try Self.underlayBytes(scene.base)
        try underlay.data.write(to: sceneFolder.appendingPathComponent(underlay.name))

        let sheets = try Self.sheets(event, scene.bundle, relay: project.relayID)
        XCTAssertFalse(sheets.isEmpty, scene.name)
        let pdf = sceneFolder.appendingPathComponent("swift.pdf")
        try CoursePDF.write(sheets: sheets, event: event, underlays: [rendering], title: scene.name, to: pdf)

        let geometries = CoursePDF.pageGeometries(event: event, sheets: sheets)
        let background = LabelBackground(underlays: [rendering])
        let document = try XCTUnwrap(CGPDFDocument(pdf as CFURL))
        XCTAssertEqual(document.numberOfPages, sheets.count, scene.name)
        var pages: [[String: Any]] = []
        for (index, (sheet, geometry)) in zip(sheets, geometries).enumerated() {
            try checkFrame(scene, geometry, sheet: sheet, event: event)
            let printed = PrintedPage(sheet: sheet, event: event, geometry: geometry, background: background)
            let page = try XCTUnwrap(document.page(at: index + 1))
            let image = PDFRaster.image(of: page, pixelsPerMillimetre: Self.pixelsPerMillimetre)
            let png = "swift-\(index + 1).png"
            try PDFRaster.writePNG(image, to: sceneFolder.appendingPathComponent(png))
            pages.append(pageRecord(sheet: sheet, geometry: geometry, printed: printed, page: page, png: png))
        }
        try writeJSON([
            "scene": scene.name,
            "underlay": ["kind": scene.base.rawValue, "file": underlay.name, "sha256": Self.sha256(underlay.data)],
            "bundle": Self.bundleRecord(scene.bundle),
            "frame": ["name": scene.frame.name, "width": scene.frame.width, "height": scene.frame.height],
            "groups": scene.groups,
            "pages": pages,
        ], to: folder.appendingPathComponent("\(scene.name).json"))
    }

    func checkFrame(_ scene: Scene, _ geometry: PageGeometry, sheet: MapSheet, event: Event) throws {
        let course = try XCTUnwrap(event.course(sheet.layout.course.id))
        let area = try XCTUnwrap(course.printArea).cgRect
        let printed = geometry.printArea
        for (found, expected) in [(printed.minX, area.minX), (printed.minY, area.minY), (printed.maxX, area.maxX), (printed.maxY, area.maxY)] {
            XCTAssertEqual(Double(found), Double(expected), accuracy: 1e-9, scene.name)
        }
        let paper = geometry.paperSize
        if scene.frame.name.hasPrefix("a5") {
            XCTAssertEqual(Double(paper.width), 210, accuracy: 1e-9, scene.name)
            XCTAssertEqual(Double(paper.height), 297, accuracy: 1e-9, scene.name)
        } else {
            XCTAssertEqual(Double(paper.width), scene.frame.width, accuracy: 1e-9, scene.name)
            XCTAssertEqual(Double(paper.height), scene.frame.height, accuracy: 1e-9, scene.name)
        }
    }

    func pageRecord(sheet: MapSheet, geometry: PageGeometry, printed: PrintedPage, page: CGPDFPage, png: String) -> [String: Any] {
        let toPaper = geometry.canonicalToPaper
        let box = page.getBoxRect(.mediaBox)
        let discs = sheet.layout.items.compactMap { item -> [String: Any]? in
            guard let disc = item.disc else { return nil }
            let centre = disc.center.applying(toPaper)
            return ["owner": Self.owner(item.owner), "centre": [Double(centre.x), Double(centre.y)],
                    "radius": Double(disc.radius * geometry.paperPerCanonical)]
        }
        let numbers = sheet.layout.items.compactMap { item -> [String: Any]? in
            guard case .number = item.owner else { return nil }
            return ["owner": Self.owner(item.owner), "box": Self.rect(item.boundingBox.applying(toPaper))]
        }
        var record: [String: Any] = [
            "title": sheet.title,
            "mediaBox": Self.rect(box),
            "paperSize": [Double(geometry.paperSize.width), Double(geometry.paperSize.height)],
            "printArea": Self.rect(geometry.printArea),
            "printAreaOnPaper": Self.rect(geometry.printArea.applying(toPaper)),
            "canonicalToPaper": [toPaper.a, toPaper.b, toPaper.c, toPaper.d, toPaper.tx, toPaper.ty].map(Double.init),
            "paperPerCanonical": Double(geometry.paperPerCanonical),
            "discs": discs,
            "numbers": numbers,
            "fonts": Self.fonts(of: page),
            "png": png,
        ]
        if let label = printed.label {
            record["label"] = ["text": label.text, "origin": [Double(label.origin.x), Double(label.origin.y)],
                               "size": [Double(label.size.width), Double(label.size.height)]]
        }
        return record
    }

    static func owner(_ owner: LayoutOwner) -> String {
        switch owner {
        case .control(let id): return "control \(id.rawValue)"
        case .number(let id): return "number \(id.rawValue)"
        case .leg(let from, let to): return "leg \(from.rawValue) \(to.rawValue)"
        case .special(let id): return "special \(id.rawValue)"
        case .corridorEdge(let id): return "corridor-edge \(id.rawValue)"
        }
    }

    static func fonts(of page: CGPDFPage) -> [String] {
        guard let dictionary = page.dictionary else { return [] }
        var names = Set<String>()
        func collect(_ resources: CGPDFDictionaryRef, depth: Int) {
            var fonts: CGPDFDictionaryRef?
            if CGPDFDictionaryGetDictionary(resources, "Font", &fonts), let fonts {
                CGPDFDictionaryApplyBlock(fonts, { _, value, _ in
                    var font: CGPDFDictionaryRef?
                    var name: UnsafePointer<CChar>?
                    if CGPDFObjectGetValue(value, .dictionary, &font), let font, CGPDFDictionaryGetName(font, "BaseFont", &name), let name {
                        names.insert(String(cString: name))
                    }
                    return true
                }, nil)
            }
            guard depth < 4 else { return }
            var objects: CGPDFDictionaryRef?
            if CGPDFDictionaryGetDictionary(resources, "XObject", &objects), let objects {
                CGPDFDictionaryApplyBlock(objects, { _, value, _ in
                    var stream: CGPDFStreamRef?
                    if CGPDFObjectGetValue(value, .stream, &stream), let stream, let inner = CGPDFStreamGetDictionary(stream) {
                        var nested: CGPDFDictionaryRef?
                        if CGPDFDictionaryGetDictionary(inner, "Resources", &nested), let nested { collect(nested, depth: depth + 1) }
                    }
                    return true
                }, nil)
            }
        }
        var resources: CGPDFDictionaryRef?
        if CGPDFDictionaryGetDictionary(dictionary, "Resources", &resources), let resources { collect(resources, depth: 0) }
        return names.sorted()
    }

    static func sha256(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    static func rect(_ rect: CGRect) -> [Double] {
        [Double(rect.minX), Double(rect.minY), Double(rect.width), Double(rect.height)]
    }

    func writeJSON(_ object: [String: Any], to url: URL) throws {
        let data = try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
        try (data + Data("\n".utf8)).write(to: url)
    }
}
