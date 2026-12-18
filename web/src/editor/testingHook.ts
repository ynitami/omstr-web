import { liveWorkerCount, startedWorkerTasks } from "../heavy/runInWorker";
import { CoursePdfWork } from "../pkg/omstr_wasm.js";
import { OffscreenTarget } from "../canvas/compositor";
import { pickTolerance, screenPoint, type MapPoint } from "../canvas/coordinates";
import type { ProjectSession } from "../storage/projectSession";
import type { Editor } from "./editor";
import type { FrameCosts } from "./frameCosts";
import { elements } from "./editorElements";
import { naturalLabelWidth } from "./pageForm";
import type { CheckHold } from "./everyCourseCheck";
import { dockTableOf, hitTestAt, layersAgainstRebuilt, overlayWithoutKeptLayouts, plusesAgainstRebuilt, traceBendCounts, whiteOf, mapSymbolsPageOf, windowTagsOf } from "./sessionAnswers";

function mapStrip(editor: Editor, centre: MapPoint, width: number, height: number): number[][] {
  const target = new OffscreenTarget(editor.renderer.gl, width, height);
  editor.renderer.draw(editor.session, { centre, pixelsPerMm: editor.view.canvasView.pointsPerMm * window.devicePixelRatio, width, height }, target.framebuffer);
  const pixels = target.readTopDown();
  target.dispose();
  editor.requestFrame();
  return Array.from({ length: width * height }, (_, index) => [pixels[index * 4], pixels[index * 4 + 1], pixels[index * 4 + 2]]);
}

const mainThreadPdfWrites = { count: 0 };

function countMainThreadPdfWrites() {
  const prototype = CoursePdfWork.prototype as unknown as Record<string, (...args: unknown[]) => unknown>;
  for (const name of ["course_pdf", "every_course_zip", "sheet_pdf", "sheets_zip", "descriptions_pdf", "assignment_pdf"]) {
    const write = prototype[name];
    prototype[name] = function (this: unknown, ...args: unknown[]) {
      mainThreadPdfWrites.count += 1;
      return write.apply(this, args);
    };
  }
}

export function editorTesting(editor: Editor) {
  countMainThreadPdfWrites();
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
    white: () => whiteOf(editor.session),
    layers: () => editor.renderer.layers.map((layer) => ({ id: layer.id, generation: layer.generation, whitening: layer.whitening, scene: layer.content.kind === "underlay" ? layer.content.scene.name : null, positions: layer.content.kind === "underlay" ? layer.content.positions : null, clips: layer.clips })),
    mapSymbols: (search = "", showsUnused = false, opened: string[] = []) => mapSymbolsPageOf(editor.session, { search, showsUnused, opened }),
    setViewport: (centre: MapPoint, pointsPerMm: number) => {
      editor.view.setViewport(centre, pointsPerMm);
      editor.requestFrame();
    },
    buildingHiddenSymbols: () => editor.session.is_building_hidden_symbols() || editor.session.hidden_scene_requests() > 0,
    mapPixel: (point: MapPoint) => {
      const [pixel] = mapStrip(editor, point, 1, 1);
      return pixel;
    },
    mapStrip: (centre: MapPoint, width: number, height: number) => mapStrip(editor, centre, width, height),
    labelWidth: (label: string) => naturalLabelWidth(label),
    fitRect: () => Array.from(editor.session.fit_rect()),
    frames: () => Number(document.body.dataset.frames ?? "0"),
    report: () => editor.report,
    saveNow: () => editor.saveNow(),
    hoverAt: () => editor.hoverAt,
    overlayKinds: () => editor.overlayItems.map((item) => item.kind),
    overlayAnchors: (kind: string) =>
      editor.overlayItems
        .filter((item) => item.kind === kind)
        .flatMap((item) => item.parts.flatMap((part) => (part.anchor ? [{ x: part.anchor[0], y: part.anchor[1] }] : []))),
    overlayMarks: (kind: string) =>
      editor.overlayItems
        .filter((item) => item.kind === kind)
        .flatMap((item) => item.parts.flatMap((part) => {
          const ends = part.d.flatMap((command) => (command[0] === "M" || command[0] === "L" ? [{ x: command[1], y: command[2] }] : []));
          return part.anchor && ends.length >= 2 ? [{ anchor: { x: part.anchor[0], y: part.anchor[1] }, from: ends[0], to: ends.at(-1)! }] : [];
        })),
    overlayScreenPaths: (kind: string) =>
      editor.overlayItems
        .filter((item) => item.kind === kind)
        .flatMap((item) => item.parts.flatMap((part) => (part.anchor ? [{ anchor: { x: part.anchor[0], y: part.anchor[1] }, points: part.d.flatMap((command) => (command[0] === "M" || command[0] === "L" ? [{ x: command[1], y: command[2] }] : [])) }] : []))),
    overlayItemPoints: (kind: string) =>
      editor.overlayItems
        .filter((item) => item.kind === kind)
        .map((item) => item.parts.flatMap((part) => (part.anchor ? [] : part.d.flatMap((command) => (command[0] === "M" || command[0] === "L" ? [{ x: command[1], y: command[2] }] : []))))),
    overlayPoints: (kind: string) =>
      editor.overlayItems
        .filter((item) => item.kind === kind)
        .flatMap((item) => item.parts.flatMap((part) => (part.anchor ? [] : part.d.flatMap((command) => (command[0] === "M" || command[0] === "L" ? [{ x: command[1], y: command[2] }] : []))))),
    show: (course: string | null, overview: boolean) => {
      editor.document.look((session) => session.show(course ?? undefined, overview));
      editor.refresh();
    },
    holdNextCheck: (hold: CheckHold) => editor.check.holdNext(hold),
    liveWorkers: () => liveWorkerCount(),
    startedWorkerTasks: (task: Parameters<typeof startedWorkerTasks>[0]) => startedWorkerTasks(task),
    mainThreadPdfWrites: () => mainThreadPdfWrites.count,
    paperPicture: () => {
      const sheet = editor.document.state().sheets?.open?.id ?? null;
      const shown = sheet === null ? null : editor.paperPictures.image(sheet);
      return { shown: shown?.key ?? null, building: editor.paperPictures.isBuilding, built: editor.paperPictures.built.map((record) => ({ ...record })) };
    },
    holdNextPaperPicture: (ms: number) => editor.paperPictures.holdNext(ms),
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
    windowTags: () => windowTagsOf(editor.session, editor.view.canvasView.pointsPerMm),
    frameWorks: () => costs.works(),
    resetFrameCosts: () => costs.reset(),
    paintedClips: () => costs.paintedClips(),
    cardWork: () => ({ ...editor.card.work }),
    drawnAgainstRebuilt: () => {
      const drawn = costs.lastDrawn;
      if (!drawn) return null;
      return { drawn: drawn.items, rebuilt: overlayWithoutKeptLayouts(editor.session, drawn.view, drawn.hoverAt) };
    },
    layersAgainstRebuilt: () => layersAgainstRebuilt(editor.session),
    plusesAgainstRebuilt: () => plusesAgainstRebuilt(editor.session, pickTolerance(editor.view.canvasView)),
    traceBendCounts: (from: string, to: string, points: MapPoint[], mapPerPoint: number) => traceBendCounts(editor.session, from, to, points, mapPerPoint),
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
