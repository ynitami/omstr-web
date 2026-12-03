import CoreGraphics
import Foundation
import Geometry
import Symbology
import XCTest
@testable import CourseModel

final class GoldenSheetLayoutTests: XCTestCase {
    func testGoldenWriteSheetLayouts() throws {
        let root = try GoldenCourseLayouts.folder("sheet-layout")
        var widths = GoldenNumberWidths()
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        try encoder.encode(GoldenSheetLayouts.windows(&widths)).write(to: root.appendingPathComponent("windows.json"))
        try encoder.encode(GoldenSheetLayouts.splitRanges(&widths)).write(to: root.appendingPathComponent("split-ranges.json"))
        try encoder.encode(GoldenSheetLayouts.overviews()).write(to: root.appendingPathComponent("overviews.json"))
        try encoder.encode(GoldenSheetLayouts.printPages(&widths)).write(to: root.appendingPathComponent("print-pages.json"))
        try encoder.encode(widths.record()).write(to: root.appendingPathComponent("number-widths.json"))
    }
}

struct GoldenNumberWidths {
    var texts: [String: Set<Double>] = [:]

    mutating func add(_ layout: CourseLayout) {
        for number in layout.numbers {
            texts[number.text, default: []].insert(number.digitHeight)
        }
    }

    func record() -> GoldenJSON {
        .object(["strings": .array(texts.keys.sorted().flatMap { text in
            texts[text]!.sorted().map { digitHeight in
                GoldenJSON.object([
                    "text": .string(text),
                    "digitHeight": .double(digitHeight),
                    "width": .double(Double(NumberGlyphs.size(of: text, digitHeight: CGFloat(digitHeight)).width)),
                    "box": .rect(NumberGlyphs.path(text, digitHeight: CGFloat(digitHeight), center: .zero).boundingBoxOfPath),
                ])
            }
        })])
    }
}

struct GoldenSheetScene {
    var name: String
    var event: Event
    var input: GoldenJSON
}

enum GoldenSheetLayouts {
    static func written(_ name: String, _ event: Event) throws -> GoldenSheetScene {
        let renamed = renumbered(event)
        let envelope = try JSONDecoder().decode(GoldenJSON.self, from: try ProjectFormat.encode(renamed))
        return GoldenSheetScene(name: name, event: renamed, input: .object(["event": envelope]))
    }

    static func referenced(_ name: String, _ event: Event) -> GoldenSheetScene {
        GoldenSheetScene(name: name, event: event, input: .object(["layoutScene": .string(name)]))
    }

    static func renumbered(_ event: Event) -> Event {
        var event = event
        for c in event.courses.indices {
            for k in event.courses[c].legs.indices { event.courses[c].legs[k].id = LegID("leg-\(k)") }
            if var mask = event.courses[c].mask {
                for k in mask.sections.indices { mask.sections[k].id = MaskSectionID("section-\(k)") }
                for k in mask.edits.indices { mask.edits[k].id = MaskEditID("edit-\(k)") }
                event.courses[c].mask = mask
            }
        }
        for k in event.specialSymbols.indices { event.specialSymbols[k].id = SpecialSymbolID("special-\(k)") }
        var windowCount = 0
        for s in event.sheets.indices {
            event.sheets[s].id = SheetID("sheet-\(s)")
            for w in event.sheets[s].windows.indices {
                event.sheets[s].windows[w].id = SheetWindowID("window-\(windowCount)")
                windowCount += 1
            }
        }
        return event
    }

    static func sheet(_ name: String, paper: SheetPaper, _ windows: [SheetWindow]) -> PrintSheet {
        PrintSheet(name: name, paper: paper, windows: windows)
    }

