use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

use crate::candidates::CandidateKind;
use crate::course::{ControlRole, PublishedControl, PublishedCourse, PublishedVariation};
use crate::frame::MapFrame;
use crate::geo::Xy;
use crate::report::MapMillimetres;

pub const PLAN_SCHEMA: &str = "omstr-plan/1";

pub const PLAN_END_LIMIT_M: f64 = 30.0;

/// 本人のルートプラン。sequence は確かめたコントロールの並び、legs は区間ごとの線（地図の mm）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub schema: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequence: Vec<PlanControl>,
    #[serde(default)]
    pub legs: Vec<PlanLeg>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanControl {
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<MapMillimetres>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<PlacedHow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlacedHow {
    Stop,
    Placed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlanHow {
    Chosen,
    Edited,
    Drawn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlanWhen {
    Before,
    After,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLeg {
    pub from: String,
    pub to: String,
    pub how: PlanHow,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate: Option<CandidateKind>,
    pub when: PlanWhen,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_hidden: Option<bool>,
    pub points: Vec<MapMillimetres>,
}

/// 1 行に写すプランの作り方
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanMeta {
    pub how: PlanHow,
    pub candidate: Option<CandidateKind>,
    pub when: PlanWhen,
    pub track_hidden: Option<bool>,
}

impl PlanLeg {
    pub fn meta(&self) -> PlanMeta {
        PlanMeta { how: self.how, candidate: self.candidate, when: self.when, track_hidden: self.track_hidden }
    }

    /// 線を m に直し、両端をコントロールにつなぐ。端がコントロールから limit_m より外れていれば使わない
    pub fn line(&self, frame: &MapFrame, from: Xy, to: Xy, limit_m: f64) -> Result<Vec<Xy>, String> {
        let points: Vec<Xy> = self.points.iter().map(|p| frame.from_paper(MapPoint::new(p.x, p.y).point())).collect();
        let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
            return Err(format!("プランの {}-{} に点がありません", self.from, self.to));
        };
        let (start_off, end_off) = (first.distance(from), last.distance(to));
        if !(start_off <= limit_m && end_off <= limit_m) {
            return Err(format!(
                "プランの {}-{} の端がコントロールから外れています（始まり {:.0} m、終わり {:.0} m。{limit_m:.0} m まで）",
                self.from, self.to, start_off, end_off
            ));
        }
        let mut line = Vec::with_capacity(points.len() + 2);
        if start_off > 0.5 {
            line.push(from);
        }
        line.extend(points);
        if end_off > 0.5 {
            line.push(to);
        }
        if line.len() < 2 {
            line.push(to);
        }
        Ok(line)
    }
}

impl Plan {
    pub fn check_schema(&self) -> Result<(), String> {
        if self.schema == PLAN_SCHEMA {
            Ok(())
        } else {
            Err(format!("プランの schema {} は読めません（{PLAN_SCHEMA} だけを読みます）", self.schema))
        }
    }

    /// 並びをコースのコントロールの添字に直す。コースに無い記号は map の位置で足す
    pub fn resolve_sequence(&self, course: &mut PublishedCourse) -> Result<Vec<usize>, String> {
        let mut sequence = Vec::with_capacity(self.sequence.len());
        for control in &self.sequence {
            let index = match course.controls.iter().position(|c| c.code == control.code) {
                Some(index) => index,
                None => {
                    let Some(map) = control.map else {
                        return Err(format!("並びの {} はコースに無く、位置もありません", control.code));
                    };
                    course.controls.push(PublishedControl { code: control.code.clone(), role: ControlRole::Control, map: MapPoint::new(map.x, map.y) });
                    course.controls.len() - 1
                }
            };
            sequence.push(index);
        }
        if sequence.len() < 2 {
            return Err("並びのコントロールが 2 つ未満です".into());
        }
        Ok(sequence)
    }
}

/// 確かめた並びを変化として足す。first_added より後ろに同じ並びがあればそれを使う
pub fn add_sequence(course: &mut PublishedCourse, sequence: Vec<usize>, first_added: usize) -> usize {
    if let Some(existing) = course.variations.iter().skip(first_added).position(|v| v.sequence == sequence) {
        return first_added + existing;
    }
    let number = course.variations.len() - first_added + 1;
    let code = if number == 1 { "plan".to_string() } else { format!("plan-{number}") };
    course.variations.push(PublishedVariation { name: code.clone(), code, sequence });
    course.variations.len() - 1
}
