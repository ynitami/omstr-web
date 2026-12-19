export type MapPointJson = { x: number, y: number, };

export type TrackCourseJson = { id: string, name: string, };

export type TrackUnderlayJson = { id: string, fileName: string, missingNotice: string, };

export type TrackOverviewJson = { courses: Array<TrackCourseJson>, canAddRuns: boolean, georeferenceNotice: string | null, courseNotice: string | null, mapUnderlay: TrackUnderlayJson | null, mapNotice: string | null, contourNotice: string, };

export type TrackMapStateName = "ready" | "noOcad" | "notLoaded" | "missing" | "unreadable";

export type TrackMapJson = { state: TrackMapStateName, notice: string | null, };

export type TrackProblemKind = "badRequest" | "noGeoreference" | "unknownCourse" | "unusableCourse" | "unreadableGpx" | "tooFewControls" | "badSequence" | "unreadablePlan" | "unknownCandidate" | "badShape" | "noSuchBend" | "noPlanLeg" | "failed";

export type TrackProblemJson = { kind: TrackProblemKind, text: string, };

export type PlacedHowName = "stop" | "placed";

export type PlanControlJson = { code: string, map: MapPointJson | null, how: PlacedHowName | null, };

export type ProposedHowName = "course" | "mapSymbol" | "otherCourse" | "stop" | "turn" | "missed";

export type ProposedControlJson = { code: string, how: ProposedHowName, howLabel: string, maybe: boolean, at: MapPointJson, elapsedS: number | null, planControl: PlanControlJson, };

export type TrackProposalAnswerJson = { "kind": "proposed", map: TrackMapJson, controls: Array<ProposedControlJson>, } | { "kind": "problem", problem: TrackProblemJson, };

export type CandidateKindName = "easiest" | "paths" | "lowClimb" | "straight";

export type CandidateJson = { kind: CandidateKindName, label: string, sameAs: Array<CandidateKindName>, sameAsLabels: Array<string>, distanceM: number, equivalentM: number, points: Array<MapPointJson>, };

export type CandidateLegJson = { legKey: string, from: string, to: string, fromAt: MapPointJson, toAt: MapPointJson, candidates: Array<CandidateJson>, };

export type TrackCandidatesAnswerJson = { "kind": "candidates", map: TrackMapJson, legs: Array<CandidateLegJson>, } | { "kind": "problem", problem: TrackProblemJson, };

export type MistakeKindName = "exit" | "en_route" | "attack" | "at_control";

export type MistakeDetailName = "wrong_direction" | "hesitant_start" | "drift" | "meander" | "lost" | "overshoot" | "veered" | "searching" | "overcautious";

export type PendingReasonName = "noPlan" | "sequenceUnconfirmed" | "planRejected";

export type JudgedLegJson = { legKey: string, from: string, to: string, fromAt: MapPointJson, toAt: MapPointJson, timeS: number | null, planned: boolean, candidate: CandidateKindName | null, candidateLabel: string | null, trackHidden: boolean | null, how: PlanHowName | null, howLabel: string | null, when: PlanWhenName | null, whenLabel: string | null, lineLabel: string | null, expectedS: number | null, delayS: number | null, planLine: Array<MapPointJson>, track: Array<MapPointJson>, };

export type MistakeJson = { legKey: string, kind: MistakeKindName, kindLabel: string, detail: MistakeDetailName | null, detailLabel: string | null, fromS: number, toS: number, estimatedLossS: number, at: MapPointJson, };

export type PendingLegJson = { legKey: string, from: string, to: string, reason: PendingReasonName, reasonLabel: string, timeS: number, expectedS: number | null, delayS: number | null, };

export type AlignmentSourceName = "estimated" | "manual" | "none";

export type AlignmentJson = { source: AlignmentSourceName, rightM: number, upM: number, };

export type PassageSourceName = "detected" | "manual" | "missing";

export type PassageJson = { index: number, code: string, at: MapPointJson, time: string | null, source: PassageSourceName, suspect: boolean, windowLegKeys: Array<string>, };

export type TimedPointJson = { at: MapPointJson, time: string, };

export type PassageWindowJson = { index: number, legKeys: Array<string>, points: Array<TimedPointJson>, };

export type OffsetTrackJson = { legKey: string, from: string, to: string, track: Array<MapPointJson>, };

export type TrackOffsetAnswerJson = { "kind": "tracks", alignment: AlignmentJson, metresPerMm: number, legs: Array<OffsetTrackJson>, } | { "kind": "problem", problem: TrackProblemJson, };

