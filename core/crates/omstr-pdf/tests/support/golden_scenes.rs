use std::path::PathBuf;

use omstr_model::event::{Event, UnderlayKind};
use omstr_model::event::CourseID;
use omstr_model::project_format::ProjectFormat;
use omstr_model::course_mask::MaskStyle;
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::sheets::{course_sheet, team_leg_pages, variation_sheets, MapSheet};
use omstr_text::{BundledFace, FontLibrary};
use serde_json::Value;

pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-pdf")
}

pub fn scene_names() -> Vec<String> {
    let list: Value = serde_json::from_slice(&std::fs::read(folder().join("scenes.json")).expect("scenes.json")).expect("json");
    list["scenes"].as_array().expect("scenes").iter().map(|name| name.as_str().expect("a name").to_owned()).collect()
}

pub fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

pub fn read_windows_by_diameter_like_e1a0687(event: &mut Event) {
    for section in event.courses.iter_mut().filter_map(|course| course.mask.as_mut()).flat_map(|mask| mask.sections.iter_mut()) {
        if section.style == MaskStyle::Window {
            section.radius.value /= 2.0;
        }
    }
}

pub struct GoldenScene {
    pub name: String,
    pub record: Value,
    pub event: Event,
    pub underlays: Vec<PdfUnderlay>,
}

impl GoldenScene {
    pub fn load(name: &str) -> GoldenScene {
        let record: Value = serde_json::from_slice(&std::fs::read(folder().join(format!("{name}.json"))).expect("the scene record")).expect("json");
        let mut event = ProjectFormat::decode(&std::fs::read(folder().join(name).join("project.json")).expect("project.json")).expect("a project");
        read_windows_by_diameter_like_e1a0687(&mut event);
        let underlays = event
            .underlays
            .iter()
            .map(|underlay| {
                let bytes = std::fs::read(folder().join(name).join(&underlay.relative_path)).expect("the underlay");
                match underlay.kind {
                    UnderlayKind::Ocad => PdfUnderlay::ocad(underlay, &bytes).expect("an OCAD map"),
                    _ => PdfUnderlay::png(underlay, &bytes).expect("a PNG"),
                }
            })
            .collect();
        GoldenScene { name: name.to_owned(), record, event, underlays }
    }

    pub fn sheets(&self) -> Vec<MapSheet> {
        let bundle = &self.record["bundle"];
        let course = |name: &str| self.event.course(&CourseID::new(name)).expect("the course").clone();
        match bundle["kind"].as_str().expect("a kind") {
            "course" => vec![course_sheet(&self.event, &course(bundle["course"].as_str().expect("a course"))).expect("a sheet")],
            "variations" => {
                let limit = bundle["limit"].as_u64().expect("a limit") as usize;
                variation_sheets(&self.event, &course(bundle["course"].as_str().expect("a course"))).expect("sheets").sheets.into_iter().take(limit).collect()
            }
            _ => {
                let relay = omstr_model::competition_class::CompetitionClassID::new(bundle["class"].as_str().expect("a class"));
                let team = self.event.teams_of(&relay)[bundle["team"].as_u64().expect("a team") as usize].id.clone();
                team_leg_pages(&self.event, &relay).expect("pages").pages.into_iter().filter(|page| page.team.id == team).map(|page| page.sheet).collect()
            }
        }
    }
}
