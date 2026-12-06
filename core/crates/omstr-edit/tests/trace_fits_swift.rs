#[path = "trace_support/mod.rs"]
mod trace_support;

use std::collections::HashMap;

use omstr_edit::leg_trace::{ControlCircle, LegTrace, TraceFit, TraceTolerance};
use omstr_edit::trace_record::TraceRecord;
use omstr_model::primitives::MapPoint;
use serde::Deserialize;
use trace_support::*;

const COORDINATE_TOLERANCE: f64 = 1e-6;
const DEVIATION_TOLERANCE: f64 = 1e-6;
const SHAPE_POINT_TOLERANCE: f64 = 1e-9;

fn deterministic_variants() -> HashMap<String, TraceShape> {
    let mut variants = HashMap::new();
    let mut add = |shape: TraceShape| {
        variants.insert(shape.name.clone(), shape);
    };
    for shape in TraceShape::all() {
        for step in [6, 12] {
            add(shape.thinned(step).renamed(&format!("{} 間引き {}", shape.name, step)));
        }
        add(shape);
    }
    let s_curve = TraceShape::s_curve();
    let last_inside_start = s_curve.points.iter().rposition(|point| point.norm() < CIRCLE_RADIUS).unwrap();
    let end = s_curve.last();
    let first_inside_end = s_curve.points.iter().position(|point| point.distance(end) < CIRCLE_RADIUS).unwrap();
    let wiggle: Vec<V2> = (0..20).map(|k| V2::new(5.0 * (k as f64).cos(), 5.0 * (k as f64).sin())).collect();
    let mut wiggled = s_curve.points[0..last_inside_start].to_vec();
    wiggled.extend(&wiggle);
    wiggled.extend(&s_curve.points[last_inside_start..=first_inside_end]);
    wiggled.extend(wiggle.iter().map(|&w| w + end));
    add(s_curve.with_points(wiggled).renamed("S 字 円の中で揺らす"));

    let one_corner = TraceShape::one_corner();
    let mut returning: Vec<V2> = (0..=30).map(|k| V2::new(k as f64, -(k as f64))).collect();
    returning.extend((0..=30).rev().map(|k| V2::new(k as f64 * 0.5, -(k as f64) * 0.5)));
    returning.extend(&one_corner.points);
    add(one_corner.with_points(returning).renamed("角 1 つ 始めの円を二度出る"));
    let corner_end = one_corner.last();
    let mut overshooting = one_corner.points.clone();
    overshooting.extend((1..=40).map(|k| corner_end + V2::new(k as f64, 0.0)));
    add(one_corner.with_points(overshooting).renamed("角 1 つ 終わりの円を通り過ぎる"));

    let straight = TraceShape::straight();
    let short: Vec<V2> = straight.points[..150].iter().map(|&p| p + V2::new(0.0, p.x * 0.1)).collect();
    add(straight.with_points(short).renamed("直線 終わりの円の外で離す"));
    for count in [17, 5] {
        add(straight.with_points(straight.points[..count].to_vec()).renamed(&format!("直線 {count} 点")));
    }
    for degrees in [39.0_f64, 41.0] {
        add(straight.with_points(folded_line(degrees)).renamed(&format!("折れ {}°", degrees as i64)));
    }
    variants
}

fn folded_line(degrees: f64) -> Vec<V2> {
    let corner = V2::new(126.0, 0.0);
    let heading = degrees * std::f64::consts::PI / 180.0;
    let mut points: Vec<V2> = (0..=63).map(|k| V2::new(2.0 * k as f64, 0.0)).collect();
    points.extend((1..=63).map(|k| corner + V2::new(heading.cos(), heading.sin()) * (2.0 * k as f64)));
    points
}

fn v2(xy: Option<[f64; 2]>) -> Option<V2> {
    xy.map(|[x, y]| V2::new(x, y))
}

