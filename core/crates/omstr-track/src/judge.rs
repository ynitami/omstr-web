use serde::{Deserialize, Serialize};

use crate::comparison::median;
use crate::causes::distance_to_line;
use crate::geo::{angle_difference, path_length, resample, signed_turn, Xy};
use crate::legs::{EpisodeKind, LegFacts};
use crate::phases::{cut, cut_with_reach, Cut, PhaseSettings, Radii};
use crate::plan::PlanMeta;
use crate::sequence::resample_timed;
use crate::track::Track;

pub const MISTAKE_VOCABULARY: &str = "causes-2";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JudgeSettings {
    pub phases: PhaseSettings,
    pub exit_off_degrees: f64,
    pub delay_min_s: f64,
    pub delay_share: f64,
    pub step_m: f64,
    pub smoothing_points: usize,
    pub on_plan_m: f64,
    pub drift_rate: f64,
    pub min_segment_m: f64,
    pub drift_min_m: f64,
    pub drift_gain_m: f64,
    pub attack_off_degrees: f64,
    pub attack_off_min_m: f64,
    pub overshoot_m: f64,
    pub search_turning_degrees: f64,
    pub control_reach_margin_m: f64,
    pub at_control_walk_mps: f64,
    pub at_control_over_usual_s: f64,
    pub at_control_min_controls: usize,
    pub reference_step_m: f64,
    pub meander: MeanderSettings,
}

