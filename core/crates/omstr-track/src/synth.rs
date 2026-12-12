//! 実データが手元に無いあいだの作例。
//! ねらった癖（方向のブレ、立ち止まり、ルートの違い、GPS のずれ）を入れた軌跡を作る
use crate::geo::{LatLon, LocalFrame, Xy};
use crate::terrain::{Terrain, Vegetation};
use crate::time::format_iso8601;

pub const ORIGIN: LatLon = LatLon { lat: 35.0, lon: 135.0 };
pub const START_EPOCH: f64 = 1_794_445_200.0;

pub fn course() -> Vec<(&'static str, Xy)> {
    vec![
        ("S", Xy::new(0.0, 0.0)),
        ("31", Xy::new(250.0, 180.0)),
        ("32", Xy::new(520.0, 60.0)),
        ("33", Xy::new(430.0, -320.0)),
        ("34", Xy::new(120.0, -260.0)),
        ("35", Xy::new(-150.0, -60.0)),
        ("F", Xy::new(-40.0, 40.0)),
    ]
}

pub const HILL: Xy = Xy { x: 280.0, y: -300.0 };
pub const CONTOUR_INTERVAL_M: f64 = 5.0;

/// 頂上 65m の丘。55m と 60m の等高線は中心から 100m と 50m の円になる
pub fn elevation(p: Xy) -> f64 {
    50.0 + 15.0 * (1.0 - p.distance(HILL) / 150.0).max(0.0)
}

pub fn contours() -> Vec<Vec<Xy>> {
    [100.0, 50.0]
        .into_iter()
        .map(|radius: f64| {
            (0..=72)
                .map(|i| {
                    let angle = (i as f64 * 5.0).to_radians();
                    HILL.add(Xy::new(angle.cos(), angle.sin()).scale(radius))
                })
                .collect()
        })
        .collect()
}

/// 31→32 の直線上に置いた、歩く程度の藪
pub fn thicket() -> Vec<Xy> {
    vec![Xy::new(345.0, 80.0), Xy::new(425.0, 80.0), Xy::new(425.0, 160.0), Xy::new(345.0, 160.0)]
}

pub fn terrain() -> Terrain {
    let mut terrain = Terrain::new(CONTOUR_INTERVAL_M);
    for contour in contours() {
        terrain.add_contour(contour);
    }
    terrain.add_area(Vegetation::Walk, vec![thicket()]);
    terrain
}

fn speed_factor(class: Vegetation) -> f64 {
    match class {
        Vegetation::Open => 1.1,
        Vegetation::Forest => 1.0,
        Vegetation::Slow => 0.75,
        Vegetation::Walk => 0.5,
        Vegetation::Fight => 0.25,
    }
}