    static func emptyEvents() -> [(String, Event)] {
        let course = CourseID("course-empty")
        let windows = [
            SheetWindow(course: course, shape: .circle, paperCenter: PaperPoint(x: 80, y: 90)),
            SheetWindow(course: course, shape: .rectangle, paperCenter: PaperPoint(x: 200, y: 110), rotationDegrees: 30),
        ]
        var map = Event(name: "Empty with map", mapScale: 10000)
        var underlay = Underlay(id: UnderlayID("underlay-map"), kind: .ocad, relativePath: "map.ocd")
        underlay.extent = MapRect(minX: 0, minY: -200, maxX: 300, maxY: 0)
        underlay.toReference = AffineTransform2D(CGAffineTransform(translationX: 10, y: 0))
        map.underlays = [underlay]
        map.referenceUnderlayID = underlay.id
        map.courses = [Course(id: course, name: "空", printScale: 15000)]
        map.sheets = [sheet("空のコース", paper: .a4Landscape, windows)]

        var area = Event(name: "Empty with print area", mapScale: 10000)
        var areaCourse = Course(id: course, name: "空", printScale: 10000)
        areaCourse.printArea = MapRect(minX: 20, minY: -150, maxX: 180, maxY: -30)
        area.courses = [areaCourse]
        area.sheets = [sheet("空のコース", paper: .a4Landscape, windows)]

        var nothing = Event(name: "Empty", mapScale: 10000)
        nothing.courses = [Course(id: course, name: "空", printScale: 10000)]
        nothing.sheets = [sheet("空のコース", paper: .a4Landscape, windows)]
        return [("empty/map", map), ("empty/print-area", area), ("empty/nothing", nothing)]
    }

    static func windowScenes() throws -> [GoldenSheetScene] {
        var scenes = [referenced("sample", SampleProject.event)]
        let turn = SheetSubject.course
        var turning = SheetSubject.event()
        let degrees: [Double] = [0, 30, 45, 90, 135]
        turning.sheets = [
            sheet("回す円", paper: .a4Landscape, degrees.enumerated().map { index, value in
                SheetWindow(course: turn, shape: .circle, paperCenter: PaperPoint(x: 50 + 45 * Double(index), y: 100), rotationDegrees: value)
            }),
            sheet("回す四角", paper: SheetPaper(size: .a3, orientation: .landscape), degrees.enumerated().map { index, value in
                SheetWindow(course: turn, shape: .rectangle, paperCenter: PaperPoint(x: 60 + 70 * Double(index), y: 140), rotationDegrees: value)
            }),
            sheet("手で決めた枠", paper: SheetPaper(size: .a4, orientation: .portrait), [
                SheetWindow(course: turn, shape: .circle, paperCenter: PaperPoint(x: 60, y: 60), rotationDegrees: 30,
                            manualFrame: ManualWindowFrame(mapCenter: MapPoint(x: 30, y: -30), width: 64, height: 64)),
                SheetWindow(course: turn, shape: .rectangle, paperCenter: PaperPoint(x: 120, y: 160), rotationDegrees: 135,
                            manualFrame: ManualWindowFrame(mapCenter: MapPoint(x: 35, y: -35), width: 90, height: 70)),
                SheetWindow(course: turn, shape: .rectangle, paperCenter: PaperPoint(x: 100, y: 250), rotationDegrees: 0,
                            manualFrame: ManualWindowFrame(mapCenter: MapPoint(x: 20, y: -20), width: 20, height: 20)),
            ]),
        ]
        scenes.append(try written("sheet-subject", turning))

        var far = SheetSubject.event(farSpecial: true)
        far.sheets = [sheet("遠い特設記号", paper: .a4Landscape, [
            SheetWindow(course: turn, shape: .rectangle, paperCenter: PaperPoint(x: 100, y: 100), rotationDegrees: 45),
            SheetWindow(course: turn, shape: .circle, paperCenter: PaperPoint(x: 200, y: 100)),
        ])]
        scenes.append(try written("sheet-subject/far-special", far))

        for (name, subject) in [("split/line", SplitSubject.line), ("split/line-corridor", corridorLine())] {
            var event = subject.event
            let course = subject.course.id
            event.sheets = [sheet("分割範囲", paper: SheetPaper(size: .a3, orientation: .landscape), [
                SheetWindow(course: course, shape: .circle, paperCenter: PaperPoint(x: 80, y: 80)),
                SheetWindow(course: course, shape: .circle, paperCenter: PaperPoint(x: 200, y: 80), range: .first),
                SheetWindow(course: course, shape: .rectangle, paperCenter: PaperPoint(x: 320, y: 80), rotationDegrees: 90,
                            range: SplitRangeReference(after: SplitSubject.id(2))),
                SheetWindow(course: course, shape: .circle, paperCenter: PaperPoint(x: 120, y: 220), rotationDegrees: 135,
                            range: SplitRangeReference(after: SplitSubject.id(4))),
                SheetWindow(course: course, shape: .rectangle, paperCenter: PaperPoint(x: 280, y: 220),
                            range: SplitRangeReference(after: SplitSubject.id(3))),
            ])]
            scenes.append(try written(name, event))
        }

        for (name, event) in emptyEvents() {
            scenes.append(try written(name, event))
        }
        return scenes
    }

