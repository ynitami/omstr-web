import CoreGraphics
import Foundation
import XCTest
@testable import Geometry

indirect enum GoldenJSON {
    case exact(CGFloat)
    case rounded(CGFloat)
    case integer(Int)
    case text(String)
    case flag(Bool)
    case list([GoldenJSON])
    case object([(String, GoldenJSON)])

    static let roundedDigits = 7

    func write(into out: inout String) {
        switch self {
        case .exact(let value):
            out += value == value.rounded() && abs(value) < 1e15 ? String(Int(value)) : String(format: "%.17g", Double(value))
        case .rounded(let value):
            let scale = pow(10.0, Double(Self.roundedDigits))
            let r = (Double(value) * scale).rounded() / scale
            var text = String(format: "%.\(Self.roundedDigits)f", r == 0 ? 0 : r)
            while text.hasSuffix("0") { text.removeLast() }
            if text.hasSuffix(".") { text.removeLast() }
            out += text
        case .integer(let value):
            out += String(value)
        case .text(let value):
            out += "\"" + value.replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "\"", with: "\\\"") + "\""
        case .flag(let value):
            out += value ? "true" : "false"
        case .list(let items):
            out += "["
            for (index, item) in items.enumerated() {
                if index > 0 { out += "," }
                item.write(into: &out)
            }
            out += "]"
        case .object(let pairs):
            out += "{"
            for (index, pair) in pairs.enumerated() {
                if index > 0 { out += "," }
                out += "\"\(pair.0)\":"
                pair.1.write(into: &out)
            }
            out += "}"
        }
    }

    static func point(_ p: CGPoint) -> GoldenJSON { .list([.exact(p.x), .exact(p.y)]) }
    static func points(_ ps: [CGPoint]) -> GoldenJSON { .list(ps.map(point)) }
    static func rect(_ r: CGRect) -> GoldenJSON { .list([.exact(r.minX), .exact(r.minY), .exact(r.width), .exact(r.height)]) }

    static func elements(_ path: CGPath) -> GoldenJSON {
        var items: [GoldenJSON] = []
        path.applyWithBlock { pointer in
            let e = pointer.pointee
            switch e.type {
            case .moveToPoint:
                items.append(.object([("type", .text("move")), ("points", points([e.points[0]]))]))
            case .addLineToPoint:
                items.append(.object([("type", .text("line")), ("points", points([e.points[0]]))]))
            case .addQuadCurveToPoint:
                items.append(.object([("type", .text("quad")), ("points", points([e.points[0], e.points[1]]))]))
            case .addCurveToPoint:
                items.append(.object([("type", .text("cubic")), ("points", points([e.points[0], e.points[1], e.points[2]]))]))
            case .closeSubpath:
                items.append(.object([("type", .text("close"))]))
            @unknown default:
                break
            }
        }
        return .list(items)
    }
}

