use std::path::Path;
use std::process::ExitCode;

use omstr_track::{analyze_on_map, AnalysisSettings, MapFeatures, MapSettings, Plan, PublishedCourse, RunInput};

const USAGE: &str = "使い方: track-analyze course.json (run.gpx ... | --runs runs.json) [--map map.json] [--map-settings settings.json] [--plan plan.json] [--known-controls ほかのコース.json ...] [--series 出力先] > report.json\n\
runs.json は [{\"name\", \"gpxPath\", \"offset\"?: {\"rightM\", \"upM\"}, \"variation\"?, \"passages\"?: [{\"index\", \"time\"}], \"referenceSpeedMps\"?, \"planPath\"?, \"paceFactor\"?, \"knownControlsPaths\"?: [...], \"barometricElevation\"?: true|false}]\n\
map.json は track-map が書いた地物、settings.json は手間の係数としきい値（書かなかった値は既定）\n\
plan.json は track-plan か画面が書いたルートプラン（omstr-plan/1）。--plan は planPath の無いすべての走りに使う\n\
--known-controls は track-course が書いたほかのコース。そのコントロールを並びの案で知っているコントロールに足す（何度でも書け、knownControlsPaths と合わせてすべての走りに使う）\n\
barometricElevation は GPX の標高が気圧計からか。書かなければ軌跡から決め、気圧計とみた走りの標高だけを高さの手がかりに使う";

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunFile {
    name: String,
    gpx_path: String,
    #[serde(default)]
    offset: Option<omstr_track::OffsetInput>,
    #[serde(default)]
    variation: Option<String>,
    #[serde(default)]
    passages: Vec<omstr_track::PassageInput>,
    #[serde(default)]
    reference_speed_mps: Option<f64>,
    #[serde(default)]
    plan_path: Option<String>,
    #[serde(default)]
    pace_factor: Option<f64>,
    #[serde(default)]
    known_controls_paths: Vec<String>,
    #[serde(default)]
    barometric_elevation: Option<bool>,
}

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

fn read_plan(path: &str) -> Result<Plan, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{path}: {e}"))
}

fn read_course(path: &str) -> Result<PublishedCourse, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{path}: {e}"))
}

fn run() -> Result<String, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let shared_courses: Vec<PublishedCourse> =
        args.windows(2).filter(|pair| pair[0] == "--known-controls").map(|pair| read_course(&pair[1])).collect::<Result<_, _>>()?;
    let shared_plan = option("--plan").map(|path| read_plan(&path)).transpose()?;
    let course_path = args.first().ok_or(USAGE)?;
    let course = read_course(course_path)?;
    let runs: Vec<RunInput> = match option("--runs") {
        Some(path) => {
            let files: Vec<RunFile> = serde_json::from_str(&read(&path)?).map_err(|e| format!("{path}: {e}"))?;
            files
                .into_iter()
                .map(|f| {
                    Ok(RunInput {
                        name: f.name,
                        gpx: read(&f.gpx_path)?,
                        offset: f.offset,
                        variation: f.variation,
                        passages: f.passages,
                        reference_speed_mps: f.reference_speed_mps,
                        plan: match &f.plan_path {
                            Some(path) => Some(read_plan(path)?),
                            None => shared_plan.clone(),
                        },
                        pace_factor: f.pace_factor,
                        other_courses: f
                            .known_controls_paths
                            .iter()
                            .map(|path| read_course(path))
                            .chain(shared_courses.iter().cloned().map(Ok))
                            .collect::<Result<_, String>>()?,
                        barometric_elevation: f.barometric_elevation,
                    })
                })
                .collect::<Result<_, String>>()?
        }
        None => {
            let mut skip = false;
            let mut runs = Vec::new();
            for arg in &args[1..] {
                if std::mem::take(&mut skip) {
                    continue;
                }
                if arg.starts_with("--") {
                    skip = true;
                    continue;
                }
                let name = Path::new(arg).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| arg.clone());
                let mut input = RunInput::new(name, read(arg)?);
                input.plan = shared_plan.clone();
                input.other_courses = shared_courses.clone();
                runs.push(input);
            }
            runs
        }
    };
    if runs.is_empty() {
        return Err(USAGE.to_string());
    }
    let map: Option<MapFeatures> = match option("--map") {
        Some(path) => Some(serde_json::from_str(&read(&path)?).map_err(|e| format!("{path}: {e}"))?),
        None => None,
    };
    let mut settings = AnalysisSettings::default();
    if let Some(path) = option("--map-settings") {
        let map_settings: MapSettings = serde_json::from_str(&read(&path)?).map_err(|e| format!("{path}: {e}"))?;
        settings.map = map_settings;
    }
    let analysis = analyze_on_map(&course, map.as_ref(), &runs, &settings).map_err(|error| error.to_string())?;
    if let Some(directory) = option("--series") {
        std::fs::create_dir_all(&directory).map_err(|e| format!("{directory}: {e}"))?;
        for run in analysis.runs.iter().flatten() {
            let path = Path::new(&directory).join(format!("{}.json", run.name));
            let json = serde_json::to_string(&analysis.series(run)).map_err(|e| e.to_string())?;
            std::fs::write(&path, json).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    serde_json::to_string_pretty(&analysis.report()).map_err(|e| e.to_string())
}
