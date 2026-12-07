use std::collections::{BTreeMap, BTreeSet};

use omstr_model::event::{Course, UnderlayID};
use omstr_model::north_lines::NorthLineSymbols;
use omstr_model::symbol_hiding_rules::{SymbolHidingInput, SymbolHidingPlan, SymbolHidingRules};

use crate::loaded_underlay::LoadedUnderlay;
use crate::north_line_choice::north_line_codes;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HiddenPaintingPlan {
    pub outside: BTreeMap<UnderlayID, BTreeSet<String>>,
    pub reduced: BTreeMap<UnderlayID, BTreeSet<String>>,
    pub north_lines: BTreeMap<UnderlayID, BTreeSet<String>>,
}

pub struct HiddenSymbolPlans<'a> {
    pub underlays: &'a [LoadedUnderlay],
    pub choices: &'a dyn Fn(&UnderlayID) -> NorthLineSymbols,
}

impl HiddenSymbolPlans<'_> {
    pub fn plan(&self, course: &Course, underlay: &LoadedUnderlay) -> SymbolHidingPlan {
        let codes = north_line_codes(&(self.choices)(&underlay.id), underlay);
        SymbolHidingRules::plan(SymbolHidingInput {
            course,
            underlay: &underlay.id,
            symbols: &underlay.symbols,
            north_line_codes: &codes,
            draws_everything: false,
            is_overview: course.has_forking_elements(),
        })
    }

    fn ocad(&self) -> impl Iterator<Item = &LoadedUnderlay> {
        self.underlays.iter().filter(|underlay| underlay.is_ocad())
    }

    pub fn hidden_everywhere(&self, course: &Course) -> BTreeMap<UnderlayID, BTreeSet<String>> {
        self.ocad()
            .filter_map(|underlay| {
                let plan = self.plan(course, underlay);
                (!plan.outside_white.is_empty()).then(|| (underlay.id.clone(), plan.outside_white.into_iter().collect()))
            })
            .collect()
    }

    pub fn painting(&self, course: &Course, whitens: bool) -> HiddenPaintingPlan {
        let mut painting = HiddenPaintingPlan::default();
        for underlay in self.ocad() {
            let plan = self.plan(course, underlay);
            if !plan.outside_white.is_empty() {
                painting.outside.insert(underlay.id.clone(), plan.outside_white.iter().cloned().collect());
            }
            if !whitens {
                continue;
            }
            if plan.draws_reduced_map_in_white() {
                painting.reduced.insert(underlay.id.clone(), plan.inside_white.iter().cloned().collect());
            } else if !plan.redrawn_north_lines.is_empty() {
                painting.north_lines.insert(underlay.id.clone(), plan.redrawn_north_lines.iter().cloned().collect());
            }
        }
        painting
    }
}