indirect enum GoldenShape {
    case circle(CGPoint, CGFloat)
    case rectangle(CGRect)
    case path(CGPath)
    case window([CGPoint], CGFloat)
    case corridor(GoldenShape, CGFloat)
    case band(CGPoint, CGPoint, CGFloat)
    case union([GoldenShape])
    case unionPairwise([GoldenShape])
    case subtract(GoldenShape, GoldenShape)
    case intersection(GoldenShape, GoldenShape)
    case symmetricDifference(GoldenShape, GoldenShape)
    case visibleArea([CGPoint], CGFloat, [GoldenShape], CGFloat)
    case mask(CGRect, GoldenShape)
    case droppingClosedLoops(GoldenShape, CGFloat)
    case lineSubtracting(GoldenShape, GoldenShape)

    var path: CGPath {
        switch self {
        case .circle(let c, let r): return Region.circle(center: c, radius: r)
        case .rectangle(let r): return Region.rectangle(r)
        case .path(let p): return p
        case .window(let cs, let r): return Region.window(controls: cs, radius: r)
        case .corridor(let leg, let w): return Region.corridor(leg.path, width: w)
        case .band(let a, let b, let w): return Region.band(from: a, to: b, width: w)
        case .union(let shapes): return Region.union(shapes.map(\.path))
        case .unionPairwise(let shapes): return Region.unionPairwise(shapes.map(\.path))
        case .subtract(let a, let b): return Region.subtract(a.path, b.path)
        case .intersection(let a, let b): return a.path.intersection(b.path, using: .winding)
        case .symmetricDifference(let a, let b): return a.path.symmetricDifference(b.path, using: .winding)
        case .visibleArea(let cs, let r, let legs, let w): return Region.visibleArea(controls: cs, radius: r, legs: legs.map(\.path), width: w)
        case .mask(let extent, let visible): return Region.mask(extent: extent, visible: visible.path)
        case .droppingClosedLoops(let p, let a): return p.path.droppingClosedLoops(enclosingLessThan: a)
        case .lineSubtracting(let line, let cut): return line.path.lineSubtracting(cut.path, using: .winding)
        }
    }

    var json: GoldenJSON {
        switch self {
        case .circle(let c, let r):
            return .object([("op", .text("circle")), ("center", .point(c)), ("radius", .exact(r))])
        case .rectangle(let r):
            return .object([("op", .text("rectangle")), ("rect", .rect(r))])
        case .path(let p):
            return .object([("op", .text("path")), ("elements", .elements(p))])
        case .window(let cs, let r):
            return .object([("op", .text("window")), ("controls", .points(cs)), ("radius", .exact(r))])
        case .corridor(let leg, let w):
            return .object([("op", .text("corridor")), ("leg", leg.json), ("width", .exact(w))])
        case .band(let a, let b, let w):
            return .object([("op", .text("band")), ("from", .point(a)), ("to", .point(b)), ("width", .exact(w))])
        case .union(let shapes):
            return .object([("op", .text("union")), ("paths", .list(shapes.map(\.json)))])
        case .unionPairwise(let shapes):
            return .object([("op", .text("unionPairwise")), ("paths", .list(shapes.map(\.json)))])
        case .subtract(let a, let b):
            return .object([("op", .text("subtract")), ("base", a.json), ("cut", b.json)])
        case .intersection(let a, let b):
            return .object([("op", .text("intersection")), ("a", a.json), ("b", b.json)])
        case .symmetricDifference(let a, let b):
            return .object([("op", .text("symmetricDifference")), ("a", a.json), ("b", b.json)])
        case .visibleArea(let cs, let r, let legs, let w):
            return .object([("op", .text("visibleArea")), ("controls", .points(cs)), ("radius", .exact(r)),
                            ("legs", .list(legs.map(\.json))), ("width", .exact(w))])
        case .mask(let extent, let visible):
            return .object([("op", .text("mask")), ("extent", .rect(extent)), ("visible", visible.json)])
        case .droppingClosedLoops(let p, let a):
            return .object([("op", .text("droppingClosedLoops")), ("path", p.json), ("minimumArea", .exact(a))])
        case .lineSubtracting(let line, let cut):
            return .object([("op", .text("lineSubtracting")), ("line", line.json), ("cut", cut.json)])
        }
    }

    var returnsLines: Bool {
        if case .lineSubtracting = self { return true }
        return false
    }
}

struct GoldenFlattening {
    static let tolerance: CGFloat = 0.0002

    static func subdivisions(_ deviation: CGFloat) -> Int {
        max(1, Int((deviation / tolerance).squareRoot().rounded(.up)))
    }

