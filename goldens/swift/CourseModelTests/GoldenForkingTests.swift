import Foundation
import XCTest
@testable import CourseModel

final class GoldenForkingTests: XCTestCase {
    func testGoldenWriteForking() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("forking", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        var cases: [GoldenJSON] = []
        for seed in ForkingPropertyTests.seeds {
            var generator = RelayCaseGenerator(seed: seed)
            cases.append(try GoldenForkingRecord.record(try generator.generate(seed: seed)))
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let file = GoldenJSON.object(["limit": .int(ForkingLimits.variationsPerCourse), "cases": .array(cases)])
        try encoder.encode(file).write(to: root.appendingPathComponent("relay-cases.json"))
    }

    func testGoldenWriteForkingScenes() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let root = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("forking", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let scenes = try GoldenForkingScenes.all().map { name, event in try GoldenForkingScenes.record(name, event) }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        try encoder.encode(GoldenJSON.object(["scenes": .array(scenes)])).write(to: root.appendingPathComponent("scenes.json"))
    }
}

enum GoldenForkingScenes {
    static func all() throws -> [(String, Event)] {
        var long = ForkFixture()
        let pair = try long.fork([long.cs("31"), long.cs("32")])
        long.course("Long", [long.c("S1"), .fork(pair), long.c("33"), long.loop("34", [long.cs("35"), long.cs("36")]), long.c("F1")], kind: .individual)

        var butterfly = ForkFixture()
        butterfly.course("Butterfly", [butterfly.c("S1"), butterfly.loop("40", [butterfly.cs("41 42"), butterfly.cs("43")]), butterfly.c("F1")], kind: .individual)

        var nested = ForkFixture()
        let inner = try nested.fork([nested.cs("31"), nested.cs("32")])
        let outer = try nested.fork([[nested.c("33"), .fork(inner), nested.c("34")], nested.cs("35")])
        nested.course("Nested", [nested.c("S1"), .fork(outer), nested.c("36"), nested.loop("40", [nested.cs("41"), nested.cs("42"), nested.cs("43")]), nested.c("F1")])

        var many = ForkFixture()
        var elements = [many.c("S1")]
        for index in 0..<10 {
            elements.append(.fork(try many.fork([many.cs("\(100 + 2 * index)"), many.cs("\(101 + 2 * index)")])))
            elements.append(many.c("\(200 + index)"))
        }
        let course = many.course("Many", elements + [many.c("F1")])
        let classID = many.relay("R", legs: [course, course], teams: 3)
        try many.event.assignRelay(classID)

        return [("sample", SampleProject.versionEight), ("long", long.event), ("butterfly", butterfly.event), ("nested", nested.event), ("many", many.event)]
    }

    static func record(_ name: String, _ generated: Event) throws -> GoldenJSON {
        let data = try ProjectFormat.encode(generated)
        let event = try ProjectFormat.decode(data)
        return .object([
            "name": .string(name),
            "event": try JSONDecoder().decode(GoldenJSON.self, from: data),
            "roundTrips": .bool(event == generated),
            "courses": .array(try event.courses.map { try course(event, $0) }),
        ])
    }

    static func course(_ event: Event, _ course: Course) throws -> GoldenJSON {
        let enumeration = try event.variations(of: course)
        let output = try event.outputVariations(of: course)
        var fields: [String: GoldenJSON] = [
            "course": .id(course.id.rawValue),
            "count": .int(enumeration.variations.count),
            "isTruncated": .bool(enumeration.isTruncated),
            "output": .object([
                "enumerationWasTruncated": .bool(output.enumerationWasTruncated),
                "variations": try .of(output.variations),
            ]),
            "summaries": .array(try output.variations.map { variation in
                try summary(try XCTUnwrap(event.summary(of: course, variation)))
            }),
        ]
        if enumeration.isTruncated {
            fields["codes"] = .array(enumeration.variations.map { .string(event.variationCode(of: course, $0)) })
        } else {
            fields["variations"] = .array(try enumeration.variations.map { variation in
                .object([
                    "code": .string(event.variationCode(of: course, variation)),
                    "name": .string(event.variationName(of: course, variation)),
                    "variation": try .of(variation),
                ])
            })
        }
        return .object(fields)
    }

