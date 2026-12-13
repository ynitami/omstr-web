//! GPS の軌跡を、コースの通過・区間の指標・走り同士の比較（G1-1）と、
//! 地図の地物から見たルートの違い・遅れの分解・理由の候補（G1-2）に読みかえる。画面（G2）はここに無い
pub mod alignment;
pub mod analysis;
pub mod angles;
pub mod candidates;
pub mod causes;
pub mod comparison;
pub mod course;
pub mod elevation;
pub mod frame;
pub mod geo;
pub mod gpx;
pub mod judge;
pub mod legs;
pub mod map;
#[cfg(feature = "ocad")]
pub mod ocad_course;
#[cfg(feature = "ocad")]
pub mod ocad_map;
pub mod passage;
pub mod phases;
pub mod plan;
pub mod report;
pub mod route;
pub mod sequence;
pub mod series;
pub mod synth;
pub mod terrain;
pub mod time;
pub mod track;

pub use analysis::{analyze, analyze_on_map, analyze_sequence, Analysis, AnalysisError, AnalysisSettings, MapSettings, OffsetInput, PassageInput, RunInput};
pub use map::MapFeatures;
pub use plan::Plan;
pub use course::{PublishError, PublishedCourse};
pub use report::Report;