    static func polylines(_ path: CGPath) -> [(closed: Bool, points: [CGPoint])] {
        var result: [(closed: Bool, points: [CGPoint])] = []
        var current: [CGPoint] = []
        var last = CGPoint.zero, start = CGPoint.zero
        func finish(closed: Bool) {
            if current.count > 1 { result.append((closed, current)) }
            current = []
        }
        path.applyWithBlock { pointer in
            let e = pointer.pointee
            switch e.type {
            case .moveToPoint:
                finish(closed: false)
                last = e.points[0]
                start = last
                current = [last]
            case .addLineToPoint:
                if current.isEmpty { current = [last] }
                last = e.points[0]
                current.append(last)
            case .addQuadCurveToPoint:
                if current.isEmpty { current = [last] }
                let p0 = last, p1 = e.points[0], p2 = e.points[1]
                let n = subdivisions(hypot(p0.x - 2 * p1.x + p2.x, p0.y - 2 * p1.y + p2.y) / 4)
                for s in 1...n {
                    let t = CGFloat(s) / CGFloat(n), u = 1 - t
                    current.append(CGPoint(x: u * u * p0.x + 2 * u * t * p1.x + t * t * p2.x,
                                           y: u * u * p0.y + 2 * u * t * p1.y + t * t * p2.y))
                }
                last = p2
            case .addCurveToPoint:
                if current.isEmpty { current = [last] }
                let p0 = last, p1 = e.points[0], p2 = e.points[1], p3 = e.points[2]
                let m = max(hypot(p0.x - 2 * p1.x + p2.x, p0.y - 2 * p1.y + p2.y), hypot(p1.x - 2 * p2.x + p3.x, p1.y - 2 * p2.y + p3.y))
                let n = subdivisions(3 * m / 4)
                for s in 1...n {
                    let t = CGFloat(s) / CGFloat(n), u = 1 - t
                    let a = u * u * u, b = 3 * u * u * t, c = 3 * u * t * t, d = t * t * t
                    current.append(CGPoint(x: a * p0.x + b * p1.x + c * p2.x + d * p3.x,
                                           y: a * p0.y + b * p1.y + c * p2.y + d * p3.y))
                }
                last = p3
            case .closeSubpath:
                finish(closed: true)
                last = start
            @unknown default:
                break
            }
        }
        finish(closed: false)
        return result
    }
}

struct GoldenRandom {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9E37_79B9_7F4A_7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }

    mutating func unit() -> CGFloat { CGFloat(next() >> 11) / CGFloat(1 << 53) }
    mutating func uniform(_ range: ClosedRange<CGFloat>) -> CGFloat { range.lowerBound + unit() * (range.upperBound - range.lowerBound) }
    mutating func index(_ count: Int) -> Int { Int(next() % UInt64(count)) }
}

final class GoldenGeometryTests: XCTestCase {
    static let frame = CGRect(x: 0, y: 0, width: 100, height: 100)

    static func white(holes: [(CGPoint, CGFloat)]) -> GoldenShape {
        .subtract(.rectangle(frame), .union(holes.map { .circle($0.0, $0.1) }))
    }

    static func polyline(_ points: [CGPoint]) -> GoldenShape { .path(Region.polyline(points)) }

    static var curvedLeg: CGPath {
        let leg = CGMutablePath()
        leg.addArc(center: .zero, radius: 5, startAngle: 0, endAngle: .pi, clockwise: false)
        return leg
    }

    static var loopedLeg: [CGPoint] {
        [CGPoint(x: 0, y: 0), CGPoint(x: 10, y: 0), CGPoint(x: 10, y: 10), CGPoint(x: 5, y: 10), CGPoint(x: 5, y: -5)]
    }

