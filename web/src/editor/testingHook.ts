import { liveWorkerCount } from "../heavy/runInWorker";
import { pickTolerance, screenPoint, type MapPoint } from "../canvas/coordinates";
import type { ProjectSession } from "../storage/projectSession";
import type { Editor } from "./editor";
import type { FrameCosts } from "./frameCosts";
import { elements } from "./editorElements";
import { naturalLabelWidth } from "./pageForm";
import type { CheckHold } from "./everyCourseCheck";
import { dockTableOf, hitTestAt, layersAgainstRebuilt, overlayWithoutKeptLayouts, plusesAgainstRebuilt } from "./sessionAnswers";

export function editorTesting(editor: Editor) {
  return {
    state: () => editor.document.state(),
    view: () => editor.view.canvasView,
    canvasBox: () => {
      const { mapCanvas } = elements;
      const box = mapCanvas.getBoundingClientRect();
      return { left: box.left, top: box.top, width: box.width, height: box.height, backingWidth: mapCanvas.width, backingHeight: mapCanvas.height };
    },
    screenPointOf: (point: MapPoint) => screenPoint(editor.view.canvasView, point),
    hitTest: (point: MapPoint) => hitTestAt(editor.session, point.x, point.y, pickTolerance(editor.view.canvasView)),
    committedProject: () => new TextDecoder().decode(editor.session.committed_project()),
    revision: () => editor.session.revision(),
    underlayWork: () => ({ ...editor.underlayWork }),
    geographicPosition: (code: string) => [...editor.session.geographic_position(code)],
    dockTable: dockTableOf,
    setViewport: (centre: MapPoint, pointsPerMm: number) => {
      editor.view.setViewport(centre, pointsPerMm);
      editor.requestFrame();
    },
    labelWidth: (label: string) => naturalLabelWidth(label),
    fitRect: () => Array.from(editor.session.fit_rect()),
    frames: () => Number(document.body.dataset.frames ?? "0"),
    report: () => editor.report,
    saveNow: () => editor.saveNow(),
    hoverAt: () => editor.hoverAt,
    overlayKinds: () => editor.overlayKinds,
    show: (course: string | null, overview: boolean) => {
      editor.document.look((session) => session.show(course ?? undefined, overview));
      editor.refresh();
    },
    holdNextCheck: (hold: CheckHold) => editor.check.holdNext(hold),
    liveWorkers: () => liveWorkerCount(),
    loadedUnderlays: () => editor.renderer.loadedUnderlays,
    drawn: async () => {
      await editor.relayering;
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return Number(document.body.dataset.frames ?? "0");
    },
  };
}

export function editorProbe(project: ProjectSession, editor: Editor, costs: FrameCosts) {
  return {
    frameCosts: () => costs.taken(),
    frameWorks: () => costs.works(),
    resetFrameCosts: () => costs.reset(),
    cardWork: () => ({ ...editor.card.work }),
    drawnAgainstRebuilt: () => {
      const drawn = costs.lastDrawn;
      if (!drawn) return null;
      return { drawn: drawn.items, rebuilt: overlayWithoutKeptLayouts(editor.session, drawn.view, drawn.hoverAt) };
    },
    layersAgainstRebuilt: () => layersAgainstRebuilt(editor.session),
    plusesAgainstRebuilt: () => plusesAgainstRebuilt(editor.session, pickTolerance(editor.view.canvasView)),
    refusedWhileSourced: (): string[] => {
      const calls: [string, () => unknown][] = [
        ["projectJson", () => project.projectJson()],
        ["summary", () => project.summary],
        ["changeEventName", () => project.changeEventName("確かめ")],
        ["relinkUnderlay", () => project.relinkUnderlay("確かめ", "確かめ.jpg")],
      ];
      return calls.flatMap(([name, call]) => {
        try {
          call();
          return [];
        } catch {
          return [name];
        }
      });
    },
  };
}

declare global {
  interface Window {
    omstrEditorTesting?: ReturnType<typeof editorTesting>;
    omstrEditorProbe?: ReturnType<typeof editorProbe>;
  }
}