    static func corridorLine() -> SplitSubject {
        var subject = SplitSubject.line
        subject.course.mask = CourseMask(sections: [MaskSection(first: SplitSubject.id(1), last: SplitSubject.id(3), style: .corridor,
                                                                width: MapLength(2, .mapMillimetres))])
        subject.commit()
        return subject
    }

    static func windows(_ widths: inout GoldenNumberWidths) throws -> GoldenJSON {
        let scenes = try windowScenes().map { scene -> GoldenJSON in
            var fields: [String: GoldenJSON] = ["name": .string(scene.name)]
            if case .object(let input) = scene.input { fields.merge(input) { first, _ in first } }
            fields["sheets"] = .array(try scene.event.sheets.map { sheet in
                .object([
                    "sheet": .string(sheet.id.rawValue),
                    "windows": .array(try scene.event.windowLayouts(of: sheet).map { try window($0, &widths) }),
                ])
            })
            return .object(fields)
        }
        return .object(["scenes": .array(scenes)])
    }

    static func window(_ found: SheetWindowLayout, _ widths: inout GoldenNumberWidths) throws -> GoldenJSON {
        if let rotated = found.rotatedLayout { widths.add(rotated) }
        let outline: GoldenJSON
        switch found.outline {
        case .circle(let center, let radius):
            outline = .object(["kind": .string("circle"), "center": .point(center), "radius": .double(Double(radius))])
        case .rectangle(let rect):
            outline = .object(["kind": .string("rectangle"), "rect": .rect(rect)])
        }
        return .object([
            "window": try .of(found.window),
            "number": .int(found.number),
            "course": .string(found.course.id.rawValue),
            "paperSize": size(found.paperSize),
            "drawsCourse": .bool(found.drawsCourse),
            "mapCenter": .array([.double(found.mapCenter.x), .double(found.mapCenter.y)]),
            "size": size(found.size),
            "fittedSize": found.fittedSize.map(size) ?? .null,
            "symbolsFit": .bool(found.symbolsFit),
            "paperFromMap": transform(found.paperFromMap),
            "paperFromRotatedMap": transform(found.paperFromRotatedMap),
            "enclosureOffset": .array([.double(Double(found.enclosureOffset.dx)), .double(Double(found.enclosureOffset.dy))]),
            "range": found.range.map(range) ?? .null,
            "outline": outline,
            "outlinePath": .pathElements(found.outline.path),
            "badgeCenter": .object([
                "plain": .point(found.badgeCenter(drawsCutLines: false)),
                "cutLines": .point(found.badgeCenter(drawsCutLines: true)),
            ]),
            "rotatedLayout": found.rotatedLayout.map { layout($0) } ?? .null,
            "maskCourseElements": .array(found.maskCourse.courseControls.map { .string($0.id.rawValue) }),
            "maskSections": .array((found.maskCourse.mask?.sections ?? []).map(section)),
            "splitDrawing": found.splitDrawing.map(drawing) ?? .null,
        ])
    }

