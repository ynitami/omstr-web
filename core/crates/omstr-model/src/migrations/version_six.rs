use crate::project_format::{Migration, ProjectFormatError, ProjectObject};

pub const MIGRATION: Migration = Migration { from: 6, upgrade };

fn upgrade(_: &mut ProjectObject) -> Result<(), ProjectFormatError> {
    Ok(())
}
