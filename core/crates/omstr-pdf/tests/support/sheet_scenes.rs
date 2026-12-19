use std::path::PathBuf;

use omstr_model::event::{CourseID, Event, UnderlayKind};
use omstr_model::sheet::PrintSheet;
use omstr_model::project_format::ProjectFormat;
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::sheets::{assignment_sheets, course_sheet, team_leg_pages, MapSheet};
use serde_json::Value;

use crate::golden_scenes::read_windows_by_diameter_like_e1a0687;

pub fn sheet_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/sheet-pdf")
}

pub fn sheet_scene_list() -> Value {
    serde_json::from_slice(&std::fs::read(sheet_folder().join("scenes.json")).expect("scenes.json")).expect("json")
}

pub fn sheet_scene_names() -> Vec<String> {
    sheet_scene_list()["scenes"].as_array().expect("scenes").iter().map(|name| name.as_str().expect("a name").to_owned()).collect()
}

pub fn web_output(kind: &str) -> Option<PathBuf> {
    std::env::var_os("OMSTR_TEST_OUT").map(|root| PathBuf::from(root).join("sheet-pdf").join(kind))
}

pub struct SheetScene {
    pub name: String,
    pub record: Value,
    pub event: Event,
}

impl SheetScene {
    pub fn load(name: &str) -> SheetScene {
        let record: Value = serde_json::from_slice(&std::fs::read(sheet_folder().join(format!("{name}.json"))).expect("the scene record")).expect("json");
        let mut event = ProjectFormat::decode(&std::fs::read(sheet_folder().join(name).join("project.json")).expect("project.json")).expect("a project");
        read_windows_by_diameter_like_e1a0687(&mut event);
        SheetScene { name: name.to_owned(), record, event }
    }

    pub fn underlays(&self) -> Vec<PdfUnderlay> {
        self.event
            .underlays
            .iter()
            .map(|underlay| {
                let bytes = self.file(&underlay.relative_path);
                match underlay.kind {
                    UnderlayKind::Ocad => PdfUnderlay::ocad(underlay, &bytes).expect("an OCAD map"),
                    UnderlayKind::Pdf => PdfUnderlay::pdf(underlay, &bytes).expect("a PDF page"),
                    _ => PdfUnderlay::png(underlay, &bytes).expect("a PNG"),
                }
            })
            .collect()
    }

    pub fn map_sheets(&self) -> Vec<MapSheet> {
        let output = &self.record["output"];
        match self.output_kind() {
            "course" => {
                let course = self.event.course(&CourseID::new(output["course"].as_str().expect("a course"))).expect("the course").clone();
                vec![course_sheet(&self.event, &course).expect("a sheet")]
            }
            "team" => {
                let relay = omstr_model::competition_class::CompetitionClassID::new(output["class"].as_str().expect("a class"));
                let team = self.event.teams_of(&relay)[output["team"].as_u64().expect("a team") as usize].id.clone();
                team_leg_pages(&self.event, &relay).expect("pages").pages.into_iter().filter(|page| page.team.id == team).map(|page| page.sheet).collect()
            }
            "assignment" => {
                let class = omstr_model::competition_class::CompetitionClassID::new(output["class"].as_str().expect("a class"));
                assignment_sheets(&self.event, &class).expect("assignment sheets").sheets
            }
            kind => panic!("{kind} is not a course map"),
        }
    }

    pub fn sheet(&self) -> PrintSheet {
        let id = self.record["output"]["sheet"].as_str().expect("a sheet");
        self.event.sheets.iter().find(|sheet| sheet.id.raw_value() == id).expect("the sheet").clone()
    }

    pub fn output_kind(&self) -> &str {
        self.record["output"]["kind"].as_str().expect("an output kind")
    }

    pub fn file(&self, name: &str) -> Vec<u8> {
        std::fs::read(sheet_folder().join(&self.name).join(name)).expect("a scene file")
    }

    pub fn write_web_file(&self, suffix: &str, bytes: &[u8]) {
        if let Some(out) = web_output("web") {
            std::fs::create_dir_all(&out).expect("the output folder");
            std::fs::write(out.join(format!("{}.{suffix}", self.name)), bytes).expect("written");
        }
    }

    pub fn write_web_pdf(&self, bytes: &[u8]) {
        if let Some(out) = web_output("web") {
            std::fs::create_dir_all(&out).expect("the output folder");
            std::fs::write(out.join(format!("{}.pdf", self.name)), bytes).expect("written");
        }
    }
}