pub fn course_csv(frame: &LocalFrame) -> String {
    course()
        .into_iter()
        .map(|(code, xy)| {
            let p = frame.to_lat_lon(xy);
            format!("{code},{:.7},{:.7}\n", p.lat, p.lon)
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub enum Move {
    To(Xy, f64),
    Wait(f64),
}

#[derive(Clone, Debug)]
pub struct Runner {
    pub name: &'static str,
    pub start_delay_s: f64,
    pub gps_offset: Xy,
    pub noise_m: f64,
    pub moves: Vec<Move>,
}

fn control(code: &str) -> Xy {
    course().into_iter().find(|(c, _)| *c == code).unwrap().1
}

pub fn runners() -> Vec<Runner> {
    let to = |code: &str, speed: f64| Move::To(control(code), speed);
    let approach = [Move::To(Xy::new(-150.0, 120.0), 1.2), Move::To(Xy::new(5.0, 5.0), 1.2), Move::Wait(20.0)];
    let leave = Move::To(Xy::new(-40.0, 160.0), 1.0);
    vec![
        Runner {
            name: "自分",
            start_delay_s: 0.0,
            gps_offset: Xy::new(6.0, -4.0),
            noise_m: 2.0,
            moves: [
                &approach[..],
                &[
                    to("31", 3.2),
                    to("32", 3.2),
                    Move::To(Xy::new(700.0, 0.0), 3.2),
                    to("33", 3.2),
                    Move::To(Xy::new(135.0, -235.0), 3.2),
                    Move::To(Xy::new(95.0, -245.0), 2.0),
                    Move::To(Xy::new(100.0, -275.0), 2.0),
                    to("34", 2.0),
                    Move::To(Xy::new(-15.0, -160.0), 3.0),
                    Move::Wait(25.0),
                    to("35", 3.0),
                    to("F", 3.6),
                    leave,
                ],
            ]
            .concat(),
        },
        Runner {
            name: "Aさん",
            start_delay_s: 240.0,
            gps_offset: Xy::new(14.0, -9.0),
            noise_m: 2.0,
            moves: [
                &approach[..],
                &[
                    to("31", 3.6),
                    to("32", 3.6),
                    to("33", 3.6),
                    Move::To(Xy::new(470.0, -260.0), 3.6),
                    to("34", 3.6),
                    Move::To(zigzag(80.0, 25.0), 3.6),
                    Move::To(zigzag(130.0, -25.0), 3.6),
                    Move::To(zigzag(180.0, 25.0), 3.6),
                    Move::To(zigzag(230.0, -25.0), 3.6),
                    to("35", 3.6),
                    to("F", 3.9),
                    leave,
                ],
            ]
            .concat(),
        },
        Runner {
            name: "Bさん",
            start_delay_s: 480.0,
            gps_offset: Xy::new(-5.0, 3.0),
            noise_m: 4.0,
            moves: [
                &approach[..],
                &[
                    to("31", 3.4),
                    Move::To(Xy::new(400.0, 250.0), 3.8),
                    to("32", 3.8),
                    to("33", 3.4),
                    Move::Wait(8.0),
                    to("34", 3.4),
                    to("35", 3.4),
                    to("F", 3.8),
                    leave,
                ],
            ]
            .concat(),
        },
    ]
}

fn zigzag(along: f64, aside: f64) -> Xy {
    let (from, to) = (control("34"), control("35"));
    let direction = to.sub(from).normalized().unwrap();
    let normal = Xy::new(direction.y, -direction.x);
    from.add(direction.scale(along)).add(normal.scale(aside))
}

/// 1 秒ずつ進め、藪では遅くする
fn truth(runner: &Runner, terrain: &Terrain) -> Vec<(Xy, f64)> {
    let mut position = Xy::new(-300.0, 200.0);
    let mut seconds = vec![(position, 0.0)];
    for step in &runner.moves {
        match *step {
            Move::To(target, speed) => loop {
                let remaining = position.distance(target);
                if remaining < 1e-6 {
                    break;
                }
                let speed = speed * speed_factor(terrain.vegetation_at(position));
                position = position.add(target.sub(position).scale(speed.min(remaining) / remaining));
                seconds.push((position, speed));
            },
            Move::Wait(duration) => seconds.extend((0..duration as usize).map(|_| (position, 0.0))),
        }
    }
    seconds
}

pub fn gpx(runner: &Runner, frame: &LocalFrame) -> String {
    let mut random = Lcg(runner.name.bytes().fold(17u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
    let mut points = String::new();
    for (second, (truth, speed)) in truth(runner, &terrain()).into_iter().enumerate() {
        let second = second as f64;
        let noise = Xy::new(random.gaussian(), random.gaussian()).scale(runner.noise_m);
        let measured = truth.add(runner.gps_offset).add(noise);
        let p = frame.to_lat_lon(measured);
        let elevation = elevation(truth);
        let heart_rate = if speed > 0.0 { 145.0 + 8.0 * (speed - 3.0) } else { 128.0 };
        points.push_str(&format!(
            "<trkpt lat=\"{:.7}\" lon=\"{:.7}\"><ele>{elevation:.1}</ele><time>{}</time>\
<extensions><gpxtpx:TrackPointExtension><gpxtpx:hr>{heart_rate:.0}</gpxtpx:hr></gpxtpx:TrackPointExtension></extensions></trkpt>\n",
            p.lat,
            p.lon,
            format_iso8601(START_EPOCH + runner.start_delay_s + second)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<gpx version=\"1.1\" creator=\"omstr-track synth\" xmlns=\"http://www.topografix.com/GPX/1/1\" \
xmlns:gpxtpx=\"http://www.garmin.com/xmlschemas/TrackPointExtension/v1\">\n\
<trk><name>{}</name><trkseg>\n{points}</trkseg></trk></gpx>\n",
        runner.name
    )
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