fn exported_trace(exported: &ExportedTrace) -> LegTrace {
    if let Some(record) = &exported.record {
        let data = std::fs::read(fixture_path(&format!("traces/{record}"))).unwrap();
        return TraceRecord::decode(&data).unwrap().trace();
    }
    let name = exported.variant.as_ref().unwrap();
    let shape = TraceShape::straight().with_points(swift_export().variant_points(name)).renamed(name);
    shape.trace_with(exported.zoom, v2(exported.start), v2(exported.end))
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn point_close(point: MapPoint, xy: [f64; 2], tolerance: f64) -> bool {
    close(point.x, xy[0], tolerance) && close(point.y, xy[1], tolerance)
}

fn optional_close(point: Option<MapPoint>, xy: Option<[f64; 2]>, tolerance: f64) -> bool {
    match (point, xy) {
        (Some(point), Some(xy)) => point_close(point, xy, tolerance),
        (None, None) => true,
        _ => false,
    }
}

fn circle_close(circle: &ControlCircle, exported: &ExportedCircle) -> bool {
    point_close(circle.center, exported.center, SHAPE_POINT_TOLERANCE) && close(circle.radius, exported.radius, SHAPE_POINT_TOLERANCE)
}

struct Difference {
    coordinate: f64,
    deviation: f64,
}

fn compare_fit(context: &str, fit: &TraceFit, expected: &ExportedFit, difference: &mut Difference) {
    assert_eq!(fit.bends.len(), expected.bends.len(), "{context} bends");
    assert_eq!(fit.corner_count(), expected.corner_count, "{context} cornerCount");
    assert_eq!(fit.shape.len(), expected.shape.len(), "{context} shape");
    let mut note = |a: Option<MapPoint>, b: Option<[f64; 2]>| {
        if let (Some(a), Some(b)) = (a, b) {
            difference.coordinate = difference.coordinate.max((a.x - b[0]).abs()).max((a.y - b[1]).abs());
        }
        optional_close(a, b, COORDINATE_TOLERANCE)
    };
    for (index, (segment, exported)) in fit.shape.iter().zip(&expected.shape).enumerate() {
        assert!(note(segment.control1, exported.control1), "{context} segment {index} control1 {:?} {:?}", segment.control1, exported.control1);
        assert!(note(segment.control2, exported.control2), "{context} segment {index} control2 {:?} {:?}", segment.control2, exported.control2);
        assert!(note(segment.bend, exported.bend), "{context} segment {index} bend {:?} {:?}", segment.bend, exported.bend);
    }
    for (index, (bend, exported)) in fit.bends.iter().zip(&expected.bends).enumerate() {
        assert_eq!(bend.is_corner, exported.is_corner, "{context} bend {index} isCorner");
        assert!(note(Some(bend.position), Some(exported.position)), "{context} bend {index}");
    }
    for (index, (position, exported)) in bend_positions(fit).iter().zip(&expected.bend_positions).enumerate() {
        assert!(close(position.x, exported[0], COORDINATE_TOLERANCE / fit.map_per_point), "{context} bendPosition {index}");
        assert!(close(position.y, exported[1], COORDINATE_TOLERANCE / fit.map_per_point), "{context} bendPosition {index}");
    }
    let deviation = (fit.max_deviation_points - expected.max_deviation_points).abs();
    difference.deviation = difference.deviation.max(deviation);
    assert!(deviation <= DEVIATION_TOLERANCE, "{context} maxDeviationPoints {} {}", fit.max_deviation_points, expected.max_deviation_points);
}

#[test]
fn the_unshaken_traces_rust_draws_are_the_points_swift_exported() {
    let export = swift_export();
    let variants = deterministic_variants();
    let mut compared = 0;
    for exported in &export.variants {
        let shaken = exported.name.contains(" 種 ") || exported.name == "長いなぞり";
        let Some(shape) = variants.get(&exported.name) else {
            assert!(shaken, "Rust draws no shape named {}", exported.name);
            continue;
        };
        assert!(!shaken, "{}", exported.name);
        assert_eq!(shape.points.len(), exported.points.len(), "{}", exported.name);
        for (index, (point, xy)) in shape.points.iter().zip(&exported.points).enumerate() {
            assert!(
                close(point.x, xy[0], SHAPE_POINT_TOLERANCE) && close(point.y, xy[1], SHAPE_POINT_TOLERANCE),
                "{} point {index}: {point:?} {xy:?}",
                exported.name
            );
        }
        compared += 1;
    }
    assert_eq!(compared, variants.len());
    assert_ne!(compared, 0);
}

#[test]
fn every_exported_trace_fits_like_swift_at_every_tolerance() {
    let export = swift_export();
    let mut traces = 0;
    let mut fitted = 0;
    let mut comparisons: HashMap<&str, usize> = HashMap::new();
    let mut difference = Difference { coordinate: 0.0, deviation: 0.0 };
    for exported in &export.traces {
        let trace = exported_trace(exported);
        assert_eq!(trace.points.len(), exported.point_count, "{}", exported.id);
        assert!(point_close(trace.points[0], exported.first_point, SHAPE_POINT_TOLERANCE), "{}", exported.id);
        assert!(point_close(trace.points[trace.points.len() - 1], exported.last_point, SHAPE_POINT_TOLERANCE), "{}", exported.id);
        assert!(close(trace.map_per_point, exported.map_per_point, 0.0), "{}", exported.id);
        assert!(circle_close(&trace.start, &exported.start_circle), "{}", exported.id);
        assert!(circle_close(&trace.end, &exported.end_circle), "{}", exported.id);
        traces += 1;
        let fits = trace.fitted();
        assert_eq!(fits.is_some(), exported.fits.is_some(), "{}", exported.id);
        let (Some(fits), Some(expected)) = (fits, exported.fits.as_ref()) else {
            continue;
        };
        fitted += 1;
        for tolerance in TraceTolerance::ALL_CASES {
            let key = tolerance_key(tolerance);
            compare_fit(&format!("{} {}", exported.id, key), &fits[tolerance], &expected[key], &mut difference);
            *comparisons.entry(key).or_default() += 1;
        }
    }
    println!("比べたなぞり {traces}（当てはめあり {fitted}）、許容ごとの比べ {comparisons:?}、座標の最大の差 {:e}、ずれの最大の差 {:e}", difference.coordinate, difference.deviation);
    assert_ne!(traces, 0);
    assert_eq!(traces, export.traces.len());
    assert_eq!(fitted, 289);
    for tolerance in TraceTolerance::ALL_CASES {
        assert_eq!(comparisons[tolerance_key(tolerance)], fitted);
    }
}

#[test]
fn a_forty_one_degree_fold_is_a_corner_and_a_thirty_nine_degree_fold_is_not() {
    let straight = TraceShape::straight();
    for (degrees, corners) in [(41.0, 1), (39.0, 0)] {
        let shape = straight.with_points(folded_line(degrees));
        let fits = shape.trace().fitted().unwrap();
        let exported = swift_export().traces.iter().find(|trace| trace.id == format!("折れ {}°", degrees as i64)).unwrap();
        for tolerance in TraceTolerance::ALL_CASES {
            assert_eq!(fits[tolerance].corner_count(), corners, "{degrees}° {}", tolerance.title());
            let mut difference = Difference { coordinate: 0.0, deviation: 0.0 };
            compare_fit(&format!("{degrees}°"), &fits[tolerance], &exported.fits.as_ref().unwrap()[tolerance_key(tolerance)], &mut difference);
        }
    }
}

#[derive(Deserialize)]
struct ExportedSplitMix {
    seed: u64,
    values: Vec<u64>,
}

#[test]
fn split_mix_64_gives_the_numbers_swift_gave_for_every_seed() {
    let exported: Vec<ExportedSplitMix> =
        serde_json::from_slice(&std::fs::read(fixture_path("trace-fits/splitmix64.json")).unwrap()).unwrap();
    let mut seeds: Vec<u64> = SEEDS.to_vec();
    seeds.push(7);
    assert_eq!(exported.iter().map(|run| run.seed).collect::<Vec<_>>(), seeds);
    for run in &exported {
        let mut generator = SplitMix64::new(run.seed);
        let values: Vec<u64> = (0..64).map(|_| generator.next()).collect();
        assert_eq!(values.len(), 64);
        assert_eq!(values, run.values, "seed {}", run.seed);
    }
}

#[test]
fn the_exported_seeds_and_zooms_are_the_ones_the_tests_use() {
    assert_eq!(swift_export().seeds, SEEDS.to_vec());
    assert_eq!(swift_export().zooms, ZOOMS.to_vec());
}

#[test]
fn trace_tolerance_points_titles_and_order_match_swift() {
    let swift: [(&str, f64, &str); 3] = [("loose", 8.0, "おおまか"), ("normal", 5.0, "ふつう"), ("exact", 3.0, "ぴったり")];
    assert_eq!(TraceTolerance::ALL_CASES.len(), swift.len());
    for (tolerance, (raw, points, title)) in TraceTolerance::ALL_CASES.into_iter().zip(swift) {
        let named = match tolerance {
            TraceTolerance::Loose => "loose",
            TraceTolerance::Normal => "normal",
            TraceTolerance::Exact => "exact",
        };
        assert_eq!(named, raw);
        assert_eq!(tolerance.raw_value(), raw);
        assert_eq!(tolerance.points(), points, "{raw}");
        assert_eq!(tolerance.title(), title, "{raw}");
        assert_eq!(serde_json::to_string(&tolerance).unwrap(), format!("\"{raw}\""));
    }
    assert_eq!(TraceTolerance::finest(), TraceTolerance::Exact);
}

#[test]
fn trace_fits_index_gives_each_tolerance_its_own_fit() {
    let export = swift_export();
    let exported = export
        .traces
        .iter()
        .find(|trace| {
            trace.fits.as_ref().is_some_and(|fits| {
                let counts: Vec<usize> = ["loose", "normal", "exact"].iter().map(|key| fits[*key].bends.len()).collect();
                counts[0] != counts[1] && counts[1] != counts[2] && counts[0] != counts[2]
            })
        })
        .expect("a trace whose three fits all differ");
    let fits = exported_trace(exported).fitted().unwrap();
    let expected = exported.fits.as_ref().unwrap();
    for tolerance in TraceTolerance::ALL_CASES {
        let key = match tolerance {
            TraceTolerance::Loose => "loose",
            TraceTolerance::Normal => "normal",
            TraceTolerance::Exact => "exact",
        };
        assert_eq!(fits[tolerance].bends.len(), expected[key].bends.len(), "{} {key}", exported.id);
        assert!(close(fits[tolerance].max_deviation_points, expected[key].max_deviation_points, DEVIATION_TOLERANCE), "{} {key}", exported.id);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportedRecord {
    time_zone: String,
    recorded_at: Vec<f64>,
    file_names: Vec<String>,
    encoded: String,
}

#[test]
fn a_record_encodes_and_names_its_file_like_swift_in_utc() {
    use omstr_edit::leg_trace::TraceTolerance;
    use omstr_edit::trace_record::{BendCountRange, RecordedAt};
    let exported: ExportedRecord = serde_json::from_slice(&std::fs::read(fixture_path("trace-fits/record.json")).unwrap()).unwrap();
    assert_eq!(exported.time_zone, "GMT");
    let mut record = TraceRecord::new(
        vec![MapPoint::new(0.0, 0.0), MapPoint::new(5.0, 1.0), MapPoint::new(10.0, 0.0)],
        0.35,
        100.0,
        RecordedAt::from_seconds_since_1970(1_800_000_000.0),
        ControlCircle::new(MapPoint::new(0.0, 0.0), 2.0),
        ControlCircle::new(MapPoint::new(10.0, 0.0), 2.0),
    );
    record.expected_bends = Some(BendCountRange::new(1, 2));
    record.tolerance = Some(TraceTolerance::Exact);
    assert_eq!(String::from_utf8(record.encoded().unwrap()).unwrap(), exported.encoded);
    assert_eq!(TraceRecord::decode(exported.encoded.as_bytes()).unwrap(), record);
    assert_eq!(exported.recorded_at.len(), exported.file_names.len());
    for (instant, name) in exported.recorded_at.iter().zip(&exported.file_names) {
        record.recorded_at = RecordedAt::from_seconds_since_1970(*instant);
        assert_eq!(&record.file_name(), name);
    }
}
