use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use omstr_model::event::{Course, Underlay, UnderlayKind};
use omstr_model::north_line_omission::{NorthLineOmission, NorthLineOmissionReason, RemainingUnderlay};
use omstr_model::north_lines::{DrawnNorthLineExtent, DrawnNorthLines};

pub struct UnderlayNorthLineFacts<'a> {
    pub underlay: &'a Underlay,
    pub codes: Option<&'a HashSet<String>>,
    pub labels: &'a HashMap<String, String>,
}

pub struct NorthLineTexts<'a> {
    pub course: Option<&'a Course>,
    pub drawn: &'a DrawnNorthLines,
    pub underlays: &'a [UnderlayNorthLineFacts<'a>],
}

fn code_order(a: &str, b: &str) -> Ordering {
    let parts = |code: &str| code.split('.').map(|part| part.parse::<u64>().ok()).collect::<Vec<_>>();
    parts(a).cmp(&parts(b)).then_with(|| a.cmp(b))
}

impl UnderlayNorthLineFacts<'_> {
    fn label(&self, code: &str) -> String {
        self.labels.get(code).map_or_else(|| code.to_owned(), |label| format!("{code} {label}"))
    }
}

impl NorthLineTexts<'_> {
    fn omits(&self) -> bool {
        self.course.is_some_and(|course| course.omits_north_lines)
    }

    fn remaining(&self) -> Vec<RemainingUnderlay> {
        let underlays: Vec<Underlay> = self.underlays.iter().map(|facts| facts.underlay.clone()).collect();
        let codes = self.underlays.iter().filter_map(|facts| facts.codes.map(|codes| (facts.underlay.id.clone(), codes.clone()))).collect();
        NorthLineOmission::remaining_underlays(&underlays, &codes)
    }

    fn remaining_names(&self, keep: impl Fn(NorthLineOmissionReason) -> bool) -> Option<String> {
        if !self.omits() {
            return None;
        }
        let names: Vec<String> = self.remaining().into_iter().filter(|underlay| keep(underlay.reason)).map(|underlay| underlay.name).collect();
        (!names.is_empty()).then(|| names.join("、"))
    }

    pub fn omitting_window_text(&self) -> String {
        let names: Vec<String> = self.remaining().into_iter().map(|underlay| underlay.name).collect();
        if names.is_empty() {
            return "このコースは磁北線を描きません".to_owned();
        }
        format!("このコースは磁北線を描きません（{}の磁北線は消せません）", names.join("、"))
    }

    pub fn omitted_rows(&self) -> Vec<String> {
        let ocad: Vec<&UnderlayNorthLineFacts> = self.underlays.iter().filter(|facts| facts.underlay.kind == UnderlayKind::Ocad).collect();
        if ocad.is_empty() {
            return vec!["なし（OCAD の下絵がありません）".to_owned()];
        }
        ocad.into_iter()
            .map(|facts| {
                let name = NorthLineOmission::name(facts.underlay);
                if let Some(reason) = NorthLineOmission::reason(facts.underlay, facts.codes) {
                    return format!("なし（{}）", reason.undetermined_text());
                }
                let mut codes: Vec<&String> = facts.codes.map(|codes| codes.iter().collect()).unwrap_or_default();
                codes.sort_by(|a, b| code_order(a, b));
                let named: Vec<String> = codes.into_iter().map(|code| facts.label(code)).collect();
                format!("{}（{name}）", named.join("、"))
            })
            .collect()
    }

    pub fn hidden_sentence(&self) -> Option<String> {
        let course = self.course.filter(|course| !course.omits_north_lines)?;
        let names: Vec<String> = self
            .underlays
            .iter()
            .filter(|facts| facts.underlay.kind == UnderlayKind::Ocad)
            .flat_map(|facts| {
                let codes = facts.codes.cloned().unwrap_or_default();
                course.symbol_hiding_for(&facts.underlay.id).hidden_everywhere.into_iter().filter(move |code| codes.contains(code)).map(move |code| facts.label(&code))
            })
            .collect();
        (!names.is_empty()).then(|| format!("{}を全体で隠しているので、下絵の磁北線は出ません", names.join("、")))
    }

    pub fn drawn_omitted_sentence(&self) -> Option<String> {
        let course = self.course.filter(|course| course.omits_north_lines)?;
        (self.drawn.extent != DrawnNorthLineExtent::Off).then(|| format!("{}では引きません（描かないため）", course.name))
    }

    pub fn not_ocad_sentence(&self) -> Option<String> {
        self.remaining_names(|reason| reason == NorthLineOmissionReason::NotOcad).map(|names| format!("{names}は PDF・画像なので、磁北線は消せません（あれば残ります）"))
    }

    pub fn undetermined_warning(&self) -> Option<String> {
        self.remaining_names(|reason| reason != NorthLineOmissionReason::NotOcad).map(|names| {
            format!("{names}は磁北線の記号が分からないので、磁北線は消せません（あれば残ります）。あるなら下の「全コース共通」で記号を選んでください（ほかのコースにも効きます）")
        })
    }
}
