mod shape;
mod views;

pub use shape::*;
pub use views::*;

use std::ops::Range;

use omstr_model::event::{CourseID, Event, UnderlayKind};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use omstr_track::candidates::CandidateKind;
use omstr_track::judge::{MistakeDetail, MistakeKind};
use omstr_track::plan::{with_sequence, PlacedHow, Plan, PlanControl, PlanHow, PlanLeg, PlanSegment, PlanShape, PlanWhen, PLAN_SCHEMA};
use omstr_track::analysis::RunAnalysis;
use omstr_track::geo::Xy;
use omstr_track::passage::Passage;
use omstr_track::track::Sample;
use omstr_track::report::{AlignmentSource, MapMillimetres, PassageSourceReport, PendingReasonReport, ProposedControlReport, ProposedHowReport, Report};
use omstr_track::time::format_iso8601;
use omstr_track::{analyze_on_map, analyze_sequence, Analysis, AnalysisSettings, MapFeatures, OffsetInput, PassageInput, PublishedCourse, RunInput};
use wasm_bindgen::prelude::*;

use crate::canvas::editor::to_json;

pub const CONTOUR_INTERVAL_M: f64 = 5.0;

enum TrackMap {
    NoOcad,
    NotLoaded,
    Missing { file_name: String },
    Unreadable { reason: String },
    Ready(Box<MapFeatures>),
}

#[wasm_bindgen]
pub struct TrackSession {
    event: Event,
    map: TrackMap,
}

struct Problem(TrackProblemKind, String);

impl Problem {
    fn view(self) -> TrackProblemView {
        TrackProblemView { kind: self.0, text: self.1 }
    }
}

fn file_name_of(relative_path: &str) -> String {
    relative_path.rsplit(['/', '\\']).next().unwrap_or(relative_path).to_string()
}

fn sentence(text: &str) -> String {
    if text.ends_with('。') {
        text.to_string()
    } else {
        format!("{text}。")
    }
}

fn point(map: MapMillimetres) -> MapPointView {
    MapPointView { x: map.x, y: map.y }
}

fn round_tenth(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn candidate_name(kind: CandidateKind) -> CandidateKindName {
    match kind {
        CandidateKind::Easiest => CandidateKindName::Easiest,
        CandidateKind::Paths => CandidateKindName::Paths,
        CandidateKind::LowClimb => CandidateKindName::LowClimb,
        CandidateKind::Straight => CandidateKindName::Straight,
    }
}

fn candidate_kind(name: CandidateKindName) -> CandidateKind {
    match name {
        CandidateKindName::Easiest => CandidateKind::Easiest,
        CandidateKindName::Paths => CandidateKind::Paths,
        CandidateKindName::LowClimb => CandidateKind::LowClimb,
        CandidateKindName::Straight => CandidateKind::Straight,
    }
}

pub fn candidate_label(kind: CandidateKindName) -> &'static str {
    match kind {
        CandidateKindName::Easiest => "最も走りやすい",
        CandidateKindName::Paths => "道を優先",
        CandidateKindName::LowClimb => "登りを避ける",
        CandidateKindName::Straight => "まっすぐ寄り",
    }
}

fn mistake_kind(kind: MistakeKind) -> (MistakeKindName, &'static str) {
    match kind {
        MistakeKind::Exit => (MistakeKindName::Exit, "脱出"),
        MistakeKind::EnRoute => (MistakeKindName::EnRoute, "途中"),
        MistakeKind::Attack => (MistakeKindName::Attack, "アタック"),
        MistakeKind::AtControl => (MistakeKindName::AtControl, "コントロールでの時間"),
    }
}

fn mistake_detail(detail: MistakeDetail) -> (MistakeDetailName, &'static str) {
    match detail {
        MistakeDetail::WrongDirection => (MistakeDetailName::WrongDirection, "向きの誤り"),
        MistakeDetail::HesitantStart => (MistakeDetailName::HesitantStart, "出だしの迷い"),
        MistakeDetail::Drift => (MistakeDetailName::Drift, "ずれ"),
        MistakeDetail::Meander => (MistakeDetailName::Meander, "蛇行"),
        MistakeDetail::Lost => (MistakeDetailName::Lost, "現在地を失った"),
        MistakeDetail::Overshoot => (MistakeDetailName::Overshoot, "通り過ぎ"),
        MistakeDetail::Veered => (MistakeDetailName::Veered, "向きが外れた"),
        MistakeDetail::Searching => (MistakeDetailName::Searching, "探し回り"),
        MistakeDetail::Overcautious => (MistakeDetailName::Overcautious, "慎重すぎ"),
    }
}

fn pending_reason(reason: PendingReasonReport) -> (PendingReasonName, &'static str) {
    match reason {
        PendingReasonReport::NoPlan => (PendingReasonName::NoPlan, "プランがありません"),
        PendingReasonReport::SequenceUnconfirmed => (PendingReasonName::SequenceUnconfirmed, "並びが決まっていません"),
        PendingReasonReport::PlanRejected => (PendingReasonName::PlanRejected, "プランの線の端がコントロールから外れています"),
    }
}

fn proposed_how(how: ProposedHowReport) -> (ProposedHowName, &'static str, Option<PlacedHowName>) {
    match how {
        ProposedHowReport::Known => (ProposedHowName::Course, "企画のコントロール", None),
        ProposedHowReport::MapSymbol => (ProposedHowName::MapSymbol, "地図の円", Some(PlacedHowName::Placed)),
        ProposedHowReport::OtherCourse => (ProposedHowName::OtherCourse, "ほかのコースのコントロール", Some(PlacedHowName::Placed)),
        ProposedHowReport::Stop => (ProposedHowName::Stop, "止まった所", Some(PlacedHowName::Stop)),
        ProposedHowReport::Turn => (ProposedHowName::Turn, "向きを変えた所", Some(PlacedHowName::Placed)),
    }
}

fn proposed_control(control: &ProposedControlReport) -> ProposedControlView {
    let (how, label, placed) = proposed_how(control.how);
    let at = point(control.at.map);
    ProposedControlView {
        code: control.code.clone(),
        how,
        how_label: label.to_string(),
        maybe: matches!(how, ProposedHowName::Stop | ProposedHowName::Turn),
        at,
        elapsed_s: Some(control.elapsed_s),
        plan_control: PlanControlView { code: control.code.clone(), map: placed.map(|_| at), how: placed },
    }
}

