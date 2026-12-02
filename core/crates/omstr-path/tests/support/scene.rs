use super::hausdorff::hausdorff;
use super::json::Json;
use super::measure::Measure;
use omstr_path::{region, Fill, Path, PathElement, Point, Polyline, Rect, DEFAULT_TOLERANCE};
use std::sync::OnceLock;

pub const AREA_RELATIVE_TOLERANCE: f64 = 0.001;
pub const ZERO_AREA_TOLERANCE: f64 = 1e-6;
pub const HAUSDORFF_TOLERANCE: f64 = 0.05;

pub fn fixture(name: &str) -> String {
    let path = format!("{}/../../../fixtures/geometry/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

pub fn scenes() -> &'static Json {
    static SCENES: OnceLock<Json> = OnceLock::new();
    SCENES.get_or_init(|| Json::parse(&fixture("scenes.json")))
}

pub fn scene(name: &str) -> &'static Json {
    scenes().get("scenes").array().iter().find(|s| s.get("name").text() == name).unwrap_or_else(|| panic!("no scene named {name}"))
}

pub fn point(json: &Json) -> Point {
    let xy = json.numbers();
    Point::new(xy[0], xy[1])
}

pub fn points(json: &Json) -> Vec<Point> {
    json.array().iter().map(point).collect()
}

pub fn rect(json: &Json) -> Rect {
    let r = json.numbers();
    Rect::new(r[0], r[1], r[2], r[3])
}

pub fn elements(json: &Json) -> Path {
    let mut path = Path::new();
    for element in json.array() {
        let pts = element.find("points").map(points).unwrap_or_default();
        match element.get("type").text() {
            "move" => path.move_to(pts[0]),
            "line" => path.line_to(pts[0]),
            "quad" => path.quad_to(pts[0], pts[1]),
            "cubic" => path.cubic_to(pts[0], pts[1], pts[2]),
            "close" => path.close(),
            other => panic!("unknown element type {other}"),
        };
    }
    path
}

pub fn element_list(json: &Json) -> Vec<PathElement> {
    elements(json).elements().to_vec()
}

pub fn build(op: &Json) -> Path {
    let paths = |key: &str| op.get(key).array().iter().map(build).collect::<Vec<_>>();
    match op.get("op").text() {
        "circle" => region::circle(point(op.get("center")), op.get("radius").number()),
        "rectangle" => region::rectangle(rect(op.get("rect"))),
        "path" => elements(op.get("elements")),
        "window" => region::window(&points(op.get("controls")), op.get("radius").number()),
        "corridor" => region::corridor(&build(op.get("leg")), op.get("width").number()),
        "band" => region::band(point(op.get("from")), point(op.get("to")), op.get("width").number()),
        "union" => region::union(&paths("paths")),
        "unionPairwise" => region::union_pairwise(&paths("paths")),
        "subtract" => region::subtract(&build(op.get("base")), &build(op.get("cut"))),
        "intersection" => build(op.get("a")).intersection(&build(op.get("b")), Fill::WINDING),
        "symmetricDifference" => build(op.get("a")).symmetric_difference(&build(op.get("b")), Fill::WINDING),
        "visibleArea" => {
            region::visible_area(&points(op.get("controls")), op.get("radius").number(), &paths("legs"), op.get("width").number())
        }
        "mask" => region::mask(rect(op.get("extent")), &build(op.get("visible"))),
        "droppingClosedLoops" => build(op.get("path")).dropping_closed_loops(op.get("minimumArea").number()),
        "lineSubtracting" => build(op.get("line")).line_subtracting(&build(op.get("cut")), Fill::WINDING),
        other => panic!("unknown op {other}"),
    }
}

pub fn golden_polylines(result: &Json) -> Vec<Polyline> {
    result
        .get("contours")
        .array()
        .iter()
        .map(|c| Polyline { points: points(c.get("points")), closed: c.get("closed").boolean() })
        .collect()
}

#[derive(Debug)]
pub struct Comparison {
    pub lines: bool,
    pub golden: Option<Measure>,
    pub rust: Option<Measure>,
    pub golden_closed: Vec<bool>,
    pub rust_closed: Vec<bool>,
    pub hausdorff: f64,
}

impl Comparison {
    pub fn area_difference(&self) -> Option<f64> {
        let (g, r) = (self.golden?, self.rust?);
        Some((r.area - g.area).abs())
    }

    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !(self.hausdorff <= HAUSDORFF_TOLERANCE) {
            problems.push(format!("hausdorff {:.6} > {HAUSDORFF_TOLERANCE}", self.hausdorff));
        }
        if self.lines && self.golden_closed != self.rust_closed {
            problems.push(format!("closed flags of the lines {:?} vs {:?}", self.rust_closed, self.golden_closed));
        }
        if let (Some(g), Some(r)) = (self.golden, self.rust) {
            let allowed = if g.area == 0.0 { ZERO_AREA_TOLERANCE } else { AREA_RELATIVE_TOLERANCE * g.area.abs() };
            let diff = (r.area - g.area).abs();
            if !(diff <= allowed) {
                problems.push(format!("area {} vs {} (diff {diff:.3e} > {allowed:.3e})", r.area, g.area));
            }
            if g.components != r.components {
                problems.push(format!("components {} vs {}", r.components, g.components));
            }
            if g.holes != r.holes {
                problems.push(format!("holes {} vs {}", r.holes, g.holes));
            }
        }
        problems
    }

    pub fn summary(&self) -> String {
        match self.area_difference() {
            Some(diff) => format!("area diff {diff:.3e}, hausdorff {:.3e}", self.hausdorff),
            None => format!("hausdorff {:.3e}", self.hausdorff),
        }
    }
}

pub fn compare(name: &str) -> Comparison {
    let scene = scene(name);
    let result = scene.get("result");
    let lines = result.get("kind").text() == "lines";
    let golden = golden_polylines(result);
    let rust = build(scene.get("input")).flatten(DEFAULT_TOLERANCE);
    let measure = |lines_: &[Polyline]| Measure::of_contours(&lines_.iter().map(|l| l.points.clone()).collect::<Vec<_>>());
    let closed_flags = |lines_: &[Polyline]| {
        let mut flags: Vec<bool> = lines_.iter().map(|l| l.closed).collect();
        flags.sort();
        flags
    };
    Comparison {
        lines,
        golden: (!lines).then(|| measure(&golden)),
        rust: (!lines).then(|| measure(&rust)),
        golden_closed: closed_flags(&golden),
        rust_closed: closed_flags(&rust),
        hausdorff: hausdorff(&golden, &rust),
    }
}

pub fn assert_matches(name: &str) {
    let comparison = compare(name);
    let problems = comparison.problems();
    assert!(problems.is_empty(), "{name}: {}", problems.join("; "));
}
