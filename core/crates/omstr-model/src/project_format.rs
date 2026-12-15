use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::event::Event;
use crate::forking::{referenced_forks, Fork, ForkCatalog, ForkingError};
use crate::migrations;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectFormatError {
    UnreadableJson { message: String },
    NotAProject,
    MissingVersion,
    NewerVersion { found: i64, supported: i64 },
    MissingMigration { from: i64 },
    UnconvertibleDescription { control_code: String },
    UndecodableEvent { message: String },
    InvalidForks(ForkingError),
    ForksNestedTooDeeply { depth: usize, deepest: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectEncodeError {
    NonFiniteNumber,
}

pub type ProjectObject = Map<String, Value>;

#[derive(Clone, Copy)]
pub struct Migration {
    pub from: i64,
    pub upgrade: fn(&mut ProjectObject) -> Result<(), ProjectFormatError>,
}

#[derive(Clone)]
pub struct MigrationChain {
    pub current_version: i64,
    pub migrations: Vec<Migration>,
}

impl MigrationChain {
    pub fn upgrade(&self, object: ProjectObject) -> Result<ProjectObject, ProjectFormatError> {
        let version = object.get(ProjectFormat::VERSION_KEY).and_then(migrations::as_int).ok_or(ProjectFormatError::MissingVersion)?;
        if version > self.current_version {
            return Err(ProjectFormatError::NewerVersion { found: version, supported: self.current_version });
        }
        let mut object = object;
        for from in version..self.current_version {
            let migration = self
                .migrations
                .iter()
                .find(|migration| migration.from == from)
                .ok_or(ProjectFormatError::MissingMigration { from })?;
            (migration.upgrade)(&mut object)?;
            object.insert(ProjectFormat::VERSION_KEY.to_string(), Value::from(from + 1));
        }
        Ok(object)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectEnvelopeOut<'a> {
    format_version: i64,
    event: &'a Event,
}

#[derive(Deserialize)]
struct ProjectEnvelopeIn {
    event: Event,
}

pub struct ProjectFormat;

impl ProjectFormat {
    pub const CURRENT_VERSION: i64 = 11;
    pub const FILE_NAME: &'static str = "project.json";
    pub const VERSION_KEY: &'static str = "formatVersion";
    pub const DEEPEST_FORK_NESTING: usize = 100;

    pub fn migration_chain() -> MigrationChain {
        MigrationChain {
            current_version: ProjectFormat::CURRENT_VERSION,
            migrations: vec![
                migrations::version_one::MIGRATION,
                migrations::version_two::MIGRATION,
                migrations::version_three::MIGRATION,
                migrations::version_four::MIGRATION,
                migrations::version_five::MIGRATION,
                migrations::version_six::MIGRATION,
                migrations::version_seven::MIGRATION,
                migrations::version_eight::MIGRATION,
                migrations::version_nine::MIGRATION,
                migrations::version_ten::MIGRATION,
            ],
        }
    }

    pub fn encode(event: &Event) -> Result<Vec<u8>, ProjectEncodeError> {
        let value = serde_json::to_value(ProjectEnvelopeOut { format_version: ProjectFormat::CURRENT_VERSION, event })
            .map_err(|_| ProjectEncodeError::NonFiniteNumber)?;
        let reread: Option<ProjectEnvelopeIn> = serde_json::from_value(value.clone()).ok();
        if reread.is_none_or(|envelope| &envelope.event != event) {
            return Err(ProjectEncodeError::NonFiniteNumber);
        }
        let mut bytes = serde_json::to_vec_pretty(&value).map_err(|_| ProjectEncodeError::NonFiniteNumber)?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Event, ProjectFormatError> {
        ProjectFormat::decode_with_chain(bytes, &ProjectFormat::migration_chain())
    }

    pub fn decode_with_chain(bytes: &[u8], chain: &MigrationChain) -> Result<Event, ProjectFormatError> {
        let value: Value =
            serde_json::from_slice(bytes).map_err(|error| ProjectFormatError::UnreadableJson { message: error.to_string() })?;
        let object = match value {
            Value::Object(object) => object,
            Value::Array(_) => return Err(ProjectFormatError::NotAProject),
            _ => return Err(ProjectFormatError::UnreadableJson { message: "the top level is neither an object nor an array".to_string() }),
        };
        ProjectFormat::refuse_deeply_nested_forks(&object)?;
        let upgraded = chain.upgrade(object)?;
        let mut event = serde_json::from_value::<ProjectEnvelopeIn>(Value::Object(upgraded))
            .map_err(|error| ProjectFormatError::UndecodableEvent { message: error.to_string() })?
            .event;
        event.normalize_symbol_hiding();
        event.normalize_sheets();
        event.normalize_splits();
        ProjectFormat::validate_forks(&event)?;
        Ok(event)
    }

    fn refuse_deeply_nested_forks(object: &ProjectObject) -> Result<(), ProjectFormatError> {
        let Some(forks) = object.get("event").and_then(|event| event.get("forks")) else { return Ok(()) };
        let Ok(forks) = Vec::<Fork>::deserialize(forks) else { return Ok(()) };
        let Ok(catalog) = ForkCatalog::new(&forks) else { return Ok(()) };
        let depth = catalog.nesting_depth();
        if depth > ProjectFormat::DEEPEST_FORK_NESTING {
            return Err(ProjectFormatError::ForksNestedTooDeeply { depth, deepest: ProjectFormat::DEEPEST_FORK_NESTING });
        }
        Ok(())
    }

    fn validate_forks(event: &Event) -> Result<(), ProjectFormatError> {
        let catalog = event.fork_catalog().map_err(ProjectFormatError::InvalidForks)?;
        let unknown = event
            .courses
            .iter()
            .flat_map(|course| referenced_forks(&course.elements))
            .find(|id| catalog.get(id).is_none());
        match unknown {
            Some(id) => Err(ProjectFormatError::InvalidForks(ForkingError::UnknownFork(id))),
            None => Ok(()),
        }
    }
}
