mod support;

use omstr_path::{circle_arcs, region, Path, PathElement, Point};
use support::json::Json;
use support::scene::{element_list, fixture, point, rect};

const COORDINATE_TOLERANCE: f64 = 1e-9;

fn primitives() -> Json {
    Json::parse(&fixture("primitives.json"))
}

fn build(call: &Json) -> Path {
    match call.get("op").text() {
        "circle" => region::circle(point(call.get("center")), call.get("radius").number()),
        "rectangle" => region::rectangle(rect(call.get("rect"))),
        "circleArcsPath" => {
            let arcs: Vec<_> = call.get("arcs").array().iter().map(|a| a.numbers()).map(|a| a[0]..=a[1]).collect();
            circle_arcs::path(point(call.get("center")), call.get("radius").number(), &arcs)
        }
        "addArc" => {
            let mut path = Path::new();
            path.add_arc(
                point(call.get("center")),
                call.get("radius").number(),
                call.get("startAngle").number(),
                call.get("endAngle").number(),
                call.get("clockwise").boolean(),
            );
            path
        }
        other => panic!("unknown primitive {other}"),
    }
}

fn points(element: &PathElement) -> Vec<Point> {
    match *element {
        PathElement::MoveTo(p) | PathElement::LineTo(p) => vec![p],
        PathElement::QuadTo(c, p) => vec![c, p],
        PathElement::CubicTo(c1, c2, p) => vec![c1, c2, p],
        PathElement::Close => vec![],
    }
}

fn kind(element: &PathElement) -> &'static str {
    match element {
        PathElement::MoveTo(_) => "move",
        PathElement::LineTo(_) => "line",
        PathElement::QuadTo(..) => "quad",
        PathElement::CubicTo(..) => "cubic",
        PathElement::Close => "close",
    }
}

fn start(path: &Path) -> Option<Point> {
    path.elements().first().and_then(|e| points(e).first().copied())
}

fn assert_near(actual: Option<Point>, expected: Option<Point>, what: &str) {
    let (a, e) = (actual.expect(what), expected.expect(what));
    assert!(a.distance(e) <= COORDINATE_TOLERANCE, "{what}: {a:?} vs {e:?}");
}

fn direction(path: &Path) -> Vec<f64> {
    path.loops().iter().map(|l| l.area.signum()).collect()
}

#[test]
fn every_primitive_matches_the_core_graphics_element_sequence() {
    let fixture = primitives();
    let list = fixture.get("primitives").array();
    assert!(!list.is_empty());
    for primitive in list {
        let name = primitive.get("name").text();
        let expected = element_list(primitive.get("elements"));
        let actual = build(primitive.get("call"));
        let actual = actual.elements();
        assert_eq!(actual.iter().map(kind).collect::<Vec<_>>(), expected.iter().map(kind).collect::<Vec<_>>(), "{name}: element types");
        for (index, (a, e)) in actual.iter().zip(&expected).enumerate() {
            for (pa, pe) in points(a).iter().zip(points(e)) {
                assert!(pa.distance(pe) <= COORDINATE_TOLERANCE, "{name}: element {index} point {pa:?} vs {pe:?}");
            }
        }
        let expected_path = Path::from_elements(expected.clone());
        let actual_path = build(primitive.get("call"));
        assert_near(start(&actual_path), start(&expected_path), &format!("{name}: start"));
        assert_near(actual_path.current_point(), expected_path.current_point(), &format!("{name}: end"));
        assert_eq!(direction(&actual_path), direction(&expected_path), "{name}: direction");
    }
}
