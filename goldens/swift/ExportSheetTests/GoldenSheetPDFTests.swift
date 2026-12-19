import CoreGraphics
import CoreText
import CourseModel
import CryptoKit
@testable import Export
import Foundation
import Symbology
import XCTest

final class GoldenSheetPDFTests: XCTestCase {
    enum Base: String {
        case image
        case ocadInsert = "ocad-insert"
        case ocadMultiply = "ocad-multiply"
        case pdfPageTwo = "pdf-page-2"
        case pdfRotated = "pdf-rotated"
    }

    enum Corner {
        case topLeft, topRight, bottomLeft, bottomRight
    }

    struct Frame {
        var name: String
        var width: Double
        var height: Double
    }

    enum Output {
        case descriptions
        case symbols
        case sheet
        case course(String)
        case team(index: Int)
        case assignment
    }

    struct Scene {
        var name: String
        var groups: [String]
        var bases: [Base]
        var output: Output
        var frame: Frame? = nil
        var edit: (inout SyntheticProject) -> Void = { _ in }
    }

    static let a5Portrait = Frame(name: "a5-portrait", width: 148, height: 210)
    static let a5Landscape = Frame(name: "a5-landscape", width: 210, height: 148)
    static let a4Portrait = Frame(name: "a4-portrait", width: 210, height: 297)
    static let a4Landscape = Frame(name: "a4-landscape", width: 297, height: 210)
    static let a3Portrait = Frame(name: "a3-portrait", width: 297, height: 420)
    static let a3Landscape = Frame(name: "a3-landscape", width: 420, height: 297)

    static let pixelsPerMillimetre: CGFloat = 200 / 25.4
    static let pointsPerMillimetre: CGFloat = 72 / 25.4
    static let mapCentre = CGPoint(x: SyntheticMap.size / 2, y: -SyntheticMap.size / 2)
    static let descriptionMargin: CGFloat = 5
    static let symbolSheetCell: CGFloat = 12
    static let japaneseEvent = "合成の大会"
    static let japaneseClass = "男子 21・女子 21"
    static let pdfUnderlayID = UnderlayID("synthetic-pdf")
    static let imageUnderlayID = UnderlayID("synthetic-image")
    static let pdfPageMillimetres: CGFloat = 120
    static let rotatedMediaBox = CGRect(x: 20, y: 30, width: 340, height: 340)