fn missed_control(code: &str, at: MapPointView) -> ProposedControlView {
    ProposedControlView {
        code: code.to_string(),
        how: ProposedHowName::Missed,
        how_label: "取れなかった".to_string(),
        maybe: false,
        at,
        elapsed_s: None,
        plan_control: PlanControlView { code: code.to_string(), map: None, how: None },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalEntry {
    Proposed(usize),
    Missed(usize),
}

pub fn with_missed_controls(proposed: &[Option<&str>], course: &[String]) -> Vec<ProposalEntry> {
    let (rows, columns) = (proposed.len(), course.len());
    let mut longest = vec![vec![0usize; columns + 1]; rows + 1];
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            longest[row][column] = if proposed[row] == Some(course[column].as_str()) {
                longest[row + 1][column + 1] + 1
            } else {
                longest[row + 1][column].max(longest[row][column + 1])
            };
        }
    }
    let mut entries = Vec::with_capacity(rows + columns);
    let (mut row, mut column) = (0, 0);
    while row < rows && column < columns {
        if proposed[row] == Some(course[column].as_str()) && longest[row][column] == longest[row + 1][column + 1] + 1 {
            entries.push(ProposalEntry::Proposed(row));
            row += 1;
            column += 1;
        } else if longest[row + 1][column] >= longest[row][column + 1] {
            entries.push(ProposalEntry::Proposed(row));
            row += 1;
        } else {
            entries.push(ProposalEntry::Missed(column));
            column += 1;
        }
    }
    entries.extend((row..rows).map(ProposalEntry::Proposed));
    entries.extend((column..columns).map(ProposalEntry::Missed));
    entries
}

pub fn plan_control(view: &PlanControlView) -> PlanControl {
    PlanControl {
        code: view.code.clone(),
        map: view.map.map(|at| MapMillimetres { x: at.x, y: at.y }),
        how: view.how.map(|how| match how {
            PlacedHowName::Stop => PlacedHow::Stop,
            PlacedHowName::Placed => PlacedHow::Placed,
        }),
    }
}

pub fn gpx_problem(reason: &str) -> TrackProblemView {
    TrackProblemView { kind: TrackProblemKind::UnreadableGpx, text: format!("この GPX を読めませんでした（{reason}）。") }
}

pub fn too_few_controls() -> TrackProblemView {
    TrackProblemView {
        kind: TrackProblemKind::TooFewControls,
        text: "この GPX は、選んだコースのコントロールの近くを 2 つ以上通っていません。別のコースか別の大会の走りかもしれません。".to_string(),
    }
}

fn parse_request<T: serde::de::DeserializeOwned>(request: &str) -> Result<T, Problem> {
    serde_json::from_str(request).map_err(|error| Problem(TrackProblemKind::BadRequest, format!("頼みの形が違います（{error}）")))
}

pub fn read_plan(plan_json: &str) -> Result<Plan, TrackProblemView> {
    let unreadable = |reason: String| TrackProblemView { kind: TrackProblemKind::UnreadablePlan, text: format!("プラン（plan.json）を読めませんでした（{reason}）。") };
    let plan: Plan = serde_json::from_str(plan_json).map_err(|error| unreadable(error.to_string()))?;
    plan.check_schema().map_err(unreadable)?;
    Ok(plan)
}

fn plan_text(plan: &Plan) -> String {
    let mut text = serde_json::to_string_pretty(plan).expect("プランは JSON に書ける");
    text.push('\n');
    text
}

pub fn choose_candidate(plan_json: Option<&str>, request: &TrackChoiceRequest) -> Result<String, TrackProblemView> {
    let mut plan = match plan_json {
        Some(text) => read_plan(text)?,
        None => Plan { schema: PLAN_SCHEMA.to_string(), sequence: Vec::new(), legs: Vec::new() },
    };
    let points = candidate_points(&request.points)?;
    let earlier = plan.legs.iter().position(|leg| leg.from == request.from && leg.to == request.to);
    let seen_before = earlier.is_some_and(|index| plan.legs[index].track_hidden == Some(false));
    let leg = PlanLeg {
        from: request.from.clone(),
        to: request.to.clone(),
        how: PlanHow::Chosen,
        candidate: Some(candidate_kind(request.candidate)),
        when: PlanWhen::After,
        track_hidden: Some(!(request.track_seen || seen_before)),
        points,
        shape: None,
    };
    match earlier {
        Some(index) => plan.legs[index] = leg,
        None => plan.legs.push(leg),
    }
    Ok(plan_text(&plan))
}

fn candidate_points(points: &[MapPointView]) -> Result<Vec<MapMillimetres>, TrackProblemView> {
    if points.len() < 2 {
        return Err(TrackProblemView { kind: TrackProblemKind::UnknownCandidate, text: "候補の線に点が 2 つ以上ありません。".to_string() });
    }
    Ok(points.iter().map(|at| MapMillimetres { x: at.x, y: at.y }).collect())
}

fn empty_plan() -> Plan {
    Plan { schema: PLAN_SCHEMA.to_string(), sequence: Vec::new(), legs: Vec::new() }
}

fn plan_or_empty(plan_json: Option<&str>) -> Result<Plan, TrackProblemView> {
    plan_json.map_or_else(|| Ok(empty_plan()), read_plan)
}

fn map_point(view: MapPointView) -> MapPoint {
    MapPoint::new(view.x, view.y)
}

fn point_view(point: MapPoint) -> MapPointView {
    MapPointView { x: point.x, y: point.y }
}

fn millimetres(point: MapPoint) -> MapMillimetres {
    MapMillimetres { x: point.x, y: point.y }
}

fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn handle_end(end: ShapeHandleEnd) -> PlanHandleEndName {
    match end {
        ShapeHandleEnd::Start => PlanHandleEndName::Start,
        ShapeHandleEnd::End => PlanHandleEndName::End,
    }
}

fn shape_handle_end(end: PlanHandleEndName) -> ShapeHandleEnd {
    match end {
        PlanHandleEndName::Start => ShapeHandleEnd::Start,
        PlanHandleEndName::End => ShapeHandleEnd::End,
    }
}

fn plan_how(how: PlanHow) -> PlanHowName {
    match how {
        PlanHow::Chosen => PlanHowName::Chosen,
        PlanHow::Edited => PlanHowName::Edited,
        PlanHow::Drawn => PlanHowName::Drawn,
    }
}

fn plan_when(when: PlanWhen) -> PlanWhenName {
    match when {
        PlanWhen::Before => PlanWhenName::Before,
        PlanWhen::After => PlanWhenName::After,
    }
}

pub fn how_label(how: PlanHowName) -> &'static str {
    match how {
        PlanHowName::Chosen => "候補から選んだ",
        PlanHowName::Edited => "候補を直した",
        PlanHowName::Drawn => "自分で描いた",
    }
}

pub fn when_label(when: PlanWhenName) -> &'static str {
    match when {
        PlanWhenName::Before => "走る前",
        PlanWhenName::After => "走った後",
    }
}

