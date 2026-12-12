//! GPS の軌跡を、コースの通過・区間の指標・走り同士の比較に読みかえる（G1-1）。
//! 地図の特徴やミスの原因（G1-2）、画面（G2）はここに無い
pub mod alignment;
pub mod analysis;
pub mod angles;
pub mod comparison;
pub mod course;
pub mod frame;
pub mod geo;
pub mod gpx;
pub mod legs;
#[cfg(feature = "ocad")]
pub mod ocad_course;
pub mod passage;
pub mod report;
pub mod series;
pub mod synth;
pub mod time;
pub mod track;

pub use analysis::{analyze, Analysis, AnalysisSettings, OffsetInput, PassageInput, RunInput};
pub use course::{PublishError, PublishedCourse};
pub use report::Report;
