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
    candidates: () => page.candidates?.map((leg) => ({ legKey: leg.legKey, kinds: leg.candidates.map((candidate) => ({ kind: candidate.kind, sameAs: [...candidate.sameAs] })) })) ?? null,
    judgedTrackPoints: () => page.judged?.legs.map((leg) => ({ legKey: leg.legKey, planned: leg.planned, track: leg.track.length, planLine: leg.planLine.length })) ?? null,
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
