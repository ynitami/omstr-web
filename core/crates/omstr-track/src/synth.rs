//! テストと試しの走りに使う作例。
//! 合成の大会（omstr-model の Event）と、ねらった癖を入れた軌跡と、その本当の通過時刻を作る
use omstr_model::event::{
    Control, ControlID, ControlKind, Course, CourseControl, CourseControlID, CourseElement, CourseID, Event, Underlay, UnderlayID,
    UnderlayKind,
};
use omstr_model::forking::{Branch, BranchID, Fork, ForkID, Loop, LoopID};
use omstr_model::geodesy::GridReference;
use omstr_model::primitives::MapPoint;

use crate::candidates::CandidateKind;
use crate::course::{ControlRole, PublishedControl, PublishedCourse, PublishedVariation};
use crate::frame::{MapFrame, MapGeoreference};
use crate::geo::Xy;
use crate::map::{MapFeatures, Relief, ReliefContour, SpotHeight, Vegetation, VegetationArea};
use crate::plan::{Plan, PlanControl, PlanHow, PlanLeg, PlanWhen, PLAN_SCHEMA};
use crate::report::MapMillimetres;
use crate::time::format_iso8601;

pub const MAP_SCALE: i64 = 10_000;
pub const START_EPOCH: f64 = 1_794_445_200.0;
pub const STRAIGHT: &str = "straight";
pub const FORKED: &str = "forked";
pub const BUTTERFLY: &str = "butterfly";
pub const MAPPED: &str = "mapped";
pub const CONTOUR_INTERVAL_M: f64 = 5.0;
pub const HILL: Xy = Xy::new(1500.0, 300.0);
pub const HILL_HEIGHT_M: f64 = 20.0;
pub const BARRIER_ISOMS: [i64; 2] = [201, 518];
pub const IMPASSABLE_ISOMS: [i64; 3] = [301, 520, 411];
pub const WALL: [Xy; 2] = [Xy::new(1650.0, -200.0), Xy::new(1750.0, -200.0)];
pub const FORBIDDEN_AREA: [Xy; 2] = [Xy::new(1200.0, -260.0), Xy::new(1300.0, -190.0)];
pub const IMPASSABLE_VEGETATION: [Xy; 2] = [Xy::new(1400.0, -280.0), Xy::new(1460.0, -220.0)];
pub const KNOLL: Xy = Xy::new(125.0, 90.0);
pub const FINISH_PATH: [Xy; 2] = [Xy::new(-150.0, -60.0), Xy::new(-40.0, 40.0)];
pub const FORK_THICKET: [Xy; 2] = [Xy::new(445.0, 10.0), Xy::new(475.0, 40.0)];
pub const LOOP_UNDERGROWTH: [Xy; 2] = [Xy::new(335.0, -130.0), Xy::new(365.0, -100.0)];

/// 地図の上での位置（m）。1:10000 なので地図の mm はこの 1/10
pub fn controls() -> Vec<(&'static str, ControlKind, Xy)> {
    vec![
        ("S", ControlKind::Start, Xy::new(0.0, 0.0)),
        ("31", ControlKind::Control, Xy::new(250.0, 180.0)),
        ("32", ControlKind::Control, Xy::new(520.0, 60.0)),
        ("33", ControlKind::Control, Xy::new(430.0, -320.0)),
        ("34", ControlKind::Control, Xy::new(120.0, -260.0)),
        ("35", ControlKind::Control, Xy::new(-150.0, -60.0)),
        ("36", ControlKind::Control, Xy::new(250.0, -80.0)),
        ("37", ControlKind::Control, Xy::new(450.0, -150.0)),
        ("38", ControlKind::Control, Xy::new(60.0, -200.0)),
        ("41", ControlKind::Control, Xy::new(380.0, 250.0)),
        ("42", ControlKind::Control, Xy::new(400.0, -10.0)),
        ("F", ControlKind::Finish, Xy::new(-40.0, 40.0)),
        ("S2", ControlKind::Start, Xy::new(1000.0, 0.0)),
        ("61", ControlKind::Control, Xy::new(1300.0, 0.0)),
        ("62", ControlKind::Control, Xy::new(1700.0, 0.0)),
        ("63", ControlKind::Control, Xy::new(1700.0, 300.0)),
        ("64", ControlKind::Control, Xy::new(1300.0, 300.0)),
        ("65", ControlKind::Control, Xy::new(1000.0, 300.0)),
        ("F2", ControlKind::Finish, Xy::new(1000.0, 150.0)),
    ]
}