    static var scenes: [Scene] {
        var scenes: [Scene] = []
        scenes.append(Scene(name: "descriptions", groups: ["descriptions", "cell-not-default"], bases: [.ocadInsert], output: .descriptions) { project in
            describe(&project.event)
            place(&project.event, "A", corner: .bottomRight, cell: 5)
        })
        scenes.append(Scene(name: "descriptions-japanese", groups: ["descriptions-japanese"], bases: [.ocadInsert], output: .descriptions) { project in
            describe(&project.event)
            project.event.name = japaneseEvent
            project.event.classes[0].name = japaneseClass
        })
        scenes.append(Scene(name: "description-symbols", groups: ["description-symbols"], bases: [.ocadInsert], output: .symbols))

        scenes.append(sheet("sheet-circle-insert", ["sheet-pdf-tests", "sheet-a4-landscape"], .ocadInsert) { _ in
            sheet([window()])
        })
        scenes.append(sheet("sheet-circle-multiply", ["sheet-pdf-tests"], .ocadMultiply) { _ in sheet([window()]) })
        scenes.append(sheet("sheet-far-special", ["far-special"], .ocadInsert, edit: { project in
            project.event.specialSymbols.append(SpecialSymbol(symbol: .outOfBoundsArea, points: [MapPoint(x: 2, y: -2), MapPoint(x: 12, y: -2), MapPoint(x: 12, y: -10)]))
        }) { _ in sheet([window()]) })
        for degrees in [90.0, 135] {
            for manual in [nil, ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -62), width: 150, height: 150)] {
                let name = "sheet-turned-\(Int(degrees))-\(manual == nil ? "fitted" : "hand")"
                scenes.append(sheet(name, ["turned-window", "sheet-pdf-tests", "sheet-a3-portrait"], .ocadInsert, edit: moveToTheCross) { _ in
                    sheet([window(degrees: degrees, manual: manual)], paper: SheetPaper(size: .a3, orientation: .portrait))
                })
            }
        }
        scenes.append(sheet("sheet-quarter-rectangle", ["turned-window", "sheet-pdf-tests"], .ocadInsert) { _ in
            sheet([window(degrees: 90, shape: .rectangle, manual: ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -60), width: 110, height: 110))])
        })
        scenes.append(sheet("sheet-overflow", ["overflowing-symbols", "sheet-pdf-tests"], .ocadInsert) { _ in
            sheet([window(manual: ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -60), width: 40, height: 40))], paper: SheetPaper(size: .a3, orientation: .portrait))
        })
        scenes.append(sheet("sheet-hidden", ["sheet-pdf-tests"], .ocadInsert, edit: { $0 = SheetBaselinePictureTests.hidden($0) }) { _ in
            sheet([window(shape: .rectangle, manual: ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -60), width: 118, height: 118))])
        })
        scenes.append(sheet("sheet-white", ["sheet-pdf-tests"], .ocadInsert, edit: { $0 = SheetBaselinePictureTests.reducedWhite($0) }) { _ in
            sheet([window(shape: .rectangle, manual: ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -60), width: 118, height: 118))])
        })
        scenes.append(sheet("sheet-dressed", ["paper-badges", "sheet-pdf-tests"], .ocadInsert) { _ in
            sheet([window(at: PaperPoint(x: 80, y: 110))], title: true, cutLines: true)
        })
        scenes.append(sheet("sheet-forked", ["forked-window", "sheet-pdf-tests"], .ocadInsert) { _ in
            sheet([window("RA", manual: ManualWindowFrame(mapCenter: MapPoint(x: 60, y: -60), width: 118, height: 118))])
        })
        scenes.append(sheet("sheet-two-windows", ["several-windows", "paper-badges", "turned-window", "sheet-pdf-tests"], .ocadInsert) { _ in
            sheet([window(degrees: 135), window(at: PaperPoint(x: 230, y: 120), shape: .rectangle)], title: true, cutLines: true)
        })
        scenes.append(sheet("sheet-off-paper", ["off-paper-window"], .ocadInsert) { _ in
            sheet([window(at: PaperPoint(x: 20, y: 25), degrees: 20)], title: true, cutLines: true)
        })
        scenes.append(sheet("sheet-a4-portrait", ["sheet-a4-portrait"], .ocadInsert) { _ in
            sheet([window(at: PaperPoint(x: 105, y: 150), degrees: 10)], paper: SheetPaper(size: .a4, orientation: .portrait), title: true)
        })
        for blend in [Base.ocadInsert, .ocadMultiply] {
            for (scene, index) in [("turned-and-hand-set", 0), ("white", 1), ("hidden", 2)] {
                let groups = index == 0 ? ["whole-window-sheets", "turned-window", "several-windows", "sheet-a3-landscape"] : ["whole-window-sheets"]
                scenes.append(sheet("whole-window-\(blend.rawValue)-\(scene)", groups, blend, edit: { project in
                    project.event = WholeWindowSheetPictureTests.scenes(underlay: project.event.underlays[0])[index].1
                }) { project in
                    WholeWindowSheetPictureTests.scenes(underlay: project.event.underlays[0])[index].2
                })
            }
        }
        scenes.append(sheet("split-ranges", ["split-ranges"], .ocadInsert, edit: { SplitRangeSheetTests.split(&$0, at: "33") }) { project in
            rangeSheet(project.event)
        })
        scenes.append(sheet("split-mark-map-exchange", ["split-ranges"], .ocadInsert, edit: { SplitRangeSheetTests.split(&$0, at: "33", mark: .mapExchange) }) { project in
            rangeSheet(project.event)
        })
        scenes.append(sheet("split-turned-90", ["split-ranges", "turned-window"], .ocadInsert, edit: { project in
            let cross = SyntheticMap.northLineCrosses[1]
            SplitRangeSheetTests.move(&project, "33", to: MapPoint(x: cross.0, y: cross.1))
            SplitRangeSheetTests.split(&project, at: "33")
        }) { project in
            rangeSheet(project.event, degrees: 90)
        })
        scenes.append(sheet("split-white", ["split-ranges"], .ocadInsert, edit: { project in
            SplitRangeSheetTests.split(&project, at: "33")
            let index = project.event.courses.firstIndex { $0.name == "A" }!
            let event = project.event
            let id = { (code: String) in SheetPDFTests.courseControl(code, in: event) }
            project.event.courses[index].mask = CourseMask(sections: [
                MaskSection(first: id("s1"), last: id("31"), style: .window),
                MaskSection(first: id("33"), last: id("f1"), style: .window),
            ])
        }) { project in
            rangeSheet(project.event)
        })
        scenes.append(sheet("split-crossing", ["split-ranges"], .ocadInsert, edit: { project in
            SplitRangeSheetTests.move(&project, "32", to: MapPoint(x: 50, y: -27.5))
            SplitRangeSheetTests.split(&project, at: "33")
        }) { project in
            rangeSheet(project.event)
        })
        scenes.append(sheet("split-export-three-ranges", ["split-export", "split-ranges"], .ocadInsert, edit: { SplitExportTests.splitting(&$0.event) }) { project in
            project.event.sheets[0]
        })
        for degrees in [0.0, 30] {
            scenes.append(sheet("sheet-circles-\(Int(degrees))", [degrees == 0 ? "sheet-circles-0" : "sheet-circles-turned"], .ocadInsert, edit: { project in
                let index = project.event.courses.firstIndex { $0.name == "A" }!
                project.event.courses[index].symbolHiding = [UnderlaySymbolHiding(underlay: UnderlayID("synthetic-ocad"), hiddenEverywhere: ["403.0"])]
                project.event.courses[index].drawsWholeMapInCircles = true
            }) { _ in
                sheet([window(degrees: degrees)], title: true)
            })
        }
        for blend in [Base.ocadInsert, .ocadMultiply] {
            for (index, name) in ["hidden-A", "reduced-white-A", "custom-tiers-A", "whole-map-north-A"].enumerated() {
                scenes.append(Scene(name: "baseline-\(blend.rawValue)-\(name)", groups: ["course-baseline"], bases: [blend], output: .course("A")) { project in
                    project = SheetBaselinePictureTests.scenes(underlay: project.event.underlays[0])[index].1
                    framedAroundTheirCentres(&project.event, a4Portrait)
                })
            }
        }
        let tables: [(Frame, Corner, Double, [String])] = [
            (a5Portrait, .topRight, 6, []),
            (a5Landscape, .topRight, 5, ["cell-not-default"]),
            (a4Portrait, .topLeft, 6, ["label-avoids-table"]),
            (a4Landscape, .bottomLeft, 6, []),
            (a3Portrait, .topRight, 7, []),
            (a3Landscape, .bottomRight, 6, []),
        ]
        for (frame, corner, cell, extra) in tables {
            scenes.append(Scene(name: "map-table-\(frame.name)", groups: ["map-table", "frame-\(frame.name)"] + extra, bases: [.ocadInsert], output: .course("A"),
                                frame: frame) { project in
                describe(&project.event)
                framed(&project.event, frame)
                place(&project.event, "A", corner: corner, cell: cell)
            })
        }
        scenes.append(Scene(name: "map-table-team", groups: ["map-table"], bases: [.ocadInsert], output: .team(index: 0)) { project in
            describe(&project.event)
            for index in project.event.courses.indices {
                project.event.courses[index].printArea = MapRect(minX: 0, minY: -297, maxX: 210, maxY: 0)
                project.event.courses[index].descriptionPlacement = DescriptionPlacement(topLeft: MapPoint(x: 5, y: -5), cellSize: 5)
            }
        })
        scenes.append(Scene(name: "pdf-underlay-page-2", groups: ["pdf-underlay-page-2"], bases: [.pdfPageTwo], output: .course("A")) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
        })
        scenes.append(Scene(name: "pdf-underlay-rotated", groups: ["pdf-underlay-rotate"], bases: [.pdfRotated], output: .course("A")) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
        })
        scenes.append(Scene(name: "pdf-underlay-gray", groups: ["pdf-underlay-gray"], bases: [.pdfPageTwo], output: .course("A")) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
            display(&project.event, pdfUnderlayID, UnderlayDisplay(dimPercent: 0, grayscale: true))
        })
        scenes.append(Scene(name: "pdf-underlay-dim", groups: ["pdf-underlay-dim"], bases: [.pdfPageTwo], output: .course("A")) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
            display(&project.event, pdfUnderlayID, UnderlayDisplay(dimPercent: 40, grayscale: false))
        })
        scenes.append(Scene(name: "pdf-underlay-gray-over-image", groups: ["pdf-underlay-gray-over-colour"], bases: [.image, .pdfPageTwo], output: .course("A")) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
            display(&project.event, pdfUnderlayID, UnderlayDisplay(dimPercent: 0, grayscale: true))
        })
        scenes.append(sheet("pdf-underlay-sheet", ["pdf-underlay-sheet", "turned-window"], .pdfPageTwo) { _ in
            sheet([window(degrees: 30), window(at: PaperPoint(x: 230, y: 110), shape: .rectangle)], title: true)
        })
        scenes.append(Scene(name: "assignment-relay", groups: ["assignment"], bases: [.ocadInsert], output: .assignment) { project in
            framedAroundTheirCentres(&project.event, a4Portrait)
        })
        return scenes
    }

    static func sheet(_ name: String, _ groups: [String], _ base: Base, edit: @escaping (inout SyntheticProject) -> Void = { _ in },
                      _ make: @escaping (SyntheticProject) -> PrintSheet) -> Scene {
        Scene(name: name, groups: groups, bases: [base], output: .sheet) { project in
            edit(&project)
            project.event.sheets = [make(project)]
        }
    }

    static func sheet(_ windows: [SheetWindow], paper: SheetPaper = .a4Landscape, title: Bool = false, cutLines: Bool = false) -> PrintSheet {
        PrintSheet(name: "練習", paper: paper, drawsTitle: title, drawsCutLines: cutLines, windows: windows)
    }

    static func window(_ course: String = "A", at center: PaperPoint = PaperPoint(x: 150, y: 105), degrees: Double = 0, shape: WindowShape = .circle,
                       manual: ManualWindowFrame? = nil) -> SheetWindow {
        SheetWindow(id: SheetWindowID("w-\(course)-\(degrees)-\(Int(center.x))"), course: CourseID(course), shape: shape, paperCenter: center,
                    rotationDegrees: degrees, manualFrame: manual)
    }

    static func rangeSheet(_ event: Event, degrees: Double = 0) -> PrintSheet {
        let after = SplitRangeReference(after: SheetPDFTests.courseControl("33", in: event))
        let wholeMap = SplitRangeSheetTests.wholeMap
        return PrintSheet(name: "分割", paper: SplitRangeSheetTests.a3, drawsTitle: false, drawsCutLines: false, windows: [
            SheetWindow(id: SheetWindowID("first"), course: CourseID("A"), shape: .rectangle, paperCenter: PaperPoint(x: 105, y: 148.5),
                        rotationDegrees: degrees, manualFrame: wholeMap, range: .first),
            SheetWindow(id: SheetWindowID("second"), course: CourseID("A"), shape: .rectangle, paperCenter: PaperPoint(x: 315, y: 148.5),
                        rotationDegrees: degrees, manualFrame: wholeMap, range: after),
        ])
    }

    static func moveToTheCross(_ project: inout SyntheticProject) {
        let cross = SyntheticMap.northLineCrosses[1]
        let index = project.event.controls.firstIndex { $0.id == ControlID("36") }!
        project.event.controls[index].position = MapPoint(x: cross.0, y: cross.1)
    }

    static func describe(_ event: inout Event) {
        func set(_ id: String, _ description: ControlDescription) {
            let index = event.controls.firstIndex { $0.id == ControlID(id) }!
            event.controls[index].description = description
        }
        set("s1", ControlDescription(feature: "1.3", location: "12.1SW"))
        set("31", ControlDescription(similar: "0.1N", feature: "1.8", appearance: "8.1", dimensions: .text("2|3"), location: "12.1NE", other: "13.1"))
        set("33", ControlDescription(feature: "1.10", dimensions: .text("1.5/2"), location: "12.2N"))
        set("36", ControlDescription(feature: "1.1", appearance: "8.4", dimensions: .symbol("10.1"), location: "12.1E", other: "13.2"))
        set("32", ControlDescription(feature: "9.99", dimensions: .text("1.5"), location: "12.1S"))
        set("34", ControlDescription(similar: "0.3", feature: "1.5"))
        let index = event.courses.firstIndex { $0.name == "A" }!
        event.courses[index].climb = 42
        event.courses[index].elements = event.courses[index].elements.map { element in
            guard case .control(var control) = element else { return element }
            if control.controlID == ControlID("s1") { control.instructionAfter = DescriptionInstruction(symbol: "14.1", length: 150) }
            if control.controlID == ControlID("36") { control.instructionAfter = DescriptionInstruction(symbol: "15.2", length: 50) }
            return .control(control)
        }
        event.courses[index].finishInstruction = DescriptionInstruction(symbol: "16.1", length: 80)
    }

    static func framed(_ event: inout Event, _ frame: Frame) {
        for index in event.courses.indices {
            let scale = Double(event.mapScale) / Double(event.courses[index].printScale)
            let width = frame.width / scale, height = frame.height / scale
            event.courses[index].printArea = MapRect(minX: mapCentre.x - width / 2, minY: mapCentre.y - height / 2,
                                                     maxX: mapCentre.x + width / 2, maxY: mapCentre.y + height / 2)
        }
    }

    static func framedAroundTheirCentres(_ event: inout Event, _ frame: Frame) {
        for index in event.courses.indices {
            let scale = Double(event.mapScale) / Double(event.courses[index].printScale)
            let width = frame.width / scale, height = frame.height / scale
            guard let area = event.courses[index].printArea else { continue }
            let centre = MapPoint(x: (area.minX + area.maxX) / 2, y: (area.minY + area.maxY) / 2)
            event.courses[index].printArea = MapRect(minX: centre.x - width / 2, minY: centre.y - height / 2,
                                                     maxX: centre.x + width / 2, maxY: centre.y + height / 2)
        }
    }

    static func pinNumbersOfTurnedWindows(_ event: inout Event) throws {
        let turned = Set(event.sheets.flatMap(\.windows).filter { $0.rotationDegrees.truncatingRemainder(dividingBy: 360) != 0 }.map(\.course))
        for index in event.courses.indices where turned.contains(event.courses[index].id) {
            let layout = try event.layout(of: event.courses[index])
            let centres = Dictionary(layout.numbers.map { ($0.courseControl, $0.center) }, uniquingKeysWith: { first, _ in first })
            event.courses[index].elements = event.courses[index].elements.map { element in
                guard case .control(var courseControl) = element, courseControl.numberOffset == nil,
                      let centre = centres[courseControl.id], let control = event.control(courseControl.controlID) else { return element }
                courseControl.numberOffset = MapPoint(x: centre.x - control.position.x, y: centre.y - control.position.y)
                return .control(courseControl)
            }
        }
    }

    static func place(_ event: inout Event, _ name: String, corner: Corner, cell: Double) {
        let index = event.courses.firstIndex { $0.name == name }!
        let course = event.courses[index]
        let page = CoursePDF.pageGeometry(event: event, course: course)
        let size = DescriptionSheet.make(event: event, course: course).size(cell: cell)
        let printed = page.printArea.applying(page.canonicalToPaper).intersection(CGRect(origin: .zero, size: page.paperSize))
        let x = corner == .topLeft || corner == .bottomLeft ? printed.minX + descriptionMargin : printed.maxX - descriptionMargin - size.width
        let y = corner == .topLeft || corner == .topRight ? printed.maxY - descriptionMargin : printed.minY + descriptionMargin + size.height
        let canonical = CGPoint(x: x, y: y).applying(page.canonicalToPaper.inverted())
        event.courses[index].descriptionPlacement = DescriptionPlacement(topLeft: MapPoint(x: canonical.x, y: canonical.y), cellSize: cell)
    }

    static func display(_ event: inout Event, _ id: UnderlayID, _ display: UnderlayDisplay) {
        let index = event.underlays.firstIndex { $0.id == id }!
        event.underlays[index].display = display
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

    static func withoutGaps(_ event: Event) throws -> Bool {
        let text = String(decoding: try ProjectFormat.encode(event), as: UTF8.self)
        return text.range(of: #""(circleGaps|gaps)"\s*:\s*\[\s*[^\]\s]"#, options: .regularExpression) == nil
    }

    static func syntheticPDF() -> Data {
        let data = NSMutableData()
        let s = pointsPerMillimetre
        var box = CGRect(x: 0, y: 0, width: pdfPageMillimetres * s, height: pdfPageMillimetres * s)
        let ctx = CGContext(consumer: CGDataConsumer(data: data as CFMutableData)!, mediaBox: &box,
                            [kCGPDFContextCreator: "omstr golden", kCGPDFContextTitle: "synthetic underlay"] as CFDictionary)!
        for page in 0..<2 {
            ctx.beginPDFPage(nil)
            ctx.scaleBy(x: s, y: s)
            if page == 0 {
                ctx.setFillColor(CGColor(red: 0.2, green: 0.2, blue: 0.8, alpha: 1))
                ctx.fill(CGRect(x: 10, y: 10, width: 100, height: 100))
            } else {
                ctx.setFillColor(CGColor(red: 1, green: 0.95, blue: 0.75, alpha: 1))
                ctx.fill(CGRect(x: 2, y: 2, width: 116, height: 116))
                ctx.setFillColor(CGColor(red: 0.9, green: 0.1, blue: 0.1, alpha: 1))
                ctx.fill(CGRect(x: 8, y: 70, width: 30, height: 22))
                ctx.setFillColor(CGColor(red: 0.05, green: 0.75, blue: 0.2, alpha: 1))
                ctx.fillEllipse(in: CGRect(x: 70, y: 66, width: 34, height: 34))
                ctx.setFillColor(CGColor(red: 0.1, green: 0.3, blue: 0.95, alpha: 1))
                ctx.move(to: CGPoint(x: 20, y: 14))
                ctx.addLine(to: CGPoint(x: 52, y: 14))
                ctx.addLine(to: CGPoint(x: 36, y: 44))
                ctx.closePath()
                ctx.fillPath()
                ctx.setStrokeColor(CGColor(gray: 0, alpha: 1))
                ctx.setLineWidth(0.35)
                for x in stride(from: 10.0, through: 110, by: 25) {
                    ctx.move(to: CGPoint(x: x, y: 4))
                    ctx.addLine(to: CGPoint(x: x + 6, y: 116))
                }
                ctx.strokePath()
                ctx.setStrokeColor(CGColor(red: 0.6, green: 0.2, blue: 0.7, alpha: 1))
                ctx.setLineWidth(1.2)
                ctx.move(to: CGPoint(x: 60, y: 20))
                ctx.addCurve(to: CGPoint(x: 112, y: 40), control1: CGPoint(x: 75, y: 60), control2: CGPoint(x: 95, y: 0))
                ctx.strokePath()
                drawText("Underlay p2", at: CGPoint(x: 8, y: 104), size: 6, in: ctx)
                drawText("下絵の文字", at: CGPoint(x: 62, y: 52), size: 5, in: ctx)
            }
            ctx.endPDFPage()
        }
        ctx.closePDF()
        return fixedDates(data as Data)
    }

    static func drawText(_ text: String, at origin: CGPoint, size: CGFloat, in ctx: CGContext) {
        let font = CTFontCreateWithName("Helvetica" as CFString, size, nil)
        let attributes = [kCTFontAttributeName: font, kCTForegroundColorAttributeName: CGColor(gray: 0.1, alpha: 1)] as CFDictionary
        let line = CTLineCreateWithAttributedString(CFAttributedStringCreate(nil, text as CFString, attributes))
        ctx.saveGState()
        ctx.textMatrix = .identity
        ctx.textPosition = origin
        CTLineDraw(line, ctx)
        ctx.restoreGState()
    }

    static func fixedDates(_ data: Data) -> Data {
        var text = String(data: data, encoding: .isoLatin1)!
        for pattern in [#"\(D:[0-9]{14}[^)]*\)"#, #"<[0-9A-Fa-f]{32}>"#] {
            let regex = try! NSRegularExpression(pattern: pattern)
            for match in regex.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
                let found = String(text[Range(match.range, in: text)!])
                let fixed = pattern.hasPrefix("<") ? "<" + String(repeating: "0", count: found.count - 2) + ">"
                                                   : "(D:20260101000000" + String(repeating: "Z", count: found.count - 18) + ")"
                text = text.replacingOccurrences(of: found, with: fixed)
            }
        }
        let fixed = text.data(using: .isoLatin1)!
        XCTAssertEqual(fixed.count, data.count, "the dates keep their length")
        return fixed
    }

    static func rotatedPDF() -> Data {
        let box = rotatedMediaBox
        let content = """
        q 1 0.92 0.8 rg \(box.minX + 5) \(box.minY + 5) \(box.width - 10) \(box.height - 10) re f
        0.85 0.1 0.15 rg \(box.minX + 30) \(box.minY + 200) 120 80 re f
        0.1 0.65 0.25 rg \(box.minX + 200) \(box.minY + 40) 100 60 re f
        0 0 0 RG 1.2 w \(box.minX + 20) \(box.minY + 20) m \(box.maxX - 20) \(box.maxY - 20) l S
        0.2 0.2 0.9 RG 3 w \(box.minX + 40) \(box.minY + 300) m \(box.minX + 120) \(box.minY + 330) \(box.minX + 220) \(box.minY + 250) \(box.minX + 300) \(box.minY + 310) c S Q
        """
        var objects: [String] = []
        objects.append("<< /Type /Catalog /Pages 2 0 R >>")
        objects.append("<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [\(box.minX) \(box.minY) \(box.maxX) \(box.maxY)] /Rotate 90 >>")
        objects.append("<< /Type /Page /Parent 2 0 R /Resources << >> /Contents 4 0 R >>")
        objects.append("<< /Length \(content.utf8.count) >>\nstream\n\(content)\nendstream")
        var pdf = "%PDF-1.4\n"
        var offsets: [Int] = []
        for (index, object) in objects.enumerated() {
            offsets.append(pdf.utf8.count)
            pdf += "\(index + 1) 0 obj\n\(object)\nendobj\n"
        }
        let xref = pdf.utf8.count
        pdf += "xref\n0 \(objects.count + 1)\n0000000000 65535 f \n"
        for offset in offsets { pdf += String(format: "%010d 00000 n \n", offset) }
        pdf += "trailer\n<< /Size \(objects.count + 1) /Root 1 0 R >>\nstartxref\n\(xref)\n%%EOF\n"
        return Data(pdf.utf8)
    }

    struct Prepared {
        var underlays: [Underlay]
        var files: [(name: String, data: Data)]
        var renderings: [UnderlayRendering]
    }

    func prepare(_ bases: [Base], in folder: URL) throws -> Prepared {
        var prepared = Prepared(underlays: [], files: [], renderings: [])
        for base in bases {
            var rendering: UnderlayRendering
            let file: (name: String, data: Data)
            switch base {
            case .image:
                rendering = SyntheticMap.imageRendering()
                let url = FileManager.default.temporaryDirectory.appendingPathComponent("golden-sheet-pdf-\(UUID().uuidString).png")
                defer { try? FileManager.default.removeItem(at: url) }
                try PDFRaster.writePNG(SyntheticMap.image(), to: url)
                file = ("synthetic.png", try Data(contentsOf: url))
            case .ocadInsert, .ocadMultiply:
                rendering = try SyntheticMap.ocadRendering(blend: base == .ocadInsert ? .insert : .multiply)
                file = ("synthetic.ocd", SyntheticProject.mapBytes())
            case .pdfPageTwo, .pdfRotated:
                let pageTwo = base == .pdfPageTwo
                file = pageTwo ? ("synthetic.pdf", Self.syntheticPDF()) : ("rotated.pdf", Self.rotatedPDF())
                let url = folder.appendingPathComponent(file.name)
                try file.data.write(to: url)
                var underlay = Underlay(id: Self.pdfUnderlayID, kind: .pdf, relativePath: file.name)
                underlay.pdfPage = pageTwo ? 1 : 0
                let s = 25.4 / 72
                let top = pageTwo ? Double(Self.pdfPageMillimetres) : Double(Self.rotatedMediaBox.maxY) * s
                let left = pageTwo ? 0 : Double(Self.rotatedMediaBox.minX) * s
                underlay.toReference = AffineTransform2D(CGAffineTransform(translationX: -left, y: -top))
                rendering = try UnderlayRendering.load(underlay, from: url)
            }
            prepared.underlays.append(rendering.underlay)
            prepared.files.append(file)
            prepared.renderings.append(rendering)
        }
        return prepared
    }

    var folder: URL!

    func testGoldenWriteSheetPDF() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        folder = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("sheet-pdf", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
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
        let sceneFolder = folder.appendingPathComponent(scene.name, isDirectory: true)
        try FileManager.default.createDirectory(at: sceneFolder, withIntermediateDirectories: true)
        let prepared = try prepare(scene.bases, in: sceneFolder)
        var project = SyntheticProject.make(underlay: prepared.underlays[0])
        project.event.underlays = prepared.underlays
        project.event.referenceUnderlayID = prepared.underlays[0].id
        scene.edit(&project)
        try Self.pinNumbersOfTurnedWindows(&project.event)
        project.event.underlays = prepared.underlays.map { underlay in project.event.underlays.first { $0.id == underlay.id } ?? underlay }
        let renderings = zip(prepared.renderings, project.event.underlays).map { UnderlayRendering(underlay: $1, content: $0.content) }
        let event = try Self.deterministic(project.event)
        XCTAssertTrue(try Self.withoutGaps(event), "\(scene.name) carries ux4 gaps")

        try (ProjectFormat.encode(event) + Data("\n".utf8)).write(to: sceneFolder.appendingPathComponent("project.json"))
        for file in prepared.files { try file.data.write(to: sceneFolder.appendingPathComponent(file.name)) }

        let pdf = sceneFolder.appendingPathComponent("swift.pdf")
        var record: [String: Any] = [
            "scene": scene.name,
            "groups": scene.groups,
            "underlays": zip(scene.bases, prepared.files).map { base, file in ["kind": base.rawValue, "file": file.name, "sha256": Self.sha256(file.data)] },
        ]
        var printed: [[String: Any]] = []
        switch scene.output {
        case .descriptions:
            let notices = try DescriptionPDF.write(event: event, to: pdf)
            let (tables, _) = DescriptionPDF.tables(event: event)
            record["output"] = ["kind": "descriptions", "cell": DescriptionTableMetrics.defaultCellMillimetres]
            record["notices"] = notices.map(\.message)
            record["tables"] = tables.map { table in ["title": table.title, "rows": table.sheet.rows.map(\.summary), "thick": table.sheet.thickBoundaries] }
            record["placements"] = DescriptionPDF.pages(of: tables, cell: CGFloat(DescriptionTableMetrics.defaultCellMillimetres)).map { page in
                page.map { placed in ["table": placed.table.title, "rows": [placed.rows.lowerBound, placed.rows.upperBound], "topLeft": Self.point(placed.topLeft)] }
            }
        case .symbols:
            try DescriptionSymbolSheet.write(catalog: .controlDescriptions2024, to: pdf)
            record["output"] = ["kind": "symbols", "cell": Double(Self.symbolSheetCell)]
            record["symbols"] = Self.symbolSlots()
        case .sheet:
            let sheet = try XCTUnwrap(event.sheets.first, scene.name)
            try SheetPDF.write(event: event, sheet: sheet, underlays: renderings, to: pdf)
            record["output"] = ["kind": "sheet", "sheet": sheet.id.rawValue]
            record["windows"] = event.windowLayouts(of: sheet).map { Self.windowRecord($0, sheet: sheet) }
            record["title"] = sheet.drawsTitle ? SheetTitle.layout(event: event, sheet: sheet).lines.map { line in
                ["text": line.text, "size": Double(line.fontSize), "bold": line.bold, "baseline": Self.point(line.baselineOrigin)]
            } : []
        case .course(let name):
            let course = try XCTUnwrap(event.course(CourseID(name)), scene.name)
            let sheets = [try MapSheets.course(event, course)]
            try CoursePDF.write(sheets: sheets, event: event, underlays: renderings, title: scene.name, to: pdf)
            record["output"] = ["kind": "course", "course": name]
            printed = try pageRecords(sheets: sheets, event: event, renderings: renderings)
        case .team(let index):
            let team = event.teams(of: project.relayID)[index]
            let sheets = try MapSheets.teamLegs(event, project.relayID).pages.filter { $0.team.id == team.id }.map(\.sheet)
            try CoursePDF.write(sheets: sheets, event: event, underlays: renderings, title: scene.name, to: pdf)
            record["output"] = ["kind": "team", "class": project.relayID.rawValue, "team": index]
            printed = try pageRecords(sheets: sheets, event: event, renderings: renderings)
        case .assignment:
            let relay = try XCTUnwrap(event.competitionClass(project.relayID))
            let result = try MapSheets.teamLegs(event, project.relayID)
            let sheets = result.pages.map(\.sheet)
            try CoursePDF.write(sheets: sheets, event: event, underlays: renderings, title: relay.name, to: pdf)
            record["output"] = ["kind": "assignment", "class": project.relayID.rawValue, "title": relay.name]
            record["notices"] = result.notices.map(\.message)
            printed = try pageRecords(sheets: sheets, event: event, renderings: renderings)
        }

        let document = try XCTUnwrap(CGPDFDocument(pdf as CFURL))
        var pages: [[String: Any]] = []
        for index in 0..<document.numberOfPages {
            let page = try XCTUnwrap(document.page(at: index + 1))
            let image = PDFRaster.image(of: page, pixelsPerMillimetre: Self.pixelsPerMillimetre)
            let png = "swift-\(index + 1).png"
            try PDFRaster.writePNG(image, to: sceneFolder.appendingPathComponent(png))
            var entry: [String: Any] = ["mediaBox": Self.rect(page.getBoxRect(.mediaBox)), "fonts": Self.fonts(of: page), "png": png]
            if index < printed.count { entry.merge(printed[index]) { $1 } }
            pages.append(entry)
        }
        record["pages"] = pages
        try writeJSON(record, to: folder.appendingPathComponent("\(scene.name).json"))
    }

    func pageRecords(sheets: [MapSheet], event: Event, renderings: [UnderlayRendering]) throws -> [[String: Any]] {
        let background = LabelBackground(underlays: renderings)
        return zip(sheets, CoursePDF.pageGeometries(event: event, sheets: sheets)).map { sheet, geometry in
            let printed = PrintedPage(sheet: sheet, event: event, geometry: geometry, background: background)
            let toPaper = geometry.canonicalToPaper
            var entry: [String: Any] = [
                "title": sheet.title,
                "paperSize": [Double(geometry.paperSize.width), Double(geometry.paperSize.height)],
                "printArea": Self.rect(geometry.printArea),
                "printAreaOnPaper": Self.rect(geometry.printArea.applying(toPaper)),
                "canonicalToPaper": Self.transform(toPaper),
                "paperPerCanonical": Double(geometry.paperPerCanonical),
                "discs": sheet.layout.items.compactMap { item -> [String: Any]? in
                    guard let disc = item.disc else { return nil }
                    return ["owner": Self.owner(item.owner), "centre": Self.point(disc.center.applying(toPaper)), "radius": Double(disc.radius * geometry.paperPerCanonical)]
                },
                "numbers": sheet.layout.items.compactMap { item -> [String: Any]? in
                    guard case .number = item.owner else { return nil }
                    return ["owner": Self.owner(item.owner), "box": Self.rect(item.boundingBox.applying(toPaper))]
                },
            ]
            if let label = printed.label {
                entry["label"] = ["text": label.text, "origin": Self.point(label.origin), "size": [Double(label.size.width), Double(label.size.height)]]
            }
            if let pasted = printed.descriptions {
                entry["descriptions"] = [
                    "cell": Double(pasted.cell),
                    "topLeft": Self.point(pasted.topLeft),
                    "frame": Self.rect(pasted.frame),
                    "rows": pasted.sheet.rows.map(\.summary),
                    "pieces": pasted.pieces.map { ["rows": [$0.rows.lowerBound, $0.rows.upperBound], "topLeft": Self.point($0.topLeft)] },
                ]
            }
            return entry
        }
    }

    static func windowRecord(_ layout: SheetWindowLayout, sheet: PrintSheet) -> [String: Any] {
        var outline: [String: Any]
        switch layout.outline {
        case .circle(let center, let radius): outline = ["kind": "circle", "centre": point(center), "radius": Double(radius)]
        case .rectangle(let rect): outline = ["kind": "rectangle", "rect": self.rect(rect)]
        }
        let discs = (layout.rotatedLayout?.items ?? []).compactMap { item -> [String: Any]? in
            guard let disc = item.disc else { return nil }
            return ["owner": GoldenSheetPDFTests.owner(item.owner), "centre": point(disc.center.applying(layout.paperFromRotatedMap)), "radius": Double(disc.radius)]
        }
        let numbers = (layout.rotatedLayout?.items ?? []).compactMap { item -> [String: Any]? in
            guard case .number = item.owner else { return nil }
            return ["owner": GoldenSheetPDFTests.owner(item.owner), "box": rect(item.boundingBox.applying(layout.paperFromRotatedMap))]
        }
        return [
            "numbers": numbers,
            "mapCenter": [layout.mapCenter.x, layout.mapCenter.y],
            "rotationDegrees": layout.window.rotationDegrees,
            "paperCenter": point(layout.paperCenter),
            "number": layout.number,
            "course": layout.course.id.rawValue,
            "range": layout.range?.number as Any,
            "outline": outline,
            "sizing": layout.sizing == .fitted ? "fitted" : "manual",
            "symbolsFit": layout.symbolsFit,
            "paperFromMap": transform(layout.paperFromMap),
            "paperFromRotatedMap": transform(layout.paperFromRotatedMap),
            "badge": point(layout.badgeCenter(drawsCutLines: sheet.drawsCutLines)),
            "discs": discs,
        ]
    }

    static func symbolSlots() -> [[String: Any]] {
        let page = CGSize(width: 210, height: 297)
        let margin: CGFloat = 10
        let cell = symbolSheetCell
        let slotWidth = (page.width - margin * 2) / 7
        let slotHeight = cell + 9
        var x = margin, top = page.height - margin, pageIndex = 0
        var slots: [[String: Any]] = []
        for symbol in DescriptionSymbolCatalog.controlDescriptions2024.symbols {
            let width = symbol.isInstructionWide ? slotWidth * 7 : slotWidth
            if x + width > page.width - margin + 0.01 {
                x = margin
                top -= slotHeight
            }
            if top - slotHeight < margin {
                pageIndex += 1
                x = margin
                top = page.height - margin
            }
            let boxWidth = symbol.isInstructionWide ? cell * 8 : cell
            let box = CGRect(x: x + (width - boxWidth) / 2, y: top - cell, width: boxWidth, height: cell)
            slots.append(["id": symbol.id, "page": pageIndex, "box": rect(box), "centre": point(CGPoint(x: box.midX, y: box.midY))])
            x += width
        }
        return slots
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

    static func point(_ point: CGPoint) -> [Double] {
        [Double(point.x), Double(point.y)]
    }

    static func transform(_ t: CGAffineTransform) -> [Double] {
        [t.a, t.b, t.c, t.d, t.tx, t.ty].map(Double.init)
    }

    func writeJSON(_ object: [String: Any], to url: URL) throws {
        let data = try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
        try (data + Data("\n".utf8)).write(to: url)
    }
}
