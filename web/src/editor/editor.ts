import type { CanvasSession } from "../pkg/omstr_wasm.js";
import type { EveryCourseReport } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";
import { backingSize, mapPoint, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import type { MapRenderer } from "../canvas/mapRenderer";
import { paintOverlay } from "../canvas/overlayPainter";
import type { ProjectSession } from "../storage/projectSession";
import { projectsUrl } from "../routes";
import { EditorChrome } from "./editorChrome";
import type { EditorDocument } from "./editorDocument";
import { elements } from "./editorElements";
import { EditorMenu } from "./editorMenu";
import { EveryCourseCheck, type CheckFonts } from "./everyCourseCheck";
import { KeyInput } from "./keyInput";
import { MapView, type MapRect, type Obstructions } from "./mapView";
import { openSession, type JapaneseFontLoader } from "./openSession";
import { rememberPlace } from "./placeMemory";
import { PointerInput } from "./pointerInput";
import type { EditorStateJson } from "./wasmTypes";

const LEFT_WITH_WORKERS_KEY = "omstr-editor-left-with-workers";

export class Editor {
  readonly view = new MapView();
  readonly chrome = new EditorChrome(this);
  readonly menu = new EditorMenu(this);
  private readonly pointer = new PointerInput(this);
  private readonly keys = new KeyInput(this);
  state: EditorStateJson;
  failure: string | null = null;
  hoverAt: MapPoint | null = null;
  spaceHeld = false;
  report: EveryCourseReport | null = null;
  overlayKinds: string[] = [];
  relayering: Promise<void> = Promise.resolve();
  private frameRequested = false;
  private missingCharacters = 0;
  readonly check = new EveryCourseCheck((report) => {
    this.report = report;
    this.chrome.renderStages(this.state);
  });

  constructor(
    readonly project: ProjectSession,
    readonly document: EditorDocument,
    readonly renderer: MapRenderer,
    private readonly fonts: JapaneseFontLoader,
  ) {
    this.state = document.state();
  }

  get session(): CanvasSession {
    return this.document.session;
  }

  showMissingCharacters(count: number): void {
    this.missingCharacters = count;
    elements.editorStatus.hidden = count === 0;
    elements.editorStatus.textContent = count === 0 ? "" : `日本語の書体を読めなかったので、欧文の書体だけで描いています。描けない字が ${count} 字あります。`;
  }

  documentChanged(): void {
    this.project.documentChanged();
    this.requestCheck();
  }

  requestCheck(): void {
    const projectJson = this.session.committed_project();
    const needsJapanese = this.session.characters_needing_japanese() > 0 && this.missingCharacters === 0;
    void this.checkFonts(needsJapanese).then((fonts) => this.check.request(projectJson, fonts));
  }

  private async checkFonts(needsJapanese: boolean): Promise<CheckFonts> {
    if (!needsJapanese) return null;
    try {
      const fonts = await this.fonts();
      return { regular: fonts.regular.bytes, bold: fonts.bold.bytes };
    } catch {
      return null;
    }
  }

  async takeOver(): Promise<void> {
    const place = { stage: this.state.stage, course: this.state.course };
    const opened = await openSession(this.project, this.renderer);
    opened.session.restore_place(place.stage, true, place.course ?? undefined);
    this.document.replace(opened.session);
    this.showMissingCharacters(opened.missingCharacters);
    this.refresh();
    this.requestCheck();
  }

  start(): void {
    const box = elements.mapArea.getBoundingClientRect();
    this.view.resize(box.width, box.height);
    this.chrome.render();
    this.fitAll();
    this.pointer.bind();
    this.keys.bind();
    this.chrome.bind();
    new ResizeObserver(() => this.resized()).observe(elements.mapArea);
    this.refresh();
  }

  private resized(): void {
    const box = elements.mapArea.getBoundingClientRect();
    if (box.width === this.view.cssWidth && box.height === this.view.cssHeight) return;
    this.view.resize(box.width, box.height);
    this.requestFrame();
  }

  private obstructions(): Obstructions {
    const { mapArea, dockArea, hint } = elements;
    const area = mapArea.getBoundingClientRect();
    const dockBox = dockArea.getBoundingClientRect();
    const hintBox = hint.getBoundingClientRect();
    return { left: 0, right: 0, top: hint.hidden ? 0 : Math.max(0, hintBox.bottom - area.top), bottom: Math.max(0, area.bottom - dockBox.top) };
  }

  fitAll(): void {
    this.view.fit(Array.from(this.session.fit_rect()) as MapRect, this.obstructions());
    this.requestFrame();
  }

  refresh(): void {
    this.state = this.document.state();
    rememberPlace(this.project.id, { stage: this.state.stage, course: this.state.course });
    this.chrome.render();
    this.relayering = this.relayering.then(async () => {
      await this.renderer.relayer(this.session);
      this.requestFrame();
    });
  }

  requestFrame(): void {
    if (this.frameRequested) return;
    this.frameRequested = true;
    requestAnimationFrame(() => {
      this.frameRequested = false;
      void this.drawFrame();
    });
  }

  private async drawFrame(): Promise<void> {
    const { mapCanvas, overlayCanvas } = elements;
    const view = this.view.canvasView;
    if (view.cssWidth <= 0 || view.cssHeight <= 0) return;
    const ratio = window.devicePixelRatio;
    const backing = backingSize(view, ratio);
    if (mapCanvas.width !== backing.width || mapCanvas.height !== backing.height) {
      mapCanvas.width = backing.width;
      mapCanvas.height = backing.height;
    }
    this.renderer.draw(this.session, { centre: view.centre, pixelsPerMm: backing.pixelsPerMm, width: backing.width, height: backing.height }, null);
    const items = await this.renderer.overlayItems(this.session, view, this.hoverAt).catch(() => []);
    if (overlayCanvas.width !== backing.width || overlayCanvas.height !== backing.height) {
      overlayCanvas.width = backing.width;
      overlayCanvas.height = backing.height;
    }
    paintOverlay(overlayCanvas.getContext("2d")!, view, ratio, items);
    this.overlayKinds = items.map((item) => item.kind);
    document.body.dataset.frames = String(Number(document.body.dataset.frames ?? "0") + 1);
  }

  mapAt(event: { clientX: number; clientY: number }): { screen: ScreenPoint; map: MapPoint } {
    const box = elements.mapCanvas.getBoundingClientRect();
    const screen = { x: event.clientX - box.left, y: event.clientY - box.top };
    return { screen, map: mapPoint(this.view.canvasView, screen) };
  }

  enterStage(stage: number): void {
    this.document.look((session) => session.enter_stage(stage));
    this.failure = null;
    this.refresh();
  }

  async leave(): Promise<void> {
    this.check.stop();
    await this.project.close();
    sessionStorage.setItem(LEFT_WITH_WORKERS_KEY, String(liveWorkerCount()));
    window.location.assign(projectsUrl());
  }
}