pub fn control(code: &str) -> Xy {
    controls().into_iter().find(|(c, _, _)| *c == code).map(|(_, _, xy)| xy).expect("a synthetic control")
}

/// 直線（S 31 32 33 34 35 F）、分岐（31 の後に 41 か 42）、蝶（36 を中心に 37 と 38 の輪）
pub fn grid_reference() -> GridReference {
    GridReference { epsg: Some(6674), ..GridReference::new(-91_000.0, -110_000.0, 0.0, MAP_SCALE as f64) }
}

pub fn event() -> Event {
    let mut event = Event::new("合成の大会", MAP_SCALE);
    let mut underlay = Underlay::new(UnderlayID::new("map"), UnderlayKind::Ocad, "map.ocd");
    underlay.grid_reference = Some(grid_reference());
    event.reference_underlay_id = Some(underlay.id.clone());
    event.underlays.push(underlay);
    for (code, kind, xy) in controls() {
        event.controls.push(Control::new(ControlID::new(code), code, kind, MapPoint::new(xy.x / 10.0, xy.y / 10.0)));
    }

    let mut placements = 0;
    let mut c = |code: &str| {
        placements += 1;
        CourseControl::new(CourseControlID::new(format!("{code}@{placements}")), ControlID::new(code))
    };
    let mut cs = |codes: &str| codes.split(' ').map(|code| CourseElement::Control(c(code))).collect::<Vec<_>>();

    let straight = cs("S 31 32 33 34 35 F");
    let fork = Fork {
        id: ForkID::new("fork"),
        branches: vec![
            Branch { id: BranchID::new("fork-a"), elements: cs("41") },
            Branch { id: BranchID::new("fork-b"), elements: cs("42") },
        ],
    };
    let forked = [cs("S 31"), vec![CourseElement::Fork(fork.id.clone())], cs("32 F")].concat();
    let center = cs("36").remove(0);
    let CourseElement::Control(center) = center else { unreachable!() };
    let butterfly = Loop {
        id: LoopID::new("loop"),
        center,
        branches: vec![
            Branch { id: BranchID::new("loop-a"), elements: cs("37") },
            Branch { id: BranchID::new("loop-b"), elements: cs("38") },
        ],
    };
    let butterfly = [cs("S 31"), vec![CourseElement::Loop(butterfly)], cs("F")].concat();
    let mapped = cs("S2 61 62 63 64 65 F2");

    event.set_fork(fork).expect("a valid fork");
    for (id, elements) in [(STRAIGHT, straight), (FORKED, forked), (BUTTERFLY, butterfly), (MAPPED, mapped)] {
        let mut course = Course::new(CourseID::new(id), id, MAP_SCALE);
        course.elements = elements;
        event.courses.push(course);
    }
    event
}

pub fn course(id: &str) -> PublishedCourse {
    PublishedCourse::from_event(&event(), &CourseID::new(id)).expect("a synthetic course publishes")
}

fn paper(x: f64, y: f64) -> MapPoint {
    MapPoint::new(x / 10.0, y / 10.0)
}

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<MapPoint> {
    vec![paper(x0, y0), paper(x1, y0), paper(x1, y1), paper(x0, y1)]
}

fn circle(center: Xy, radius: f64, sides: usize) -> Vec<MapPoint> {
    (0..=sides)
        .map(|i| {
            let angle = std::f64::consts::TAU * (i % sides) as f64 / sides as f64;
            paper(center.x + radius * angle.cos(), center.y + radius * angle.sin())
        })
        .collect()
}