pub fn line_label(how: PlanHowName, candidate: Option<CandidateKindName>) -> String {
    let label = candidate.map(candidate_label);
    match how {
        PlanHowName::Chosen => label.unwrap_or("候補の線").to_string(),
        PlanHowName::Edited => format!("{}を直した線", label.unwrap_or("候補")),
        PlanHowName::Drawn => "自分で描いた線".to_string(),
    }
}

fn shape_problem(error: ShapeError) -> TrackProblemView {
    match error {
        ShapeError::NoSegments => TrackProblemView { kind: TrackProblemKind::BadShape, text: "線の形に区切りがありません。".to_string() },
        ShapeError::NoSuchBend => TrackProblemView {
            kind: TrackProblemKind::NoSuchBend,
            text: "その曲げ点はありません。線の端は前後のコントロールの位置なので、動かしたり消したりできません。".to_string(),
        },
        ShapeError::NoSuchHandle => TrackProblemView { kind: TrackProblemKind::NoSuchBend, text: "その方向線はありません。".to_string() },
    }
}

pub fn editable_shape(view: &PlanShapeView) -> Result<EditableShape, TrackProblemView> {
    let mut anchors = vec![map_point(view.start)];
    anchors.extend(view.segments.iter().map(|segment| map_point(segment.end)));
    let segments = view.segments.iter().map(|segment| SegmentControls { control1: segment.control1.map(map_point), control2: segment.control2.map(map_point) }).collect();
    EditableShape::new(anchors, segments).map_err(shape_problem)
}

fn editable_plan_shape(shape: &PlanShape) -> Result<EditableShape, TrackProblemView> {
    let point = |at: MapMillimetres| MapPoint::new(at.x, at.y);
    let mut anchors = vec![point(shape.start)];
    anchors.extend(shape.segments.iter().map(|segment| point(segment.end)));
    let segments = shape.segments.iter().map(|segment| SegmentControls { control1: segment.control1.map(point), control2: segment.control2.map(point) }).collect();
    EditableShape::new(anchors, segments).map_err(shape_problem)
}

pub fn shape_view(shape: &EditableShape) -> PlanShapeView {
    PlanShapeView {
        start: point_view(shape.start()),
        segments: shape
            .segments
            .iter()
            .enumerate()
            .map(|(index, controls)| PlanSegmentView {
                control1: controls.control1.map(point_view),
                control2: controls.control2.map(point_view),
                end: point_view(shape.anchors[index + 1]),
            })
            .collect(),
    }
}

fn plan_shape(shape: &EditableShape) -> PlanShape {
    PlanShape {
        start: millimetres(shape.start()),
        segments: shape
            .segments
            .iter()
            .enumerate()
            .map(|(index, controls)| PlanSegment {
                control1: controls.control1.map(millimetres),
                control2: controls.control2.map(millimetres),
                end: millimetres(shape.anchors[index + 1]),
            })
            .collect(),
    }
}

pub fn plan_points(shape: &EditableShape) -> Vec<MapMillimetres> {
    let flattened = shape.flattened();
    let last = flattened.len() - 1;
    flattened
        .iter()
        .enumerate()
        .map(|(index, point)| if index == 0 || index == last { millimetres(*point) } else { MapMillimetres { x: hundredths(point.x), y: hundredths(point.y) } })
        .collect()
}

pub fn shape_answer(shape: &EditableShape) -> PlanShapeAnswer {
    PlanShapeAnswer::Shaped {
        shape: shape_view(shape),
        points: plan_points(shape).into_iter().map(point).collect(),
        bends: shape.bends().iter().enumerate().map(|(index, at)| PlanBendView { index, at: point_view(*at), smooth: shape.is_smooth_bend(index) }).collect(),
        handles: shape
            .handles()
            .into_iter()
            .map(|handle| PlanHandleView { segment: handle.segment, end: handle_end(handle.end), position: point_view(handle.position), anchor: point_view(handle.anchor) })
            .collect(),
    }
}

fn answer_of(result: Result<EditableShape, TrackProblemView>) -> PlanShapeAnswer {
    match result {
        Ok(shape) => shape_answer(&shape),
        Err(problem) => PlanShapeAnswer::Problem { problem },
    }
}

pub fn fitted_shape(request: &PlanShapeFitRequest) -> EditableShape {
    let points: Vec<MapPoint> = request.points.iter().copied().map(map_point).collect();
    EditableShape::fitted(map_point(request.from_at), map_point(request.to_at), &points)
}

pub fn drawn_shape(request: &PlanShapeDrawRequest) -> EditableShape {
    let placed: Vec<MapPoint> = request.placed.iter().copied().map(map_point).collect();
    EditableShape::corners(map_point(request.from_at), map_point(request.to_at), &placed)
}

pub fn edited_shape(request: &PlanShapeEditRequest) -> Result<EditableShape, TrackProblemView> {
    let mut shape = editable_shape(&request.shape)?;
    let result = match request.edit {
        PlanShapeEdit::BendLine { grabbed, current } => shape.bend_line(map_point(grabbed), map_point(current)),
        PlanShapeEdit::AddBend { near } => {
            shape.add_bend(map_point(near));
            Ok(())
        }
        PlanShapeEdit::MoveBend { index, to } => shape.move_bend(index, map_point(to)),
        PlanShapeEdit::RemoveBend { index } => shape.remove_bend(index),
        PlanShapeEdit::ToggleSmooth { index } => shape.toggle_smooth(index),
        PlanShapeEdit::MoveHandle { segment, end, to, keeping_smooth } => shape.move_handle(segment, shape_handle_end(end), map_point(to), keeping_smooth),
    };
    result.map_err(shape_problem)?;
    Ok(shape)
}

pub fn shape_hit(request: &PlanShapeHitRequest) -> PlanShapeHit {
    let Ok(shape) = editable_shape(&request.shape) else { return PlanShapeHit::Nothing };
    match shape.hit(map_point(request.at), request.tolerance_mm) {
        ShapeHit::Handle { segment, end } => PlanShapeHit::Handle { segment, end: handle_end(end) },
        ShapeHit::Bend { index } => PlanShapeHit::Bend { index },
        ShapeHit::End => PlanShapeHit::End,
        ShapeHit::Line => PlanShapeHit::Line,
        ShapeHit::Nothing => PlanShapeHit::Nothing,
    }
}

fn no_plan_leg(from: &str, to: &str) -> TrackProblemView {
    TrackProblemView { kind: TrackProblemKind::NoPlanLeg, text: format!("区間 {from}-{to} にはまだプランがありません。") }
}

