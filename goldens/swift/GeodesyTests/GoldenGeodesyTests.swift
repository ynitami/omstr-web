import Foundation
import XCTest
@testable import Geodesy

final class GoldenGeodesyTests: XCTestCase {
    private let catalog = CoordinateSystemCatalog.bundled

    private func dms(_ degrees: Double, _ minutes: Double, _ seconds: Double) -> Double {
        degrees + minutes / 60 + seconds / 3600
    }

    private func number(_ value: Double) -> String { "\(value)" }

    private func projectionJSON(_ projection: TransverseMercator, epsg: Int?) -> String {
        let fields = [
            "\"epsg\":\(epsg.map(String.init) ?? "null")",
            "\"semiMajorAxis\":\(number(projection.ellipsoid.semiMajorAxis))",
            "\"inverseFlattening\":\(number(projection.ellipsoid.inverseFlattening))",
            "\"latitudeOfOrigin\":\(number(projection.latitudeOfOrigin))",
            "\"centralMeridian\":\(number(projection.centralMeridian))",
            "\"scaleFactor\":\(number(projection.scaleFactor))",
            "\"falseEasting\":\(number(projection.falseEasting))",
            "\"falseNorthing\":\(number(projection.falseNorthing))",
        ]
        return "{" + fields.joined(separator: ",") + "}"
    }

    private func projection(_ epsg: Int) throws -> TransverseMercator {
        catalog.projection(for: try XCTUnwrap(catalog.system(epsg: epsg)))
    }

    private func forward(_ test: String, _ projection: TransverseMercator, epsg: Int?, latitude: Double, longitude: Double) -> String {
        let grid = projection.grid(GeographicCoordinate(latitude: latitude, longitude: longitude))
        return "{\"test\":\"\(test)\",\"direction\":\"forward\",\"projection\":\(projectionJSON(projection, epsg: epsg))," +
            "\"latitude\":\(number(latitude)),\"longitude\":\(number(longitude))," +
            "\"easting\":\(number(grid.easting)),\"northing\":\(number(grid.northing))}"
    }

    private func inverse(_ test: String, _ projection: TransverseMercator, epsg: Int?, easting: Double, northing: Double) -> String {
        let geographic = projection.geographic(GridCoordinate(easting: easting, northing: northing))
        return "{\"test\":\"\(test)\",\"direction\":\"inverse\",\"projection\":\(projectionJSON(projection, epsg: epsg))," +
            "\"easting\":\(number(easting)),\"northing\":\(number(northing))," +
            "\"latitude\":\(number(geographic.latitude)),\"longitude\":\(number(geographic.longitude))}"
    }

    func testGoldenWriteAgencyCheckPoints() throws {
        let outPath = try XCTUnwrap(ProcessInfo.processInfo.environment["OMSTR_GOLDEN_OUT"], "OMSTR_GOLDEN_OUT is not set")
        let dir = URL(fileURLWithPath: outPath, isDirectory: true).appendingPathComponent("geodesy", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

        let tm35 = try projection(3067)
        let tm21 = TransverseMercator(ellipsoid: .grs80, latitudeOfOrigin: 0, centralMeridian: 21, scaleFactor: 0.9996, falseEasting: 500_000, falseNorthing: 0)
        var points: [String] = [
            inverse("testTM35FINInverseMatchesTheNationalLandSurveyWorkedExample", tm35, epsg: 3067, easting: 214_141.4227, northing: 7_016_196.1450),
            forward("testTM35FINForwardMatchesTheNationalLandSurveyWorkedExamples", tm35, epsg: 3067,
                    latitude: 1.102369021930 * 180 / .pi, longitude: 0.372098448769 * 180 / .pi),
            forward("testTM35FINForwardMatchesTheNationalLandSurveyWorkedExamples", tm35, epsg: 3067, latitude: 59.868887715, longitude: 24.302773384),
            inverse("testTM21InverseMatchesTheTraficomReportExample", tm21, epsg: nil, easting: 684_899, northing: 6_641_421),
        ]
        let inverseCases: [(epsg: Int, x: Double, y: Double)] = [(6677, 10_000, 10_000), (6680, 50_000, 50_000), (6669, 20_000, -100_000)]
        for c in inverseCases {
            points.append(inverse("testJapanPlaneRectangularInverseMatchesTheGSICalculator", try projection(c.epsg), epsg: c.epsg, easting: c.y, northing: c.x))
        }
        let forwardCases: [(epsg: Int, latitude: Double, longitude: Double)] = [
            (6674, 35, 135), (6680, 43, 141), (6683, 26.5, 127.8), (6677, dms(36, 6, 13.58925), dms(140, 5, 16.27815)),
        ]
        for c in forwardCases {
            points.append(forward("testJapanPlaneRectangularForwardMatchesTheGSICalculator", try projection(c.epsg), epsg: c.epsg,
                                  latitude: c.latitude, longitude: c.longitude))
        }
        let text = "{\"points\":[\n" + points.joined(separator: ",\n") + "\n]}\n"
        try text.write(to: dir.appendingPathComponent("agency-check-points.json"), atomically: true, encoding: .utf8)
    }
}