    static func size(_ value: CGSize) -> GoldenJSON { .array([.double(Double(value.width)), .double(Double(value.height))]) }

    static func transform(_ t: CGAffineTransform) -> GoldenJSON {
        .array([t.a, t.b, t.c, t.d, t.tx, t.ty].map { .double(Double($0)) })
    }

    static func optionalRect(_ rect: CGRect?) -> GoldenJSON {
        guard let rect, !rect.isNull, !rect.isInfinite else { return .null }
        return .rect(rect)
    }

    static func range(_ range: SplitRange) -> GoldenJSON {
        .object([
            "number": .int(range.number),
            "after": range.reference.after.map { .string($0.rawValue) } ?? .null,
            "bounds": .array([.int(range.bounds.lowerBound), .int(range.bounds.upperBound)]),
        ])
    }

    static func section(_ section: MaskSection) -> GoldenJSON {
        .object(["section": .string(section.id.rawValue), "first": .string(section.first.rawValue), "last": .string(section.last.rawValue)])
    }

    static func mark(_ mark: SplitPointMark?) -> GoldenJSON {
        switch mark {
        case nil: return .null
        case .start: return .string("start")
        case .mapExchange: return .string("mapExchange")
        case .plainCircle: return .string("plainCircle")
        }
    }

    static func drawing(_ drawing: SplitRangeDrawing) -> GoldenJSON {
        .object([
            "points": .array(drawing.points.keys.sorted { $0.rawValue < $1.rawValue }.map { id in
                let point = drawing.points[id]!
                return .object(["courseControl": .string(id.rawValue), "mark": mark(point.mark), "heading": point.heading.map { .string($0.rawValue) } ?? .null])
            }),
            "numberTexts": texts(drawing.numberTexts),
            "numberCenters": .array(drawing.numberCenters.keys.sorted { $0.rawValue < $1.rawValue }.map { id in
                .object(["courseControl": .string(id.rawValue), "center": .point(drawing.numberCenters[id]!)])
            }),
        ])
    }

    static func texts(_ texts: [CourseControlID: String]) -> GoldenJSON {
        .array(texts.keys.sorted { $0.rawValue < $1.rawValue }.map { id in
            .object(["courseControl": .string(id.rawValue), "text": .string(texts[id]!)])
        })
    }

    static func layoutItem(_ item: LayoutItem) -> GoldenJSON {
        guard case .object(var fields) = GoldenCourseLayouts.item(item) else { return .null }
        fields["isSpecial"] = .bool(item.isSpecial)
        fields["boundingBox"] = optionalRect(item.boundingBox)
        return .object(fields)
    }

    static func boxOnly(_ item: LayoutItem) -> GoldenJSON {
        .object([
            "symbol": .string(item.symbol.rawValue),
            "owner": GoldenCourseLayouts.owner(item.owner),
            "isSpecial": .bool(item.isSpecial),
            "boundingBox": optionalRect(item.boundingBox),
        ])
    }

    static func layout(_ layout: CourseLayout) -> GoldenJSON {
        .object([
            "items": .array(layout.items.map(layoutItem)),
            "pickOnlyItems": .array(layout.pickOnlyItems.map(layoutItem)),
            "numbers": .array(layout.numbers.map { number in
                .object([
                    "courseControl": .string(number.courseControl.rawValue),
                    "text": .string(number.text),
                    "center": .array([.double(number.center.x), .double(number.center.y)]),
                    "digitHeight": .double(number.digitHeight),
                ])
            }),
        ])
    }

    struct SplitScene {
        var name: String
        var subject: SplitSubject
        var frame: CGRect
    }