    static func summary(_ found: VariationSummary) throws -> GoldenJSON {
        .object([
            "variation": try .of(found.variation),
            "name": .string(found.name),
            "code": .string(found.code),
            "course": try .of(found.course),
            "controlCodes": .array(found.controlCodes.map { .string($0) }),
            "numbers": .array(found.numbers.map { $0.map { .string($0) } ?? .null }),
            "legs": .array(found.legs.map { leg in
                .object(["from": .string(leg.from), "to": .string(leg.to), "length": length(leg.length)])
            }),
            "length": length(found.length),
        ])
    }

    static func length(_ value: CourseLength) -> GoldenJSON {
        .object(["millimetres": .double(value.millimetres), "metres": .double(value.metres)])
    }
}

indirect enum GoldenJSON: Codable, Equatable {
    case null
    case bool(Bool)
    case int(Int)
    case double(Double)
    case string(String)
    case array([GoldenJSON])
    case object([String: GoldenJSON])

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
        } else if let value = try? container.decode([GoldenJSON].self) {
            self = .array(value)
        } else {
            self = .object(try container.decode([String: GoldenJSON].self))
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

    static func of<T: Encodable>(_ value: T) throws -> GoldenJSON {
        try JSONDecoder().decode(GoldenJSON.self, from: JSONEncoder().encode(value))
    }

    static func id(_ raw: String) -> GoldenJSON { .string(raw) }
}

enum GoldenForkingRecord {
    static func record(_ generated: RelayCase) throws -> GoldenJSON {
        let data = try ProjectFormat.encode(generated.event)
        let event = try ProjectFormat.decode(data)
        let c = RelayCase(seed: generated.seed, event: event, classID: generated.classID, bigCourse: generated.bigCourse, traits: generated.traits)
        let legCourses = c.legCourses
        var fields: [String: GoldenJSON] = [
            "seed": .int(Int(c.seed)),
            "event": try JSONDecoder().decode(GoldenJSON.self, from: data),
            "classID": .id(c.classID.rawValue),
            "bigCourse": c.bigCourse.map { .id($0.rawValue) } ?? .null,
            "traits": .array(c.traits.sorted().map { .string($0) }),
            "roundTrips": .bool(event == generated.event),
            "courses": .array(try event.courses.map { try courseRecord(event, $0) }),
            "forkingProblems": .array(event.forkingProblems.map(forkingProblem)),
            "shapeViolations": .array(event.shapeViolations(courses: legCourses.map(\.id)).map { shapeViolation($0, event) }),
        ]
        do {
            let plan = try event.relayPlan(for: c.classID)
            let loops = plan.loopBranchCounts.sorted { $0.key.rawValue < $1.key.rawValue }
            fields["relayPlan"] = .object(["plan": .object([
                "legCourses": .array(plan.legCourses.map { .id($0.rawValue) }),
                "divisions": .array(plan.divisions.map(division)),
                "loopBranchCounts": .array(loops.map { .object(["loop": .id($0.key.rawValue), "count": .int($0.value)]) }),
                "period": .int(plan.period),
            ])])
        } catch let refusal as RelayRefusal {
            fields["relayPlan"] = .object(["refused": .array(refusal.problems.map { relayProblem($0, event) })])
        }
        do {
            let built = try event.buildRelayAssignments(for: c.classID)
            fields["assignments"] = .object(["built": try .of(built)])
            fields["fairness"] = fairness(event.checkRelayFairness(of: c.classID, assignments: built), event)
        } catch let refusal as RelayRefusal {
            fields["assignments"] = .object(["refused": .array(refusal.problems.map { relayProblem($0, event) })])
            fields["fairness"] = .null
        }
        if event.forkingProblems.isEmpty {
            fields["naiveFairness"] = fairness(event.checkRelayFairness(of: c.classID, assignments: try naiveRotation(c)), event)
        } else {
            fields["naiveFairness"] = .null
        }
        return .object(fields)
    }

