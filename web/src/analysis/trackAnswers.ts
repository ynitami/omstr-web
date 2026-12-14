import { choose_plan_candidate, TrackSession } from "../pkg/omstr_wasm.js";
import type { JsonValue, StoredRun } from "../storage/runStore";
import type {
  PlanControlJson,
  TrackCandidatesAnswerJson,
  TrackChoiceRequestJson,
  TrackJudgmentAnswerJson,
  TrackOverviewJson,
  TrackPlanAnswerJson,
  TrackProposalAnswerJson,
} from "./trackTypes";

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

export function choosePlanCandidate(planJson: string | null, request: TrackChoiceRequestJson): TrackPlanAnswerJson {
  return JSON.parse(choose_plan_candidate(planJson ?? undefined, JSON.stringify(request))) as TrackPlanAnswerJson;
}

export function confirmedSequenceOf(run: StoredRun): PlanControlJson[] | null {
  return run.info.sequence as PlanControlJson[] | null;
}

export function storedSequenceOf(sequence: PlanControlJson[]): JsonValue[] {
  return sequence;
}
