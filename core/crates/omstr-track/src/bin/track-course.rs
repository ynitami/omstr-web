use std::process::ExitCode;

use omstr_model::event::{Course, CourseControl, CourseControlID, CourseElement, CourseID, Event};
use omstr_model::project_archive::ProjectArchive;
use omstr_track::frame::{MapFrame, MapGeoreference};
use omstr_track::gpx::parse_gpx;
use omstr_track::ocad_course::event_from_course_setting;
use omstr_track::PublishedCourse;

const USAGE: &str = "使い方: track-course (course-setting.ocd | project.omstr) (--course 名前 | --visited run.gpx [--radius 30]) > course.json\n\
--visited は決まったコースを走っていない練習のために、近くを通ったコントロールを通った順に並べたコースを作る";

fn main() -> ExitCode {
    match run() {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().ok_or(USAGE)?;
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let event: Event = if bytes.starts_with(b"PK") {
        ProjectArchive::read(&bytes).map_err(|e| format!("{path}: {e:?}"))?.event
    } else {
        event_from_course_setting(&bytes)?
    };
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let mut event = event;
    if let Some(gpx) = option("--visited") {
        let radius = option("--radius").and_then(|v| v.parse().ok()).unwrap_or(30.0);
        let text = std::fs::read_to_string(gpx).map_err(|e| format!("{gpx}: {e}"))?;
        let id = visited_course(&mut event, &text, radius)?;
        let published = PublishedCourse::from_event(&event, &id).map_err(|e| e.to_string())?;
        return serde_json::to_string_pretty(&published).map_err(|e| e.to_string());
    }
    let name = option("--course");
    let Some(name) = name else {
        let names: Vec<&str> = event.courses.iter().map(|c| c.name.as_str()).collect();
        return Err(format!("{USAGE}\nコース: {}", names.join(", ")));
    };
    let course = event.courses.iter().find(|c| &c.name == name).ok_or_else(|| format!("コース {name} がありません"))?;
    let id: CourseID = course.id.clone();
    let published = PublishedCourse::from_event(&event, &id).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&published).map_err(|e| e.to_string())
}

/// 円に入るたびに、そのコントロールを最も近づいた時刻で 1 つ数え、時刻の順に並べる。続けて同じものは 1 つにする
fn visited_course(event: &mut Event, gpx: &str, radius: f64) -> Result<CourseID, String> {
    let track = parse_gpx(gpx).map_err(|e| format!("GPX を読めません: {e}"))?;
    let georeferencer = event.georeferencer().map_err(|p| p.explanation())?;
    let frame = MapFrame::new(&MapGeoreference::from(&georeferencer)).map_err(|_| "地図の座標設定が縮退しています")?;
    let points: Vec<_> = track.points.iter().map(|p| frame.from_geographic(p.position)).collect();
    let mut visits: Vec<(usize, usize)> = Vec::new();
    for (control_index, control) in event.controls.iter().enumerate() {
        let center = frame.from_paper(control.position.point());
        let mut best: Option<(usize, f64)> = None;
        for (index, point) in points.iter().enumerate() {
            let distance = point.distance(center);
            if distance <= radius {
                if best.is_none_or(|(_, d)| distance < d) {
                    best = Some((index, distance));
                }
            } else if let Some((at, _)) = best.take() {
                visits.push((at, control_index));
            }
        }
        if let Some((at, _)) = best {
            visits.push((at, control_index));
        }
    }
    visits.sort();
    visits.dedup_by(|later, earlier| later.1 == earlier.1);
    if visits.len() < 2 {
        return Err("半径の中を通ったコントロールが 2 つ未満です".into());
    }
    let mut course = Course::new(CourseID::new("visited"), "visited", event.map_scale);
    course.elements = visits
        .iter()
        .enumerate()
        .map(|(index, (_, control))| {
            CourseElement::Control(CourseControl::new(CourseControlID::new(format!("visited-{index}")), event.controls[*control].id.clone()))
        })
        .collect();
    let id = course.id.clone();
    event.courses.push(course);
    Ok(id)
}