    static func regionScenes() -> [(String, GoldenShape)] {
        let d: CGFloat = 1.98
        let o = CGPoint.zero
        let crossEnds = [CGPoint(x: 10, y: 0), CGPoint(x: -10, y: 0), CGPoint(x: 0, y: 10), CGPoint(x: 0, y: -10), CGPoint(x: 10, y: 0)]
        let controlEnds = [CGPoint(x: 10, y: 0), CGPoint(x: -10, y: 0), CGPoint(x: 7, y: 7)]
        let islandLeg = [CGPoint(x: 20, y: 20), CGPoint(x: 30, y: 20), CGPoint(x: 30, y: 30), CGPoint(x: 25, y: 30), CGPoint(x: 25, y: 15)]
        let grid = (0..<25).map { i in GoldenShape.circle(CGPoint(x: CGFloat(i % 5) * 4.5, y: CGFloat(i / 5) * 4.5), 2.5) }
        let scenes: [(String, GoldenShape)] = [
            ("tangent_circles_keep_both_discs", .window([CGPoint(x: 0, y: 0), CGPoint(x: 2, y: 0)], 1)),
            ("ring_of_tangent_circles_leaves_the_middle_uncovered", .window([CGPoint(x: 0, y: 0), CGPoint(x: 2, y: 0), CGPoint(x: 2, y: 2), CGPoint(x: 0, y: 2)], 1)),
            ("ring_of_slightly_overlapping_circles_encloses_one_hole", .window([CGPoint(x: 0, y: 0), CGPoint(x: d, y: 0), CGPoint(x: d, y: d), CGPoint(x: 0, y: d)], 1)),
            ("nearly_overlapping_circles_merge_into_one", .window([CGPoint(x: 0, y: 0), CGPoint(x: 1e-4, y: 0)], 1)),
            ("coincident_circles_count_once", .window([CGPoint(x: 5, y: 5), CGPoint(x: 5, y: 5)], 1)),
            ("nearly_tangent_circles_stay_separate", .window([CGPoint(x: 0, y: 0), CGPoint(x: 2.001, y: 0)], 1)),
            ("self_intersecting_leg_encloses_the_loop", .corridor(polyline(loopedLeg), 1)),
            ("crossing_zigzag_leg_encloses_the_triangle", .corridor(polyline([CGPoint(x: 0, y: 0), CGPoint(x: 10, y: 10), CGPoint(x: 10, y: 0), CGPoint(x: 0, y: 10)]), 1)),
            ("dogleg_returning_on_itself_is_one_capsule", .corridor(polyline([CGPoint(x: 0, y: 0), CGPoint(x: 10, y: 0), CGPoint(x: 0, y: 0)]), 1)),
            ("acute_dogleg_leaves_no_sliver", .corridor(polyline([CGPoint(x: 0, y: 0), CGPoint(x: 10, y: 0), CGPoint(x: 0, y: 0.4)]), 1)),
            ("curved_leg_keeps_its_width_along_the_bezier", .corridor(.path(curvedLeg), 1)),
            ("legs_through_the_same_point_form_one_cross", .visibleArea([], 0, crossEnds.map { polyline([o, $0]) }, 1)),
            ("legs_through_a_control_circle_union_with_the_window", .visibleArea([o], 3, controlEnds.map { polyline([o, $0]) }, 1)),
            ("mask_has_one_hole_per_separate_window", .mask(CGRect(x: 0, y: 0, width: 100, height: 100), .window([CGPoint(x: 20, y: 20), CGPoint(x: 60, y: 70)], 3))),
            ("mask_keeps_the_island_inside_a_looped_leg", .mask(CGRect(x: 0, y: 0, width: 50, height: 50), .corridor(polyline(islandLeg), 1))),
            ("pairwise_union_agrees_with_single_normalisation_single", .union(grid)),
            ("pairwise_union_agrees_with_single_normalisation_pairwise", .unionPairwise(grid)),
        ]
        return scenes.map { ("region_" + $0.0, $0.1) }
    }

