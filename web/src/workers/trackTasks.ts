import { TrackSession } from "../pkg/omstr_wasm.js";
import type { HeavyTaskResult, TrackCandidatesWork, TrackJudgmentWork, TrackProposalWork, TrackWork } from "../heavy/protocol";

function withTrackSession(source: TrackWork, work: (session: TrackSession) => string): string {
  const session = new TrackSession(source.projectJson);
  try {
    if (source.map.kind === "ocad") session.use_map(source.map.bytes);
    else if (source.map.kind === "missing") session.map_missing();
    return work(session);
  } finally {
    session.free();
  }
}

export function proposeTrackSequence(input: TrackProposalWork): HeavyTaskResult<"proposeTrackSequence"> {
  return { output: withTrackSession(input, (session) => session.propose(input.request, input.gpx)) };
}

export function trackCandidates(input: TrackCandidatesWork): HeavyTaskResult<"trackCandidates"> {
  return { output: withTrackSession(input, (session) => session.candidates_of(input.request)) };
}

export function judgeTrack(input: TrackJudgmentWork): HeavyTaskResult<"judgeTrack"> {
  return { output: withTrackSession(input, (session) => session.judge(input.request, input.gpx, input.plan ?? undefined)) };
}

export function offsetTracks(input: TrackJudgmentWork): HeavyTaskResult<"offsetTracks"> {
  return { output: withTrackSession(input, (session) => session.offset_tracks_of(input.request, input.gpx, input.plan ?? undefined)) };
}
