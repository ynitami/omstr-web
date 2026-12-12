use std::path::Path;
use std::process::ExitCode;

use omstr_track::synth;

fn main() -> ExitCode {
    let Some(directory) = std::env::args().nth(1) else {
        eprintln!("使い方: track-synth 出力先");
        return ExitCode::FAILURE;
    };
    match write(Path::new(&directory)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn write(directory: &Path) -> Result<(), String> {
    let frame = synth::frame();
    let sets = [
        (synth::STRAIGHT, synth::straight_runners()),
        (synth::FORKED, synth::forked_runners()),
        (synth::BUTTERFLY, synth::butterfly_runners()),
    ];
    for (course, runners) in sets {
        let folder = directory.join(course);
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let json = serde_json::to_string_pretty(&synth::course(course)).map_err(|e| e.to_string())?;
        std::fs::write(folder.join("course.json"), json).map_err(|e| e.to_string())?;
        for runner in runners {
            std::fs::write(folder.join(format!("{}.gpx", runner.name)), synth::synthesize(&runner, &frame).gpx).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
