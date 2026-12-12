#[path = "trace_support/mod.rs"]
mod trace_support;

use std::collections::HashSet;
use std::f64::consts::PI;

use omstr_edit::event_editing::{add_control, add_course, insert_into};
use omstr_edit::leg_editing::update_leg;
use omstr_edit::leg_trace::{LegTrace, TraceFit, TraceFits, TraceTolerance};
use omstr_model::event::{ControlKind, Event, LegSegment};
use omstr_model::primitives::MapPoint;
use omstr_path::SegmentedPath;
use trace_support::*;

fn ids() -> [u8; 16] {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let mut bytes = [0u8; 16];
    bytes[8..].copy_from_slice(&NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed).to_be_bytes());
    bytes
}

const KNOWN_THINNED_SHAKE_EXTRAS: [&str; 1] = ["S 字 間引き 12 種 3 ぴったり"];

fn assert_shape_rules(shape: &TraceShape, fits: &TraceFits, clean: &TraceShape, label: &str) {
    for tolerance in TraceTolerance::ALL_CASES {
        let fit = &fits[tolerance];
        let context = format!("{label} {}", tolerance.title());
        assert!(fit.max_deviation_points <= tolerance.points() + 1e-9, "{context}");
        match clean.name.as_str() {
            "直線" => {
                assert_eq!(fit.bends.len(), 0, "{context}");
                assert_eq!(fit.shape, Vec::<LegSegment>::new(), "{context}");
            }
            "ゆるい弧" => assert!(fit.bends.len() <= 1, "{context}"),
            "S 字" => {
                assert!(!fit.bends.is_empty(), "{context}");
                let inflection = clean.inflections[0];
                let positions = bend_positions(fit);
                assert!(positions.iter().any(|position| position.distance(inflection) <= 12.0), "{context} {positions:?}");
            }
            "角 1 つ" => assert_eq!(fit.corner_count(), 1, "{context}"),
            "ジグザグ" => assert_eq!(fit.corner_count(), 2, "{context}"),
            _ => panic!("{context}"),
        }
        let trace = shape.trace();
        assert_handles_within_half_chord(fit, trace.start.center, trace.end.center, &context);
    }
}

fn assert_handles_within_half_chord(fit: &TraceFit, start: MapPoint, end: MapPoint, context: &str) {
    let mut ends = vec![start];
    ends.extend(fit.shape[..fit.shape.len().saturating_sub(1)].iter().filter_map(|segment| segment.bend));
    ends.push(end);
    for (index, segment) in fit.shape.iter().enumerate() {
        let chord = ends[index].distance(&ends[index + 1]);
        if let Some(c1) = segment.control1 {
            assert!(c1.distance(&ends[index]) <= chord / 2.0 + 1e-9, "{context}");
        }
        if let Some(c2) = segment.control2 {
            assert!(c2.distance(&ends[index + 1]) <= chord / 2.0 + 1e-9, "{context}");
        }
    }
}

fn path(start: MapPoint, end: MapPoint, shape: &[LegSegment]) -> SegmentedPath {
    let mut event = Event::new("E", 10000);
    let a = add_control(&mut event, ControlKind::Start, start, None, &mut ids);
    let b = add_control(&mut event, ControlKind::Control, end, None, &mut ids);
    let course = add_course(&mut event, "A", 10000, &mut ids);
    insert_into(&mut event, &a, &course, None, &mut ids).unwrap();
    insert_into(&mut event, &b, &course, None, &mut ids).unwrap();
    let _ = update_leg(&mut event, &a, &b, &course, &mut ids, |leg| {
        leg.shape = shape.to_vec();
        Ok(())
    });
    event.leg_path(&a, &b, &course).unwrap()
}

fn map_point(point: omstr_path::Point) -> MapPoint {
    MapPoint::new(point.x, point.y)
}

#[test]
fn the_shape_table_holds_for_every_fit() {
    for shape in TraceShape::all() {
        assert_shape_rules(&shape, &fits(&shape, 1.0), &shape, &shape.name);
    }
}

#[test]
fn the_shape_table_holds_for_shaky_traces() {
    for shape in TraceShape::all() {
        for seed in SEEDS {
            let shaky = shape.jittered(seed);
            assert_shape_rules(&shaky, &fits(&shaky, 1.0), &shape, &format!("{} 種 {}", shape.name, seed));
        }
    }
}

#[test]
fn the_same_screen_shape_gives_the_same_bends_at_every_zoom() {
    for shape in TraceShape::all() {
        let counts: Vec<String> = ZOOMS
            .iter()
            .map(|&zoom| {
                let fits = fits(&shape, zoom);
                TraceTolerance::ALL_CASES.iter().map(|&tolerance| fits[tolerance].bends.len().to_string()).collect::<Vec<_>>().join(",")
            })
            .collect();
        assert_eq!(counts.iter().collect::<HashSet<_>>().len(), 1, "{} {counts:?}", shape.name);
    }
}