pub fn plan_leg_shape(plan_json: Option<&str>, request: &PlanLegShapeRequest) -> Result<EditableShape, TrackProblemView> {
    let plan = plan_or_empty(plan_json)?;
    let leg = plan.legs.iter().find(|leg| leg.from == request.from && leg.to == request.to).ok_or_else(|| no_plan_leg(&request.from, &request.to))?;
    let (from, to) = (map_point(request.from_at), map_point(request.to_at));
    match &leg.shape {
        Some(stored) => {
            let mut shape = editable_plan_shape(stored)?;
            let last = shape.anchors.len() - 1;
            shape.anchors[0] = from;
            shape.anchors[last] = to;
            Ok(shape)
        }
        None => {
            let points: Vec<MapPoint> = leg.points.iter().map(|at| MapPoint::new(at.x, at.y)).collect();
            Ok(EditableShape::fitted(from, to, &points))
        }
    }
}

pub fn decide_leg(plan_json: Option<&str>, request: &TrackDecideRequest) -> Result<String, TrackProblemView> {
    let mut plan = plan_or_empty(plan_json)?;
    let earlier = plan.legs.iter().position(|leg| leg.from == request.from && leg.to == request.to);
    let (how, candidate) = match &request.start {
        PlanStartView::Candidate { candidate, .. } => (if request.changed { PlanHow::Edited } else { PlanHow::Chosen }, Some(candidate_kind(*candidate))),
        PlanStartView::Drawn => (PlanHow::Drawn, None),
        PlanStartView::Plan => {
            let leg = &plan.legs[earlier.ok_or_else(|| no_plan_leg(&request.from, &request.to))?];
            if !request.changed {
                return Ok(plan_text(&plan));
            }
            match leg.how {
                PlanHow::Drawn => (PlanHow::Drawn, None),
                PlanHow::Chosen | PlanHow::Edited => (PlanHow::Edited, leg.candidate),
            }
        }
    };
    let (points, shape) = match (&request.start, how) {
        (PlanStartView::Candidate { points, .. }, PlanHow::Chosen) => (candidate_points(points)?, None),
        _ => {
            let view = request.shape.as_ref().ok_or_else(|| TrackProblemView { kind: TrackProblemKind::BadShape, text: "決める線の形がありません。".to_string() })?;
            let shape = editable_shape(view)?;
            (plan_points(&shape), Some(plan_shape(&shape)))
        }
    };
    let decided_after_run = request.before_run && earlier.is_some_and(|index| plan.legs[index].when == PlanWhen::After);
    let track_seen = request.track_seen || decided_after_run || earlier.is_some_and(|index| plan.legs[index].track_hidden == Some(false));
    let leg = PlanLeg {
        from: request.from.clone(),
        to: request.to.clone(),
        how,
        candidate,
        when: if request.before_run && !track_seen { PlanWhen::Before } else { PlanWhen::After },
        track_hidden: Some(!track_seen),
        points,
        shape,
    };
    match earlier {
        Some(index) => plan.legs[index] = leg,
        None => plan.legs.push(leg),
    }
    Ok(plan_text(&plan))
}

pub fn import_plan(plan_json: Option<&str>, file: &str) -> Result<(String, usize, usize), TrackProblemView> {
    let mut plan = plan_or_empty(plan_json)?;
    let unreadable = |reason: String| TrackProblemView {
        kind: TrackProblemKind::UnreadablePlan,
        text: format!("このファイルをプラン（omstr-plan/1）として読めませんでした（{reason}）。"),
    };
    let imported: Plan = serde_json::from_str(file).map_err(|error| unreadable(error.to_string()))?;
    imported.check_schema().map_err(unreadable)?;
    let (mut replaced, mut added) = (0, 0);
    for leg in imported.legs {
        match plan.legs.iter().position(|existing| existing.from == leg.from && existing.to == leg.to) {
            Some(index) => {
                plan.legs[index] = leg;
                replaced += 1;
            }
            None => {
                plan.legs.push(leg);
                added += 1;
            }
        }
    }
    Ok((plan_text(&plan), replaced, added))
}

pub fn plan_leg_views(plan_json: Option<&str>) -> Result<Vec<PlanLegView>, TrackProblemView> {
    let plan = plan_or_empty(plan_json)?;
    Ok(plan
        .legs
        .iter()
        .map(|leg| {
            let how = plan_how(leg.how);
            let when = plan_when(leg.when);
            let candidate = leg.candidate.map(candidate_name);
            PlanLegView {
                from: leg.from.clone(),
                to: leg.to.clone(),
                how,
                how_label: how_label(how).to_string(),
                candidate,
                candidate_label: candidate.map(|kind| candidate_label(kind).to_string()),
                when,
                when_label: when_label(when).to_string(),
                track_hidden: leg.track_hidden,
                line_label: line_label(how, candidate),
                points: leg.points.iter().map(|at| point(*at)).collect(),
                shaped: leg.shape.is_some(),
            }
        })
        .collect())
}

impl TrackSession {
    pub fn open(project_json: &[u8]) -> Result<TrackSession, String> {
        let event = ProjectFormat::decode(project_json).map_err(|error| format!("文書を読めない: {error:?}"))?;
        let map = if TrackSession::ocad_underlay_of(&event).is_some() { TrackMap::NotLoaded } else { TrackMap::NoOcad };
        Ok(TrackSession { event, map })
    }

    fn ocad_underlay_of(event: &Event) -> Option<&omstr_model::event::Underlay> {
        let is_ocad = |underlay: &&omstr_model::event::Underlay| underlay.kind == UnderlayKind::Ocad;
        event.reference_underlay().filter(is_ocad).or_else(|| event.underlays.iter().find(is_ocad))
    }

    pub fn event(&self) -> &Event {
        &self.event
    }

    pub fn map_features(&self) -> Option<&MapFeatures> {
        match &self.map {
            TrackMap::Ready(features) => Some(features),
            _ => None,
        }
    }

    pub fn use_map_bytes(&mut self, bytes: &[u8]) {
        let Some(underlay) = TrackSession::ocad_underlay_of(&self.event) else { return };
        self.map = match MapFeatures::from_ocad(bytes, &underlay.to_reference, CONTOUR_INTERVAL_M) {
            Ok(features) => TrackMap::Ready(Box::new(features)),
            Err(reason) => TrackMap::Unreadable { reason },
        };
    }

    pub fn mark_map_missing(&mut self) {
        let Some(underlay) = TrackSession::ocad_underlay_of(&self.event) else { return };
        self.map = TrackMap::Missing { file_name: file_name_of(&underlay.relative_path) };
    }

