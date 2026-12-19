use std::collections::BTreeMap;

use omstr_model::event::{Event, UnderlayID, UnderlayKind};
use omstr_model::forking::ForkingError;
use omstr_model::project_archive::{ArchiveReadError, ArchiveWriteError, ProjectArchive};
use omstr_model::project_format::{ProjectEncodeError, ProjectFormat, ProjectFormatError};
use omstr_ocad::OcadFile;
use serde_json::json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectFileError {
    kind: &'static str,
    detail: String,
    found: Option<f64>,
    supported: Option<f64>,
}

#[wasm_bindgen]
impl ProjectFileError {
    pub fn kind(&self) -> String {
        self.kind.to_string()
    }

    pub fn detail(&self) -> String {
        self.detail.clone()
    }

    pub fn found(&self) -> Option<f64> {
        self.found
    }

    pub fn supported(&self) -> Option<f64> {
        self.supported
    }
}

impl ProjectFileError {
    fn of(kind: &'static str, detail: impl Into<String>) -> ProjectFileError {
        ProjectFileError { kind, detail: detail.into(), found: None, supported: None }
    }

    fn versions(kind: &'static str, found: i64, supported: Option<i64>) -> ProjectFileError {
        ProjectFileError { kind, detail: String::new(), found: Some(found as f64), supported: supported.map(|value| value as f64) }
    }

    pub fn kind_name(&self) -> &'static str {
        self.kind
    }
}

impl From<ProjectFormatError> for ProjectFileError {
    fn from(error: ProjectFormatError) -> ProjectFileError {
        match error {
            ProjectFormatError::UnreadableJson { message } => ProjectFileError::of("project.unreadableJson", message),
            ProjectFormatError::NotAProject => ProjectFileError::of("project.notAProject", ""),
            ProjectFormatError::MissingVersion => ProjectFileError::of("project.missingVersion", ""),
            ProjectFormatError::NewerVersion { found, supported } => ProjectFileError::versions("project.newerVersion", found, Some(supported)),
            ProjectFormatError::MissingMigration { from } => ProjectFileError::versions("project.missingMigration", from, None),
            ProjectFormatError::UnconvertibleDescription { control_code } => {
                ProjectFileError::of("project.unconvertibleDescription", control_code)
            }
            ProjectFormatError::UndecodableEvent { message } => ProjectFileError::of("project.undecodableEvent", message),
            ProjectFormatError::InvalidForks(ForkingError::UnknownFork(id)) => ProjectFileError::of("project.unknownFork", id.raw_value()),
            ProjectFormatError::InvalidForks(ForkingError::ContainsItself(id)) => {
                ProjectFileError::of("project.forkContainsItself", id.raw_value())
            }
            ProjectFormatError::InvalidForks(ForkingError::StillReferenced(id)) => {
                ProjectFileError::of("project.forkStillReferenced", id.raw_value())
            }
            ProjectFormatError::ForksNestedTooDeeply { depth, deepest } => {
                ProjectFileError::versions("project.forksNestedTooDeeply", depth as i64, Some(deepest as i64))
            }
        }
    }
}