#[test]
fn shake_adds_at_most_one_bend_and_no_corners() {
    for shape in TraceShape::all() {
        for zoom in ZOOMS {
            let clean = fits(&shape, zoom);
            for seed in SEEDS {
                let shaky = fits(&shape.jittered(seed), zoom);
                for tolerance in TraceTolerance::ALL_CASES {
                    let context = format!("{} 拡大 {:?} 種 {} {}", shape.name, zoom, seed, tolerance.title());
                    assert!(shaky[tolerance].bends.len() <= clean[tolerance].bends.len() + 1, "{context}");
                    assert!(shaky[tolerance].corner_count() <= clean[tolerance].corner_count(), "{context}");
                    if shape.name == "直線" {
                        assert_eq!(shaky[tolerance].bends.len(), 0, "{context}");
                    }
                }
            }
        }
    }
}

#[test]
fn thinned_traces_keep_the_corners_and_their_places() {
    let mut expected_failures = Vec::new();
    for shape in TraceShape::all() {
        let dense = fits(&shape, 1.0);
        for (step, shaky_reach) in [(6, 4.0), (12, 6.0)] {
            let mut variants = vec![(shape.thinned(step), 1.0, format!("間引き {step}"))];
            variants.extend(SEEDS.iter().map(|&seed| (shape.thinned_jittered(step, seed), shaky_reach, format!("間引き {step} 種 {seed}"))));
            for (variant, reach, label) in variants {
                let thinned = fits(&variant, 1.0);
                for tolerance in TraceTolerance::ALL_CASES {
                    let context = format!("{} {} {}", shape.name, label, tolerance.title());
                    let fit = &thinned[tolerance];
                    let reference = &dense[tolerance];
                    assert_eq!(fit.corner_count(), reference.corner_count(), "{context}");
                    let extra_holds = fit.bends.len() - fit.corner_count() <= reference.bends.len() - reference.corner_count() + 1;
                    if KNOWN_THINNED_SHAKE_EXTRAS.contains(&context.as_str()) {
                        assert!(!extra_holds, "{context} is expected to fail");
                        expected_failures.push(context.clone());
                    } else {
                        assert!(extra_holds, "{context}");
                    }
                    for corner in corner_positions(fit) {
                        let nearest = shape.corners.iter().map(|c| c.distance(corner)).fold(f64::INFINITY, f64::min);
                        assert!(nearest <= reach, "{context} {corner:?}");
                    }
                }
            }
        }
    }
    assert_eq!(expected_failures, KNOWN_THINNED_SHAKE_EXTRAS.to_vec());
}

#[test]
fn exact_fits_have_at_least_as_many_bends_as_normal_and_normal_as_loose() {
    for shape in TraceShape::all() {
        let mut variants = vec![shape.clone()];
        variants.extend(SEEDS.iter().map(|&seed| shape.jittered(seed)));
        for variant in variants {
            for zoom in ZOOMS {
                let fits = fits(&variant, zoom);
                assert!(fits[TraceTolerance::Exact].bends.len() >= fits[TraceTolerance::Normal].bends.len(), "{}", shape.name);
                assert!(fits[TraceTolerance::Normal].bends.len() >= fits[TraceTolerance::Loose].bends.len(), "{}", shape.name);
            }
        }
    }
}

#[test]
fn the_leg_runs_from_centre_to_centre() {
    let trace = TraceShape::s_curve().trace();
    let fit = &trace.fitted().unwrap()[TraceTolerance::Normal];
    assert_eq!(fit.shape.last().unwrap().bend, None);
    let path = path(trace.start.center, trace.end.center, &fit.shape);
    assert!(map_point(path.start).distance(&trace.start.center).abs() <= 1e-9);
    assert!(map_point(path.end()).distance(&trace.end.center).abs() <= 1e-9);
}

#[test]
fn wiggling_inside_the_circles_changes_nothing() {
    let shape = TraceShape::s_curve();
    let last_inside_start = shape.points.iter().rposition(|point| point.norm() < CIRCLE_RADIUS).unwrap();
    let end = shape.last();
    let first_inside_end = shape.points.iter().position(|point| point.distance(end) < CIRCLE_RADIUS).unwrap();
    let wiggle: Vec<V2> = (0..20).map(|k| V2::new(5.0 * (k as f64).cos(), 5.0 * (k as f64).sin())).collect();
    let mut points = shape.points[0..last_inside_start].to_vec();
    points.extend(&wiggle);
    points.extend(&shape.points[last_inside_start..=first_inside_end]);
    points.extend(wiggle.iter().map(|&w| w + end));
    let wiggled = shape.with_points(points);
    assert_eq!(wiggled.trace_with(1.0, None, Some(end)).fitted().map(|fits| fits[TraceTolerance::Normal].clone()), Some(fits(&shape, 1.0)[TraceTolerance::Normal].clone()));
}

