use omstr_model::event::Underlay;
use omstr_model::primitives::MapRect;

use crate::files::same_extent;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlayLoadError {
    Unreadable(String),
    NoPage(i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlayStatus {
    Loaded,
    Missing(String),
    Unreadable(String),
    ChangedExtent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChange {
    Reloaded,
    ChangedExtent,
}

impl FileChange {
    pub fn notice(self) -> &'static str {
        match self {
            FileChange::Reloaded => "下絵が更新されたので読み直しました",
            FileChange::ChangedExtent => "下絵の範囲が変わりました。位置を合わせ直すか、このまま使うかを選んでください",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnderlayFileState {
    Missing,
    Failed(UnderlayLoadError),
    Read { native_bounds: MapRect, hash: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnderlayLoadOutcome {
    pub status: UnderlayStatus,
    pub stored_extent: Option<MapRect>,
}

impl UnderlayStatus {
    pub fn after_load(underlay: &Underlay, file: &UnderlayFileState) -> UnderlayLoadOutcome {
        let unchanged = |status| UnderlayLoadOutcome { status, stored_extent: None };
        match file {
            UnderlayFileState::Missing => unchanged(UnderlayStatus::Missing(underlay.relative_path.clone())),
            UnderlayFileState::Failed(error) => unchanged(UnderlayStatus::Unreadable(format!("{error:?}"))),
            UnderlayFileState::Read { native_bounds, hash } => {
                if same_extent(underlay.extent, *native_bounds) {
                    unchanged(UnderlayStatus::Loaded)
                } else if underlay.content_hash.as_deref() == Some(hash.as_str()) {
                    UnderlayLoadOutcome { status: UnderlayStatus::Loaded, stored_extent: Some(*native_bounds) }
                } else {
                    unchanged(UnderlayStatus::ChangedExtent)
                }
            }
        }
    }

    pub fn file_change(underlay: &Underlay, file: &UnderlayFileState) -> Option<FileChange> {
        let UnderlayFileState::Read { hash, .. } = file else { return None };
        let stored = underlay.content_hash.as_deref()?;
        if !UnderlayStatus::needs_reload(stored, Some(hash)) {
            return None;
        }
        match UnderlayStatus::after_load(underlay, file).status {
            UnderlayStatus::Loaded => Some(FileChange::Reloaded),
            UnderlayStatus::ChangedExtent => Some(FileChange::ChangedExtent),
            UnderlayStatus::Missing(_) | UnderlayStatus::Unreadable(_) => None,
        }
    }

    pub fn needs_reload(loaded_hash: &str, current_hash: Option<&str>) -> bool {
        current_hash.is_some_and(|hash| hash != loaded_hash)
    }
}
