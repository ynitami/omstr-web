use std::process::ExitCode;

use omstr_track::candidates::CandidateKind;
use omstr_track::plan::{plan_from_candidates, with_sequence, PlacedHow, PlanControl, PlanWhen};
use omstr_track::report::MapMillimetres;
use omstr_track::{analyze_on_map, AnalysisSettings, MapFeatures, MapSettings, PublishedCourse};

const USAGE: &str = "使い方: track-plan course.json --map map.json [--map-settings settings.json] [--variation 変化 | --sequence 並び] [--when before|after] (--all 種類 | --leg 前-次=種類 ...) > plan.json\n\
地図だけから出した候補（easiest・paths・lowClimb・straight）を区間ごとに選び、omstr-plan/1 のプランを書く。軌跡は読まない\n\
--sequence は記号をコンマでつなぐ。コースに無いコントロールは 記号@x:y（地図の mm）、止まった所から残したものは 記号@x:y:stop\n\
--when は決めた時期（既定は after）。--all はすべての区間、--leg はその区間だけを選ぶ（--all より強い）";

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

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn kind(name: &str) -> Result<CandidateKind, String> {
    CandidateKind::from_name(name).ok_or_else(|| format!("候補の種類 {name} はありません（easiest・paths・lowClimb・straight）"))
}

fn sequence_item(item: &str) -> Result<PlanControl, String> {
    let Some((code, at)) = item.split_once('@') else { return Ok(PlanControl { code: item.to_string(), map: None, how: None }) };
    let parts: Vec<&str> = at.split(':').collect();
    let number = |text: &str| text.parse::<f64>().map_err(|_| format!("並びの {item} の位置が読めません"));
    let (x, y, how) = match parts.as_slice() {
        [x, y] => (number(x)?, number(y)?, PlacedHow::Placed),
        [x, y, "stop"] => (number(x)?, number(y)?, PlacedHow::Stop),
        _ => return Err(format!("並びの {item} は 記号@x:y か 記号@x:y:stop にします")),
    };
    Ok(PlanControl { code: code.to_string(), map: Some(MapMillimetres { x, y }), how: Some(how) })
}

fn run() -> Result<String, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let course_path = args.first().filter(|a| !a.starts_with("--")).ok_or(USAGE)?;
    let course: PublishedCourse = serde_json::from_str(&read(course_path)?).map_err(|e| format!("{course_path}: {e}"))?;
    let map_path = option("--map").ok_or(USAGE)?;
    let map: MapFeatures = serde_json::from_str(&read(&map_path)?).map_err(|e| format!("{map_path}: {e}"))?;
    let mut settings = AnalysisSettings::default();
    if let Some(path) = option("--map-settings") {
        let map_settings: MapSettings = serde_json::from_str(&read(&path)?).map_err(|e| format!("{path}: {e}"))?;
        settings.map = map_settings;
    }
    let sequence: Vec<PlanControl> = match (option("--sequence"), option("--variation")) {
        (Some(text), _) => text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(sequence_item).collect::<Result<_, _>>()?,
        (None, variation) => {
            let chosen = match &variation {
                Some(code) => course.variations.iter().find(|v| &v.code == code).ok_or_else(|| format!("変化 {code} はこのコースにありません"))?,
                None if course.variations.len() == 1 => &course.variations[0],
                None => {
                    let codes: Vec<&str> = course.variations.iter().map(|v| v.code.as_str()).collect();
                    return Err(format!("変化が {} 通りあるので --variation か --sequence で選んでください: {}", codes.len(), codes.join(", ")));
                }
            };
            chosen.sequence.iter().map(|i| PlanControl { code: course.controls[*i].code.clone(), map: None, how: None }).collect()
        }
    };
    let when = match option("--when").as_deref() {
        None | Some("after") => PlanWhen::After,
        Some("before") => PlanWhen::Before,
        Some(other) => return Err(format!("--when は before か after にします（{other}）")),
    };
    let all = option("--all").map(|name| kind(&name)).transpose()?;
    let mut chosen: Vec<(String, String, CandidateKind)> = Vec::new();
    for (index, arg) in args.iter().enumerate() {
        if arg != "--leg" {
            continue;
        }
        let text = args.get(index + 1).ok_or(USAGE)?;
        let (leg, name) = text.split_once('=').ok_or_else(|| format!("--leg は 前-次=種類 にします（{text}）"))?;
        let codes: Vec<&str> = sequence.iter().map(|c| c.code.as_str()).collect();
        let (from, to) = leg
            .match_indices('-')
            .map(|(at, _)| (&leg[..at], &leg[at + 1..]))
            .find(|(from, to)| codes.windows(2).any(|pair| pair[0] == *from && pair[1] == *to))
            .ok_or_else(|| format!("区間 {leg} は並びにありません"))?;
        chosen.push((from.to_string(), to.to_string(), kind(name)?));
    }
    if all.is_none() && chosen.is_empty() {
        return Err(format!("{USAGE}\n区間の候補を --all か --leg で選んでください"));
    }
    let (course, variation) = with_sequence(&course, &sequence)?;
    let analysis = analyze_on_map(&course, Some(&map), &[], &settings).map_err(|error| error.to_string())?;
    let choice = |from: &str, to: &str| chosen.iter().find(|(f, t, _)| f == from && t == to).map(|(_, _, kind)| *kind).or(all);
    let plan = plan_from_candidates(&analysis, variation, sequence, choice, when)?;
    serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())
}