    static func fillDifferenceScenes() -> [(String, GoldenShape, GoldenShape?)] {
        var scenes: [(String, GoldenShape, GoldenShape?)] = []
        scenes.append(("the_same_path_has_no_difference", white(holes: [(CGPoint(x: 30, y: 50), 10)]), nil))
        let still = (CGPoint(x: 80, y: 80), CGFloat(8))
        scenes.append(("moving_one_hole_before", white(holes: [(CGPoint(x: 30, y: 50), 10), still]), nil))
        scenes.append(("moving_one_hole_after", white(holes: [(CGPoint(x: 33, y: 50), 10), still]), nil))
        var random = GoldenRandom(state: 0x6F6D_7374_72)
        for round in 0..<5 {
            var holes = (0..<6).map { _ in (CGPoint(x: random.uniform(10...90), y: random.uniform(10...90)), random.uniform(3...15)) }
            let before = white(holes: holes)
            let moved = random.index(holes.count)
            holes[moved].0.x += random.uniform(-6...6)
            holes[moved].0.y += random.uniform(-6...6)
            let after = white(holes: holes)
            scenes.append(("random_move_\(round)_before", before, nil))
            scenes.append(("random_move_\(round)_after", after, before))
            scenes.append(("random_move_\(round)_symmetric_difference", .symmetricDifference(before, after), nil))
        }
        return scenes.map { ("fill_difference_" + $0.0, $0.1, $0.2) }
    }

    static func extraScenes() -> [(String, GoldenShape)] {
        let looped = Region.window(controls: [CGPoint(x: 0, y: 0), CGPoint(x: 4, y: 0)], radius: 3)
        let scenes: [(String, GoldenShape)] = [
            ("line_subtracting_circle_outline_by_circle", .lineSubtracting(.droppingClosedLoops(.circle(.zero, 3), 0.01), .circle(CGPoint(x: 3, y: 0), 2))),
            ("line_subtracting_window_outline_by_circle", .lineSubtracting(.droppingClosedLoops(.path(looped), 0.01), .circle(CGPoint(x: 2, y: 3), 1.5))),
            ("intersection_of_two_circles_is_a_lens", .intersection(.circle(.zero, 2), .circle(CGPoint(x: 2, y: 0), 2))),
            ("intersection_of_corridor_and_rectangle", .intersection(.corridor(polyline(loopedLeg), 1), .rectangle(CGRect(x: 2, y: -2, width: 10, height: 6)))),
            ("band_along_the_x_axis", .band(.zero, CGPoint(x: 10, y: 0), 1)),
            ("band_on_a_slant", .band(CGPoint(x: 1, y: 1), CGPoint(x: 4, y: 5), 2)),
        ]
        return scenes.map { ("extra_" + $0.0, $0.1) }
    }

    static func result(_ shape: GoldenShape) -> GoldenJSON {
        let path = shape.path
        let contours = GoldenFlattening.polylines(path).map { line -> GoldenJSON in
            .object([("closed", .flag(line.closed)), ("points", .list(line.points.map { .list([.rounded($0.x), .rounded($0.y)]) }))])
        }
        var pairs: [(String, GoldenJSON)] = [("kind", .text(shape.returnsLines ? "lines" : "area")), ("contours", .list(contours))]
        if !shape.returnsLines {
            let m = RegionMeasure(path)
            pairs += [("area", .exact(m.area)), ("components", .integer(m.components)), ("holes", .integer(m.holes)), ("rasterArea", .exact(m.rasterArea))]
        }
        return .object(pairs)
    }

    static func scene(_ name: String, _ shape: GoldenShape, extra: [(String, GoldenJSON)] = []) -> GoldenJSON {
        .object([("name", .text(name)), ("input", shape.json), ("result", result(shape))] + extra)
    }