pub fn hill_height(at: Xy) -> f64 {
    let r = at.distance(HILL);
    (HILL_HEIGHT_M - r / (25.0 / CONTOUR_INTERVAL_M)).max(0.0)
}

pub fn map_features() -> MapFeatures {
    let mut features = MapFeatures::new(CONTOUR_INTERVAL_M);
    for radius in [25.0, 50.0, 75.0] {
        features.contours.push(circle(HILL, radius, 48));
    }
    features.vegetation.push(VegetationArea { class: Vegetation::Fight, rings: vec![rectangle(1400.0, -50.0, 1460.0, 50.0)] });
    features.paths.push(vec![paper(1700.0, 0.0), paper(1850.0, 0.0), paper(1850.0, 300.0), paper(1700.0, 300.0)]);
    features.barriers.push(vec![paper(1500.0, -150.0), paper(1600.0, -150.0)]);
    let mut lake = circle(Xy::new(1150.0, 120.0), 30.0, 8);
    lake.pop();
    features.impassable.push(vec![lake]);
    features.barriers.push(WALL.iter().map(|p| paper(p.x, p.y)).collect());
    let [low, high] = FORBIDDEN_AREA;
    features.impassable.push(vec![rectangle(low.x, low.y, high.x, high.y)]);
    let [low, high] = IMPASSABLE_VEGETATION;
    features.impassable.push(vec![rectangle(low.x, low.y, high.x, high.y)]);

    for radius in [20.0, 40.0] {
        features.contours.push(circle(KNOLL, radius, 32));
    }
    features.paths.push(FINISH_PATH.iter().map(|p| paper(p.x, p.y)).collect());
    let [low, high] = FORK_THICKET;
    features.vegetation.push(VegetationArea { class: Vegetation::Walk, rings: vec![rectangle(low.x, low.y, high.x, high.y)] });
    let [low, high] = LOOP_UNDERGROWTH;
    features.vegetation.push(VegetationArea { class: Vegetation::Slow, rings: vec![rectangle(low.x, low.y, high.x, high.y)] });
    features
}

#[cfg(feature = "ocad")]
pub fn map_ocd() -> Vec<u8> {
    map_features().to_ocad_with_obstacle_isoms(&grid_reference(), &BARRIER_ISOMS, &IMPASSABLE_ISOMS).expect("the synthetic map writes")
}

pub const ELEVATION_PLAIN_M: f64 = 102.5;
pub const RIDGE: Xy = Xy::new(0.0, 0.0);
pub const CRAG: Xy = Xy::new(0.0, 360.0);
pub const SINK: Xy = Xy::new(380.0, 0.0);
pub const POND: Xy = Xy::new(-380.0, 0.0);
pub const POND_LEVEL_M: f64 = 93.0;
pub const POND_RADIUS_M: f64 = 30.0;
pub const LONE_KNOLL: Xy = Xy::new(1000.0, 0.0);

fn dome(top_contour_m: f64, radius: f64, r: f64, sign: f64) -> f64 {
    top_contour_m + sign * CONTOUR_INTERVAL_M / 2.0 * (1.0 - (r / radius).powi(2))
}

pub fn elevation_truth(at: Xy) -> Option<f64> {
    let (ridge, crag, sink, pond) = (at.distance(RIDGE), at.distance(CRAG), at.distance(SINK), at.distance(POND));
    let plain = ELEVATION_PLAIN_M;
    Some(if ridge <= 25.0 {
        dome(125.0, 25.0, ridge, 1.0)
    } else if crag <= 12.5 {
        dome(120.0, 12.5, crag, 1.0)
    } else if sink <= 25.0 {
        dome(90.0, 25.0, sink, -1.0)
    } else if pond <= POND_RADIUS_M {
        POND_LEVEL_M
    } else if pond <= 50.0 {
        POND_LEVEL_M + (pond - POND_RADIUS_M) / 10.0
    } else if at.distance(LONE_KNOLL) <= 60.0 {
        return None;
    } else {
        let hills = (130.0 - 0.2 * ridge).max(125.0 - 0.4 * crag);
        let hollows = (85.0 + 0.2 * sink).min(95.0 + (pond - 50.0) / 6.0);
        plain.max(hills).min(if hills > plain { f64::INFINITY } else { hollows })
    })
}

