import { choose_plan_candidate, decide_plan_leg, draw_plan_shape, edit_plan_shape, fit_plan_shape, hit_plan_shape, import_plan_file, plan_legs_of, plan_shape_of_leg, TrackSession } from "../pkg/omstr_wasm.js";
import type { JsonValue, StoredRun } from "../storage/runStore";
import type {
  PlanControlJson,
  PlanLegShapeRequestJson,
  PlanShapeAnswerJson,
  PlanShapeDrawRequestJson,
  PlanShapeEditRequestJson,
  PlanShapeFitRequestJson,
  PlanShapeHitJson,
  PlanShapeHitRequestJson,
  TrackCandidatesAnswerJson,
  TrackChoiceRequestJson,
  TrackDecideRequestJson,
  TrackJudgmentAnswerJson,
  TrackOffsetAnswerJson,
  TrackOverviewJson,
  TrackPlanAnswerJson,
  TrackPlanImportAnswerJson,
  TrackPlanLegsAnswerJson,
  TrackProblemJson,
  TrackProposalAnswerJson,
} from "./trackTypes";

export class AnswerProblem extends Error {
  constructor(readonly problem: TrackProblemJson) {
    super(problem.text);
  }
}

export function trackOverviewOf(projectJson: Uint8Array): TrackOverviewJson {
  const session = new TrackSession(projectJson);
  try {
    return JSON.parse(session.overview()) as TrackOverviewJson;
  } finally {
    session.free();
  }
}

export function proposalAnswerOf(text: string): TrackProposalAnswerJson {
  return JSON.parse(text) as TrackProposalAnswerJson;
}

export function candidatesAnswerOf(text: string): TrackCandidatesAnswerJson {
  return JSON.parse(text) as TrackCandidatesAnswerJson;
}

export function judgmentAnswerOf(text: string): TrackJudgmentAnswerJson {
  return JSON.parse(text) as TrackJudgmentAnswerJson;
}

export function offsetTracksAnswerOf(text: string): TrackOffsetAnswerJson {
  return JSON.parse(text) as TrackOffsetAnswerJson;
}

export function choosePlanCandidate(planJson: string | null, request: TrackChoiceRequestJson): TrackPlanAnswerJson {
  return JSON.parse(choose_plan_candidate(planJson ?? undefined, JSON.stringify(request))) as TrackPlanAnswerJson;
}

export function fitPlanShape(request: PlanShapeFitRequestJson): PlanShapeAnswerJson {
  return JSON.parse(fit_plan_shape(JSON.stringify(request))) as PlanShapeAnswerJson;
}

export function drawPlanShape(request: PlanShapeDrawRequestJson): PlanShapeAnswerJson {
  return JSON.parse(draw_plan_shape(JSON.stringify(request))) as PlanShapeAnswerJson;
}

export function planShapeOfLeg(planJson: string | null, request: PlanLegShapeRequestJson): PlanShapeAnswerJson {
  return JSON.parse(plan_shape_of_leg(planJson ?? undefined, JSON.stringify(request))) as PlanShapeAnswerJson;
}

export function editPlanShape(request: PlanShapeEditRequestJson): PlanShapeAnswerJson {
  return JSON.parse(edit_plan_shape(JSON.stringify(request))) as PlanShapeAnswerJson;
}

export function hitPlanShape(request: PlanShapeHitRequestJson): PlanShapeHitJson {
  return JSON.parse(hit_plan_shape(JSON.stringify(request))) as PlanShapeHitJson;
}

export function decidePlanLeg(planJson: string | null, request: TrackDecideRequestJson): TrackPlanAnswerJson {
  return JSON.parse(decide_plan_leg(planJson ?? undefined, JSON.stringify(request))) as TrackPlanAnswerJson;
}

export function importPlanFile(planJson: string | null, file: string): TrackPlanImportAnswerJson {
  return JSON.parse(import_plan_file(planJson ?? undefined, file)) as TrackPlanImportAnswerJson;
}

export function planLegsOf(planJson: string | null): TrackPlanLegsAnswerJson {
  return JSON.parse(plan_legs_of(planJson ?? undefined)) as TrackPlanLegsAnswerJson;
}

export function confirmedSequenceOf(run: StoredRun): PlanControlJson[] | null {
  return run.info.sequence as PlanControlJson[] | null;
}

export function storedSequenceOf(sequence: PlanControlJson[]): JsonValue[] {
  return sequence;
}