impl From<ArchiveReadError> for ProjectFileError {
    fn from(error: ArchiveReadError) -> ProjectFileError {
        match error {
            ArchiveReadError::NotAZip => ProjectFileError::of("archive.notAZip", ""),
            ArchiveReadError::Truncated => ProjectFileError::of("archive.truncated", ""),
            ArchiveReadError::Corrupt(detail) => ProjectFileError::of("archive.corrupt", detail),
            ArchiveReadError::Unsupported(detail) => ProjectFileError::of("archive.unsupported", detail),
            ArchiveReadError::UnsafeName(name) => ProjectFileError::of("archive.unsafeName", name),
            ArchiveReadError::DuplicateName(name) => ProjectFileError::of("archive.duplicateName", name),
            ArchiveReadError::CrcMismatch(name) => ProjectFileError::of("archive.crcMismatch", name),
            ArchiveReadError::TooLarge(name) => ProjectFileError::of("archive.tooLarge", name),
            ArchiveReadError::MissingManifest => ProjectFileError::of("archive.missingManifest", ""),
            ArchiveReadError::UnreadableManifest(detail) => ProjectFileError::of("archive.unreadableManifest", detail),
            ArchiveReadError::NewerArchiveVersion { found, supported } => {
                ProjectFileError::versions("archive.newerArchiveVersion", found, Some(supported))
            }
            ArchiveReadError::MissingEntry(name) => ProjectFileError::of("archive.missingEntry", name),
            ArchiveReadError::Project(inner) => ProjectFileError::from(inner),
            ArchiveReadError::InvalidArchiveVersion { found } => ProjectFileError::versions("archive.invalidArchiveVersion", found, None),
            ArchiveReadError::RepeatedEntry(name) => ProjectFileError::of("archive.repeatedEntry", name),
            ArchiveReadError::TooLargeInTotal => ProjectFileError::of("archive.tooLargeInTotal", ""),
            ArchiveReadError::UnknownUnderlay(id) => ProjectFileError::of("archive.unknownUnderlay", id),
        }
    }
}

impl From<ProjectEncodeError> for ProjectFileError {
    fn from(error: ProjectEncodeError) -> ProjectFileError {
        match error {
            ProjectEncodeError::NonFiniteNumber => ProjectFileError::of("encode.nonFiniteNumber", ""),
        }
    }
}

impl From<ArchiveWriteError> for ProjectFileError {
    fn from(error: ArchiveWriteError) -> ProjectFileError {
        match error {
            ArchiveWriteError::Encode(inner) => ProjectFileError::from(inner),
            ArchiveWriteError::UnknownUnderlay(id) => ProjectFileError::of("archiveWrite.unknownUnderlay", id.raw_value()),
            ArchiveWriteError::UnsafeUnderlayID(id) => ProjectFileError::of("archiveWrite.unsafeUnderlayID", id.raw_value()),
            ArchiveWriteError::TooLarge => ProjectFileError::of("archiveWrite.tooLarge", ""),
        }
    }
}

fn kind_name(kind: UnderlayKind) -> &'static str {
    match kind {
        UnderlayKind::Ocad => "ocad",
        UnderlayKind::Pdf => "pdf",
        UnderlayKind::Image => "image",
    }
}