fn arc(center: Xy, radius: f64, from_degrees: f64, to_degrees: f64, sides: usize) -> Vec<MapPoint> {
    (0..=sides)
        .map(|i| {
            let angle = (from_degrees + (to_degrees - from_degrees) * i as f64 / sides as f64).to_radians();
            paper(center.x + radius * angle.cos(), center.y + radius * angle.sin())
        })
        .collect()
}

fn tick(center: Xy, radius: f64, degrees: f64, outward_m: f64) -> Vec<MapPoint> {
    let direction = Xy::new(degrees.to_radians().cos(), degrees.to_radians().sin());
    let on = center + direction.scale(radius);
    let end = on + direction.scale(outward_m);
    vec![paper(on.x, on.y), paper(end.x, end.y)]
}

pub fn elevation_map_features() -> MapFeatures {
    let mut features = MapFeatures::new(CONTOUR_INTERVAL_M);
    for radius in [125.0, 100.0, 75.0, 50.0] {
        features.contours.push(circle(RIDGE, radius, 72));
    }
    features.index_contours.push(circle(RIDGE, 25.0, 32));
    features.form_lines.push(arc(RIDGE, 62.5, 200.0, 340.0, 24));
    features.knolls.push(paper(RIDGE.x, RIDGE.y));

    for radius in [50.0, 37.5, 25.0, 12.5] {
        features.contours.push(circle(CRAG, radius, 48));
    }
    for degrees in [0.0, 90.0, 180.0, 270.0] {
        features.slope_lines.push(tick(CRAG, 37.5, degrees, 4.0));
    }

    features.index_contours.push(circle(SINK, 75.0, 64));
    features.contours.push(circle(SINK, 50.0, 48));
    features.relief_contours.push(ReliefContour { relief: Relief::Hollow, line: circle(SINK, 25.0, 32) });
    for degrees in [45.0, 225.0] {
        features.slope_lines.push(tick(SINK, 50.0, degrees, -4.0));
    }
    features.hollows.push(paper(SINK.x, SINK.y));

    features.index_contours.push(circle(POND, 80.0, 64));
    features.contours.push(circle(POND, 50.0, 48));
    let mut pond = circle(POND, POND_RADIUS_M, 24);
    pond.pop();
    features.impassable.push(vec![pond.clone()]);
    features.water.push(vec![pond]);
    features.spot_heights.push(SpotHeight { at: paper(POND.x, POND.y), height_m: POND_LEVEL_M });

    for radius in [40.0, 20.0] {
        features.contours.push(circle(LONE_KNOLL, radius, 32));
    }
    features
}

pub fn frame() -> MapFrame {
    let event = event();
    MapFrame::new(&MapGeoreference::from(&event.georeferencer().unwrap())).unwrap()
}

