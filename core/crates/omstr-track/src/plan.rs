use omstr_model::primitives::MapPoint;
use serde::{Deserialize, Serialize};

use crate::analysis::Analysis;
use crate::candidates::CandidateKind;
use crate::course::{ControlRole, PublishedControl, PublishedCourse, PublishedVariation};
use crate::frame::MapFrame;
use crate::geo::Xy;
use crate::report::{round, MapMillimetres};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<PlanShape>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanShape {
    pub start: MapMillimetres,
    pub segments: Vec<PlanSegment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSegment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control1: Option<MapMillimetres>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control2: Option<MapMillimetres>,
    pub end: MapMillimetres,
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
        self.resolve_sequence_with(course, &[])
    }

    /// resolve_sequence と同じだが、コースに無く map の無い記号は known（地図に刷られた記号やほかのコースのコントロールの、コースの地図の mm）の位置で足す
    pub fn resolve_sequence_with(&self, course: &mut PublishedCourse, known: &[(String, MapPoint)]) -> Result<Vec<usize>, String> {
        let mut sequence = Vec::with_capacity(self.sequence.len());
        for control in &self.sequence {
            let index = match course.controls.iter().position(|c| c.code == control.code) {
                Some(index) => index,
                None => {
                    let known_at = known.iter().find(|(code, _)| *code == control.code).map(|(_, at)| *at);
                    let Some(map) = control.map.map(|map| MapPoint::new(map.x, map.y)).or(known_at) else {
                        return Err(format!("並びの {} はコースに無く、位置もありません", control.code));
                    };
                    course.controls.push(PublishedControl { code: control.code.clone(), role: ControlRole::Control, map });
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

/// 並びを確かめた変化として足したコースと、その変化の添字
pub fn with_sequence(course: &PublishedCourse, sequence: &[PlanControl]) -> Result<(PublishedCourse, usize), String> {
    let plan = Plan { schema: PLAN_SCHEMA.to_string(), sequence: sequence.to_vec(), legs: Vec::new() };
    let mut course = course.clone();
    let first_added = course.variations.len();
    let resolved = plan.resolve_sequence(&mut course)?;
    let variation = add_sequence(&mut course, resolved, first_added);
    Ok((course, variation))
}

/// 区間ごとに選んだ種類の候補をそのままプランにする（how は chosen、trackHidden は省く）。choice が None の区間はプランに入れない
pub fn plan_from_candidates(
    analysis: &Analysis,
    variation: usize,
    sequence: Vec<PlanControl>,
    choice: impl Fn(&str, &str) -> Option<CandidateKind>,
    when: PlanWhen,
) -> Result<Plan, String> {
    let course = &analysis.course;
    let map = analysis.map.as_ref().ok_or("候補を出すには地図が要ります")?;
    let mut legs = Vec::new();
    for pair in course.variations[variation].sequence.windows(2) {
        let (from, to) = (course.controls[pair[0]].code.as_str(), course.controls[pair[1]].code.as_str());
        let Some(kind) = choice(from, to) else { continue };
        let leg = map.leg(pair[0], pair[1]).ok_or_else(|| format!("区間 {from}-{to} が地図の区間にありません"))?;
        let candidate = leg.candidates.iter().find(|c| c.covers(kind)).ok_or_else(|| {
            let kinds: Vec<&str> = leg.candidates.iter().flat_map(|c| std::iter::once(c.kind).chain(c.same_as.iter().copied())).map(CandidateKind::name).collect();
            format!("区間 {from}-{to} に候補 {} はありません（ある候補: {}）", kind.name(), kinds.join(", "))
        })?;
        legs.push(PlanLeg {
            from: from.to_string(),
            to: to.to_string(),
            how: PlanHow::Chosen,
            candidate: Some(kind),
            when,
            track_hidden: None,
            points: candidate
                .line
                .iter()
                .map(|p| {
                    let paper = analysis.frame.to_paper(*p);
                    MapMillimetres { x: round(paper.x, 2), y: round(paper.y, 2) }
                })
                .collect(),
            shape: None,
        });
    }
    Ok(Plan { schema: PLAN_SCHEMA.to_string(), sequence, legs })
}