    static func primitives() -> GoldenJSON {
        func entry(_ name: String, _ call: GoldenJSON, _ path: CGPath) -> GoldenJSON {
            .object([("name", .text(name)), ("call", call), ("elements", .elements(path))])
        }
        func arcPath(_ center: CGPoint, _ radius: CGFloat, _ start: CGFloat, _ end: CGFloat, clockwise: Bool) -> CGPath {
            let p = CGMutablePath()
            p.addArc(center: center, radius: radius, startAngle: start, endAngle: end, clockwise: clockwise)
            return p
        }
        let circles: [(CGPoint, CGFloat)] = [(.zero, 1), (CGPoint(x: 10, y: 20), 5), (CGPoint(x: -3, y: 2.5), 0.75)]
        let rects = [CGRect(x: 0, y: 0, width: 4, height: 3), CGRect(x: -1, y: 2, width: 3, height: 5), CGRect(x: 10, y: -20, width: 0.5, height: 0.25)]
        let arcSets: [(CGPoint, CGFloat, [ClosedRange<CGFloat>])] = [
            (.zero, 5, [0...(2 * .pi)]),
            (.zero, 5, CircleArcs.visibleArcs(gaps: [(-0.5)...0.5])),
            (CGPoint(x: 3, y: -1), 2, CircleArcs.visibleArcs(gaps: [1...2, 4...5])),
            (CGPoint(x: 1, y: 1), 1.5, [0.3...1.2]),
        ]
        let arcs: [(CGPoint, CGFloat, CGFloat, CGFloat, Bool)] = [
            (.zero, 5, 0, .pi, false),
            (.zero, 5, 0, .pi, true),
            (CGPoint(x: 2, y: 3), 1, 0.3, 2.0, false),
            (CGPoint(x: 2, y: 3), 1, -0.4, 4.0, false),
            (CGPoint(x: -1, y: 0), 2, 1.0, -2.5, true),
        ]
        var items: [GoldenJSON] = []
        for (i, c) in circles.enumerated() {
            items.append(entry("circle_\(i)", .object([("op", .text("circle")), ("center", .point(c.0)), ("radius", .exact(c.1))]), Region.circle(center: c.0, radius: c.1)))
        }
        for (i, r) in rects.enumerated() {
            items.append(entry("rectangle_\(i)", .object([("op", .text("rectangle")), ("rect", .rect(r))]), Region.rectangle(r)))
        }
        for (i, a) in arcSets.enumerated() {
            let ranges = GoldenJSON.list(a.2.map { .list([.exact($0.lowerBound), .exact($0.upperBound)]) })
            items.append(entry("circle_arcs_\(i)", .object([("op", .text("circleArcsPath")), ("center", .point(a.0)), ("radius", .exact(a.1)), ("arcs", ranges)]),
                               CircleArcs.path(center: a.0, radius: a.1, arcs: a.2)))
        }
        for (i, a) in arcs.enumerated() {
            items.append(entry("add_arc_\(i)", .object([("op", .text("addArc")), ("center", .point(a.0)), ("radius", .exact(a.1)),
                                                        ("startAngle", .exact(a.2)), ("endAngle", .exact(a.3)), ("clockwise", .flag(a.4))]),
                               arcPath(a.0, a.1, a.2, a.3, clockwise: a.4)))
        }
        return .object([("source", .text("Swift c066669 Tests/GeometryTests/GoldenGeometryTests.swift")), ("primitives", .list(items))])
    }

    func testGoldenWriteGeometry() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("geometry", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        var scenes: [GoldenJSON] = []
        for (name, shape) in Self.regionScenes() { scenes.append(Self.scene(name, shape)) }
        for (name, shape, previous) in Self.fillDifferenceScenes() {
            var extra: [(String, GoldenJSON)] = []
            if let previous {
                let bounds = previous.path.fillDifferenceBounds(shape.path)
                extra.append(("fillDifferenceBoundsFromPrevious", bounds.isNull ? .text("null") : .rect(bounds)))
            }
            scenes.append(Self.scene(name, shape, extra: extra))
        }
        for (name, shape) in Self.extraScenes() { scenes.append(Self.scene(name, shape)) }
        let doc = GoldenJSON.object([
            ("source", .text("Swift c066669 Tests/GeometryTests/GoldenGeometryTests.swift")),
            ("flatteningTolerance", .exact(GoldenFlattening.tolerance)),
            ("roundedDigits", .integer(GoldenJSON.roundedDigits)),
            ("scenes", .list(scenes)),
        ])
        var text = ""
        doc.write(into: &text)
        try text.write(to: dir.appendingPathComponent("scenes.json"), atomically: true, encoding: .utf8)
        var prim = ""
        Self.primitives().write(into: &prim)
        try prim.write(to: dir.appendingPathComponent("primitives.json"), atomically: true, encoding: .utf8)
    }
}
