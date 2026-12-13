use std::path::PathBuf;
use std::process::Command;

use omstr_track::plan::{Plan, PlanShape, PlanSegment};
use omstr_track::report::{MapMillimetres, Report};
use omstr_track::synth;
use omstr_track::{analyze, AnalysisSettings, RunInput};

const G2_1_PLAN: &str = r#"{
  "schema": "omstr-plan/1",
  "legs": [
    {
      "from": "S2",
      "to": "61",
      "how": "chosen",
      "candidate": "easiest",
      "when": "after",
      "trackHidden": true,
      "points": [
        {
          "x": 21.4,
          "y": -3.07
        },
        {
          "x": 40.0,
          "y": 12.5
        },
        {
          "x": 64.12,
          "y": 8.0
        }
      ]
    }
  ]
}
"#;

fn mm(x: f64, y: f64) -> MapMillimetres {
    MapMillimetres { x, y }
}

fn written(plan: &Plan) -> String {
    let mut text = serde_json::to_string_pretty(plan).unwrap();
    text.push('\n');
    text
}

fn bent_shape(points: &[MapMillimetres]) -> PlanShape {
    let start = points[0];
    let end = *points.last().unwrap();
    let middle = mm((start.x + end.x) / 2.0 + 3.0, (start.y + end.y) / 2.0 - 2.0);
    PlanShape {
        start,
        segments: vec![
            PlanSegment { control1: Some(mm(start.x + 1.0, start.y + 1.0)), control2: Some(mm(middle.x - 1.0, middle.y)), end: middle },
            PlanSegment { control1: None, control2: None, end },
        ],
    }
}

fn shaped(plan: &Plan) -> Plan {
    let mut plan = plan.clone();
    for leg in &mut plan.legs {
        leg.shape = Some(bent_shape(&leg.points));
    }
    plan
}

#[test]
fn a_plan_with_shapes_reads_back_to_the_same_plan_with_its_shapes() {
    let plan = shaped(&synth::judged_plan());
    let text = written(&plan);
    assert!(text.contains("\"shape\""));
    assert!(text.contains("\"control1\""));
    let read: Plan = serde_json::from_str(&text).unwrap();
    assert_eq!(read, plan);
    assert_eq!(written(&read), text);
}

#[test]
fn a_plan_without_shapes_reads_and_writes_back_to_the_same_text_without_a_shape_key() {
    let read: Plan = serde_json::from_str(G2_1_PLAN).unwrap();
    assert_eq!(read.legs[0].shape, None);
    let text = written(&read);
    assert!(!text.contains("shape"));
    assert_eq!(text, G2_1_PLAN);
}

#[test]
fn a_straight_segment_writes_no_direction_lines() {
    let segment = PlanSegment { control1: None, control2: None, end: mm(1.0, 2.0) };
    assert_eq!(serde_json::to_value(segment).unwrap(), serde_json::json!({"end": {"x": 1.0, "y": 2.0}}));
}

fn gpx() -> String {
    let runner = synth::judged_runner("clean", 2.0, synth::judged_legs(3.4));
    synth::synthesize(&runner, &synth::frame()).gpx
}

fn report_of(plan: Plan) -> Report {
    let mut input = RunInput::new("clean", gpx());
    input.plan = Some(plan);
    analyze(&synth::judged_course(), &[input], &AnalysisSettings::default()).unwrap().report()
}

#[test]
fn the_report_reads_only_the_points_of_a_plan_and_not_its_shapes() {
    let plain = report_of(synth::judged_plan());
    let with_shapes = report_of(shaped(&synth::judged_plan()));
    assert!(plain.runs[0].legs.iter().all(|leg| leg.phases.as_ref().is_some_and(|phases| phases.plan.planned)));
    assert_eq!(with_shapes, plain);
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let directory = std::env::temp_dir().join(format!("omstr-track-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        Scratch(directory)
    }

    fn file(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn track_analyze(course: &str, gpx: &str, plan: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_track-analyze")).args([course, gpx, "--plan", plan]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn the_cli_reads_a_plan_with_shapes_and_writes_the_same_report_as_for_the_plan_without_them() {
    let scratch = Scratch::new("plan-shape");
    let course = scratch.file("course.json", &serde_json::to_string(&synth::judged_course()).unwrap());
    let run = scratch.file("clean.gpx", &gpx());
    let plain = scratch.file("plain.json", &written(&synth::judged_plan()));
    let with_shapes = scratch.file("shaped.json", &written(&shaped(&synth::judged_plan())));
    let expected = track_analyze(&course, &run, &plain);
    let actual = track_analyze(&course, &run, &with_shapes);
    let report: Report = serde_json::from_str(&actual).unwrap();
    assert!(report.runs[0].legs.iter().all(|leg| leg.phases.as_ref().is_some_and(|phases| phases.plan.planned)));
    assert_eq!(actual, expected);
    assert_eq!(report, report_of(synth::judged_plan()));
}