    static func splitScenes() -> [SplitScene] {
        let lineFrame = CGRect(x: -20, y: -40, width: 280, height: 120)
        let whiteFrame = CGRect(x: -20, y: -60, width: 300, height: 120)
        var scenes = [SplitScene(name: "line", subject: SplitSubject.line, frame: lineFrame)]

        var swapped = SplitSubject.line
        swapped.update(4) { $0.split?.numbering = .continuing }
        swapped.update(2) { $0.split?.numbering = .restarting }
        scenes.append(SplitScene(name: "line/restart-swapped", subject: swapped, frame: lineFrame))

        scenes.append(SplitScene(name: "line/corridor-narrow", subject: corridorLine(), frame: lineFrame))

        var across = SplitSubject.line
        across.course.mask = CourseMask(sections: [MaskSection(first: SplitSubject.id(0), last: SplitSubject.id(6), style: .corridor)])
        across.commit()
        scenes.append(SplitScene(name: "line/corridor-across", subject: across, frame: lineFrame))

        var twice = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("32", .control, 80, 0), ("33", .control, 120, 0), ("34", .control, 160, 0),
                                  ("F", .finish, 200, 0)], visits: ["S", "31", "32", "31", "33", "31", "34", "F"])
        twice.split(4)
        scenes.append(SplitScene(name: "twice", subject: twice, frame: lineFrame))

        var onTheMark = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("32", .control, 80, 0), ("F", .finish, 120, 0)],
                                     visits: ["S", "31", "32", "31", "F"])
        onTheMark.split(1)
        scenes.append(SplitScene(name: "on-the-mark", subject: onTheMark, frame: lineFrame))

        var offsets = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("32", .control, 80, 0), ("33", .control, 100, 30), ("F", .finish, 140, 30)],
                                   visits: ["S", "31", "32", "33", "31", "F"])
        offsets.update(3) { $0.numberOffset = MapPoint(x: -6, y: 4) }
        offsets.split(2)
        scenes.append(SplitScene(name: "offsets", subject: offsets, frame: lineFrame))
        var revisitOffset = offsets
        revisitOffset.update(4) { $0.numberOffset = MapPoint(x: 5, y: -5) }
        scenes.append(SplitScene(name: "offsets/revisit", subject: revisitOffset, frame: lineFrame))

        for (kindName, kind) in [("start", ControlKind.start), ("map-issue", .mapIssue)] {
            var subject = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("K", kind, 80, 0), ("32", .control, 80, 40), ("F", .finish, 120, 40)])
            subject.split(2)
            scenes.append(SplitScene(name: "mid-\(kindName)", subject: subject, frame: lineFrame))
        }

        var finish = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("F2", .finish, 80, 0), ("32", .control, 120, 0), ("F", .finish, 160, 0)])
        finish.split(2)
        scenes.append(SplitScene(name: "mid-finish", subject: finish, frame: lineFrame))

        var crowded = SplitSubject([("S", .start, 0, 0), ("31", .control, 40, 0), ("32", .control, 80, 40), ("33", .control, 44, 3), ("F", .finish, 80, 80)])
        crowded.split(2)
        scenes.append(SplitScene(name: "crowded", subject: crowded, frame: CGRect(x: -20, y: -20, width: 120, height: 120)))

        var unbroken = SplitSubject([("S", .start, 0, 0), ("31", .control, 100, 0), ("32", .control, 100, 40), ("33", .control, 50, 1), ("F", .finish, 50, 60)])
        unbroken.split(2)
        scenes.append(SplitScene(name: "unbroken", subject: unbroken, frame: CGRect(x: -20, y: -20, width: 140, height: 100)))

        let whiteCases: [(String, [(Int, Int)])] = [
            ("one-in-each", [(1, 2), (4, 5)]), ("across", [(1, 5)]), ("ending-at-split", [(1, 3)]), ("starting-at-split", [(3, 5)]),
            ("single-at-split", [(3, 3)]), ("single-inside", [(1, 1)]), ("to-the-end", [(3, 6)]),
        ]
        for (name, sections) in whiteCases {
            scenes.append(SplitScene(name: "white/\(name)", subject: SplitRangeWhiteTests.subject(sections), frame: whiteFrame))
        }
        let hole = MaskEdit(operation: .removeWhite, shape: .circle(center: MapPoint(x: 200, y: 30), radius: 8))
        scenes.append(SplitScene(name: "white/hand-edit", subject: SplitRangeWhiteTests.subject([(3, 6)], edits: [hole]), frame: whiteFrame))
        return scenes
    }

    static func splitRanges(_ widths: inout GoldenNumberWidths) throws -> GoldenJSON {
        let scenes = try splitScenes().map { scene -> GoldenJSON in
            let event = renumbered(scene.subject.event)
            let course = try XCTUnwrap(event.course(scene.subject.course.id))
            let envelope = try JSONDecoder().decode(GoldenJSON.self, from: try ProjectFormat.encode(event))
            let numberTexts = event.splitRangeNumberTexts(of: course)
            let ranges = try course.splitRanges.map { found -> GoldenJSON in
                let drawn = event.splitRangeDrawing(of: course, range: found)
                let copy = course.splitRangeCopy(found)
                let rangeLayout = try event.layout(of: found, in: course)
                widths.add(rangeLayout)
                var fields: [String: GoldenJSON] = [
                    "range": range(found),
                    "length": GoldenForkingScenes.length(event.length(of: found, in: course)),
                    "drawing": drawing(drawn),
                    "copyElements": .array(copy.courseControls.map { .string($0.id.rawValue) }),
                    "copySections": .array((copy.mask?.sections ?? []).map(section)),
                    "copyEdits": .array((copy.mask?.edits ?? []).map { .string($0.id.rawValue) }),
                    "layout": layout(rangeLayout),
                ]
                let maskLayout = event.maskLayout(of: copy, drawing: drawn)
                let geometry = event.maskGeometry(of: copy, frame: scene.frame, drawing: drawn)
                fields["mask"] = maskLayout.map(GoldenMaskCases.summary) ?? .null
                fields["hasGeometry"] = .bool(geometry != nil)
                fields["geometry"] = geometry.map(GoldenMaskCases.shapes) ?? .null
                fields["corridorEdges"] = maskLayout.map { found in
                    .array(found.corridorEdges.map { .object(["section": .string($0.section.rawValue), "edge": .pathElements($0.edge)]) })
                } ?? .null
                return .object(fields)
            }
            return .object([
                "name": .string(scene.name),
                "event": envelope,
                "course": .string(course.id.rawValue),
                "frame": .rect(scene.frame),
                "numberTexts": .array(numberTexts.keys.sorted().map { number in
                    .object(["range": .int(number), "texts": texts(numberTexts[number]!)])
                }),
                "ranges": .array(ranges),
            ])
        }
        return .object(["scenes": .array(scenes)])
    }

    static func overviews() throws -> GoldenJSON {
        var records: [GoldenJSON] = []
        for (name, event) in try GoldenForkingScenes.all() {
            for course in event.courses where course.hasForkingElements {
                let overview = try event.overviewLayout(of: course)
                records.append(.object([
                    "layoutScene": .string("forking/\(name)"),
                    "course": .string(course.id.rawValue),
                    "items": .array(overview.items.map(layoutItem)),
                    "numbers": .array(overview.numbers.map { .string($0.text) }),
                ]))
            }
        }
        return .object(["courses": .array(records)])
    }

    static func paperEvents() -> [(String, Event)] {
        let targets: [(CGFloat, CGFloat)] = [(150, 250), (260, 180), (250, 380), (380, 250), (460, 250)]
        var events: [(String, Event)] = []
        for printScale in [10000, 15000] {
            for (width, height) in targets {
                let scale = CGFloat(10000) / CGFloat(printScale)
                let far = MapPoint(x: Double((width - 14) / scale), y: Double(-(height - 14) / scale))
                var event = Event(name: "Paper", mapScale: 10000)
                let spots: [(String, ControlKind, Double, Double)] = [("S1", .start, 0, 0), ("31", .control, far.x, 0), ("32", .control, far.x, far.y), ("F1", .finish, 0, far.y)]
                event.controls = spots.map { Control(id: ControlID($0.0), code: $0.0, kind: $0.1, position: MapPoint(x: $0.2, y: $0.3)) }
                var course = Course(id: CourseID("course-paper"), name: "用紙", printScale: printScale)
                course.elements = spots.map { .control(CourseControl(id: CourseControlID("cc-\($0.0)"), controlID: ControlID($0.0))) }
                event.courses = [course]
                events.append(("paper/\(Int(width))x\(Int(height))@\(printScale)", event))
            }
        }
        var manual = Event(name: "Manual", mapScale: 10000)
        let spots: [(String, ControlKind, Double, Double)] = [("S1", .start, 10, -10), ("31", .control, 200, -20), ("F1", .finish, 400, -280)]
        manual.controls = spots.map { Control(id: ControlID($0.0), code: $0.0, kind: $0.1, position: MapPoint(x: $0.2, y: $0.3)) }
        var large = Course(id: CourseID("course-large"), name: "大きい枠", printScale: 10000)
        large.elements = spots.map { .control(CourseControl(id: CourseControlID("cc-\($0.0)"), controlID: ControlID($0.0))) }
        large.printArea = MapRect(minX: 0, minY: -320, maxX: 460, maxY: 0)
        var wide = large
        wide.id = CourseID("course-wide")
        wide.printArea = MapRect(minX: 0, minY: -100, maxX: 460, maxY: 0)
        var small = large
        small.id = CourseID("course-small")
        small.printArea = MapRect(minX: 10, minY: -80, maxX: 130, maxY: -20)
        manual.courses = [large, wide, small]
        events.append(("paper/manual", manual))
        return events
    }

    static func printPages(_ widths: inout GoldenNumberWidths) throws -> GoldenJSON {
        var scenes = [referenced("sample", SampleProject.event)]
        scenes += try GoldenForkingScenes.all().map { referenced("forking/\($0.0)", $0.1) }
        scenes += try emptyEvents().map { try written($0.0, $0.1) }
        scenes += try paperEvents().map { try written($0.0, $0.1) }
        let records = try scenes.map { scene -> GoldenJSON in
            let event = scene.event
            var fields: [String: GoldenJSON] = [
                "name": .string(scene.name),
                "referenceMapExtent": optionalRect(event.referenceMapExtent),
            ]
            if case .object(let input) = scene.input { fields.merge(input) { first, _ in first } }
            fields["courses"] = .array(try event.courses.map { course in
                let source = try course.hasForkingElements ? event.overviewLayout(of: course) : event.layout(of: course)
                widths.add(source)
                let page = event.printPage(of: course)
                return .object([
                    "course": .string(course.id.rawValue),
                    "paperPerCanonical": .double(Double(event.paperPerCanonical(of: course))),
                    "courseExtent": optionalRect(event.courseExtent(of: course)),
                    "automaticPrintContent": optionalRect(event.automaticPrintContent(of: course)),
                    "extentItems": .array(source.items.map(boxOnly)),
                    "printPage": page.map { page in
                        .object([
                            "paper": (try? GoldenJSON.of(page.paper)) ?? .null,
                            "fits": .bool(page.fits),
                            "isAutomatic": .bool(page.isAutomatic),
                            "paperPerCanonical": .double(Double(page.paperPerCanonical)),
                            "paperArea": optionalRect(page.paperArea),
                            "printedArea": optionalRect(page.printedArea),
                            "frame": optionalRect(page.frame),
                            "paperName": .string(page.paperName),
                        ])
                    } ?? .null,
                ])
            })
            return .object(fields)
        }
        return .object(["scenes": .array(records)])
    }
}
