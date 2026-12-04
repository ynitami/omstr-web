use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Leg, LegID, LegSegment, LengthMeasure,
    SpecialSymbol, SpecialSymbolID,
};
use omstr_model::primitives::MapPoint;
use omstr_model::symbology::CourseSymbolID;
use omstr_path::{Point, Rect};
use omstr_rules::{cg_intersects, CrossingChecker, FeatureOrigin, FeaturePolyline, FeatureShape, FindingKind, MapFeature, RuleFinding, RuleSet, Severity};

struct Scene {
    event: Event,
    rules: RuleSet,
}

impl Scene {
    fn new() -> Self {
        let mut event = Event::new("Test", 10000);
        let rules = RuleSet::bundled(&event.rule_set).expect("the default rule set is bundled");
        let start = Control::new(ControlID::new("start"), "S1", ControlKind::Start, MapPoint { x: 0.0, y: 0.0 });
        let control = Control::new(ControlID::new("control"), "31", ControlKind::Control, MapPoint { x: 100.0, y: 0.0 });
        let mut course = Course::new(CourseID::new("A"), "A", 10000);
        course.elements = vec![
            CourseElement::Control(CourseControl::new(CourseControlID::new("A-start"), start.id.clone())),
            CourseElement::Control(CourseControl::new(CourseControlID::new("A-control"), control.id.clone())),
        ];
        event.controls = vec![start, control];
        event.courses = vec![course];
        Scene { event, rules }
    }

    fn check(&self, features: &[MapFeature]) -> Vec<RuleFinding> {
        self.check_course(features, &self.event.courses[0])
    }

    fn check_course(&self, features: &[MapFeature], course: &Course) -> Vec<RuleFinding> {
        CrossingChecker::new(self.rules.clone(), features.to_vec()).check(&self.event, course)
    }

    fn special(&mut self, symbol: CourseSymbolID, points: &[(f64, f64)]) {
        self.event.special_symbols = vec![SpecialSymbol {
            id: SpecialSymbolID::new("special"),
            symbol,
            points: map_points(points),
            angle_degrees: 0.0,
            courses: None,
        }];
    }

    fn bent_leg(&self) -> Leg {
        let mut leg = Leg::new(LegID::new("leg"), self.event.controls[0].id.clone(), self.event.controls[1].id.clone());
        leg.shape = vec![LegSegment { bend: Some(MapPoint { x: 50.0, y: 20.0 }), ..LegSegment::default() }, LegSegment::default()];
        leg
    }
}

fn map_points(points: &[(f64, f64)]) -> Vec<MapPoint> {
    points.iter().map(|&(x, y)| MapPoint { x, y }).collect()
}

fn polyline(points: &[(f64, f64)]) -> FeaturePolyline {
    FeaturePolyline::new(points.iter().map(|&(x, y)| Point::new(x, y)).collect())
}

fn underlay(isom: i64, shape: FeatureShape) -> MapFeature {
    MapFeature::new(FeatureOrigin::Underlay { isom, symbol: format!("{isom}.0") }, shape)
}

fn square(x: f64, y: f64, side: f64) -> Vec<FeaturePolyline> {
    vec![polyline(&[(x, y), (x + side, y), (x + side, y + side), (x, y + side), (x, y)])]
}

fn cliff_at(x: f64) -> MapFeature {
    underlay(201, FeatureShape::Line(polyline(&[(x, -10.0), (x, 10.0)])))
}

fn kinds(findings: &[RuleFinding]) -> Vec<Option<FindingKind>> {
    findings.iter().map(RuleFinding::leg_kind).collect()
}

#[test]
fn a_leg_through_an_area_that_shall_not_be_entered_is_a_warning() {
    let findings = Scene::new().check(&[underlay(520, FeatureShape::Area { rings: square(40.0, -5.0, 10.0) })]);
    assert_eq!(findings.len(), 1);
    let finding = &findings[0];
    assert_eq!(finding.rule_id, "forbidden-crossing");
    assert_eq!(finding.severity, Severity::Warning);
    assert_eq!(finding.leg_kind(), Some(FindingKind::Enters));
    assert!((finding.location.x - 40.0).abs() <= 0.2);
}

#[test]
fn a_hole_in_the_area_is_not_inside() {
    let mut rings = square(30.0, -20.0, 40.0);
    rings.extend(square(35.0, -15.0, 30.0));
    let ring = FeatureShape::Area { rings };
    assert!(ring.contains(Point::new(32.0, 0.0)));
    assert!(!ring.contains(Point::new(50.0, 0.0)));
}

#[test]
fn out_of_bounds_boundary_counts_only_on_courses_that_show_it() {
    let mut scene = Scene::new();
    scene.special(CourseSymbolID::OutOfBoundsBoundary, &[(50.0, -10.0), (50.0, 10.0)]);
    assert_eq!(kinds(&scene.check(&[])), vec![Some(FindingKind::Crosses)]);
    scene.event.special_symbols[0].courses = Some(vec![CourseID::new("other")]);
    assert_eq!(scene.check(&[]), vec![]);
}