#[derive(Clone, Debug)]
pub enum Move {
    To(Xy, f64),
    Wait(f64),
    /// 着いた（スタートでは出た）時刻を本当の通過として残す
    Punch(&'static str),
}

#[derive(Clone, Debug)]
pub struct Runner {
    pub name: &'static str,
    pub start_delay_s: f64,
    pub gps_offset: Xy,
    pub noise_m: f64,
    pub moves: Vec<Move>,
}

/// 走り、本当の通過時刻（スタートからの秒ではなく GPX と同じ時刻）
pub struct Synthetic {
    pub gpx: String,
    pub punches: Vec<(&'static str, f64)>,
}

fn to(code: &'static str, speed: f64) -> [Move; 2] {
    [Move::To(control(code), speed), Move::Punch(code)]
}

fn approach() -> Vec<Move> {
    vec![Move::To(Xy::new(-150.0, 120.0), 1.2), Move::To(Xy::new(0.0, 0.0), 1.2), Move::Wait(20.0), Move::Punch("S")]
}

fn leave() -> Move {
    Move::To(Xy::new(-40.0, 160.0), 1.0)
}

fn along(from: &str, to: &str, distance: f64, aside: f64) -> Xy {
    let (a, b) = (control(from), control(to));
    let direction = (b - a).normalized().unwrap();
    let normal = Xy::new(direction.y, -direction.x);
    a + direction.scale(distance) + normal.scale(aside)
}

fn route(parts: &[&[Move]]) -> Vec<Move> {
    parts.concat()
}

/// 直線のコースの 4 人。
/// 自分は 32→33 で大きくそれ、34→35 で 25 秒止まる。A さんは 34→35 でジグザグ。
/// B さんは 31→32 を回り込み、34→35 の途中で引き返す。C さんは 33 を飛ばす
pub fn straight_runners() -> Vec<Runner> {
    let a = approach();
    vec![
        Runner {
            name: "自分",
            start_delay_s: 0.0,
            gps_offset: Xy::new(6.0, -4.0),
            noise_m: 2.0,
            moves: route(&[
                &a,
                &to("31", 3.2),
                &to("32", 3.2),
                &[Move::To(Xy::new(700.0, 0.0), 3.2)],
                &to("33", 3.2),
                &to("34", 3.2),
                &[Move::To(along("34", "35", 130.0, 0.0), 3.0), Move::Wait(25.0)],
                &to("35", 3.0),
                &to("F", 3.6),
                &[leave()],
            ]),
        },
        Runner {
            name: "Aさん",
            start_delay_s: 240.0,
            gps_offset: Xy::new(14.0, -9.0),
            noise_m: 2.0,
            moves: route(&[
                &a,
                &to("31", 3.6),
                &to("32", 3.6),
                &to("33", 3.6),
                &to("34", 3.6),
                &[
                    Move::To(along("34", "35", 80.0, 25.0), 3.6),
                    Move::To(along("34", "35", 130.0, -25.0), 3.6),
                    Move::To(along("34", "35", 180.0, 25.0), 3.6),
                    Move::To(along("34", "35", 230.0, -25.0), 3.6),
                ],
                &to("35", 3.6),
                &to("F", 3.9),
                &[leave()],
            ]),
        },
        Runner {
            name: "Bさん",
            start_delay_s: 480.0,
            gps_offset: Xy::new(-5.0, 3.0),
            noise_m: 4.0,
            moves: route(&[
                &a,
                &to("31", 3.4),
                &[Move::To(Xy::new(400.0, 250.0), 3.8)],
                &to("32", 3.8),
                &to("33", 3.4),
                &[Move::Wait(8.0)],
                &to("34", 3.4),
                &[Move::To(along("34", "35", 160.0, 0.0), 3.4), Move::To(along("34", "35", 100.0, 0.0), 3.0)],
                &to("35", 3.4),
                &to("F", 3.8),
                &[leave()],
            ]),
        },
        Runner {
            name: "Cさん",
            start_delay_s: 720.0,
            gps_offset: Xy::new(3.0, 8.0),
            noise_m: 2.0,
            moves: route(&[&a, &to("31", 3.3), &to("32", 3.3), &to("34", 3.3), &to("35", 3.3), &to("F", 3.6), &[leave()]]),
        },
    ]
}

/// 分岐のコースの 2 人。D さんは 41、E さんは 42 を通る
pub fn forked_runners() -> Vec<Runner> {
    let a = approach();
    let runner = |name, delay, via: &'static str, offset| Runner {
        name,
        start_delay_s: delay,
        gps_offset: offset,
        noise_m: 2.0,
        moves: route(&[&a, &to("31", 3.4), &to(via, 3.4), &to("32", 3.4), &to("F", 3.6), &[leave()]]),
    };
    vec![runner("Dさん", 0.0, "41", Xy::new(-8.0, 5.0)), runner("Eさん", 120.0, "42", Xy::new(10.0, 4.0))]
}

/// 蝶のコースの 1 人。38 の輪を先に回る
pub fn butterfly_runners() -> Vec<Runner> {
    vec![Runner {
        name: "Gさん",
        start_delay_s: 0.0,
        gps_offset: Xy::new(12.0, -7.0),
        noise_m: 2.0,
        moves: route(&[
            &approach(),
            &to("31", 3.4),
            &to("36", 3.4),
            &to("38", 3.4),
            &to("36", 3.4),
            &to("37", 3.4),
            &to("36", 3.4),
            &to("F", 3.6),
            &[leave()],
        ]),
    }]
}

fn start_at(code: &'static str) -> Vec<Move> {
    vec![Move::To(Xy::new(900.0, 100.0), 3.0), Move::To(control(code), 1.2), Move::Wait(20.0), Move::Punch(code)]
}

fn leave_mapped() -> Move {
    Move::To(Xy::new(850.0, 150.0), 1.0)
}

fn by(points: &[(f64, f64)], speed: f64) -> Vec<Move> {
    points.iter().map(|(x, y)| Move::To(Xy::new(*x, *y), speed)).collect()
}

/// 地図のあるコースの 4 人。植え込んだ理由の候補は次の通り。
/// H さん: 61→62 で藪を北へ回り込む（avoids_rough）、63→64 で丘を歩いて登る（climb）、64→65 で地図に理由のない減速（hesitation）。
/// I さん: 61→62 で藪をまっすぐ抜ける（rough）、62→63 で道を回る（path）、65→F2 で引き返す（direction）。
/// J さん: 63→64 で丘を北へ回る（avoids_climb）、64→65 で南へ出てしまう（direction、誤った脱出）。
/// K さん: S2→61 で南へそれる（direction）、64→65 で 25 秒止まる（stop）
pub fn mapped_runners() -> Vec<Runner> {
    let s = start_at("S2");
    let around_thicket = by(&[(1400.0, 60.0), (1460.0, 60.0)], 3.4);
    vec![
        Runner {
            name: "Hさん",
            start_delay_s: 0.0,
            gps_offset: Xy::new(7.0, -5.0),
            noise_m: 2.0,
            moves: route(&[
                &s,
                &to("61", 3.4),
                &by(&[(1340.0, 100.0), (1660.0, 100.0)], 3.4),
                &to("62", 3.4),
                &to("63", 3.4),
                &by(&[(1540.0, 300.0)], 3.4),
                &by(&[(1500.0, 300.0)], 1.0),
                &to("64", 3.4),
                &by(&[(1240.0, 300.0)], 3.4),
                &by(&[(1200.0, 300.0)], 1.0),
                &to("65", 3.4),
                &to("F2", 3.6),
                &[leave_mapped()],
            ]),
        },
        Runner {
            name: "Iさん",
            start_delay_s: 200.0,
            gps_offset: Xy::new(-6.0, 9.0),
            noise_m: 2.0,
            moves: route(&[
                &s,
                &to("61", 3.4),
                &by(&[(1400.0, 0.0)], 3.4),
                &by(&[(1460.0, 0.0)], 1.0),
                &to("62", 3.4),
                &by(&[(1850.0, 0.0), (1850.0, 300.0)], 3.4),
                &to("63", 3.4),
                &to("64", 3.4),
                &to("65", 3.4),
                &by(&[(1000.0, 190.0), (1000.0, 260.0)], 3.4),
                &to("F2", 3.6),
                &[leave_mapped()],
            ]),
        },
        Runner {
            name: "Jさん",
            start_delay_s: 400.0,
            gps_offset: Xy::new(10.0, 4.0),
            noise_m: 2.0,
            moves: route(&[
                &s,
                &to("61", 3.4),
                &around_thicket,
                &to("62", 3.4),
                &to("63", 3.4),
                &by(&[(1660.0, 420.0), (1340.0, 420.0)], 3.4),
                &to("64", 3.4),
                &by(&[(1300.0, 180.0)], 3.4),
                &to("65", 3.4),
                &to("F2", 3.6),
                &[leave_mapped()],
            ]),
        },
        Runner {
            name: "Kさん",
            start_delay_s: 600.0,
            gps_offset: Xy::new(-9.0, -6.0),
            noise_m: 2.0,
            moves: route(&[
                &s,
                &by(&[(1050.0, -200.0)], 3.4),
                &to("61", 3.4),
                &around_thicket,
                &to("62", 3.4),
                &to("63", 3.4),
                &to("64", 3.4),
                &by(&[(1150.0, 300.0)], 3.4),
                &[Move::Wait(25.0)],
                &to("65", 3.4),
                &to("F2", 3.6),
                &[leave_mapped()],
            ]),
        },
    ]
}

/// 時刻を連続に進めて折れ点と着いた時刻を求め、1 秒ごとの位置はその間を補う
fn truth(runner: &Runner) -> (Vec<Xy>, Vec<(&'static str, f64)>) {
    let mut position = Xy::new(-300.0, 200.0);
    let mut clock = 0.0;
    let mut corners = vec![(0.0, position)];
    let mut punches = Vec::new();
    for step in &runner.moves {
        match *step {
            Move::To(target, speed) => {
                clock += position.distance(target) / speed;
                position = target;
            }
            Move::Wait(duration) => clock += duration,
            Move::Punch(code) => punches.push((code, clock)),
        }
        corners.push((clock, position));
    }
    let seconds = (0..=clock.ceil() as usize)
        .map(|second| {
            let time = second as f64;
            let after = corners.partition_point(|(t, _)| *t < time).min(corners.len() - 1);
            let (t1, p1) = corners[after];
            let (t0, p0) = corners[after.saturating_sub(1)];
            if t1 <= t0 {
                return p1;
            }
            p0 + (p1 - p0).scale(((time - t0) / (t1 - t0)).clamp(0.0, 1.0))
        })
        .collect();
    (seconds, punches)
}

pub fn synthesize(runner: &Runner, frame: &MapFrame) -> Synthetic {
    let mut random = Lcg(runner.name.bytes().fold(17u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
    let start = START_EPOCH + runner.start_delay_s;
    let (seconds, punches) = truth(runner);
    let mut points = String::new();
    for (second, truth) in seconds.iter().enumerate() {
        let noise = Xy::new(random.gaussian(), random.gaussian()).scale(runner.noise_m);
        let p = frame.to_geographic(*truth + runner.gps_offset + noise);
        let elevation = 50.0 + 0.02 * truth.y + hill_height(*truth);
        points.push_str(&format!(
            "<trkpt lat=\"{:.8}\" lon=\"{:.8}\"><ele>{elevation:.1}</ele><time>{}</time>\
<extensions><gpxtpx:TrackPointExtension><gpxtpx:hr>{}</gpxtpx:hr><gpxtpx:cad>88</gpxtpx:cad></gpxtpx:TrackPointExtension></extensions></trkpt>\n",
            p.latitude,
            p.longitude,
            format_iso8601(start + second as f64),
            140 + second % 20
        ));
    }
    let gpx = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<gpx version=\"1.1\" creator=\"omstr-track synth\" xmlns=\"http://www.topografix.com/GPX/1/1\" \
xmlns:gpxtpx=\"http://www.garmin.com/xmlschemas/TrackPointExtension/v1\">\n\
<trk><name>{}</name><trkseg>\n{points}</trkseg></trk></gpx>\n",
        runner.name
    );
    Synthetic { gpx, punches: punches.into_iter().map(|(code, s)| (code, start + s)).collect() }
}

struct Lcg(u64);

impl Lcg {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn gaussian(&mut self) -> f64 {
        (0..4).map(|_| self.uniform()).sum::<f64>() - 2.0
    }
}

pub const JUDGED: &str = "judged";

/// 判定を確かめるコース（m）。どの区間も地物の無い所を通るので、プランの線はどれも直線でよい
pub const JUDGED_CONTROLS: [(&str, ControlRole, Xy); 7] = [
    ("JS", ControlRole::Start, Xy::new(0.0, -1000.0)),
    ("71", ControlRole::Control, Xy::new(500.0, -1000.0)),
    ("72", ControlRole::Control, Xy::new(500.0, -500.0)),
    ("73", ControlRole::Control, Xy::new(1000.0, -500.0)),
    ("74", ControlRole::Control, Xy::new(1000.0, -1100.0)),
    ("75", ControlRole::Control, Xy::new(1900.0, -1100.0)),
    ("JF", ControlRole::Finish, Xy::new(1900.0, -700.0)),
];

pub fn judged_control(code: &str) -> Xy {
    JUDGED_CONTROLS.iter().find(|(c, _, _)| *c == code).map(|(_, _, xy)| *xy).expect("a judged control")
}

pub fn judged_course() -> PublishedCourse {
    PublishedCourse {
        name: JUDGED.to_string(),
        georeference: MapGeoreference::from(&event().georeferencer().expect("the synthetic event has a georeference")),
        controls: JUDGED_CONTROLS.iter().map(|(code, role, xy)| PublishedControl { code: code.to_string(), role: *role, map: paper(xy.x, xy.y) }).collect(),
        variations: vec![PublishedVariation { code: JUDGED.to_string(), name: JUDGED.to_string(), sequence: (0..JUDGED_CONTROLS.len()).collect() }],
        variations_truncated: false,
    }
}

pub fn plan_point(xy: Xy) -> MapMillimetres {
    MapMillimetres { x: xy.x / 10.0, y: xy.y / 10.0 }
}

/// 候補を選んだ走った後のプランの区間。points は m
pub fn plan_leg(from: &str, to: &str, points: &[Xy], candidate: CandidateKind) -> PlanLeg {
    PlanLeg {
        from: from.to_string(),
        to: to.to_string(),
        how: PlanHow::Chosen,
        candidate: Some(candidate),
        when: PlanWhen::After,
        track_hidden: Some(true),
        points: points.iter().map(|p| plan_point(*p)).collect(),
        shape: None,
    }
}

/// 判定のコースの並びを確かめ、すべての区間を直線で決めたプラン
pub fn judged_plan() -> Plan {
    let codes: Vec<&str> = JUDGED_CONTROLS.iter().map(|(code, _, _)| *code).collect();
    Plan {
        schema: PLAN_SCHEMA.to_string(),
        sequence: codes.iter().map(|code| PlanControl { code: code.to_string(), map: None, how: None }).collect(),
        legs: codes.windows(2).map(|pair| plan_leg(pair[0], pair[1], &[judged_control(pair[0]), judged_control(pair[1])], CandidateKind::Easiest)).collect(),
    }
}

/// 判定のコースの区間ごとの動き。区間 i は i 番目のコントロールを出て i + 1 番目で終わる
pub fn judged_legs(speed: f64) -> Vec<Vec<Move>> {
    JUDGED_CONTROLS.windows(2).map(|pair| vec![Move::To(pair[1].2, speed), Move::Punch(pair[1].0)]).collect()
}

/// 判定のコースを、区間ごとの動きで走る。最後に円から歩いて離れる
pub fn judged_runner(name: &'static str, noise_m: f64, legs: Vec<Vec<Move>>) -> Runner {
    let start = judged_control("JS");
    let finish = judged_control("JF");
    let mut moves = vec![Move::To(start + Xy::new(-150.0, 100.0), 4.0), Move::To(start, 1.2), Move::Wait(20.0), Move::Punch("JS")];
    moves.extend(legs.into_iter().flatten());
    moves.push(Move::To(finish + Xy::new(60.0, 80.0), 1.0));
    Runner { name, start_delay_s: 0.0, gps_offset: Xy::default(), noise_m, moves }
}
