use std::path::PathBuf;

use omstr_track::geo::LocalFrame;
use omstr_track::synth;

fn main() -> Result<(), String> {
    let directory = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "track-sample".to_string()));
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let frame = LocalFrame::new(synth::ORIGIN);
    let write = |name: &str, bytes: &[u8]| std::fs::write(directory.join(name), bytes).map_err(|e| format!("{name}: {e}"));
    write("course.csv", synth::course_csv(&frame).as_bytes())?;
    for (index, runner) in synth::runners().iter().enumerate() {
        write(&format!("run{}.gpx", index + 1), synth::gpx(runner, &frame).as_bytes())?;
    }
    #[cfg(feature = "ocad")]
    write(
        "map.ocd",
        &omstr_track::ocad_map::write_synthetic_map(
            &frame,
            &synth::contours(),
            &[(omstr_track::terrain::Vegetation::Walk, synth::thicket())],
        )?,
    )?;
    eprintln!("{} に作例を書きました", directory.display());
    Ok(())
}