fn summary_of(event: &Event) -> String {
    let underlays: Vec<_> = event
        .underlays
        .iter()
        .map(|underlay| {
            json!({
                "id": underlay.id.raw_value(),
                "kind": kind_name(underlay.kind),
                "relativePath": underlay.relative_path,
                "contentHash": underlay.content_hash,
            })
        })
        .collect();
    json!({ "eventName": event.name, "courseCount": event.courses.len(), "underlays": underlays }).to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapScaleChange {
    pub from: i64,
    pub to: i64,
}

impl MapScaleChange {
    fn fields(self) -> Vec<f64> {
        vec![self.from as f64, self.to as f64]
    }
}

pub fn align_map_scale(event: &mut Event, underlay: &UnderlayID, ocad: &[u8]) -> Option<MapScaleChange> {
    let reference = event.reference_underlay().filter(|reference| &reference.id == underlay && reference.kind == UnderlayKind::Ocad)?;
    let ocad_scale = OcadFile::parse(ocad).ok()?.map_scale().filter(|scale| scale.is_finite() && *scale > 0.0)?;
    let stretch = reference.to_reference.affine_transform().determinant().abs().sqrt();
    let to = Some(ocad_scale / stretch).filter(|scale| scale.is_finite() && *scale >= 1.0)?.round() as i64;
    if to == event.map_scale {
        return None;
    }
    let change = MapScaleChange { from: event.map_scale, to };
    event.map_scale = to;
    Some(change)
}

pub const NEW_PROJECT_MAP_SCALE: i64 = 10000;

#[wasm_bindgen]
pub struct ProjectFile {
    event: Event,
}

impl ProjectFile {
    pub fn event(&self) -> &Event {
        &self.event
    }
}

#[wasm_bindgen]
impl ProjectFile {
    pub fn new_project(name: &str) -> ProjectFile {
        ProjectFile { event: Event::new(name, NEW_PROJECT_MAP_SCALE) }
    }

    pub fn from_project_json(bytes: &[u8]) -> Result<ProjectFile, ProjectFileError> {
        Ok(ProjectFile { event: ProjectFormat::decode(bytes)? })
    }

    pub fn project_json(&self) -> Result<Vec<u8>, ProjectFileError> {
        Ok(ProjectFormat::encode(&self.event)?)
    }

    pub fn summary(&self) -> String {
        summary_of(&self.event)
    }

    pub fn change_event_name(&mut self, name: &str) {
        self.event.name = name.to_string();
    }

    pub fn align_map_scale(&mut self, underlay_id: &str, ocad: &[u8]) -> Option<Vec<f64>> {
        align_map_scale(&mut self.event, &UnderlayID::new(underlay_id), ocad).map(MapScaleChange::fields)
    }

    pub fn relink_underlay(&mut self, id: &str, file_name: &str) -> bool {
        let Some(underlay) = self.event.underlays.iter_mut().find(|underlay| underlay.id.raw_value() == id) else { return false };
        let folder = underlay.relative_path.rfind('/').map_or("", |slash| &underlay.relative_path[..=slash]);
        underlay.relative_path = format!("{folder}{file_name}");
        underlay.bookmark = None;
        true
    }
}

#[wasm_bindgen]
pub struct ArchiveContents {
    event: Event,
    maps: BTreeMap<UnderlayID, Vec<u8>>,
    map_scale_change: Option<MapScaleChange>,
}

#[wasm_bindgen]
impl ArchiveContents {
    pub fn read(bytes: &[u8]) -> Result<ArchiveContents, ProjectFileError> {
        let mut archive = ProjectArchive::read(bytes)?;
        let map_scale_change = archive
            .event
            .reference_underlay_id
            .clone()
            .and_then(|reference| archive.maps.get(&reference).and_then(|ocad| align_map_scale(&mut archive.event, &reference, ocad)));
        Ok(ArchiveContents { event: archive.event, maps: archive.maps, map_scale_change })
    }

    pub fn map_scale_change(&self) -> Option<Vec<f64>> {
        self.map_scale_change.map(MapScaleChange::fields)
    }

    pub fn project_json(&self) -> Result<Vec<u8>, ProjectFileError> {
        Ok(ProjectFormat::encode(&self.event)?)
    }

    pub fn summary(&self) -> String {
        summary_of(&self.event)
    }

    pub fn map_ids(&self) -> Vec<String> {
        self.maps.keys().map(|id| id.raw_value().to_string()).collect()
    }

    pub fn take_map(&mut self, id: &str) -> Option<Vec<u8>> {
        self.maps.remove(&UnderlayID::new(id))
    }
}

#[wasm_bindgen]
pub struct ArchiveBuilder {
    event: Event,
    maps: BTreeMap<UnderlayID, Vec<u8>>,
}

#[wasm_bindgen]
impl ArchiveBuilder {
    #[wasm_bindgen(constructor)]
    pub fn new(project_json: &[u8]) -> Result<ArchiveBuilder, ProjectFileError> {
        Ok(ArchiveBuilder { event: ProjectFormat::decode(project_json)?, maps: BTreeMap::new() })
    }

    pub fn add_map(&mut self, id: &str, bytes: Vec<u8>) {
        let id = UnderlayID::new(id);
        if self.event.underlay(&id).is_some() {
            self.maps.insert(id, bytes);
        }
    }

    pub fn finish(&self) -> Result<Vec<u8>, ProjectFileError> {
        Ok(ProjectArchive::write(&self.event, &self.maps)?)
    }
}