export type TrackJudgmentAnswerJson = { "kind": "judged", map: TrackMapJson, totalS: number | null, legs: Array<JudgedLegJson>, mistakes: Array<MistakeJson>, pending: Array<PendingLegJson>, warnings: Array<string>, alignment: AlignmentJson, metresPerMm: number, passages: Array<PassageJson>, passageWindow: PassageWindowJson | null, } | { "kind": "problem", problem: TrackProblemJson, };

export type TrackPlanAnswerJson = { "kind": "chosen", planJson: string, } | { "kind": "problem", problem: TrackProblemJson, };

export type TrackProposalRequestJson = { courseId: string, runName: string, offset: OffsetJson | null, };

export type TrackCandidatesRequestJson = { courseId: string, sequence: Array<PlanControlJson> | null, };

export type TrackJudgeRequestJson = { courseId: string, runName: string, sequence: Array<PlanControlJson> | null, offset: OffsetJson | null, passages: Array<PassageFixJson>, passageWindow: number | null, };

export type OffsetJson = { rightM: number, upM: number, };

export type PassageFixJson = { index: number, time: string, };

export type TrackChoiceRequestJson = { from: string, to: string, candidate: CandidateKindName, points: Array<MapPointJson>, trackSeen: boolean, };

export type PlanHowName = "chosen" | "edited" | "drawn";

export type PlanWhenName = "before" | "after";

export type PlanSegmentJson = { control1: MapPointJson | null, control2: MapPointJson | null, end: MapPointJson, };

export type PlanShapeJson = { start: MapPointJson, segments: Array<PlanSegmentJson>, };

export type PlanHandleEndName = "start" | "end";

export type PlanHandleJson = { segment: number, end: PlanHandleEndName, position: MapPointJson, anchor: MapPointJson, };

export type PlanBendJson = { index: number, at: MapPointJson, smooth: boolean, };

export type PlanShapeAnswerJson = { "kind": "shaped", shape: PlanShapeJson, points: Array<MapPointJson>, bends: Array<PlanBendJson>, handles: Array<PlanHandleJson>, } | { "kind": "problem", problem: TrackProblemJson, };

export type PlanShapeFitRequestJson = { fromAt: MapPointJson, toAt: MapPointJson, points: Array<MapPointJson>, };

export type PlanShapeDrawRequestJson = { fromAt: MapPointJson, toAt: MapPointJson, placed: Array<MapPointJson>, };

export type PlanLegShapeRequestJson = { from: string, to: string, fromAt: MapPointJson, toAt: MapPointJson, };

export type PlanShapeEditJson = { "kind": "bendLine", grabbed: MapPointJson, current: MapPointJson, } | { "kind": "addBend", near: MapPointJson, } | { "kind": "moveBend", index: number, to: MapPointJson, } | { "kind": "removeBend", index: number, } | { "kind": "toggleSmooth", index: number, } | { "kind": "moveHandle", segment: number, end: PlanHandleEndName, to: MapPointJson, keepingSmooth: boolean, };

export type PlanShapeEditRequestJson = { shape: PlanShapeJson, edit: PlanShapeEditJson, };

export type PlanShapeHitRequestJson = { shape: PlanShapeJson, at: MapPointJson, toleranceMm: number, };

export type PlanShapeHitJson = { "kind": "handle", segment: number, end: PlanHandleEndName, } | { "kind": "bend", index: number, } | { "kind": "end" } | { "kind": "line" } | { "kind": "nothing" };

export type PlanStartJson = { "kind": "candidate", candidate: CandidateKindName, points: Array<MapPointJson>, } | { "kind": "drawn" } | { "kind": "plan" };

export type TrackDecideRequestJson = { from: string, to: string, start: PlanStartJson, changed: boolean, shape: PlanShapeJson | null, trackSeen: boolean, beforeRun: boolean, };

export type TrackPlanImportAnswerJson = { "kind": "imported", planJson: string, replaced: number, added: number, } | { "kind": "problem", problem: TrackProblemJson, };

export type PlanLegJson = { from: string, to: string, how: PlanHowName, howLabel: string, candidate: CandidateKindName | null, candidateLabel: string | null, when: PlanWhenName, whenLabel: string, trackHidden: boolean | null, lineLabel: string, points: Array<MapPointJson>, shaped: boolean, };

export type TrackPlanLegsAnswerJson = { "kind": "legs", legs: Array<PlanLegJson>, } | { "kind": "problem", problem: TrackProblemJson, };
