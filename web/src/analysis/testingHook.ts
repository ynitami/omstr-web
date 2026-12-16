import type { MapPoint } from "../canvas/coordinates";
import type { AnalysisPage } from "./analysisPage";
import { elements } from "./analysisElements";

export function analysisTesting(page: AnalysisPage) {
  return {
    view: () => page.view.canvasView,
    canvasBox: () => {
      const box = elements.mapCanvas.getBoundingClientRect();
      return { left: box.left, top: box.top, width: box.width, height: box.height };
    },
    screenPointOf: (point: MapPoint) => page.screenPointOf(point),
    overlayKinds: () => [...page.overlayKinds],
    trackLegs: () => [...page.trackLegs],
    labels: () => [...page.labels],
    candidates: () => page.candidates?.map((leg) => ({ legKey: leg.legKey, kinds: leg.candidates.map((candidate) => ({ kind: candidate.kind, sameAs: [...candidate.sameAs] })) })) ?? null,
    candidatePointCount: (legKey: string, kind: string) => page.candidates?.find((leg) => leg.legKey === legKey)?.candidates.find((candidate) => candidate.kind === kind)?.points.length ?? null,
    candidatePoints: (legKey: string, kind: string) =>
      page.candidates?.find((leg) => leg.legKey === legKey)?.candidates.find((candidate) => candidate.kind === kind)?.points.map(({ x, y }) => ({ x, y })) ?? null,
    judgedLegs: () =>
      page.judged?.legs.map(({ legKey, planned, candidate, how, when, lineLabel, timeS, expectedS, delayS }) => ({ legKey, planned, candidate, how, when, lineLabel, timeS, expectedS, delayS })) ?? null,
    judgedMistakes: () => page.judged?.mistakes.map(({ legKey, kind, detail, fromS, toS, estimatedLossS }) => ({ legKey, kind, detail, fromS, toS, estimatedLossS })) ?? null,
    pendingLegs: () => page.judged?.pending.map(({ legKey, timeS, expectedS, delayS }) => ({ legKey, timeS, expectedS, delayS })) ?? null,
    alignment: () => {
      const judged = page.judged;
      return judged ? { source: judged.alignment.source, rightM: judged.alignment.rightM, upM: judged.alignment.upM, metresPerMm: judged.metresPerMm } : null;
    },
    judgedPassages: () => page.judged?.passages.map(({ index, code, at, time, source, suspect }) => ({ index, code, at: { x: at.x, y: at.y }, time, source, suspect })) ?? null,
    offsetCorrection: () => page.offsetCorrection,
    passageCorrection: () => page.passageCorrection,
    judgedTrackPoints: () => page.judged?.legs.map((leg) => ({ legKey: leg.legKey, planned: leg.planned, track: leg.track.length, planLine: leg.planLine.length })) ?? null,
    editingShape: () => {
      const editing = page.editing;
      if (!editing) return null;
      const { shape, bends, handles, points } = editing.shaped;
      const end = shape.segments.at(-1)?.end ?? shape.start;
      return {
        legKey: editing.leg.legKey,
        mode: editing.mode,
        placed: editing.placedCount,
        changed: editing.changed,
        selectedBend: editing.selectedBend,
        anchors: [
          { x: shape.start.x, y: shape.start.y, end: true, smooth: false },
          ...bends.map((bend) => ({ x: bend.at.x, y: bend.at.y, end: false, smooth: bend.smooth })),
          { x: end.x, y: end.y, end: true, smooth: false },
        ],
        handles: handles.map((handle) => ({ segment: handle.segment, end: handle.end, x: handle.position.x, y: handle.position.y })),
        points: points.length,
      };
    },
    drawn: async () => {
      await page.relayering;
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      await page.drawing;
      return Number(document.body.dataset.frames ?? "0");
    },
  };
}

declare global {
  interface Window {
    omstrAnalysisTesting?: ReturnType<typeof analysisTesting>;
  }
}