    fn missing_notice(file_name: &str) -> String {
        format!("下絵の地図ファイル（{file_name}）がこの端末に無いので、候補のルートを出せません。編集のページで地図のファイルを付け直すと出せます。")
    }

    fn no_ocad_notice() -> String {
        "候補のルートは下絵の OCAD の地図（.ocd）から作ります。この企画の下絵には .ocd が無いので、並びの確認と区間のタイム、プラン待ちの並びだけを出します。".to_string()
    }

    pub fn map_view(&self) -> TrackMapView {
        match &self.map {
            TrackMap::Ready(_) => TrackMapView { state: TrackMapStateName::Ready, notice: None },
            TrackMap::NotLoaded => TrackMapView { state: TrackMapStateName::NotLoaded, notice: None },
            TrackMap::NoOcad => TrackMapView { state: TrackMapStateName::NoOcad, notice: Some(TrackSession::no_ocad_notice()) },
            TrackMap::Missing { file_name } => TrackMapView { state: TrackMapStateName::Missing, notice: Some(TrackSession::missing_notice(file_name)) },
            TrackMap::Unreadable { reason } => TrackMapView {
                state: TrackMapStateName::Unreadable,
                notice: Some(format!("下絵の .ocd から地図の地物を作れませんでした（{reason}）。")),
            },
        }
    }

    pub fn overview_view(&self) -> TrackOverviewView {
        let georeference_notice = self.event.georeferencer().err().map(|problem| {
            format!("この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。{}", sentence(&problem.explanation()))
        });
        let courses: Vec<TrackCourseView> =
            self.event.courses.iter().map(|course| TrackCourseView { id: course.id.raw_value().to_string(), name: course.name.clone() }).collect();
        let course_notice = courses.is_empty().then(|| "この企画にはコースが無いので、走りを足せません。編集のページでコースを作ると足せます。".to_string());
        let map_underlay = TrackSession::ocad_underlay_of(&self.event).map(|underlay| {
            let file_name = file_name_of(&underlay.relative_path);
            TrackUnderlayView { id: underlay.id.raw_value().to_string(), missing_notice: TrackSession::missing_notice(&file_name), file_name }
        });
        TrackOverviewView {
            can_add_runs: georeference_notice.is_none() && course_notice.is_none(),
            map_notice: map_underlay.is_none().then(TrackSession::no_ocad_notice),
            courses,
            georeference_notice,
            course_notice,
            map_underlay,
            contour_notice: format!("等高線の間隔 {CONTOUR_INTERVAL_M} m で計算しています"),
        }
    }

    fn course(&self, course_id: &str) -> Result<PublishedCourse, Problem> {
        if let Err(problem) = self.event.georeferencer() {
            return Err(Problem(
                TrackProblemKind::NoGeoreference,
                format!("この企画には地図の緯度経度が無いので、GPX を地図に重ねられません。{}", sentence(&problem.explanation())),
            ));
        }
        let id = CourseID::new(course_id);
        if self.event.course(&id).is_none() {
            return Err(Problem(TrackProblemKind::UnknownCourse, "選んだコースがこの企画にありません。".to_string()));
        }
        PublishedCourse::from_event(&self.event, &id).map_err(|error| Problem(TrackProblemKind::UnusableCourse, sentence(&error.to_string())))
    }