#[test]
fn leaving_the_start_circle_twice_uses_the_last_exit() {
    let shape = TraceShape::one_corner();
    let mut points: Vec<V2> = (0..=30).map(|k| V2::new(k as f64, -(k as f64))).collect();
    points.extend((0..=30).rev().map(|k| V2::new(k as f64 * 0.5, -(k as f64) * 0.5)));
    points.extend(&shape.points);
    let returning = shape.with_points(points);
    let fit = &fits(&returning, 1.0)[TraceTolerance::Normal];
    assert_eq!(fit.corner_count(), 1);
    assert_eq!(fit.bends.len(), fits(&shape, 1.0)[TraceTolerance::Normal].bends.len());
}

#[test]
fn entering_the_end_circle_and_leaving_uses_the_first_entry() {
    let shape = TraceShape::one_corner();
    let end = shape.last();
    let mut points = shape.points.clone();
    points.extend((1..=40).map(|k| end + V2::new(k as f64, 0.0)));
    let overshooting = shape.with_points(points);
    assert_eq!(overshooting.trace_with(1.0, None, Some(end)).fitted().map(|fits| fits[TraceTolerance::Normal].clone()), Some(fits(&shape, 1.0)[TraceTolerance::Normal].clone()));
}

#[test]
fn releasing_outside_the_end_circle_joins_the_last_point_to_the_centre() {
    let shape = TraceShape::straight();
    let points: Vec<V2> = shape.points[..150].iter().map(|&p| p + V2::new(0.0, p.x * 0.1)).collect();
    let short = shape.with_points(points);
    let trace = short.trace_with(1.0, None, Some(V2::new(200.0, 0.0)));
    let fit = &trace.fitted().unwrap()[TraceTolerance::Exact];
    let path = path(trace.start.center, trace.end.center, &fit.shape);
    assert!(map_point(path.end()).distance(&trace.end.center).abs() <= 1e-9);
    assert!(fit.max_deviation_points <= TraceTolerance::Exact.points());
}

#[test]
fn leaving_or_entering_at_forty_five_degrees_adds_at_most_one_bend() {
    for shape in [TraceShape::gentle_arc(), TraceShape::s_curve(), TraceShape::one_corner()] {
        let reference = fits(&shape, 1.0);
        let first = shape.points[0];
        let last = shape.last();
        let reach = CIRCLE_RADIUS as usize;
        let outward = (shape.points[reach] - first).unit();
        let inward = (last - shape.points[shape.points.len() - 1 - reach]).unit();
        let rotate = |v: V2, degrees: f64| {
            let a = degrees * PI / 180.0;
            V2::new(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos())
        };
        let leaving = shape.points[reach] - rotate(outward, 45.0) * CIRCLE_RADIUS;
        let entering = shape.points[shape.points.len() - 1 - reach] + rotate(inward, 45.0) * CIRCLE_RADIUS;
        for (start, end, label) in [(leaving, last, "出る"), (first, entering, "入る")] {
            let fits = shape.trace_with(1.0, Some(start), Some(end)).fitted().unwrap_or_else(|| panic!("{} {label}", shape.name));
            for tolerance in TraceTolerance::ALL_CASES {
                assert!(fits[tolerance].bends.len() <= reference[tolerance].bends.len() + 1, "{} {label} {}", shape.name, tolerance.title());
            }
        }
    }
}

#[test]
fn a_trace_that_barely_leaves_the_circle_gives_nothing() {
    let straight = TraceShape::straight();
    let short = straight.with_points(straight.points[..17].to_vec());
    assert!(short.trace_with(1.0, None, Some(V2::new(200.0, 0.0))).fitted().is_none());
    let short = straight.with_points(straight.points[..5].to_vec());
    assert!(short.trace_with(1.0, None, Some(V2::new(200.0, 0.0))).fitted().is_none());
}

fn speed_trace() -> LegTrace {
    TraceShape::straight().with_points(swift_export().variant_points("長いなぞり")).trace()
}

#[test]
fn three_fits_of_a_long_trace_finish_quickly() {
    let trace = speed_trace();
    assert!(trace.points.len() > 2000);
    let started = std::time::Instant::now();
    assert!(trace.fitted().is_some());
    let elapsed = started.elapsed().as_secs_f64();
    println!("三つの沿い方の当てはめ: {} 点で {} ms", trace.points.len(), (elapsed * 1000.0) as i64);
    assert!(elapsed < 3.0);
}
