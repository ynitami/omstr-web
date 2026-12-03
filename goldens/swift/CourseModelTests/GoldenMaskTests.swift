import CoreGraphics
import Foundation
import Geometry
import Symbology
import XCTest
@testable import CourseModel

final class GoldenMaskTests: XCTestCase {
    func testGoldenWriteMaskCases() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("mask", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        for stream in GoldenMaskCases.streams {
            let cases = try GoldenMaskCases.cases(stream).enumerated().map { index, sample in
                try GoldenMaskCases.record(sample, writesShapes: index < GoldenMaskCases.shapeCount)
            }
            let file = GoldenJSON.object([
                "seed": .string(String(stream.seed, radix: 16)),
                "count": .int(stream.count),
                "edits": .bool(stream.edits),
                "shapeCount": .int(GoldenMaskCases.shapeCount),
                "cases": .array(cases),
            ])
            try encoder.encode(file).write(to: root.appendingPathComponent(stream.file))
        }
    }
}

struct GoldenMaskStream {
    var seed: UInt64
    var count: Int
    var edits: Bool
    var file: String
}

enum GoldenMaskCases {
    static let shapeCount = 40

    static let streams = [
        GoldenMaskStream(seed: 0x4D41534B, count: 160, edits: false, file: "cases-4d41534b.json"),
        GoldenMaskStream(seed: 0x4F505320, count: 80, edits: true, file: "cases-4f505320.json"),
        GoldenMaskStream(seed: 0xC0_771D_0E, count: 60, edits: false, file: "cases-c0771d0e.json"),
    ]

    static func cases(_ stream: GoldenMaskStream) throws -> [MaskCase] {
        var generator = MaskCaseGenerator(seed: stream.seed)
        return (0..<stream.count).map { _ in
            var sample = generator.make()
            if stream.edits {
                let edits = generator.edits()
                sample.event.courses[0].mask?.edits = edits
            }
            return renumbered(sample)
        }
    }

    static func renumbered(_ sample: MaskCase) -> MaskCase {
        var sample = sample
        for courseIndex in sample.event.courses.indices {
            var course = sample.event.courses[courseIndex]
            for k in course.legs.indices { course.legs[k].id = LegID("leg-\(k)") }
            if var mask = course.mask {
                for k in mask.sections.indices { mask.sections[k].id = MaskSectionID("section-\(k)") }
                for k in mask.edits.indices { mask.edits[k].id = MaskEditID("edit-\(k)") }
                course.mask = mask
            }
            sample.event.courses[courseIndex] = course
        }
        return sample
    }

    static func record(_ sample: MaskCase, writesShapes: Bool) throws -> GoldenJSON {
        let data = try ProjectFormat.encode(sample.event)
        let course = sample.course
        let layout = sample.event.maskLayout(of: course)
        let geometry = sample.event.maskGeometry(of: course, frame: sample.frame)
        var fields: [String: GoldenJSON] = [
            "seed": .string(String(sample.seed)),
            "traits": .array(sample.traits.sorted().map { .string($0) }),
            "event": try JSONDecoder().decode(GoldenJSON.self, from: data),
            "course": .string(course.id.rawValue),
            "frame": .rect(sample.frame),
            "layout": layout.map(summary) ?? .null,
            "hasGeometry": .bool(geometry != nil),
            "corridorEdgeSections": layout.map { found in .array(found.corridorEdges.map { .string($0.section.rawValue) }) } ?? .null,
            "writesShapes": .bool(writesShapes),
        ]
        if writesShapes {
            fields["geometry"] = geometry.map(shapes) ?? .null
            fields["corridorEdges"] = layout.map { found in
                .array(found.corridorEdges.map { .object(["section": .string($0.section.rawValue), "edge": .pathElements($0.edge)]) })
            } ?? .null
        }
        return .object(fields)
    }

    static func summary(_ layout: MaskLayout) -> GoldenJSON {
        .object([
            "coversWholeCourse": .bool(layout.coversWholeCourse),
            "normalLegs": .int(layout.normalLegs.count),
            "normalControls": .int(layout.normalControls.count),
            "keepClear": .double(Double(layout.keepClear)),
            "sections": .array(layout.sections.map { section in
                .object(["section": .string(section.section.id.rawValue), "reach": .double(Double(section.reach))])
            }),
        ])
    }

    static func shapes(_ geometry: MaskGeometry) -> GoldenJSON {
        .object([
            "whiteRange": .pathElements(geometry.whiteRange),
            "visibleArea": .pathElements(geometry.visibleArea),
            "keptClear": .pathElements(geometry.keptClear),
            "white": .pathElements(geometry.white),
            "opacity": .double(Double(geometry.opacity)),
        ])
    }
}

extension GoldenJSON {
    static func point(_ p: CGPoint) -> GoldenJSON { .array([.double(Double(p.x)), .double(Double(p.y))]) }

    static func rect(_ r: CGRect) -> GoldenJSON {
        .array([.double(Double(r.minX)), .double(Double(r.minY)), .double(Double(r.width)), .double(Double(r.height))])
    }

    static func pathElements(_ path: CGPath) -> GoldenJSON {
        var items: [GoldenJSON] = []
        path.applyWithBlock { pointer in
            let e = pointer.pointee
            switch e.type {
            case .moveToPoint:
                items.append(.object(["type": .string("move"), "points": .array([point(e.points[0])])]))
            case .addLineToPoint:
                items.append(.object(["type": .string("line"), "points": .array([point(e.points[0])])]))
            case .addQuadCurveToPoint:
                items.append(.object(["type": .string("quad"), "points": .array([point(e.points[0]), point(e.points[1])])]))
            case .addCurveToPoint:
                items.append(.object(["type": .string("cubic"), "points": .array([point(e.points[0]), point(e.points[1]), point(e.points[2])])]))
            case .closeSubpath:
                items.append(.object(["type": .string("close")]))
            @unknown default:
                break
            }
        }
        return .array(items)
    }
}
