import CoreGraphics
import Foundation
import Geometry
import Symbology
import XCTest
@testable import CourseModel

final class GoldenCourseLayoutTests: XCTestCase {
    func testGoldenWriteCourseLayouts() throws {
        let root = try GoldenCourseLayouts.folder("course-layout")
        let scenes = try GoldenCourseLayouts.scenes().map(GoldenCourseLayouts.record)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        try encoder.encode(GoldenJSON.object(["scenes": .array(scenes)])).write(to: root.appendingPathComponent("layouts.json"))
    }

    func testGoldenWriteNumberGlyphWidths() throws {
        let root = try GoldenCourseLayouts.folder("number-glyphs")
        let characters = "0123456789/".map { String($0) }
        var texts: [String: Set<Double>] = [:]
        for scene in try GoldenCourseLayouts.scenes() {
            for number in try scene.event.layout(of: scene.course).numbers {
                texts[number.text, default: []].insert(number.digitHeight)
            }
        }
        let strings: [GoldenJSON] = texts.keys.sorted().flatMap { text in
            texts[text]!.sorted().map { digitHeight in
                GoldenJSON.object([
                    "text": .string(text),
                    "digitHeight": .double(digitHeight),
                    "width": .double(Double(NumberGlyphs.size(of: text, digitHeight: CGFloat(digitHeight)).width)),
                    "box": .rect(NumberGlyphs.path(text, digitHeight: CGFloat(digitHeight), center: .zero).boundingBoxOfPath),
                ])
            }
        }
        let file = GoldenJSON.object([
            "font": .string(NumberGlyphs.fontName),
            "characters": .array(characters.map { .string($0) }),
            "advances": .array(characters.map { .double(Double(NumberGlyphs.size(of: $0, digitHeight: 1).width)) }),
            "inkBoxes": .array(characters.map { .rect(NumberGlyphs.path($0, digitHeight: 1, center: .zero).boundingBoxOfPath) }),
            "pairs": .array(characters.flatMap { first in
                characters.map { second in
                    GoldenJSON.object([
                        "text": .string(first + second),
                        "width": .double(Double(NumberGlyphs.size(of: first + second, digitHeight: 1).width)),
                    ])
                }
            }),
            "strings": .array(strings),
        ])
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        try encoder.encode(file).write(to: root.appendingPathComponent("widths.json"))
    }
}

struct GoldenLayoutScene {
    var name: String
    var event: Event
    var course: Course
    var input: GoldenJSON
}

enum GoldenCourseLayouts {
    static let maskSceneCount = 40

    static func folder(_ name: String) throws -> URL {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent(name, isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        return root
    }

    static func scenes() throws -> [GoldenLayoutScene] {
        var scenes: [GoldenLayoutScene] = []
        let sources = [("sample", SampleProject.event)] + (try GoldenForkingScenes.all()).map { ("forking/\($0.0)", $0.1) }
        for (name, event) in sources {
            let envelope = try JSONDecoder().decode(GoldenJSON.self, from: try ProjectFormat.encode(event))
            for course in event.courses {
                scenes.append(GoldenLayoutScene(name: name, event: event, course: course, input: .object(["event": envelope])))
            }
        }
        let stream = GoldenMaskCases.streams[0]
        let limited = GoldenMaskStream(seed: stream.seed, count: maskSceneCount, edits: stream.edits, file: stream.file)
        for (index, sample) in try GoldenMaskCases.cases(limited).enumerated() {
            scenes.append(GoldenLayoutScene(
                name: "mask/\(String(stream.seed, radix: 16))/\(index)", event: sample.event, course: sample.course,
                input: .object(["source": .object(["mask": .string(stream.file), "index": .int(index)])])))
        }
        return scenes
    }

    static func record(_ scene: GoldenLayoutScene) throws -> GoldenJSON {
        let layout = try scene.event.layout(of: scene.course)
        var fields: [String: GoldenJSON] = [
            "name": .string(scene.name),
            "course": .string(scene.course.id.rawValue),
            "items": .array(layout.items.map(item)),
            "pickOnlyItems": .array(layout.pickOnlyItems.map(item)),
            "numbers": .array(layout.numbers.map { number in
                .object([
                    "courseControl": .string(number.courseControl.rawValue),
                    "text": .string(number.text),
                    "center": .array([.double(number.center.x), .double(number.center.y)]),
                    "digitHeight": .double(number.digitHeight),
                ])
            }),
        ]
        if case .object(let input) = scene.input {
            fields.merge(input) { first, _ in first }
        }
        return .object(fields)
    }

    static func item(_ item: LayoutItem) -> GoldenJSON {
        let shape: GoldenJSON
        switch item.shape {
        case .stroke(let stroke):
            shape = .object([
                "kind": .string("stroke"),
                "path": .pathElements(stroke.path),
                "width": .double(Double(stroke.width)),
                "dash": .array(stroke.dash.map { .double(Double($0)) }),
                "clip": stroke.clip.map { .pathElements($0) } ?? .null,
            ])
        case .fill(let path):
            if case .number = item.owner {
                shape = .object(["kind": .string("fill"), "boundingBox": .rect(path.boundingBoxOfPath)])
            } else {
                shape = .object(["kind": .string("fill"), "path": .pathElements(path)])
            }
        }
        return .object([
            "symbol": .string(item.symbol.rawValue),
            "layer": .string(item.layer.rawValue),
            "owner": owner(item.owner),
            "shape": shape,
        ])
    }

    static func owner(_ owner: LayoutOwner) -> GoldenJSON {
        switch owner {
        case .control(let id): return .object(["kind": .string("control"), "courseControl": .string(id.rawValue)])
        case .number(let id): return .object(["kind": .string("number"), "courseControl": .string(id.rawValue)])
        case .leg(let from, let to): return .object(["kind": .string("leg"), "from": .string(from.rawValue), "to": .string(to.rawValue)])
        case .special(let id): return .object(["kind": .string("special"), "special": .string(id.rawValue)])
        case .corridorEdge(let id): return .object(["kind": .string("corridorEdge"), "section": .string(id.rawValue)])
        }
    }
}
