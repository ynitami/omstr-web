import { runInWorker } from "../heavy/runInWorker";
import type { TrackMapSource } from "../heavy/protocol";
import { candidatesAnswerOf, judgmentAnswerOf, offsetTracksAnswerOf, proposalAnswerOf } from "./trackAnswers";
import type {
  TrackCandidatesAnswerJson,
  TrackCandidatesRequestJson,
  TrackJudgeRequestJson,
  TrackJudgmentAnswerJson,
  TrackOffsetAnswerJson,
  TrackOverviewJson,
  TrackProposalAnswerJson,
  TrackProposalRequestJson,
} from "./trackTypes";

export type TrackSources = { projectJson: Uint8Array; map: TrackMapSource };

export async function trackMapSourceOf(overview: TrackOverviewJson, readMap: (underlayId: string) => Promise<Uint8Array | null>): Promise<TrackMapSource> {
  if (!overview.mapUnderlay) return { kind: "none" };
  const bytes = await readMap(overview.mapUnderlay.id);
  return bytes ? { kind: "ocad", bytes } : { kind: "missing" };
}

export async function proposeSequence(sources: TrackSources, request: TrackProposalRequestJson, gpx: Uint8Array, signal?: AbortSignal): Promise<TrackProposalAnswerJson> {
  return proposalAnswerOf(await runInWorker("proposeTrackSequence", { ...sources, request: JSON.stringify(request), gpx }, [], signal));
}

export async function candidatesFor(sources: TrackSources, request: TrackCandidatesRequestJson, signal?: AbortSignal): Promise<TrackCandidatesAnswerJson> {
  return candidatesAnswerOf(await runInWorker("trackCandidates", { ...sources, request: JSON.stringify(request) }, [], signal));
}

export async function judgeRun(sources: TrackSources, request: TrackJudgeRequestJson, gpx: Uint8Array, plan: string | null, signal?: AbortSignal): Promise<TrackJudgmentAnswerJson> {
  return judgmentAnswerOf(await runInWorker("judgeTrack", { ...sources, request: JSON.stringify(request), gpx, plan }, [], signal));
}

export async function offsetTracksOf(sources: TrackSources, request: TrackJudgeRequestJson, gpx: Uint8Array, plan: string | null, signal?: AbortSignal): Promise<TrackOffsetAnswerJson> {
  return offsetTracksAnswerOf(await runInWorker("offsetTracks", { ...sources, request: JSON.stringify(request), gpx, plan }, [], signal));
}
