pub mod control_checker;
pub mod crossing_checker;
pub mod forking_checker;
pub mod map_feature;
pub mod ocad_grid;
pub mod rule_set;

pub use control_checker::ControlChecker;
pub use crossing_checker::{cg_intersects, CrossingChecker, FindingKind, FindingSubject, Hit, RuleFinding};
pub use forking_checker::{ForkingChecker, LegOrder};
pub use ocad_grid::ocad_grid_reference;
pub use map_feature::{FeatureOrigin, FeaturePolyline, FeatureShape, MapFeature, OcadOutline, UnderlayFeatures, CURVE_STEPS};
pub use rule_set::{
    BranchLengthRow, CommonFinishRow, ControlCodeRule, ForbiddenCrossingRule, ForkingRow, ForkingRules, ImpassableCrossingRule,
    MissingDescriptionRule, RuleSet, RuleSetError, RuleSource, Severity,
};