impl Default for JudgeSettings {
    fn default() -> Self {
        JudgeSettings {
            phases: PhaseSettings::default(),
            exit_off_degrees: 20.0,
            delay_min_s: 15.0,
            delay_share: 0.5,
            step_m: 5.0,
            smoothing_points: 2,
            on_plan_m: 10.0,
            drift_rate: 10f64.to_radians().sin(),
            min_segment_m: 30.0,
            drift_min_m: 30.0,
            drift_gain_m: 10.0,
            attack_off_degrees: 30.0,
            attack_off_min_m: 20.0,
            overshoot_m: 10.0,
            search_turning_degrees: 360.0,
            control_reach_margin_m: 5.0,
            at_control_walk_mps: 1.5,
            at_control_over_usual_s: 15.0,
            at_control_min_controls: 3,
            reference_step_m: 2.0,
            meander: MeanderSettings::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MeanderSettings {
    pub fine_step_m: f64,
    pub smoothing_s: [f64; 3],
    pub noise_limit: f64,
    pub coarse_half_m: f64,
    pub window_m: f64,
    pub ratio: f64,
    pub extra_m: f64,
    pub calm_share: f64,
    pub max_interval_s: f64,
}

impl Default for MeanderSettings {
    fn default() -> Self {
        MeanderSettings {
            fine_step_m: 2.0,
            smoothing_s: [2.0, 4.0, 6.0],
            noise_limit: 1.05,
            coarse_half_m: 15.0,
            window_m: 60.0,
            ratio: 1.15,
            extra_m: 8.0,
            calm_share: 0.7,
            max_interval_s: 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MistakeKind {
    Exit,
    EnRoute,
    Attack,
    AtControl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MistakeDetail {
    WrongDirection,
    HesitantStart,
    Drift,
    Meander,
    Lost,
    Overshoot,
    Veered,
    Searching,
    Overcautious,
}

impl MistakeKind {
    pub const ALL: [MistakeKind; 4] = [MistakeKind::Exit, MistakeKind::EnRoute, MistakeKind::Attack, MistakeKind::AtControl];

    pub fn meaning(self) -> &'static str {
        match self {
            MistakeKind::Exit => "コントロールの小さな円を出てから脱出の円を出るまで",
            MistakeKind::EnRoute => "脱出の円を出てからアタックの円に入るまで",
            MistakeKind::Attack => "アタックの円に入ってから次のコントロールの小さな円に入るまで",
            MistakeKind::AtControl => "コントロールのそばで歩きか止まりだった時間が、その走りの普段の値より長い",
        }
    }

    pub fn details(self) -> &'static [MistakeDetail] {
        match self {
            MistakeKind::Exit => &[MistakeDetail::WrongDirection, MistakeDetail::HesitantStart],
            MistakeKind::EnRoute => &[MistakeDetail::Drift, MistakeDetail::Meander, MistakeDetail::Lost],
            MistakeKind::Attack => &[MistakeDetail::Overshoot, MistakeDetail::Veered, MistakeDetail::Searching, MistakeDetail::Overcautious],
            MistakeKind::AtControl => &[],
        }
    }
}

impl MistakeDetail {
    pub fn meaning(self) -> &'static str {
        match self {
            MistakeDetail::WrongDirection => "脱出の円を出た向きがプランと出る向きのしきい値以上ずれた",
            MistakeDetail::HesitantStart => "向きは合っているが脱出が遅れた",
            MistakeDetail::Drift => "プランから離れ続けた",
            MistakeDetail::Meander => "プランの上か平行に進みながら細かく揺れて走った距離がふくらんだ",
            MistakeDetail::Lost => "離れていく間に止まったか引き返した（現在地を失った）",
            MistakeDetail::Overshoot => "コントロールへ向かわずに進み、最も近い所より離れた（通り過ぎ）",
            MistakeDetail::Veered => "距離は増えていないが、コントロールへ向かっていなかった",
            MistakeDetail::Searching => "コントロールへ向かっていたが、向きを何度も変えて遅れた（探し回り）",
            MistakeDetail::Overcautious => "コントロールへ向かい、向きもほとんど変えずに遅れた（慎重すぎ）",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    OnPlan,
    Maintain,
    Drift,
    Recovery,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Breakdown {
    pub on_plan_m: f64,
    pub maintain_m: f64,
    pub drift_m: f64,
    pub recovery_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriftFacts {
    pub lateral_gain_m: f64,
    pub distance_m: f64,
    pub angle_degrees: f64,
    pub max_lateral_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanderFacts {
    pub distance_m: f64,
    pub extra_m: f64,
    pub ratio: f64,
    pub end: Xy,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackOff {
    pub off_m: f64,
    pub closest_m: Option<f64>,
}

/// from_time と to_time は軌跡の時刻。evidence は区間の episodes の添字
#[derive(Clone, Debug, PartialEq)]
pub struct Mistake {
    pub kind: MistakeKind,
    pub detail: Option<MistakeDetail>,
    pub from_time: f64,
    pub to_time: f64,
    pub at: Xy,
    pub estimated_loss_s: f64,
    pub drift: Option<DriftFacts>,
    pub meander: Option<MeanderFacts>,
    pub attack: Option<AttackOff>,
    pub evidence: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseTiming {
    pub start: f64,
    pub end: f64,
    pub expected_s: Option<f64>,
}

impl PhaseTiming {
    pub fn actual_s(&self) -> f64 {
        self.end - self.start
    }

    pub fn delay_s(&self) -> Option<f64> {
        self.expected_s.map(|expected| self.actual_s() - expected)
    }

    fn delayed(&self, settings: &JudgeSettings) -> bool {
        self.expected_s.zip(self.delay_s()).is_some_and(|(expected, delay)| delay >= settings.delay_min_s && delay >= settings.delay_share * expected)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingReason {
    NoPlan,
    SequenceUnconfirmed,
    PlanRejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaceSource {
    Given,
    Estimated,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanderBasis {
    pub smoothing_s: f64,
    pub typical: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegJudgment {
    pub radii: Radii,
    pub cut: Cut,
    pub exit: PhaseTiming,
    pub en_route: PhaseTiming,
    pub attack: PhaseTiming,
    pub at_control: Option<AtControl>,
    pub plan: Result<PlanMeta, PendingReason>,
    pub exit_off_degrees: Option<f64>,
    pub entry_off_degrees: Option<f64>,
    pub reference_s: Option<f64>,
    pub breakdown: Option<Breakdown>,
    pub mistakes: Vec<Mistake>,
}

impl LegJudgment {
    pub fn at_control_s(&self) -> Option<f64> {
        self.at_control.map(|a| (a.end - a.start).max(0.0))
    }

    pub fn at_control_slow_s(&self) -> Option<f64> {
        self.at_control.map(|a| a.slow_s)
    }
}

/// 次のコントロールのそばにいた間。slow_s はそのうち歩きか止まりだった時間
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtControl {
    pub start: f64,
    pub end: f64,
    pub slow_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunJudgment {
    pub base_speed_mps: Option<f64>,
    pub pace: Option<(f64, PaceSource)>,
    pub meander: Option<MeanderBasis>,
    pub usual_at_control_s: Option<f64>,
    pub legs: Vec<Option<LegJudgment>>,
}

/// reference は本人のプランの線。プランが無ければ待つ理由。easiest はプラン待ちの区間の遅れと速さの係数に使う
pub struct LegInput<'a> {
    pub from: Xy,
    pub to: Xy,
    pub to_is_control: bool,
    pub start_time: f64,
    pub end_time: f64,
    pub facts: &'a LegFacts,
    pub reference: Result<(Vec<Xy>, PlanMeta), PendingReason>,
    pub easiest: Vec<Xy>,
}

pub struct RunInputs<'a> {
    pub track: &'a Track,
    pub legs: Vec<Option<LegInput<'a>>>,
    pub cost: &'a dyn Fn(&[Xy]) -> f64,
    pub base_speed_mps: Option<f64>,
    pub given_pace: Option<f64>,
    pub recording_interval_s: Option<f64>,
    pub settings: &'a JudgeSettings,
}

struct ReferenceParts {
    line: Vec<Xy>,
    exit: Vec<Xy>,
    en_route: Vec<Xy>,
    attack: Vec<Xy>,
    exit_point: Option<Xy>,
    entry_point: Option<Xy>,
}

struct Prepared<'a> {
    input: &'a LegInput<'a>,
    radii: Radii,
    cut: Cut,
    parts: ReferenceParts,
    raw_s: Option<[f64; 3]>,
}

fn time(track: &Track, index: usize) -> f64 {
    track.samples[index].time
}

pub fn judge(inputs: &RunInputs) -> RunJudgment {
    let settings = inputs.settings;
    let track = inputs.track;
    let windows: Vec<Option<(usize, usize)>> =
        inputs.legs.iter().map(|leg| leg.as_ref().map(|input| (track.index_at_or_after(input.start_time), track.index_at_or_after(input.end_time)))).collect();
    let neighbour = |index: Option<usize>, at: Xy, from_side: bool| {
        let other = inputs.legs.get(index?)?.as_ref()?;
        let shared = if from_side { other.from } else { other.to };
        (shared.distance(at) < 1e-6).then(|| windows[index?]).flatten()
    };
    let prepared: Vec<Option<Prepared>> = inputs
        .legs
        .iter()
        .enumerate()
        .map(|(index, leg)| {
            let input = leg.as_ref()?;
            let radii = settings.phases.radii(input.from.distance(input.to));
            let (lo, hi) = windows[index]?;
            let from_reach = control_reach(track, &[Some((lo, hi)), neighbour(index.checked_sub(1), input.from, false)], input.from, radii.control_m, settings);
            let to_reach = control_reach(track, &[Some((lo, hi)), neighbour(Some(index + 1), input.to, true)], input.to, radii.control_m, settings);
            let cut = cut_with_reach(&track.smoothed, lo, hi, input.from, input.to, &radii, from_reach, to_reach);
            let line = match &input.reference {
                Ok((line, _)) => line.clone(),
                Err(_) => input.easiest.clone(),
            };
            let parts = reference_parts(&line, input.from, input.to, &radii, settings.reference_step_m);
            let raw_s = inputs.base_speed_mps.map(|v| [&parts.exit, &parts.en_route, &parts.attack].map(|part| (inputs.cost)(part) / v));
            Some(Prepared { input, radii, cut, parts, raw_s })
        })
        .collect();

    let pace = match inputs.given_pace {
        Some(pace) => Some((pace, PaceSource::Given)),
        None => {
            let ratios: Vec<f64> = prepared
                .iter()
                .flatten()
                .filter_map(|p| Some((p, p.raw_s?)))
                .flat_map(|(p, raw)| {
                    let actual = phase_times(track, &p.cut);
                    (0..3).filter(move |i| raw[*i] >= 1.0 && actual[*i] > 0.0).map(move |i| actual[i] / raw[i])
                })
                .collect();
            (!ratios.is_empty()).then(|| (median(&ratios), PaceSource::Estimated))
        }
    };
    let pace_factor = pace.map(|(p, _)| p);

    let meander = meander_basis(track, &prepared, inputs.recording_interval_s, &settings.meander);

    let mut legs: Vec<Option<LegJudgment>> = prepared
        .iter()
        .enumerate()
        .map(|(index, prepared_leg)| {
            let p = prepared_leg.as_ref()?;
            let next_leave = prepared.get(index + 1).and_then(|n| n.as_ref()).map(|n| n.cut.leave);
            Some(judge_leg(track, p, next_leave, pace_factor, inputs.base_speed_mps, inputs.cost, meander, settings))
        })
        .collect();
    let usual_at_control_s = usual_at_control(&legs, settings);
    if let Some(usual) = usual_at_control_s {
        for (judged, p) in legs.iter_mut().zip(&prepared) {
            let (Some(judged), Some(p)) = (judged.as_mut(), p.as_ref()) else { continue };
            add_at_control_row(track, p, judged, usual, settings);
        }
    }
    RunJudgment { base_speed_mps: inputs.base_speed_mps, pace, meander, usual_at_control_s, legs }
}

fn control_reach(track: &Track, windows: &[Option<(usize, usize)>], at: Xy, control_m: f64, settings: &JudgeSettings) -> f64 {
    let last = track.smoothed.len().saturating_sub(1);
    let nearest = windows.iter().flatten().flat_map(|&(lo, hi)| &track.smoothed[lo.min(last)..=hi.min(last)]).map(|p| p.distance(at)).fold(f64::INFINITY, f64::min);
    if nearest.is_finite() {
        control_m.max(nearest + settings.control_reach_margin_m)
    } else {
        control_m
    }
}

fn slow_time(track: &Track, from: usize, to: usize, walk_mps: f64) -> f64 {
    (from..to.min(track.smoothed.len().saturating_sub(1)))
        .map(|i| {
            let dt = time(track, i + 1) - time(track, i);
            let moved = track.smoothed[i + 1].distance(track.smoothed[i]);
            if dt > 0.0 && moved / dt <= walk_mps {
                dt
            } else {
                0.0
            }
        })
        .sum()
}

fn usual_at_control(legs: &[Option<LegJudgment>], settings: &JudgeSettings) -> Option<f64> {
    let slow: Vec<f64> = legs.iter().flatten().filter_map(LegJudgment::at_control_slow_s).collect();
    (slow.len() >= settings.at_control_min_controls).then(|| median(&slow))
}

fn add_at_control_row(track: &Track, p: &Prepared, judged: &mut LegJudgment, usual: f64, settings: &JudgeSettings) {
    let Some(at) = judged.at_control else { return };
    let over = at.slow_s - usual;
    if over < settings.at_control_over_usual_s {
        return;
    }
    let timing = PhaseTiming { start: at.start, end: at.end, expected_s: None };
    let mut mistake = row(MistakeKind::AtControl, None, &timing, track.smoothed[judged.cut.arrival], over);
    mistake.evidence = evidence(p.input, mistake.from_time, mistake.to_time);
    judged.mistakes.push(mistake);
    judged.mistakes.sort_by(|a, b| a.from_time.total_cmp(&b.from_time).then(a.kind.cmp(&b.kind)));
}

fn phase_times(track: &Track, cut: &Cut) -> [f64; 3] {
    [
        time(track, cut.exit_end) - time(track, cut.leave),
        time(track, cut.attack_start) - time(track, cut.exit_end),
        time(track, cut.arrival) - time(track, cut.attack_start),
    ]
}

fn densified(line: &[Xy], step_m: f64) -> Vec<Xy> {
    let mut dense = resample(line, step_m);
    if let Some(&last) = line.last() {
        if dense.last().is_none_or(|p| p.distance(last) > 1e-6) {
            dense.push(last);
        }
    }
    dense
}

fn reference_parts(line: &[Xy], from: Xy, to: Xy, radii: &Radii, step_m: f64) -> ReferenceParts {
    let dense = densified(line, step_m);
    if dense.len() < 2 {
        return ReferenceParts { line: line.to_vec(), exit: Vec::new(), en_route: Vec::new(), attack: Vec::new(), exit_point: None, entry_point: None };
    }
    let cut = cut(&dense, 0, dense.len() - 1, from, to, radii);
    let crossed = |i: usize, center: Xy, radius: f64| (dense[i].distance(center) >= radius - step_m).then_some(dense[i]);
    let entered = |i: usize, center: Xy, radius: f64| (dense[i].distance(center) <= radius + step_m).then_some(dense[i]);
    ReferenceParts {
        line: line.to_vec(),
        exit: dense[cut.leave..=cut.exit_end].to_vec(),
        en_route: dense[cut.exit_end..=cut.attack_start].to_vec(),
        attack: dense[cut.attack_start..=cut.arrival].to_vec(),
        exit_point: crossed(cut.exit_end, from, radii.exit_m),
        entry_point: entered(cut.attack_start, to, radii.attack_m),
    }
}

#[expect(clippy::too_many_arguments, reason = "一つの区間の判定に走り全体から決まる値をそのまま渡す")]
fn judge_leg(
    track: &Track,
    p: &Prepared,
    next_leave: Option<usize>,
    pace: Option<f64>,
    base_speed: Option<f64>,
    cost: &dyn Fn(&[Xy]) -> f64,
    meander: Option<MeanderBasis>,
    settings: &JudgeSettings,
) -> LegJudgment {
    let input = p.input;
    let cut = p.cut;
    let expected = |i: usize| p.raw_s.zip(pace).map(|(raw, pace)| raw[i] * pace);
    let timing = |a: usize, b: usize, i: usize| PhaseTiming { start: time(track, a), end: time(track, b), expected_s: expected(i) };
    let exit = timing(cut.leave, cut.exit_end, 0);
    let en_route = timing(cut.exit_end, cut.attack_start, 1);
    let attack = timing(cut.attack_start, cut.arrival, 2);
    let at_control = input.to_is_control.then_some(()).and(next_leave).map(|leave| {
        let leave = leave.max(cut.arrival);
        AtControl { start: time(track, cut.arrival), end: time(track, leave), slow_s: slow_time(track, cut.arrival, leave, settings.at_control_walk_mps) }
    });
    let reference_s = base_speed.zip(pace).map(|(v, pace)| cost(&p.parts.line) / v * pace);
    let plan = input.reference.as_ref().map(|(_, meta)| *meta).map_err(|reason| *reason);

    let mut judgment = LegJudgment {
        radii: p.radii,
        cut,
        exit,
        en_route,
        attack,
        at_control,
        plan,
        exit_off_degrees: None,
        entry_off_degrees: None,
        reference_s,
        breakdown: None,
        mistakes: Vec::new(),
    };
    if input.reference.is_err() {
        return judgment;
    }
    let smoothed = &track.smoothed;
    let exit_point = smoothed[cut.exit_end];
    judgment.exit_off_degrees = p
        .parts
        .exit_point
        .filter(|_| exit_point.distance(input.from) >= p.radii.exit_m - settings.step_m)
        .map(|planned| angle_difference(input.from.bearing_to(planned), input.from.bearing_to(exit_point)));
    let entry_point = smoothed[cut.attack_start];
    judgment.entry_off_degrees = p
        .parts
        .entry_point
        .filter(|_| entry_point.distance(input.to) <= p.radii.attack_m + settings.step_m)
        .map(|planned| angle_difference(input.to.bearing_to(planned), input.to.bearing_to(entry_point)));

    let mut mistakes = Vec::new();
    if judgment.exit_off_degrees.is_some_and(|off| off >= settings.exit_off_degrees) {
        mistakes.push(row(MistakeKind::Exit, Some(MistakeDetail::WrongDirection), &exit, smoothed[cut.leave], exit.delay_s().unwrap_or(0.0).max(0.0)));
    } else if exit.delayed(settings) {
        mistakes.push(row(MistakeKind::Exit, Some(MistakeDetail::HesitantStart), &exit, smoothed[cut.leave], exit.delay_s().unwrap_or(0.0)));
    }

    let points = timed(track, cut.exit_end, cut.attack_start, settings.step_m);
    let planned_speed = |part: &[Xy], timing: &PhaseTiming| {
        timing.expected_s.filter(|s| *s > 0.0).map(|s| path_length(part) / s).unwrap_or(input.facts.cruise_speed_mps).max(0.1)
    };
    let classified = classify(&points, &p.parts.line, settings);
    if let Some(classified) = &classified {
        judgment.breakdown = Some(classified.breakdown());
        let speed = planned_speed(&p.parts.en_route, &en_route);
        mistakes.extend(drifts(&points, classified, &p.parts.line, speed, input, settings));
        if let Some(basis) = meander {
            mistakes.extend(meanders(track, &en_route, &points, classified, basis, input.facts.speed_mps, &settings.meander));
        }
    }

    let attack_points = timed(track, cut.attack_start, cut.arrival, settings.step_m);
    let speed = planned_speed(&p.parts.attack, &attack);
    mistakes.extend(attack_rows(&attack_points, input.to, &attack, speed, settings));

    for mistake in &mut mistakes {
        mistake.evidence = evidence(input, mistake.from_time, mistake.to_time);
    }
    mistakes.sort_by(|a, b| a.from_time.total_cmp(&b.from_time).then(a.kind.cmp(&b.kind)));
    judgment.mistakes = mistakes;
    judgment
}

fn row(kind: MistakeKind, detail: Option<MistakeDetail>, timing: &PhaseTiming, at: Xy, loss: f64) -> Mistake {
    Mistake {
        kind,
        detail,
        from_time: timing.start,
        to_time: timing.end,
        at,
        estimated_loss_s: loss,
        drift: None,
        meander: None,
        attack: None,
        evidence: Vec::new(),
    }
}

fn evidence(input: &LegInput, from_time: f64, to_time: f64) -> Vec<usize> {
    input
        .facts
        .episodes
        .iter()
        .enumerate()
        .filter(|(_, e)| input.start_time + e.from_s <= to_time && input.start_time + e.to_s >= from_time)
        .map(|(i, _)| i)
        .collect()
}

fn timed(track: &Track, from: usize, to: usize, step_m: f64) -> Vec<(f64, Xy)> {
    let to = to.max(from);
    let times: Vec<f64> = track.samples[from..=to].iter().map(|s| s.time).collect();
    resample_timed(&track.smoothed[from..=to], &times, step_m)
}

fn window_mean(values: &[f64], i: usize, reach: usize) -> f64 {
    let (lo, hi) = (i.saturating_sub(reach), (i + reach).min(values.len() - 1));
    values[lo..=hi].iter().sum::<f64>() / (hi - lo + 1) as f64
}

/// 点の並びに沿って、始めの点から各点までの道のり
fn walked(points: &[(f64, Xy)]) -> Vec<f64> {
    let mut total = 0.0;
    let mut result = Vec::with_capacity(points.len());
    for (i, (_, p)) in points.iter().enumerate() {
        if i > 0 {
            total += points[i - 1].1.distance(*p);
        }
        result.push(total);
    }
    result
}

/// 各点の進む向き。前後 reach 点の間の方角で、端では片側を縮める
fn smoothed_headings(points: &[(f64, Xy)], reach: usize) -> Vec<Option<f64>> {
    let n = points.len();
    (0..n)
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(reach), (i + reach).min(n - 1));
            (hi > lo).then(|| points[lo].1.bearing_to(points[hi].1))
        })
        .collect()
}

struct Classified {
    lateral: Vec<f64>,
    walked: Vec<f64>,
    relation: Vec<Relation>,
    segments: Vec<(Relation, usize, usize)>,
}

impl Classified {
    /// 隣の点どうしの道のりを、両端が同じ分けならその分けに、違えば半分ずつに入れる
    fn breakdown(&self) -> Breakdown {
        let mut result = Breakdown::default();
        let mut add = |relation: Relation, length: f64| match relation {
            Relation::OnPlan => result.on_plan_m += length,
            Relation::Maintain => result.maintain_m += length,
            Relation::Drift => result.drift_m += length,
            Relation::Recovery => result.recovery_m += length,
        };
        for i in 1..self.relation.len() {
            let length = self.walked[i] - self.walked[i - 1];
            add(self.relation[i - 1], length / 2.0);
            add(self.relation[i], length / 2.0);
        }
        result
    }

    fn length(&self, a: usize, b: usize) -> f64 {
        self.walked[b] - self.walked[a]
    }
}

/// プランからの横の離れを前後の点でならし、離れの速さで分ける。続けて離れていく（近づく）並びが一度でもプランの上を出れば、その並びは始めからずれ（リカバリー）にする
fn classify(points: &[(f64, Xy)], reference: &[Xy], settings: &JudgeSettings) -> Option<Classified> {
    if points.len() < 2 || reference.len() < 2 {
        return None;
    }
    let reach = settings.smoothing_points;
    let raw: Vec<f64> = points.iter().map(|(_, p)| distance_to_line(*p, reference)).collect();
    let lateral: Vec<f64> = (0..raw.len()).map(|i| window_mean(&raw, i, reach)).collect();
    let walked = walked(points);
    let n = lateral.len();
    let rate: Vec<f64> = (0..n)
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(reach), (i + reach).min(n - 1));
            let distance = walked[hi] - walked[lo];
            if distance <= 1e-9 {
                0.0
            } else {
                (lateral[hi] - lateral[lo]) / distance
            }
        })
        .collect();
    let mut relation: Vec<Relation> = (0..n)
        .map(|i| {
            if lateral[i] < settings.on_plan_m {
                Relation::OnPlan
            } else if rate[i] > settings.drift_rate {
                Relation::Drift
            } else if rate[i] < -settings.drift_rate {
                Relation::Recovery
            } else {
                Relation::Maintain
            }
        })
        .collect();
    for (kind, moving) in [(Relation::Drift, (|r: f64, t: f64| r > t) as fn(f64, f64) -> bool), (Relation::Recovery, |r, t| r < -t)] {
        let mut i = 0;
        while i < n {
            if !moving(rate[i], settings.drift_rate) {
                i += 1;
                continue;
            }
            let end = (i..n).take_while(|&j| moving(rate[j], settings.drift_rate)).last().unwrap_or(i);
            if relation[i..=end].contains(&kind) {
                relation[i..=end].iter_mut().for_each(|r| *r = kind);
            }
            i = end + 1;
        }
    }
    let mut segments: Vec<(Relation, usize, usize)> = Vec::new();
    for (i, r) in relation.iter().enumerate() {
        match segments.last_mut() {
            Some((last, _, end)) if last == r => *end = i,
            _ => segments.push((*r, i, i)),
        }
    }
    let length = |s: &(Relation, usize, usize)| walked[s.2] - walked[s.1];
    while segments.len() > 1 {
        let Some(short) = (0..segments.len()).filter(|&i| length(&segments[i]) < settings.min_segment_m).min_by(|a, b| length(&segments[*a]).total_cmp(&length(&segments[*b])))
        else {
            break;
        };
        let before = short.checked_sub(1);
        let after = (short + 1 < segments.len()).then_some(short + 1);
        match (before, after) {
            (Some(b), Some(a)) if segments[b].0 == segments[a].0 => {
                segments[b].2 = segments[a].2;
                segments.drain(short..=a);
            }
            (Some(b), Some(a)) if length(&segments[b]) < length(&segments[a]) => {
                segments[a].1 = segments[short].1;
                segments.remove(short);
            }
            (Some(b), _) => {
                segments[b].2 = segments[short].2;
                segments.remove(short);
            }
            (None, Some(a)) => {
                segments[a].1 = segments[short].1;
                segments.remove(short);
            }
            (None, None) => break,
        }
    }
    for &(r, a, b) in &segments {
        relation[a..=b].iter_mut().for_each(|x| *x = r);
    }
    Some(Classified { lateral, walked, relation, segments })
}

/// 線の始まりから、p に最も近い線の上の点までの道のり
fn along(line: &[Xy], p: Xy) -> f64 {
    let mut best = (f64::INFINITY, 0.0);
    let mut walked = 0.0;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let ab = b - a;
        let length = ab.length();
        let t = if length < 1e-9 { 0.0 } else { ((p - a).dot(ab) / (length * length)).clamp(0.0, 1.0) };
        let distance = p.distance(a + ab.scale(t));
        if distance < best.0 {
            best = (distance, walked + t * length);
        }
        walked += length;
    }
    best.1
}

fn drifts(points: &[(f64, Xy)], classified: &Classified, reference: &[Xy], planned_speed: f64, input: &LegInput, settings: &JudgeSettings) -> Vec<Mistake> {
    let mut result = Vec::new();
    for (position, &(relation, a, b)) in classified.segments.iter().enumerate() {
        if relation != Relation::Drift {
            continue;
        }
        let distance_m = classified.length(a, b);
        let gain = classified.lateral[b] - classified.lateral[a];
        if distance_m < settings.drift_min_m || gain < settings.drift_gain_m {
            continue;
        }
        let max_lateral_m = classified.lateral[a..=b].iter().copied().fold(0.0, f64::max);
        let next_start = classified.segments.get(position + 1).map_or(b, |s| s.1);
        let back = classified.segments[position + 1..].iter().find(|s| s.0 == Relation::OnPlan).map_or(points.len() - 1, |s| s.1);
        let span = points[back].0 - points[a].0;
        let progress = along(reference, points[back].1) - along(reference, points[a].1);
        let loss = (span - progress.max(0.0) / planned_speed).max(0.0);
        let (from_time, to_time) = (points[a].0, points[b].0);
        let lost = input.facts.episodes.iter().any(|e| {
            matches!(e.kind, EpisodeKind::Stop | EpisodeKind::Reversal)
                && input.start_time + e.from_s <= points[next_start].0
                && input.start_time + e.to_s >= from_time
        });
        result.push(Mistake {
            kind: MistakeKind::EnRoute,
            detail: Some(if lost { MistakeDetail::Lost } else { MistakeDetail::Drift }),
            from_time,
            to_time: if lost { points[next_start].0 } else { to_time },
            at: points[a].1,
            estimated_loss_s: loss,
            drift: Some(DriftFacts { lateral_gain_m: gain, distance_m, angle_degrees: (gain / distance_m).min(1.0).asin().to_degrees(), max_lateral_m }),
            meander: None,
            attack: None,
            evidence: Vec::new(),
        });
    }
    result
}

/// 前後 half_s 秒の平均でならした位置を step_m おきに置き直す
fn fine_line(track: &Track, from_time: f64, to_time: f64, half_s: f64, step_m: f64) -> Vec<(f64, Xy)> {
    let (lo, hi) = (track.index_at_or_after(from_time), track.index_at_or_after(to_time));
    if hi <= lo {
        return Vec::new();
    }
    let samples = &track.samples;
    let positions: Vec<Xy> = (lo..=hi)
        .map(|i| {
            let center = samples[i].time;
            let first = samples.partition_point(|s| s.time < center - half_s);
            let last = samples.partition_point(|s| s.time <= center + half_s).max(first + 1);
            samples[first..last].iter().fold(Xy::default(), |sum, s| sum + s.position).scale(1.0 / (last - first) as f64)
        })
        .collect();
    let times: Vec<f64> = samples[lo..=hi].iter().map(|s| s.time).collect();
    resample_timed(&positions, &times, step_m)
}

/// 端では左右が同じ数になるまで幅を狭める。片側だけでならすと端の線が縮んで、ふくらみが大きく出る
fn coarse_line(fine: &[(f64, Xy)], half_m: f64, step_m: f64) -> Vec<Xy> {
    let reach = (half_m / step_m).round() as usize;
    (0..fine.len())
        .map(|i| {
            let reach = reach.min(i).min(fine.len() - 1 - i);
            let (lo, hi) = (i - reach, i + reach);
            fine[lo..=hi].iter().fold(Xy::default(), |sum, (_, p)| sum + *p).scale(1.0 / (hi - lo + 1) as f64)
        })
        .collect()
}

struct Windows {
    fine: Vec<(f64, Xy)>,
    coarse: Vec<Xy>,
    spans: Vec<(usize, usize)>,
}

impl Windows {
    fn lengths(&self, a: usize, b: usize) -> (f64, f64) {
        let fine: Vec<Xy> = self.fine[a..=b].iter().map(|(_, p)| *p).collect();
        (path_length(&fine), path_length(&self.coarse[a..=b]))
    }
}

fn windows(track: &Track, timing: &PhaseTiming, half_s: f64, settings: &MeanderSettings) -> Windows {
    let fine = fine_line(track, timing.start, timing.end, half_s, settings.fine_step_m);
    let coarse = if fine.is_empty() { Vec::new() } else { coarse_line(&fine, settings.coarse_half_m, settings.fine_step_m) };
    let width = (settings.window_m / settings.fine_step_m).round() as usize;
    let spans = if fine.len() > width { (0..fine.len() - width).map(|a| (a, a + width)).collect() } else { Vec::new() };
    Windows { fine, coarse, spans }
}

/// 途中の段の全窓のふくらみの中央値。揺れが大きければならす幅を広げ、広げきっても大きければ蛇行は判定しない
fn meander_basis(track: &Track, prepared: &[Option<Prepared>], interval_s: Option<f64>, settings: &MeanderSettings) -> Option<MeanderBasis> {
    if interval_s.is_some_and(|interval| interval > settings.max_interval_s) {
        return None;
    }
    for half_s in settings.smoothing_s {
        let ratios: Vec<f64> = prepared
            .iter()
            .flatten()
            .flat_map(|p| {
                let timing = PhaseTiming { start: time(track, p.cut.exit_end), end: time(track, p.cut.attack_start), expected_s: None };
                let windows = windows(track, &timing, half_s, settings);
                windows
                    .spans
                    .iter()
                    .filter_map(|&(a, b)| {
                        let (fine, coarse) = windows.lengths(a, b);
                        (coarse > 1e-6).then(|| fine / coarse)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        if ratios.is_empty() {
            return None;
        }
        let typical = median(&ratios);
        if typical <= settings.noise_limit {
            return Some(MeanderBasis { smoothing_s: half_s, typical });
        }
    }
    None
}

fn meanders(
    track: &Track,
    timing: &PhaseTiming,
    points: &[(f64, Xy)],
    classified: &Classified,
    basis: MeanderBasis,
    speed_mps: f64,
    settings: &MeanderSettings,
) -> Vec<Mistake> {
    let windows = windows(track, timing, basis.smoothing_s, settings);
    let relation_at = |time: f64| {
        let after = points.partition_point(|(t, _)| *t < time).min(points.len() - 1);
        let before = after.saturating_sub(1);
        let nearest = if (points[before].0 - time).abs() <= (points[after].0 - time).abs() { before } else { after };
        classified.relation[nearest]
    };
    let calm = |a: usize, b: usize| {
        let calm = windows.fine[a..=b].iter().filter(|(t, _)| matches!(relation_at(*t), Relation::OnPlan | Relation::Maintain)).count();
        calm as f64 >= settings.calm_share * (b - a + 1) as f64
    };
    let extra = |a: usize, b: usize| {
        let (fine, coarse) = windows.lengths(a, b);
        (fine, coarse, fine - basis.typical * coarse)
    };
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for &(a, b) in &windows.spans {
        let (fine, coarse, more) = extra(a, b);
        let swollen = coarse > 1e-6 && fine / coarse >= settings.ratio * basis.typical && more >= settings.extra_m;
        if !(swollen && calm(a, b)) {
            continue;
        }
        match spans.last_mut() {
            Some(last) if a <= last.1 => last.1 = b,
            _ => spans.push((a, b)),
        }
    }
    spans
        .into_iter()
        .map(|(a, b)| {
            let (fine, coarse, more) = extra(a, b);
            Mistake {
                kind: MistakeKind::EnRoute,
                detail: Some(MistakeDetail::Meander),
                from_time: windows.fine[a].0,
                to_time: windows.fine[b].0,
                at: windows.fine[a].1,
                estimated_loss_s: more.max(0.0) / speed_mps.max(0.1),
                drift: None,
                meander: Some(MeanderFacts { distance_m: fine, extra_m: more, ratio: fine / coarse.max(1e-6), end: windows.fine[b].1 }),
                attack: None,
                evidence: Vec::new(),
            }
        })
        .collect()
}

fn attack_rows(points: &[(f64, Xy)], to: Xy, timing: &PhaseTiming, planned_speed: f64, settings: &JudgeSettings) -> Vec<Mistake> {
    let n = points.len();
    let reach = settings.smoothing_points;
    let distance: Vec<f64> = points.iter().map(|(_, p)| p.distance(to)).collect();
    let walked = walked(points);
    let headings = smoothed_headings(points, reach);
    let away: Vec<bool> = (0..n)
        .map(|i| match headings[i] {
            Some(heading) if distance[i] > settings.phases.control_radius_m => angle_difference(heading, points[i].1.bearing_to(to)) > settings.attack_off_degrees,
            _ => false,
        })
        .collect();
    let mut result = Vec::new();
    let mut i = 0;
    while i < n {
        if !away[i] {
            i += 1;
            continue;
        }
        let end = (i..n).take_while(|&j| away[j]).last().unwrap_or(i);
        let off_m = walked[end] - walked[i];
        if off_m >= settings.attack_off_min_m {
            let closest = (i..=end).find_map(|j| {
                let nearest = distance[..=j].iter().copied().fold(f64::INFINITY, f64::min);
                (distance[j] >= nearest + settings.overshoot_m).then_some(nearest)
            });
            let span = points[end].0 - points[i].0;
            let loss = (span - (distance[i] - distance[end]).max(0.0) / planned_speed).max(0.0);
            result.push(Mistake {
                kind: MistakeKind::Attack,
                detail: Some(if closest.is_some() { MistakeDetail::Overshoot } else { MistakeDetail::Veered }),
                from_time: points[i].0,
                to_time: points[end].0,
                at: points[i].1,
                estimated_loss_s: loss,
                drift: None,
                meander: None,
                attack: Some(AttackOff { off_m, closest_m: closest }),
                evidence: Vec::new(),
            });
        }
        i = end + 1;
    }
    if result.is_empty() && timing.delayed(settings) {
        let bearings: Vec<f64> = headings.iter().flatten().copied().collect();
        let turned: f64 = bearings.windows(2).map(|pair| signed_turn(pair[0], pair[1]).abs()).sum();
        let detail = if turned >= settings.search_turning_degrees { MistakeDetail::Searching } else { MistakeDetail::Overcautious };
        let at = points.first().map_or(to, |(_, p)| *p);
        result.push(row(MistakeKind::Attack, Some(detail), timing, at, timing.delay_s().unwrap_or(0.0)));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{PlanHow, PlanWhen};

    fn timed_points(points: &[Xy]) -> Vec<(f64, Xy)> {
        points.iter().enumerate().map(|(i, p)| (i as f64 * 1.5, *p)).collect()
    }

    fn walk(from: Xy, legs: &[(f64, usize)]) -> Vec<Xy> {
        let mut points = vec![from];
        for &(degrees, steps) in legs {
            let direction = Xy::new(degrees.to_radians().cos(), degrees.to_radians().sin());
            for _ in 0..steps {
                let last = *points.last().unwrap();
                points.push(last + direction.scale(5.0));
            }
        }
        points
    }

    fn facts() -> LegFacts {
        LegFacts {
            time_s: 100.0,
            run_distance_m: 300.0,
            straight_distance_m: 300.0,
            speed_mps: 3.0,
            cruise_speed_mps: 3.0,
            speed_variation: None,
            stopped_s: 0.0,
            max_lateral_m: 0.0,
            mean_lateral_m: 0.0,
            mean_off_degrees: None,
            wide_off_s: 0.0,
            ascent_m: None,
            descent_m: None,
            heart_rate: None,
            turning: None,
            exit: None,
            approach: None,
            episodes: Vec::new(),
        }
    }

    #[test]
    fn heading_off_over_four_points_5_metres_apart_is_15_metres_and_too_short_for_an_attack_row() {
        let settings = JudgeSettings::default();
        let timing = PhaseTiming { start: 0.0, end: 10.0, expected_s: None };
        let control = Xy::new(0.0, 200.0);
        let east = |steps: usize| timed_points(&walk(Xy::default(), &[(0.0, steps)]));
        assert!(attack_rows(&east(3), control, &timing, 3.0, &settings).is_empty());
        let rows = attack_rows(&east(4), control, &timing, 3.0, &settings);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!((rows[0].attack.unwrap().off_m - 20.0).abs() < 1e-9, "{rows:?}");
    }

    #[test]
    fn a_drift_is_as_long_as_the_way_between_its_ends_and_the_breakdown_adds_up_to_the_way_run() {
        let settings = JudgeSettings::default();
        let points = timed_points(&walk(Xy::default(), &[(0.0, 20), (30.0, 16), (0.0, 20)]));
        let reference = vec![Xy::new(0.0, 0.0), Xy::new(400.0, 0.0)];
        let classified = classify(&points, &reference, &settings).unwrap();
        let breakdown = classified.breakdown();
        let total = breakdown.on_plan_m + breakdown.maintain_m + breakdown.drift_m + breakdown.recovery_m;
        assert!((total - 5.0 * (points.len() - 1) as f64).abs() < 1e-6, "{breakdown:?}");

        let facts = facts();
        let meta = PlanMeta { how: PlanHow::Chosen, candidate: None, when: PlanWhen::After, track_hidden: None };
        let input = LegInput {
            from: reference[0],
            to: reference[1],
            to_is_control: true,
            start_time: 0.0,
            end_time: 100.0,
            facts: &facts,
            reference: Ok((reference.clone(), meta)),
            easiest: reference.clone(),
        };
        let rows = drifts(&points, &classified, &reference, 3.0, &input, &settings);
        assert_eq!(rows.len(), 1, "{rows:?}");
        let index = |time: f64| (time / 1.5).round() as usize;
        let between = 5.0 * (index(rows[0].to_time) - index(rows[0].from_time)) as f64;
        let drift = rows[0].drift.unwrap();
        assert!((drift.distance_m - between).abs() < 1e-6, "{drift:?} against {between}");
    }
}