    pub fn proposal_report(&self, request: &TrackProposalRequest, gpx: &str) -> Result<Report, TrackProblemView> {
        let course = self.course(&request.course_id).map_err(Problem::view)?;
        let mut run = RunInput::new(request.run_name.clone(), gpx);
        run.offset = request.offset.map(offset_input);
        let analysis = analyze_sequence(&course, self.map_features(), &[run], &AnalysisSettings::default())
            .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())).view())?;
        let report = analysis.report();
        if let Some(problem) = report.problems.first() {
            return Err(gpx_problem(&problem.message));
        }
        Ok(report)
    }

    pub fn proposal(&self, request: &TrackProposalRequest, gpx: &str) -> TrackProposalAnswer {
        let report = match self.proposal_report(request, gpx) {
            Ok(report) => report,
            Err(problem) => return TrackProposalAnswer::Problem { problem },
        };
        let run = &report.runs[0];
        let proposal = &run.sequence_proposal;
        if proposal.iter().filter(|control| control.how == ProposedHowReport::Known).count() < 2 {
            return TrackProposalAnswer::Problem { problem: too_few_controls() };
        }
        let course_codes: &[String] = report.course.variations.iter().find(|variation| variation.code == run.variation).map_or(&[], |variation| &variation.controls);
        let proposed_codes: Vec<Option<&str>> =
            proposal.iter().map(|control| (control.how == ProposedHowReport::Known).then_some(control.code.as_str())).collect();
        let controls = with_missed_controls(&proposed_codes, course_codes)
            .into_iter()
            .filter_map(|entry| match entry {
                ProposalEntry::Proposed(index) => Some(proposed_control(&proposal[index])),
                ProposalEntry::Missed(index) => {
                    let code = &course_codes[index];
                    report.course.controls.iter().find(|control| &control.code == code).map(|control| missed_control(code, point(control.at.map)))
                }
            })
            .collect();
        TrackProposalAnswer::Proposed { map: self.map_view(), controls }
    }

    fn sequenced_course(&self, course_id: &str, sequence: &[PlanControlView]) -> Result<(PublishedCourse, usize, Vec<PlanControl>), Problem> {
        let course = self.course(course_id)?;
        let sequence: Vec<PlanControl> = sequence.iter().map(plan_control).collect();
        let (course, variation) = with_sequence(&course, &sequence).map_err(|problem| Problem(TrackProblemKind::BadSequence, sentence(&problem)))?;
        Ok((course, variation, sequence))
    }

    pub fn candidates(&self, request: &TrackCandidatesRequest) -> TrackCandidatesAnswer {
        match self.candidate_legs(request) {
            Ok(legs) => TrackCandidatesAnswer::Candidates { map: self.map_view(), legs },
            Err(problem) => TrackCandidatesAnswer::Problem { problem: problem.view() },
        }
    }

    fn candidate_legs(&self, request: &TrackCandidatesRequest) -> Result<Vec<CandidateLegView>, Problem> {
        let (course, pairs) = match &request.sequence {
            Some(sequence) => {
                let (course, variation, _) = self.sequenced_course(&request.course_id, sequence)?;
                if self.map_features().is_none() {
                    return Ok(Vec::new());
                }
                let pairs: Vec<(usize, usize)> = course.variations[variation].sequence.windows(2).map(|pair| (pair[0], pair[1])).collect();
                (course, pairs)
            }
            None => {
                let course = self.course(&request.course_id)?;
                let mut pairs: Vec<(usize, usize)> = Vec::new();
                for variation in &course.variations {
                    for pair in variation.sequence.windows(2) {
                        if !pairs.iter().any(|known| course.leg_key(known.0, known.1) == course.leg_key(pair[0], pair[1])) {
                            pairs.push((pair[0], pair[1]));
                        }
                    }
                }
                (course, pairs)
            }
        };
        let report = match self.map_features() {
            Some(features) => Some(
                analyze_on_map(&course, Some(features), &[], &AnalysisSettings::default())
                    .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())))?
                    .report(),
            ),
            None => None,
        };
        let map_legs = report.as_ref().and_then(|report| report.map.as_ref()).map(|map| map.legs.as_slice()).unwrap_or_default();
        let at = |index: usize| {
            let paper = course.controls[index].map;
            MapPointView { x: paper.x, y: paper.y }
        };
        let legs = pairs
            .into_iter()
            .map(|(from, to)| {
                let key = course.leg_key(from, to);
                let leg = map_legs.iter().find(|leg| leg.leg_key == key);
                CandidateLegView {
                    leg_key: key,
                    from: course.controls[from].code.clone(),
                    to: course.controls[to].code.clone(),
                    from_at: at(from),
                    to_at: at(to),
                    candidates: leg
                        .map(|leg| {
                            leg.candidates
                                .iter()
                                .map(|candidate| {
                                    let kind = candidate_name(candidate.kind);
                                    let same_as: Vec<CandidateKindName> = candidate.same_as.iter().copied().map(candidate_name).collect();
                                    CandidateView {
                                        kind,
                                        label: candidate_label(kind).to_string(),
                                        same_as_labels: same_as.iter().map(|k| candidate_label(*k).to_string()).collect(),
                                        same_as,
                                        distance_m: candidate.distance_m,
                                        equivalent_m: candidate.equivalent_m,
                                        points: candidate.route.iter().map(|location| point(location.map)).collect(),
                                    }
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                }
            })
            .collect();
        Ok(legs)
    }

    pub fn analysis(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> Result<Analysis, TrackProblemView> {
        let course = self.course(&request.course_id).map_err(Problem::view)?;
        let mut run = RunInput::new(request.run_name.clone(), gpx);
        run.offset = request.offset.map(offset_input);
        run.passages = request.passages.iter().map(|passage| PassageInput { index: passage.index, time: passage.time.clone() }).collect();
        if let Some(sequence) = &request.sequence {
            let (_, _, sequence) = self.sequenced_course(&request.course_id, sequence).map_err(Problem::view)?;
            let legs = match plan_json {
                Some(text) => read_plan(text)?.legs,
                None => Vec::new(),
            };
            run.plan = Some(Plan { schema: PLAN_SCHEMA.to_string(), sequence, legs });
        }
        let analysis = analyze_on_map(&course, self.map_features(), &[run], &AnalysisSettings::default())
            .map_err(|error| Problem(TrackProblemKind::Failed, sentence(&error.to_string())).view())?;
        if let Some(Err((_, problem))) = analysis.runs.first() {
            return Err(gpx_problem(&problem.to_string()));
        }
        Ok(analysis)
    }

    pub fn report(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> Result<Report, TrackProblemView> {
        self.analysis(request, gpx, plan_json).map(|analysis| analysis.report())
    }

    pub fn judgment(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> TrackJudgmentAnswer {
        match self.analysis(request, gpx, plan_json) {
            Ok(analysis) => self.judged(&analysis, request.sequence.is_some(), request.passage_window),
            Err(problem) => TrackJudgmentAnswer::Problem { problem },
        }
    }

    pub fn offset_tracks(&self, request: &TrackJudgeRequest, gpx: &str, plan_json: Option<&str>) -> TrackOffsetAnswer {
        let automatic = TrackJudgeRequest { offset: None, passage_window: None, ..request.clone() };
        let analysis = match self.analysis(&automatic, gpx, plan_json) {
            Ok(analysis) => analysis,
            Err(problem) => return TrackOffsetAnswer::Problem { problem },
        };
        let Some(Ok(run)) = analysis.runs.first() else {
            return TrackOffsetAnswer::Problem { problem: Problem(TrackProblemKind::Failed, "走りを分析できませんでした。".to_string()).view() };
        };
        let alignment = analysis.report().runs[0].alignment.clone();
        let course = &analysis.course;
        let sequence = &course.variations[run.variation].sequence;
        let controls: Vec<Xy> = sequence.iter().map(|control| analysis.frame.from_paper(course.controls[*control].map.point())).collect();
        let picked = closest_in_order(&controls, &run.track.samples);
        let plan_legs: &[PlanLeg] = run.plan.as_ref().map(|state| state.plan.legs.as_slice()).unwrap_or_default();
        let keys = analysis.leg_keys(run);
        let legs = sequence
            .windows(2)
            .enumerate()
            .filter_map(|(index, pair)| {
                let (from, to) = (&course.controls[pair[0]].code, &course.controls[pair[1]].code);
                plan_legs.iter().any(|leg| &leg.from == from && &leg.to == to).then(|| {
                    let (start, end) = (picked[index], picked[index + 1]);
                    let track = if start < end { run.track.samples[start..=end].iter().map(|sample| paper_view(&analysis, sample.position)).collect() } else { Vec::new() };
                    OffsetTrackView { leg_key: keys[index].clone(), from: from.clone(), to: to.clone(), track }
                })
            })
            .collect();
        TrackOffsetAnswer::Tracks {
            alignment: AlignmentView { source: alignment_source(alignment.source), right_m: alignment.right_m, up_m: alignment.up_m },
            metres_per_mm: analysis.frame.metres_per_millimetre(),
            legs,
        }
    }

    fn judged(&self, analysis: &Analysis, sequenced: bool, window: Option<usize>) -> TrackJudgmentAnswer {
        let report = analysis.report();
        let Some(Ok(run)) = analysis.runs.first() else {
            return TrackJudgmentAnswer::Problem { problem: Problem(TrackProblemKind::Failed, "走りを分析できませんでした。".to_string()).view() };
        };
        let run_report = &report.runs[0];
        if !sequenced && run_report.legs.iter().all(|leg| leg.summary.is_none()) {
            return TrackJudgmentAnswer::Problem { problem: too_few_controls() };
        }
        let series = analysis.series(run);
        let plan_legs: &[PlanLeg] = run.plan.as_ref().map(|state| state.plan.legs.as_slice()).unwrap_or_default();
        let sequence = &analysis.course.variations[run.variation].sequence;
        let at = |position: usize| {
            let paper = analysis.course.controls[sequence[position]].map;
            MapPointView { x: paper.x, y: paper.y }
        };
        let legs: Vec<JudgedLegView> = run_report
            .legs
            .iter()
            .enumerate()
            .map(|(index, leg)| {
                let status = leg.phases.as_ref().map(|phases| &phases.plan);
                let planned = status.is_some_and(|status| status.planned);
                let time_s = leg.summary.as_ref().map(|summary| summary.time_s);
                let expected_s = leg.phases.as_ref().and_then(|phases| phases.reference_s);
                let candidate = status.and_then(|status| status.candidate).map(candidate_name);
                let how = status.filter(|status| status.planned).and_then(|status| status.how).map(plan_how);
                let when = status.filter(|status| status.planned).and_then(|status| status.when).map(plan_when);
                JudgedLegView {
                    leg_key: leg.leg_key.clone(),
                    from: leg.from.clone(),
                    to: leg.to.clone(),
                    from_at: at(index),
                    to_at: at(index + 1),
                    time_s,
                    planned,
                    candidate,
                    candidate_label: candidate.map(|kind| candidate_label(kind).to_string()),
                    track_hidden: status.and_then(|status| status.track_hidden),
                    how,
                    how_label: how.map(|how| how_label(how).to_string()),
                    when,
                    when_label: when.map(|when| when_label(when).to_string()),
                    line_label: how.map(|how| line_label(how, candidate)),
                    expected_s,
                    delay_s: time_s.zip(expected_s).map(|(time, expected)| round_tenth(time - expected)),
                    plan_line: if planned {
                        plan_legs
                            .iter()
                            .find(|plan| plan.from == leg.from && plan.to == leg.to)
                            .map(|plan| plan.points.iter().map(|p| point(*p)).collect())
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    },
                    track: if planned { series.iter().filter(|row| row.leg == Some(index)).map(|row| point(row.at.map)).collect() } else { Vec::new() },
                }
            })
            .collect();
        let mistakes = report
            .mistakes
            .iter()
            .map(|row| {
                let (kind, kind_label) = mistake_kind(row.kind);
                let detail = row.detail.map(mistake_detail);
                MistakeView {
                    leg_key: row.leg_key.clone(),
                    kind,
                    kind_label: kind_label.to_string(),
                    detail: detail.map(|(name, _)| name),
                    detail_label: detail.map(|(_, label)| label.to_string()),
                    from_s: row.from_s,
                    to_s: row.to_s,
                    estimated_loss_s: row.estimated_loss_s,
                    at: point(row.at.map),
                }
            })
            .collect();
        let pending = report
            .pending
            .iter()
            .map(|row| {
                let (reason, reason_label) = pending_reason(row.reason);
                let leg = legs.iter().find(|leg| leg.leg_key == row.leg_key);
                PendingLegView {
                    leg_key: row.leg_key.clone(),
                    from: leg.map(|leg| leg.from.clone()).unwrap_or_default(),
                    to: leg.map(|leg| leg.to.clone()).unwrap_or_default(),
                    reason,
                    reason_label: reason_label.to_string(),
                    time_s: row.time_s,
                    expected_s: row.expected_s,
                    delay_s: row.delay_s,
                }
            })
            .collect();
        let leg_keys: Vec<String> = run_report.legs.iter().map(|leg| leg.leg_key.clone()).collect();
        let passages = run_report
            .passages
            .iter()
            .map(|passage| PassageView {
                index: passage.index,
                code: passage.code.clone(),
                at: at(passage.index),
                time: passage.time.clone(),
                source: passage_source(passage.source),
                suspect: passage.suspect,
                window_leg_keys: leg_keys[window_legs(&run.detection.passages, passage.index)].to_vec(),
            })
            .collect();
        TrackJudgmentAnswer::Judged {
            map: self.map_view(),
            total_s: run_report.total_s,
            legs,
            mistakes,
            pending,
            warnings: run_report.plan.as_ref().map(|plan| plan.warnings.clone()).unwrap_or_default(),
            alignment: AlignmentView { source: alignment_source(run_report.alignment.source), right_m: run_report.alignment.right_m, up_m: run_report.alignment.up_m },
            metres_per_mm: analysis.frame.metres_per_millimetre(),
            passages,
            passage_window: window.and_then(|index| passage_window(analysis, run, index, &leg_keys)).map(Box::new),
        }
    }
}

fn offset_input(offset: OffsetView) -> OffsetInput {
    OffsetInput { right_m: offset.right_m, up_m: offset.up_m }
}

fn alignment_source(source: AlignmentSource) -> AlignmentSourceName {
    match source {
        AlignmentSource::Estimated => AlignmentSourceName::Estimated,
        AlignmentSource::Manual => AlignmentSourceName::Manual,
        AlignmentSource::None => AlignmentSourceName::None,
    }
}

fn passage_source(source: PassageSourceReport) -> PassageSourceName {
    match source {
        PassageSourceReport::Detected => PassageSourceName::Detected,
        PassageSourceReport::Manual => PassageSourceName::Manual,
        PassageSourceReport::Missing => PassageSourceName::Missing,
    }
}

fn paper_view(analysis: &Analysis, position: Xy) -> MapPointView {
    let paper = analysis.frame.to_paper(position);
    MapPointView { x: hundredths(paper.x), y: hundredths(paper.y) }
}

fn found_around(passages: &[Option<Passage>], index: usize) -> (Option<usize>, Option<usize>) {
    let before = passages[..index].iter().rposition(Option::is_some);
    let after = passages[index + 1..].iter().position(Option::is_some).map(|ahead| index + 1 + ahead);
    (before, after)
}

pub fn window_legs(passages: &[Option<Passage>], index: usize) -> Range<usize> {
    let (before, after) = found_around(passages, index);
    before.unwrap_or(0)..after.unwrap_or(passages.len().saturating_sub(1))
}

pub fn passage_window(analysis: &Analysis, run: &RunAnalysis, index: usize, leg_keys: &[String]) -> Option<PassageWindowView> {
    let passages = &run.detection.passages;
    if index >= passages.len() {
        return None;
    }
    let samples = &run.track.samples;
    let (first, last) = (samples.first()?.time, samples.last()?.time);
    let (before, after) = found_around(passages, index);
    let time_of = |found: Option<usize>| found.and_then(|position| passages[position]).map(|passage| passage.time);
    let (from, to) = (time_of(before).unwrap_or(first), time_of(after).unwrap_or(last));
    let points = samples
        .iter()
        .filter(|sample| sample.time >= from && sample.time <= to)
        .map(|sample| TimedPointView { at: paper_view(analysis, sample.position), time: format_iso8601(sample.time) })
        .collect();
    Some(PassageWindowView { index, leg_keys: leg_keys[window_legs(passages, index)].to_vec(), points })
}

pub fn closest_in_order(controls: &[Xy], samples: &[Sample]) -> Vec<usize> {
    if samples.is_empty() {
        return Vec::new();
    }
    let mut reached: Vec<f64> = vec![0.0; samples.len()];
    let mut choices: Vec<Vec<usize>> = Vec::with_capacity(controls.len());
    for control in controls {
        let mut best_cost = f64::INFINITY;
        let mut best_at = 0;
        let mut chosen = Vec::with_capacity(samples.len());
        for (index, sample) in samples.iter().enumerate() {
            let cost = reached[index] + sample.position.distance(*control);
            if cost < best_cost {
                best_cost = cost;
                best_at = index;
            }
            reached[index] = best_cost;
            chosen.push(best_at);
        }
        choices.push(chosen);
    }
    let mut at = samples.len() - 1;
    let mut picked = vec![0; controls.len()];
    for (position, chosen) in choices.iter().enumerate().rev() {
        at = chosen[at];
        picked[position] = at;
    }
    picked
}

#[wasm_bindgen]
impl TrackSession {
    #[wasm_bindgen(constructor)]
    pub fn new(project_json: &[u8]) -> Result<TrackSession, JsError> {
        TrackSession::open(project_json).map_err(|message| JsError::new(&message))
    }

    pub fn overview(&self) -> String {
        to_json(&self.overview_view())
    }

    pub fn use_map(&mut self, bytes: &[u8]) {
        self.use_map_bytes(bytes);
    }

    pub fn map_missing(&mut self) {
        self.mark_map_missing();
    }

    pub fn propose(&self, request: &str, gpx: &[u8]) -> String {
        let answer = match parse_request::<TrackProposalRequest>(request) {
            Ok(request) => self.proposal(&request, &String::from_utf8_lossy(gpx)),
            Err(problem) => TrackProposalAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn candidates_of(&self, request: &str) -> String {
        let answer = match parse_request::<TrackCandidatesRequest>(request) {
            Ok(request) => self.candidates(&request),
            Err(problem) => TrackCandidatesAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn judge(&self, request: &str, gpx: &[u8], plan_json: Option<String>) -> String {
        let answer = match parse_request::<TrackJudgeRequest>(request) {
            Ok(request) => self.judgment(&request, &String::from_utf8_lossy(gpx), plan_json.as_deref()),
            Err(problem) => TrackJudgmentAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn offset_tracks_of(&self, request: &str, gpx: &[u8], plan_json: Option<String>) -> String {
        let answer = match parse_request::<TrackJudgeRequest>(request) {
            Ok(request) => self.offset_tracks(&request, &String::from_utf8_lossy(gpx), plan_json.as_deref()),
            Err(problem) => TrackOffsetAnswer::Problem { problem: problem.view() },
        };
        to_json(&answer)
    }

    pub fn report_json(&self, request: &str, gpx: &[u8], plan_json: Option<String>) -> Result<String, JsError> {
        let request: TrackJudgeRequest = parse_request(request).map_err(|problem| JsError::new(&problem.1))?;
        let report = self.report(&request, &String::from_utf8_lossy(gpx), plan_json.as_deref()).map_err(|problem| JsError::new(&problem.text))?;
        Ok(serde_json::to_string(&report).expect("レポートは JSON に書ける"))
    }
}

#[wasm_bindgen]
pub fn choose_plan_candidate(plan_json: Option<String>, request: &str) -> String {
    let answer = match parse_request::<TrackChoiceRequest>(request) {
        Ok(request) => match choose_candidate(plan_json.as_deref(), &request) {
            Ok(plan_json) => TrackPlanAnswer::Chosen { plan_json },
            Err(problem) => TrackPlanAnswer::Problem { problem },
        },
        Err(problem) => TrackPlanAnswer::Problem { problem: problem.view() },
    };
    to_json(&answer)
}

fn to_plan_answer(result: Result<String, TrackProblemView>) -> String {
    let answer = match result {
        Ok(plan_json) => TrackPlanAnswer::Chosen { plan_json },
        Err(problem) => TrackPlanAnswer::Problem { problem },
    };
    to_json(&answer)
}

fn shape_answer_json(request: &str, shape_of: impl FnOnce(&str) -> Result<EditableShape, TrackProblemView>) -> String {
    to_json(&answer_of(shape_of(request)))
}

fn parsed<T: serde::de::DeserializeOwned>(request: &str) -> Result<T, TrackProblemView> {
    parse_request(request).map_err(Problem::view)
}

#[wasm_bindgen]
pub fn fit_plan_shape(request: &str) -> String {
    shape_answer_json(request, |text| parsed::<PlanShapeFitRequest>(text).map(|request| fitted_shape(&request)))
}

#[wasm_bindgen]
pub fn draw_plan_shape(request: &str) -> String {
    shape_answer_json(request, |text| parsed::<PlanShapeDrawRequest>(text).map(|request| drawn_shape(&request)))
}

#[wasm_bindgen]
pub fn edit_plan_shape(request: &str) -> String {
    shape_answer_json(request, |text| parsed::<PlanShapeEditRequest>(text).and_then(|request| edited_shape(&request)))
}

#[wasm_bindgen]
pub fn hit_plan_shape(request: &str) -> String {
    let hit = parsed::<PlanShapeHitRequest>(request).map_or(PlanShapeHit::Nothing, |request| shape_hit(&request));
    to_json(&hit)
}

#[wasm_bindgen]
pub fn plan_shape_of_leg(plan_json: Option<String>, request: &str) -> String {
    shape_answer_json(request, |text| parsed::<PlanLegShapeRequest>(text).and_then(|request| plan_leg_shape(plan_json.as_deref(), &request)))
}

#[wasm_bindgen]
pub fn decide_plan_leg(plan_json: Option<String>, request: &str) -> String {
    to_plan_answer(parsed::<TrackDecideRequest>(request).and_then(|request| decide_leg(plan_json.as_deref(), &request)))
}

#[wasm_bindgen]
pub fn import_plan_file(plan_json: Option<String>, file: &str) -> String {
    let answer = match import_plan(plan_json.as_deref(), file) {
        Ok((plan_json, replaced, added)) => TrackPlanImportAnswer::Imported { plan_json, replaced, added },
        Err(problem) => TrackPlanImportAnswer::Problem { problem },
    };
    to_json(&answer)
}

#[wasm_bindgen]
pub fn plan_legs_of(plan_json: Option<String>) -> String {
    let answer = match plan_leg_views(plan_json.as_deref()) {
        Ok(legs) => TrackPlanLegsAnswer::Legs { legs },
        Err(problem) => TrackPlanLegsAnswer::Problem { problem },
    };
    to_json(&answer)
}