    static func naiveRotation(_ c: RelayCase) throws -> [TeamLegAssignment] {
        let catalog = try c.event.forkCatalog()
        return c.event.teams(of: c.classID).enumerated().flatMap { index, team in
            RelayRotation.variations(legCourses: c.legCourses, catalog: catalog, teamIndex: index).enumerated().map { leg, variation in
                TeamLegAssignment(team: team.id, leg: leg + 1, course: c.legCourses[leg].id, variation: variation)
            }
        }
    }

    static func courseRecord(_ event: Event, _ course: Course) throws -> GoldenJSON {
        let enumeration: VariationEnumeration
        do {
            enumeration = try event.variations(of: course)
        } catch let error as ForkingError {
            return .object(["course": .id(course.id.rawValue), "error": forkingError(error)])
        }
        return .object([
            "course": .id(course.id.rawValue),
            "count": .int(enumeration.variations.count),
            "isTruncated": .bool(enumeration.isTruncated),
            "codes": .array(enumeration.variations.map { .string(event.variationCode(of: course, $0)) }),
        ])
    }

    static func forkingError(_ error: ForkingError) -> GoldenJSON {
        switch error {
        case .unknownFork(let id): return .object(["kind": .string("unknownFork"), "fork": .id(id.rawValue), "message": .string(error.message)])
        case .containsItself(let id): return .object(["kind": .string("containsItself"), "fork": .id(id.rawValue), "message": .string(error.message)])
        case .stillReferenced(let id): return .object(["kind": .string("stillReferenced"), "fork": .id(id.rawValue), "message": .string(error.message)])
        }
    }

    static func forkingProblem(_ problem: ForkingProblem) -> GoldenJSON {
        var fields: [String: GoldenJSON] = ["message": .string(problem.message)]
        switch problem {
        case .invalidForks(let error):
            fields["kind"] = .string("invalidForks")
            fields["error"] = forkingError(error)
        case .unknownFork(let course, let fork):
            fields["kind"] = .string("unknownFork")
            fields["course"] = .id(course.rawValue)
            fields["fork"] = .id(fork.rawValue)
        case .tooDeep(let course, let depth, let limit):
            fields["kind"] = .string("tooDeep")
            fields["course"] = .id(course.rawValue)
            fields["depth"] = .int(depth)
            fields["limit"] = .int(limit)
        case .forkWithoutBranches(let fork):
            fields["kind"] = .string("forkWithoutBranches")
            fields["fork"] = .id(fork.rawValue)
        case .loopWithoutBranches(let loop):
            fields["kind"] = .string("loopWithoutBranches")
            fields["loop"] = .id(loop.rawValue)
        case .emptyLoopBranch(let loop):
            fields["kind"] = .string("emptyLoopBranch")
            fields["loop"] = .id(loop.rawValue)
        }
        return .object(fields)
    }

    static func boundary(_ boundary: Boundary) -> GoldenJSON {
        switch boundary {
        case .none: return .null
        case .control(let id): return .id(id.rawValue)
        }
    }

    static func neighbours(_ found: ForkNeighbours) -> GoldenJSON {
        .object([
            "predecessors": .array(found.predecessors.sorted().map(boundary)),
            "successors": .array(found.successors.sorted().map(boundary)),
        ])
    }

