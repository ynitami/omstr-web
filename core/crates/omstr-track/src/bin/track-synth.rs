use std::path::PathBuf;

use omstr_track::geo::LocalFrame;
use omstr_track::synth;

fn main() -> std::io::Result<()> {
    let directory = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "track-sample".to_string()));
    std::fs::create_dir_all(&directory)?;
    let frame = LocalFrame::new(synth::ORIGIN);
    std::fs::write(directory.join("course.csv"), synth::course_csv(&frame))?;
    for (index, runner) in synth::runners().iter().enumerate() {
        std::fs::write(directory.join(format!("run{}.gpx", index + 1)), synth::gpx(runner, &frame))?;
    }
    eprintln!("{} に course.csv と GPX を書きました", directory.display());
    Ok(())
}
