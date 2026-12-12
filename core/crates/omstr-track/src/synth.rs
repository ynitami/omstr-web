//! 実データが手元に無いあいだの作例。
//! ねらった癖（方向のブレ、立ち止まり、ルートの違い、GPS のずれ）を入れた軌跡を作る
use crate::geo::{LatLon, LocalFrame, Xy};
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
                    to("34", 3.2),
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
                &[to("31", 3.6), to("32", 3.6), to("33", 3.6), to("34", 3.6), to("35", 3.6), to("F", 3.9), leave],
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

struct Knot {
    time: f64,
    position: Xy,
    speed: f64,
}

pub fn gpx(runner: &Runner, frame: &LocalFrame) -> String {
    let mut knots = vec![Knot { time: 0.0, position: Xy::new(-300.0, 200.0), speed: 0.0 }];
    for step in &runner.moves {
        let last = knots.last().unwrap();
        let (time, position, speed) = match *step {
            Move::To(target, speed) => (last.time + last.position.distance(target) / speed, target, speed),
            Move::Wait(seconds) => (last.time + seconds, last.position, 0.0),
        };
        knots.push(Knot { time, position, speed });
    }

    let mut random = Lcg(runner.name.bytes().fold(17u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64)));
    let end = knots.last().unwrap().time;
    let mut points = String::new();
    let mut second = 0.0;
    while second <= end {
        let after = knots.iter().position(|k| k.time >= second).unwrap_or(knots.len() - 1).max(1);
        let (a, b) = (&knots[after - 1], &knots[after]);
        let t = if b.time > a.time { (second - a.time) / (b.time - a.time) } else { 1.0 };
        let truth = a.position.add(b.position.sub(a.position).scale(t));
        let noise = Xy::new(random.gaussian(), random.gaussian()).scale(runner.noise_m);
        let measured = truth.add(runner.gps_offset).add(noise);
        let p = frame.to_lat_lon(measured);
        let elevation = 50.0 + 8.0 * (truth.x / 120.0).sin() + 6.0 * (truth.y / 90.0).cos();
        let heart_rate = if b.speed > 0.0 { 145.0 + 8.0 * (b.speed - 3.0) } else { 128.0 };
        points.push_str(&format!(
            "<trkpt lat=\"{:.7}\" lon=\"{:.7}\"><ele>{elevation:.1}</ele><time>{}</time>\
<extensions><gpxtpx:TrackPointExtension><gpxtpx:hr>{heart_rate:.0}</gpxtpx:hr></gpxtpx:TrackPointExtension></extensions></trkpt>\n",
            p.lat,
            p.lon,
            format_iso8601(START_EPOCH + runner.start_delay_s + second)
        ));
        second += 1.0;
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