    static func shapeViolation(_ violation: ShapeRuleViolation, _ event: Event) -> GoldenJSON {
        var fields: [String: GoldenJSON] = ["message": .string(violation.message(in: event))]
        switch violation {
        case .ambiguousNeighbours(let course, let fork, let found):
            fields["kind"] = .string("ambiguousNeighbours")
            fields["course"] = .id(course.rawValue)
            fields["fork"] = .id(fork.rawValue)
            fields["neighbours"] = neighbours(found)
        case .inconsistentNeighbours(let fork, let occurrences):
            fields["kind"] = .string("inconsistentNeighbours")
            fields["fork"] = .id(fork.rawValue)
            fields["occurrences"] = .array(occurrences.map(neighbours))
        case .repeatedOnPath(let course, let fork, let times):
            fields["kind"] = .string("repeatedOnPath")
            fields["course"] = .id(course.rawValue)
            fields["fork"] = .id(fork.rawValue)
            fields["times"] = .int(times)
        }
        return .object(fields)
    }

    static func division(_ division: ForkDivision) -> GoldenJSON {
        .object(["fork": .id(division.fork.rawValue), "runners": .int(division.runners), "branches": .int(division.branches)])
    }

    static func relayProblem(_ problem: RelayProblem, _ event: Event) -> GoldenJSON {
        var fields: [String: GoldenJSON] = ["message": .string(problem.message(in: event))]
        switch problem {
        case .notARelayClass:
            fields["kind"] = .string("notARelayClass")
        case .legWithoutCourse(let leg):
            fields["kind"] = .string("legWithoutCourse")
            fields["leg"] = .int(leg)
        case .unknownCourse(let leg):
            fields["kind"] = .string("unknownCourse")
            fields["leg"] = .int(leg)
        case .model(let inner):
            fields["kind"] = .string("model")
            fields["problem"] = forkingProblem(inner)
        case .shape(let violation):
            fields["kind"] = .string("shape")
            fields["violation"] = shapeViolation(violation, event)
        case .indivisible(let found):
            fields["kind"] = .string("indivisible")
            fields["fork"] = .id(found.fork.rawValue)
            fields["runners"] = .int(found.runners)
            fields["branches"] = .int(found.branches)
        case .undetermined(let fork, let outer):
            fields["kind"] = .string("undetermined")
            fields["fork"] = .id(fork.rawValue)
            fields["outer"] = .id(outer.rawValue)
        case .noTeams:
            fields["kind"] = .string("noTeams")
        }
        return .object(fields)
    }

    static func fairnessProblem(_ problem: FairnessProblem, _ event: Event) -> GoldenJSON {
        var fields: [String: GoldenJSON] = ["message": .string(problem.message(in: event))]
        switch problem {
        case .missingLeg(let team, let leg):
            fields["kind"] = .string("missingLeg")
            fields["team"] = .id(team.rawValue)
            fields["leg"] = .int(leg)
        case .duplicateLeg(let team, let leg):
            fields["kind"] = .string("duplicateLeg")
            fields["team"] = .id(team.rawValue)
            fields["leg"] = .int(leg)
        case .wrongCourse(let team, let leg):
            fields["kind"] = .string("wrongCourse")
            fields["team"] = .id(team.rawValue)
            fields["leg"] = .int(leg)
        case .unknownVariation(let team, let leg):
            fields["kind"] = .string("unknownVariation")
            fields["team"] = .id(team.rawValue)
            fields["leg"] = .int(leg)
        case .differentLegs(let team, let reference):
            fields["kind"] = .string("differentLegs")
            fields["team"] = .id(team.rawValue)
            fields["reference"] = .id(reference.rawValue)
        }
        return .object(fields)
    }

    static func fairness(_ report: FairnessReport, _ event: Event) -> GoldenJSON {
        let teams = report.legCounts.sorted { $0.key.rawValue < $1.key.rawValue }
        return .object([
            "problems": .array(report.problems.map { fairnessProblem($0, event) }),
            "legCounts": .array(teams.map { team, legs in
                .object([
                    "team": .id(team.rawValue),
                    "legs": .array(legs.sorted { $0.key < $1.key }.map { .object(["from": .id($0.key.from.rawValue), "to": .id($0.key.to.rawValue), "count": .int($0.value)]) }),
                ])
            }),
        ])
    }
}