#[test]
fn an_out_of_bounds_area_shown_on_the_course_is_a_warning() {
    let mut scene = Scene::new();
    scene.special(CourseSymbolID::OutOfBoundsArea, &[(40.0, -5.0), (50.0, -5.0), (50.0, 5.0), (40.0, 5.0)]);
    let findings = scene.check(&[]);
    assert_eq!(findings.iter().map(|finding| finding.rule_id.as_str()).collect::<Vec<_>>(), vec!["forbidden-crossing"]);
    assert_eq!(findings[0].severity, Severity::Warning);
    scene.event.special_symbols[0].courses = Some(vec![CourseID::new("other")]);
    assert_eq!(scene.check(&[]), vec![]);
}

#[test]
fn an_out_of_bounds_route_may_be_crossed_at_right_angles_only() {
    let mut scene = Scene::new();
    scene.special(CourseSymbolID::OutOfBoundsRoute, &[(50.0, -10.0), (50.0, 10.0)]);
    assert_eq!(scene.check(&[]), vec![]);
    scene.event.special_symbols[0].points = map_points(&[(40.0, -5.0), (60.0, 5.0)]);
    let findings = scene.check(&[]);
    assert_eq!(kinds(&findings), vec![Some(FindingKind::CrossesObliquely)]);
    assert!(findings[0].message.contains("27°"), "{}", findings[0].message);
}

#[test]
fn running_along_an_out_of_bounds_route_is_a_warning() {
    let mut scene = Scene::new();
    scene.special(CourseSymbolID::OutOfBoundsRoute, &[(20.0, 0.1), (60.0, 0.1)]);
    assert_eq!(kinds(&scene.check(&[])), vec![Some(FindingKind::RunsAlong)]);
}

#[test]
fn a_straight_leg_over_an_impassable_cliff_asks_for_a_detour() {
    let findings = Scene::new().check(&[cliff_at(50.0)]);
    let finding = &findings[0];
    assert_eq!(finding.rule_id, "impassable-crossing");
    assert_eq!(finding.severity, Severity::Notice);
    assert!(finding.message.contains("線に沿う"), "{}", finding.message);
}

#[test]
fn a_bent_leg_is_judged_by_the_line_it_is_measured_along() {
    let mut scene = Scene::new();
    scene.event.courses[0].legs = vec![scene.bent_leg()];
    assert_eq!(scene.check(&[cliff_at(50.0)]).len(), 1);
    scene.event.courses[0].legs[0].length_measure = LengthMeasure::AlongPath;
    assert_eq!(scene.check(&[cliff_at(50.0)]), vec![]);
}

#[test]
fn a_control_standing_on_the_feature_is_not_a_crossing() {
    assert_eq!(Scene::new().check(&[cliff_at(100.0)]), vec![]);
}

#[test]
fn features_outside_the_rule_are_ignored() {
    assert_eq!(Scene::new().check(&[underlay(410, FeatureShape::Area { rings: square(40.0, -5.0, 10.0) })]), vec![]);
}

#[test]
fn each_course_is_judged_by_its_own_shape_of_the_leg() {
    let mut scene = Scene::new();
    let mut other = Course::new(CourseID::new("B"), "B", 10000);
    other.elements = scene.event.courses[0].elements.clone();
    let mut leg = scene.bent_leg();
    leg.length_measure = LengthMeasure::AlongPath;
    scene.event.courses[0].legs = vec![leg];
    scene.event.courses.push(other.clone());
    assert_eq!(scene.check(&[cliff_at(50.0)]), vec![]);
    assert_eq!(scene.check_course(&[cliff_at(50.0)], &other).len(), 1);
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect { x, y, width, height }
}

#[test]
fn bounds_overlap_the_way_core_graphics_judges_it() {
    assert!(!cg_intersects(&rect(0.0, 0.0, 5.0, 5.0), &rect(5.0, 0.0, 5.0, 5.0)));
    assert!(!cg_intersects(&rect(0.0, 5.0, 10.0, 0.0), &rect(0.0, 0.0, 10.0, 5.0)));
    assert!(cg_intersects(&rect(0.0, 5.0, 10.0, 0.0), &rect(0.0, 5.0, 10.0, 5.0)));
    assert!(!cg_intersects(&rect(10.0, 10.0, 0.0, 0.0), &rect(0.0, 0.0, 10.0, 10.0)));
    assert!(cg_intersects(&rect(0.0, 0.0, 0.0, 0.0), &rect(0.0, 0.0, 10.0, 10.0)));
    assert!(!cg_intersects(&rect(0.5, 0.0, 98.5, 0.0), &rect(99.5, -10.0, 0.0, 20.0)));
    assert!(cg_intersects(&rect(0.5, 0.0, 98.5, 0.0), &rect(0.5, -10.0, 0.0, 20.0)));
}
