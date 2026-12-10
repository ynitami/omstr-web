import init, { CanvasSession, MapDocument, underlay_kind_of } from "../pkg/omstr_wasm.js";
import { registerServiceWorker } from "../app/serviceWorkerRegistration";
import { fetchJapaneseFonts, type FetchedJapaneseFonts } from "../fonts/japaneseFonts";
import type { EveryCourseReport, FindingDestinationJson } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";
import { backingSize, mapPoint, pickTolerance, screenPoint, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { MapRenderer, underlaysOf, type UnderlayInfo } from "../canvas/mapRenderer";
import { contentHash, openUnderlay } from "../heavy/underlays";
import { textureTileLimit } from "../bench/underlayRenderer";
import { paintOverlay } from "../canvas/overlayPainter";
import { openDeviceStore } from "../storage/deviceStore";
import { ProjectSession } from "../storage/projectSession";
import { STORAGE_MESSAGES } from "../storage/messages";
import { projectsUrl, readProjectId } from "../routes";
import { askToConfirm } from "./confirmDialog";
import { ClickCounter } from "./clickCount";
import { EditorDocument } from "./editorDocument";
import { checkSourcesOf, EveryCourseCheck, type CheckFonts, type CheckHold, type CheckSources } from "./everyCourseCheck";
import { rememberedPlace, rememberPlace } from "./placeMemory";
import { isTextField, keyAction, type KeyAction } from "./keys";
import { MapMenu } from "./mapMenu";
import { findingsButtonText, findingsPageView } from "./findingsPage";
import { Outline } from "./outline";
import { underlaysPageView } from "./underlaysPage";
import { outlineShown, rememberOutlineShown } from "./outlinePreference";
import { emptyPageView, PAGE_VIEW_NAMES, Sidebar, type PageName, type PageView } from "./sidebar";
import { ACTUAL_SIZE_POINTS_PER_MM, MapView, type MapRect, type Obstructions } from "./mapView";
import type { EditorStateJson, HitTestJson, RegistrationBandJson, LetterKeyJson, MapMenuJson, MenuItemJson, OutcomeJson, PageMenuJson } from "./wasmTypes";

const PRESS_SHIFT = 1;
const PRESS_OPTION = 2;
const PRESS_SPACE = 4;
const LEFT_BUTTON = 0;
const PRECISE_ZOOM_PER_DELTA = 0.01;
const COARSE_ZOOM_PER_DELTA = 0.1;
const COARSE_PAN_PER_DELTA = 10;

function element<T extends HTMLElement>(testId: string): T {
  return document.querySelector<T>(`[data-testid="${testId}"]`)!;
}

const editorRoot = element<HTMLDivElement>("editor");
const missing = element<HTMLElement>("editor-missing");
const mapArea = element<HTMLDivElement>("map-area");
const mapCanvas = element<HTMLCanvasElement>("map-canvas");
const overlayCanvas = element<HTMLCanvasElement>("map-overlay");
const hint = element<HTMLParagraphElement>("map-hint");
const registrationBand = element<HTMLDivElement>("registration-band");
const registrationSummary = element<HTMLSpanElement>("registration-summary");
const registrationApply = element<HTMLButtonElement>("registration-apply");
const registrationUndoPair = element<HTMLButtonElement>("registration-undo-pair");
const registrationCancel = element<HTMLButtonElement>("registration-cancel");
const dock = element<HTMLDivElement>("dock");
const dockArea = element<HTMLDivElement>("dock-area");
const canvasStatus = element<HTMLUListElement>("canvas-status");
const outline = element<HTMLElement>("outline");
const sidebarRoot = element<HTMLElement>("sidebar");
const findingsButton = element<HTMLButtonElement>("top-findings");
const pageMenu = element<HTMLSelectElement>("page-menu");
const outlineToggle = element<HTMLButtonElement>("toggle-outline");
const projectName = element<HTMLSpanElement>("project-name");
const coursePicker = element<HTMLSelectElement>("course-picker");
const addCourseButton = element<HTMLButtonElement>("add-course");
const undoButton = element<HTMLButtonElement>("undo");
const redoButton = element<HTMLButtonElement>("redo");
const showMapButton = element<HTMLButtonElement>("show-map");
const showPaperButton = element<HTMLButtonElement>("show-paper");
const readOnlyBadge = element<HTMLSpanElement>("read-only");
const saveState = element<HTMLSpanElement>("save-state");
const editorStatus = element<HTMLParagraphElement>("editor-status");
const backButton = element<HTMLButtonElement>("back-to-list");
const confirmDialog = element<HTMLDialogElement>("confirm-dialog");
const menu = new MapMenu(element<HTMLDivElement>("map-menu"));

const ALL_CONTROLS_TITLE = "すべてのコントロール";
const LEFT_WITH_WORKERS_KEY = "omstr-editor-left-with-workers";

const SAVE_STATE_TEXTS = { saved: "保存済み", waiting: "保存待ち", saving: "保存中", failed: "保存できませんでした" } as const;

type JapaneseFontLoader = () => Promise<FetchedJapaneseFonts>;

function onceLoader(load: JapaneseFontLoader): JapaneseFontLoader {
  let loading: Promise<FetchedJapaneseFonts> | null = null;
  return () => {
    loading ??= load();
    loading.catch(() => {
      loading = null;
    });
    return loading;
  };
}

type OpenedSession = { session: CanvasSession; missingCharacters: number; sources: CheckSources };

function ocadFacts(bytes: Uint8Array): { nativeBounds: number[]; mapScale: number | null; lowerPurplePosition: number } {
  const map = new MapDocument(bytes);
  try {
    return JSON.parse(map.underlay_facts()) as { nativeBounds: number[]; mapScale: number | null; lowerPurplePosition: number };
  } finally {
    map.free();
  }
}

async function loadUnderlay(session: CanvasSession, renderer: MapRenderer, underlay: UnderlayInfo, bytes: Uint8Array, sources: CheckSources): Promise<void> {
  const hash = await contentHash(bytes.slice().buffer);
  try {
    if (underlay.kind === "ocad") {
      const facts = ocadFacts(bytes);
      await renderer.addOcadUnderlay(session, underlay.id, bytes);
      session.underlay_file_read(underlay.id, Float64Array.from(facts.nativeBounds), hash);
      sources.set(underlay.id, bytes);
    } else {
      const native = await renderer.addRasterUnderlay(session, underlay, bytes.slice().buffer);
      session.underlay_file_read(underlay.id, Float64Array.from(native), hash);
      sources.set(underlay.id, null);
    }
  } catch (error) {
    sources.delete(underlay.id);
    session.underlay_file_unreadable(underlay.id, error instanceof Error ? error.message : String(error));
  }
}

async function openSession(project: ProjectSession, renderer: MapRenderer): Promise<OpenedSession> {
  const session = new CanvasSession(project.projectJsonAsRead());
  const sources: CheckSources = new Map();
  renderer.begin();
  for (const underlay of underlaysOf(session)) {
    const bytes = await project.readMap(underlay.id);
    if (bytes) await loadUnderlay(session, renderer, underlay, bytes, sources);
    else session.underlay_file_missing(underlay.id);
  }
  const needed = session.characters_needing_japanese();
  try {
    if (needed > 0) await renderer.useJapaneseFonts(session);
    else await renderer.useJapaneseFontsIfMissing(session);
    return { session, missingCharacters: 0, sources };
  } catch {
    return { session, missingCharacters: needed, sources };
  }
}

const MISSING_REASONS = {
  missing: "URL にプロジェクトの id がありません。",
  malformed: "URL のプロジェクトの id の形が違います。",
  notOnDevice: "このブラウザの端末内に、この id のプロジェクトはありません。",
  unreadable: "このプロジェクトを読めませんでした。",
  noDeviceStorage: STORAGE_MESSAGES.deviceStorageUnavailable,
} as const;

function showMissing(reason: keyof typeof MISSING_REASONS): void {
  editorRoot.hidden = true;
  missing.hidden = false;
  element<HTMLParagraphElement>("editor-missing-reason").textContent = MISSING_REASONS[reason];
  element<HTMLAnchorElement>("editor-missing-back").href = projectsUrl();
  document.body.dataset.ready = "missing";
}

type Press = { pointerId: number; start: ScreenPoint; origin: MapPoint; panning: boolean; inRust: boolean };

class Editor {
  readonly view = new MapView();
  private press: Press | null = null;
  private spaceHeld = false;
  private state: EditorStateJson;
  private frameRequested = false;
  private relayering: Promise<void> = Promise.resolve();
  private failure: string | null = null;
  private controlClickOpenedMenu = false;
  private hoverAt: MapPoint | null = null;
  private gestureScale = 1;
  private overlayKinds: string[] = [];
  private readonly clicks = new ClickCounter();
  private report: EveryCourseReport | null = null;
  private missingCharacters = 0;
  private readonly check = new EveryCourseCheck((report) => {
    this.report = report;
    this.renderOutline(this.state);
    this.sidebar.render(this.state);
  });
  private readonly outline = new Outline(outline, {
    enterStage: (stage) => {
      this.enterStage(stage);
      mapCanvas.focus();
    },
    showPage: (name) => {
      this.showPage(name);
      mapCanvas.focus();
    },
    openFindings: () => {
      this.openFindings();
      mapCanvas.focus();
    },
  });
  private readonly sidebar: Sidebar;

  constructor(
    readonly project: ProjectSession,
    readonly document: EditorDocument,
    readonly renderer: MapRenderer,
    private readonly fonts: JapaneseFontLoader,
    private sources: CheckSources,
    pageViews: Partial<Record<PageName, PageView>>,
  ) {
    this.state = document.state();
    const ownViews: Partial<Record<PageName, PageView>> = {
      findings: findingsPageView(() => this.report, (destination) => this.goToFinding(destination)),
      underlays: underlaysPageView({
        addFile: (file) => void this.addUnderlayFile(file).catch((error: unknown) => this.failUnderlay(`下絵を読めませんでした: ${error instanceof Error ? error.message : String(error)}`)),
        relinkFile: (id, file) => void this.relinkUnderlayFile(id, file).catch((error: unknown) => this.failUnderlay(`下絵を読めませんでした: ${error instanceof Error ? error.message : String(error)}`)),
        remove: (id) => this.changeUnderlays((session) => session.remove_underlay(id)),
        acceptExtent: (id) => this.changeUnderlays((session) => session.accept_changed_extent(id)),
        reducedTo: (id) => this.renderer.reducedRasters.get(id),
        startRegistration: (id) => this.changeUnderlays((session) => session.start_registration(id)),
        setDisplay: (id, dimPercent, grayscale) => this.changeUnderlays((session) => session.set_display(id, dimPercent, grayscale)),
        setPurpleBlend: (id, multiply) => this.changeUnderlays((session) => session.set_purple_blend(id, multiply)),
        setLowerPurplePosition: (id, position) => this.changeUnderlays((session) => session.set_lower_purple_position(id, position === 0 ? undefined : position)),
      }),
      ...pageViews,
    };
    const views = Object.fromEntries(PAGE_VIEW_NAMES.map((name) => [name, ownViews[name] ?? emptyPageView()])) as Record<PageName, PageView>;
    this.sidebar = new Sidebar(sidebarRoot, views, {
      closeMessage: () => {
        this.document.look((session) => session.clear_message());
        this.refresh();
      },
      addCourse: () => {
        this.document.edit((session) => session.add_course());
        this.refresh();
      },
      chooseCourse: (id) => {
        this.document.look((session) => session.choose_course(id));
        this.refresh();
      },
    });
  }

  showMissingCharacters(count: number): void {
    this.missingCharacters = count;
    editorStatus.hidden = count === 0;
    editorStatus.textContent = count === 0 ? "" : `日本語の書体を読めなかったので、欧文の書体だけで描いています。描けない字が ${count} 字あります。`;
  }

  documentChanged(): void {
    this.project.documentChanged();
    this.requestCheck();
  }

  requestCheck(): void {
    const projectJson = this.session.committed_project();
    const needsJapanese = this.session.characters_needing_japanese() > 0 && this.missingCharacters === 0;
    void this.checkFonts(needsJapanese).then((fonts) => this.check.request(projectJson, fonts, checkSourcesOf(this.sources)));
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
    this.sources = opened.sources;
    this.showMissingCharacters(opened.missingCharacters);
    this.refresh();
    this.requestCheck();
  }

  get session(): CanvasSession {
    return this.document.session;
  }

  start(): void {
    const box = mapArea.getBoundingClientRect();
    this.view.resize(box.width, box.height);
    this.renderChrome();
    this.fitAll();
    this.bindPointer();
    this.bindKeys();
    this.bindChrome();
    new ResizeObserver(() => this.resized()).observe(mapArea);
    this.refresh();
  }

  private resized(): void {
    const box = mapArea.getBoundingClientRect();
    if (box.width === this.view.cssWidth && box.height === this.view.cssHeight) return;
    this.view.resize(box.width, box.height);
    this.requestFrame();
  }

  obstructions(): Obstructions {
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
    this.renderChrome();
    this.relayering = this.relayering.then(async () => {
      await this.renderer.relayer(this.session);
      this.showUnderlayText();
      this.requestFrame();
    });
  }

  showUnderlayText(): void {
    mapCanvas.dataset.underlayText = this.session.underlay_text();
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

  private mapAt(event: { clientX: number; clientY: number }): { screen: ScreenPoint; map: MapPoint } {
    const box = mapCanvas.getBoundingClientRect();
    const screen = { x: event.clientX - box.left, y: event.clientY - box.top };
    return { screen, map: mapPoint(this.view.canvasView, screen) };
  }

  private bindPointer(): void {
    mapCanvas.addEventListener("pointerdown", (event) => this.pointerDown(event));
    mapCanvas.addEventListener("pointermove", (event) => this.pointerMoved(event));
    mapCanvas.addEventListener("pointerleave", () => this.hoverLeft());
    mapCanvas.addEventListener("wheel", (event) => this.wheel(event), { passive: false });
    mapCanvas.addEventListener("gesturestart", (event) => this.gestureStarted(event as GestureEvent), { passive: false });
    mapCanvas.addEventListener("gesturechange", (event) => this.gestureChanged(event as GestureEvent), { passive: false });
    mapCanvas.addEventListener("pointerup", () => {
      this.controlClickOpenedMenu = false;
      this.finishPress();
    });
    mapCanvas.addEventListener("pointercancel", () => this.finishPress());
    mapCanvas.addEventListener("lostpointercapture", () => this.finishPress());
    window.addEventListener("blur", () => this.finishPress());
    mapCanvas.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      if (this.controlClickOpenedMenu) {
        this.controlClickOpenedMenu = false;
        return;
      }
      void this.openMenu(event);
    });
    document.addEventListener("pointerdown", (event) => {
      if (menu.isOpen && !menu.contains(event.target) && event.target !== mapCanvas) this.closeMenu();
    });
  }

  private pointerDown(event: PointerEvent): void {
    if (menu.isOpen) {
      this.closeMenu();
      if (event.button === LEFT_BUTTON && !event.ctrlKey) return;
    }
    if (event.button !== LEFT_BUTTON) return;
    const clickCount = this.clicks.count(event);
    if (event.ctrlKey) {
      event.preventDefault();
      this.controlClickOpenedMenu = true;
      void this.openMenu(event);
      return;
    }
    mapCanvas.focus();
    mapCanvas.setPointerCapture(event.pointerId);
    const { screen, map } = this.mapAt(event);
    const press: Press = { pointerId: event.pointerId, start: screen, origin: { ...this.view.centre }, panning: this.spaceHeld, inRust: false };
    this.press = press;
    if (press.panning || this.state.paper) return;
    const modifiers = (event.shiftKey ? PRESS_SHIFT : 0) | (event.altKey ? PRESS_OPTION : 0);
    const tolerance = pickTolerance(this.view.canvasView);
    press.inRust = this.document.edit((session) => {
      session.press_with(map.x, map.y, tolerance, clickCount, modifiers);
      return true;
    }) ?? false;
    this.refresh();
  }

  private pointerMoved(event: PointerEvent): void {
    const press = this.press;
    const { screen, map } = this.mapAt(event);
    if (!press) return this.hoverMoved(map);
    if (press.pointerId !== event.pointerId) return;
    if (!press.panning && press.inRust) {
      press.panning = this.document.edit((session) => session.drag_to(map.x, map.y)) ?? false;
      this.renderer.refreshWhite(this.session);
      if (!press.panning) {
        this.refresh();
        return;
      }
    }
    if (press.panning) {
      this.view.setViewport({ x: press.origin.x - (screen.x - press.start.x) / this.view.pointsPerMm, y: press.origin.y + (screen.y - press.start.y) / this.view.pointsPerMm }, this.view.pointsPerMm);
      this.requestFrame();
    }
  }

  private hoverMoved(map: MapPoint): void {
    if (this.state.paper) return;
    this.hoverAt = map;
    const tolerance = pickTolerance(this.view.canvasView);
    this.document.look((session) => session.hover_moved(map.x, map.y, tolerance));
    this.renderStatus(this.document.state());
    this.requestFrame();
  }

  private hoverLeft(): void {
    if (this.press) return;
    this.hoverAt = null;
    this.document.look((session) => session.hover_left());
    this.renderStatus(this.document.state());
    this.requestFrame();
  }

  private wheel(event: WheelEvent): void {
    event.preventDefault();
    const { screen } = this.mapAt(event);
    if (event.metaKey || event.altKey || event.ctrlKey) {
      const perDelta = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? PRECISE_ZOOM_PER_DELTA : COARSE_ZOOM_PER_DELTA;
      this.view.zoomBy(Math.exp(-event.deltaY * perDelta), screen);
    } else {
      const scale = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? 1 : COARSE_PAN_PER_DELTA;
      this.view.panByScreen(-event.deltaX * scale, -event.deltaY * scale);
    }
    this.requestFrame();
  }

  private gestureStarted(event: GestureEvent): void {
    event.preventDefault();
    this.gestureScale = 1;
  }

  private gestureChanged(event: GestureEvent): void {
    event.preventDefault();
    const { screen } = this.mapAt(event);
    this.view.zoomBy(event.scale / this.gestureScale, screen);
    this.gestureScale = event.scale;
    this.requestFrame();
  }

  finishPress(): void {
    const press = this.press;
    if (!press) return;
    this.press = null;
    if (mapCanvas.hasPointerCapture(press.pointerId)) mapCanvas.releasePointerCapture(press.pointerId);
    if (press.inRust) this.document.edit((session) => JSON.parse(session.release()) as OutcomeJson);
    this.refresh();
  }

  private async openMenu(event: MouseEvent): Promise<void> {
    this.closeMenu();
    if (this.state.paper) return;
    const { map } = this.mapAt(event);
    const tolerance = pickTolerance(this.view.canvasView);
    const opened = this.document.edit((session) => JSON.parse(session.open_menu(map.x, map.y, tolerance)) as MapMenuJson | null);
    this.refresh();
    if (!opened) return;
    menu.show(opened, { x: event.clientX, y: event.clientY }, (item) => void this.chooseMenu(item));
  }

  private async chooseMenu(item: MenuItemJson): Promise<void> {
    menu.hide();
    if (item.confirm && !(await askToConfirm(confirmDialog, item.confirm))) {
      this.document.look((session) => session.close_menu());
      this.refresh();
      return;
    }
    this.document.edit((session) => session.choose_menu(item.index));
    this.refresh();
    mapCanvas.focus();
  }

  closeMenu(): void {
    if (!menu.isOpen) return;
    menu.hide();
    this.document.look((session) => session.close_menu());
    this.refresh();
  }

  private bindKeys(): void {
    window.addEventListener("keydown", (event) => this.keyDown(event));
    window.addEventListener("keyup", (event) => {
      if (event.key === " " && this.spaceHeld) {
        this.spaceHeld = false;
        mapCanvas.dataset.hand = "false";
        this.renderStatus(this.state);
      }
    });
  }

  private keyDown(event: KeyboardEvent): void {
    if (event.defaultPrevented || isTextField(event.target) || confirmDialog.open) return;
    if (event.ctrlKey && event.metaKey && !event.altKey && event.key.toLowerCase() === "s") {
      event.preventDefault();
      this.toggleOutline();
      return;
    }
    if (event.target instanceof Node && outline.contains(event.target) && (event.key === "ArrowUp" || event.key === "ArrowDown") && !event.metaKey && !event.ctrlKey) {
      event.preventDefault();
      this.document.look((session) => session.step_page(event.key === "ArrowUp" ? -1 : 1));
      this.refresh();
      outline.querySelector<HTMLElement>('.page-row[aria-current="page"]')?.focus();
      return;
    }
    if (event.target instanceof HTMLButtonElement && (event.key === " " || event.key === "Enter")) return;
    const action = keyAction(event);
    if (!action) return;
    if (this.runKey(action)) event.preventDefault();
  }

  private runKey(action: KeyAction): boolean {
    const onMap = !this.state.paper;
    switch (action.kind) {
      case "space":
        this.spaceHeld = true;
        mapCanvas.dataset.hand = "true";
        this.renderStatus(this.state);
        return true;
      case "escape":
        if (menu.isOpen) {
          this.closeMenu();
          return true;
        }
        this.document.look((session) => session.escape());
        break;
      case "delete":
        if (onMap) this.document.edit((session) => session.delete_key());
        break;
      case "return":
        if (onMap) this.document.edit((session) => session.return_key());
        break;
      case "arrow":
        if (onMap) this.document.edit((session) => session.arrow_key(action.dx, action.dy));
        break;
      case "courseStep":
        this.document.look((session) => session.step_course(action.offset));
        break;
      case "undo":
        this.document.edit((session) => session.undo());
        break;
      case "redo":
        this.document.edit((session) => session.redo());
        break;
      case "save":
        void this.project.saveNow();
        return true;
      case "zoom":
        this.view.zoomBy(action.factor, { x: this.view.cssWidth / 2, y: this.view.cssHeight / 2 });
        this.requestFrame();
        return true;
      case "actualSize":
        this.view.setViewport(this.view.centre, ACTUAL_SIZE_POINTS_PER_MM);
        this.requestFrame();
        return true;
      case "stage":
        this.enterStage(action.stage);
        return true;
      case "fit":
        this.fitAll();
        return true;
      case "letter": {
        if (!onMap) return false;
        const result = this.document.edit((session) => JSON.parse(session.letter_key(action.key)) as LetterKeyJson);
        if (!result?.taken) return false;
        this.failure = result.failure;
        break;
      }
    }
    this.refresh();
    return true;
  }

  enterStage(stage: number): void {
    this.document.look((session) => session.enter_stage(stage));
    this.failure = null;
    this.refresh();
  }

  showPage(name: string): void {
    this.document.look((session) => session.show_page(name));
    this.refresh();
  }

  changeUnderlays(change: (session: CanvasSession) => unknown): void {
    this.document.edit(change);
    this.renderer.syncUnderlays(this.session);
    this.refresh();
  }

  private failUnderlay(text: string): void {
    this.document.look((session) => session.show_failure(text));
    this.refresh();
  }

  async addUnderlayFile(file: File): Promise<void> {
    if (!this.document.writable) return;
    const kind = underlay_kind_of(file.name);
    if (!kind) return this.failUnderlay(`下絵を読めませんでした: ${file.name}`);
    const bytes = new Uint8Array(await file.arrayBuffer());
    const id = crypto.randomUUID().toUpperCase();
    let facts: { nativeBounds: number[]; pixelsPerMillimetre: number | null; mapScale: number | null; lowerPurplePosition: number | null };
    try {
      if (kind === "ocad") facts = { ...ocadFacts(bytes), pixelsPerMillimetre: null };
      else {
        const opened = await openUnderlay({ bytes: bytes.slice().buffer, fileName: file.name, pdfPage: 0, pixelsPerMillimetre: null, toReference: [1, 0, 0, 1, 0, 0], placing: { near: null }, tileLimit: textureTileLimit(this.renderer.gl) });
        facts = { nativeBounds: [...opened.nativeBounds], pixelsPerMillimetre: kind === "image" ? opened.pixelsPerMillimetre : null, mapScale: null, lowerPurplePosition: null };
      }
    } catch (error) {
      return this.failUnderlay(`下絵を読めませんでした: ${error instanceof Error ? error.message : String(error)}`);
    }
    const hash = await contentHash(bytes.slice().buffer);
    await this.project.putMap(id, bytes);
    const first = this.state.underlays.length === 0;
    const centre = this.view.centre;
    this.document.edit((session) =>
      session.add_underlay(JSON.stringify({ id, kind, relativePath: file.name, ...facts, contentHash: hash, centre: [centre.x, centre.y] })),
    );
    const underlay = underlaysOf(this.session).find((candidate) => candidate.id === id);
    if (underlay) await loadUnderlay(this.session, this.renderer, underlay, bytes, this.sources);
    this.refresh();
    this.requestCheck();
    if (first) this.fitAll();
  }

  async relinkUnderlayFile(id: string, file: File): Promise<void> {
    if (!this.document.writable) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    await this.project.putMap(id, bytes);
    this.document.edit((session) => session.relink_underlay(id, file.name));
    const underlay = underlaysOf(this.session).find((candidate) => candidate.id === id);
    if (underlay) await loadUnderlay(this.session, this.renderer, underlay, bytes, this.sources);
    this.refresh();
    this.requestCheck();
  }

  goToFinding(destination: FindingDestinationJson): void {
    const arrival = this.document.look((session) => JSON.parse(session.go_to_finding(JSON.stringify(destination))) as { focus: [number, number] | null });
    if (arrival.focus) this.view.setViewport({ x: arrival.focus[0], y: arrival.focus[1] }, this.view.pointsPerMm);
    this.refresh();
    mapCanvas.focus();
  }

  openFindings(): void {
    this.document.look((session) => session.open_findings());
    this.refresh();
  }

  toggleOutline(): void {
    const shown = editorRoot.dataset.outline !== "shown";
    rememberOutlineShown(shown);
    this.showOutline(shown);
  }

  showOutline(shown: boolean): void {
    editorRoot.dataset.outline = shown ? "shown" : "hidden";
    outline.hidden = !shown;
    outlineToggle.textContent = shown ? "目次を隠す" : "目次を出す";
    outlineToggle.setAttribute("aria-pressed", String(!shown));
  }

  private bindChrome(): void {
    coursePicker.addEventListener("change", () => {
      const course = coursePicker.value;
      this.document.look((session) => session.choose_course(course === "" ? undefined : course));
      this.refresh();
      mapCanvas.focus();
    });
    registrationApply.addEventListener("click", () => {
      this.changeUnderlays((session) => session.apply_registration());
      mapCanvas.focus();
    });
    registrationUndoPair.addEventListener("click", () => {
      this.changeUnderlays((session) => session.undo_registration_pair());
      mapCanvas.focus();
    });
    registrationCancel.addEventListener("click", () => {
      this.changeUnderlays((session) => session.cancel_registration());
      mapCanvas.focus();
    });
    addCourseButton.addEventListener("click", () => {
      this.document.edit((session) => session.add_course());
      this.refresh();
    });
    undoButton.addEventListener("click", () => {
      this.document.edit((session) => session.undo());
      this.refresh();
    });
    redoButton.addEventListener("click", () => {
      this.document.edit((session) => session.redo());
      this.refresh();
    });
    showMapButton.addEventListener("click", () => {
      this.document.look((session) => session.show_map());
      this.refresh();
    });
    showPaperButton.addEventListener("click", () => {
      this.hoverAt = null;
      this.document.look((session) => {
        session.hover_left();
        session.show_paper_view();
      });
      this.refresh();
    });
    backButton.addEventListener("click", () => void this.leave());
    findingsButton.addEventListener("click", () => {
      this.openFindings();
      mapCanvas.focus();
    });
    outlineToggle.addEventListener("click", () => this.toggleOutline());
    this.renderPageMenu();
    pageMenu.addEventListener("change", () => {
      const name = pageMenu.value;
      if (name === "") return;
      if (name === "findings") this.openFindings();
      else this.showPage(name);
      mapCanvas.focus();
    });
  }

  private renderPageMenu(): void {
    const menu = JSON.parse(CanvasSession.page_menu()) as PageMenuJson;
    const groups = menu.map((group) => {
      const options = group.pages.map(({ name, title }) => Object.assign(document.createElement("option"), { value: name, textContent: title }));
      if (group.title === null) return options;
      const optgroup = document.createElement("optgroup");
      optgroup.label = group.title;
      optgroup.append(...options);
      return [optgroup];
    });
    pageMenu.replaceChildren(...groups.flat());
  }

  private async leave(): Promise<void> {
    backButton.disabled = true;
    this.check.stop();
    await this.project.close();
    sessionStorage.setItem(LEFT_WITH_WORKERS_KEY, String(liveWorkerCount()));
    window.location.assign(projectsUrl());
  }

  private chooseSlot(name: string): void {
    this.failure = this.document.look((session) => session.choose_slot(name)) ?? null;
    this.refresh();
    mapCanvas.focus();
  }

  private pinSlot(name: string): void {
    this.failure = this.document.look((session) => session.pin_slot(name)) ?? null;
    this.refresh();
    mapCanvas.focus();
  }

  renderChrome(): void {
    const state = this.state;
    projectName.textContent = this.project.meta.name;
    readOnlyBadge.hidden = this.document.writable;
    saveState.hidden = !this.document.writable;
    document.body.dataset.mode = this.project.mode;
    this.renderCourses(state);
    addCourseButton.disabled = !this.document.writable;
    undoButton.disabled = !this.document.writable || state.undo.count === 0;
    undoButton.title = state.undo.name ? `取り消す: ${state.undo.name}（⌘Z）` : "取り消す（⌘Z）";
    redoButton.disabled = !this.document.writable || state.redo.count === 0;
    redoButton.title = state.redo.name ? `やり直す: ${state.redo.name}（⇧⌘Z）` : "やり直す（⇧⌘Z）";
    showMapButton.setAttribute("aria-pressed", String(!state.paper));
    showPaperButton.setAttribute("aria-pressed", String(state.paper));
    showPaperButton.disabled = !state.canShowPaper;
    this.renderOutline(state);
    this.sidebar.render(state);
    pageMenu.value = state.page.name;
    findingsButton.setAttribute("aria-pressed", String(state.page.name === "findings"));
    this.renderDock(state);
    this.renderStatus(state);
    this.renderRegistrationBand();
    hint.textContent = this.failure ?? state.message?.text ?? state.pressNote ?? state.tool.modeTitle;
    editorRoot.dataset.stage = String(state.stage);
    editorRoot.dataset.paper = String(state.paper);
  }

  private renderRegistrationBand(): void {
    const band = this.document.look((session) => JSON.parse(session.registration_band()) as RegistrationBandJson | null);
    registrationBand.hidden = band === null;
    registrationSummary.textContent = band?.text ?? "";
    registrationApply.disabled = !band?.canApply;
    registrationBand.dataset.pairs = JSON.stringify(band?.pairs ?? []);
    registrationBand.dataset.pending = JSON.stringify(band?.pending ?? null);
  }

  private renderStatus(state: EditorStateJson): void {
    canvasStatus.replaceChildren(
      ...state.status.lines.map((line) => {
        const item = document.createElement("li");
        item.textContent = line;
        return item;
      }),
    );
    mapCanvas.style.cursor = this.spaceHeld ? "grab" : state.status.cursor;
  }

  private renderCourses(state: EditorStateJson): void {
    const options = [{ id: "", name: ALL_CONTROLS_TITLE }, ...state.courses].map(({ id, name }) => {
      const option = document.createElement("option");
      option.value = id;
      option.textContent = name;
      return option;
    });
    coursePicker.replaceChildren(...options);
    coursePicker.value = state.course ?? "";
  }

  private renderOutline(state: EditorStateJson): void {
    this.outline.render(state, this.report);
    findingsButton.textContent = findingsButtonText(this.report);
    outline.dataset.pageTable = CanvasSession.page_table();
  }

  private renderDock(state: EditorStateJson): void {
    dock.replaceChildren(
      ...state.dock.map((slot) => {
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.testid = "dock-slot";
        button.dataset.slot = slot.name;
        button.dataset.pinned = String(state.pinnedSlot === slot.name);
        button.title = slot.title;
        button.textContent = slot.label;
        button.setAttribute("aria-pressed", String(state.tool.slot === slot.name));
        button.addEventListener("click", () => this.chooseSlot(slot.name));
        button.addEventListener("dblclick", () => this.pinSlot(slot.name));
        return button;
      }),
    );
  }

  testing() {
    return {
      state: () => this.document.state(),
      view: () => this.view.canvasView,
      canvasBox: () => {
        const box = mapCanvas.getBoundingClientRect();
        return { left: box.left, top: box.top, width: box.width, height: box.height, backingWidth: mapCanvas.width, backingHeight: mapCanvas.height };
      },
      screenPointOf: (point: MapPoint) => screenPoint(this.view.canvasView, point),
      hitTest: (point: MapPoint) => JSON.parse(this.session.hit_test(point.x, point.y, pickTolerance(this.view.canvasView))) as HitTestJson,
      committedProject: () => new TextDecoder().decode(this.session.committed_project()),
      revision: () => this.session.revision(),
      dockTable: (stage: number, paper: boolean) => JSON.parse(CanvasSession.dock_table(stage, paper)),
      setViewport: (centre: MapPoint, pointsPerMm: number) => {
        this.view.setViewport(centre, pointsPerMm);
        this.requestFrame();
      },
      fitRect: () => Array.from(this.session.fit_rect()),
      frames: () => Number(document.body.dataset.frames ?? "0"),
      report: () => this.report,
      saveNow: () => this.project.saveNow(),
      hoverAt: () => this.hoverAt,
      overlayKinds: () => this.overlayKinds,
      show: (course: string | null, overview: boolean) => {
        this.document.look((session) => session.show(course ?? undefined, overview));
        this.refresh();
      },
      holdNextCheck: (hold: CheckHold) => this.check.holdNext(hold),
      liveWorkers: () => liveWorkerCount(),
      loadedUnderlays: () => this.renderer.loadedUnderlays,
      drawn: async () => {
        await this.relayering;
        await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        return Number(document.body.dataset.frames ?? "0");
      },
    };
  }
}

async function openEditor(): Promise<void> {
  const reading = readProjectId(window.location);
  if (reading.kind !== "found") return showMissing(reading.kind);
  const opening = await openDeviceStore(() => undefined);
  if (!opening.usable) return showMissing("noDeviceStorage");
  const store = opening.store;
  const listings = await store.list();
  if (!listings.some((listing) => listing.id === reading.id)) return showMissing("notOnDevice");
  await init();
  let editor: Editor | null = null;
  let project: ProjectSession;
  try {
    project = await ProjectSession.open(store, reading.id, {
      onAutosave: (state) => {
        saveState.textContent = SAVE_STATE_TEXTS[state.status];
      },
      onModeChange: (mode) => {
        if (mode === "writable" && editor) void editor.takeOver();
        else editor?.refresh();
      },
    });
  } catch {
    return showMissing("unreadable");
  }
  const fonts = onceLoader(fetchJapaneseFonts);
  editorRoot.hidden = false;
  const renderer = await MapRenderer.start(() => mapCanvas, fonts);
  let opened: OpenedSession;
  try {
    opened = await openSession(project, renderer);
  } catch {
    editorRoot.hidden = true;
    project.release();
    return showMissing("unreadable");
  }
  const place = rememberedPlace(project.id);
  opened.session.restore_place(place?.stage, place !== null, place?.course ?? undefined);
  const document_ = new EditorDocument(opened.session, () => project.mode === "writable", () => editor?.documentChanged());
  editor = new Editor(project, document_, renderer, fonts, opened.sources, {});
  project.takeDocumentFrom(() => document_.session.committed_project());
  if (import.meta.env.VITE_OMSTR_TESTING === "1") window.omstrEditorProbe = { refusedWhileSourced: () => refusedWhileSourced(project) };
  editor.showMissingCharacters(opened.missingCharacters);
  editor.showOutline(outlineShown());
  editor.start();
  window.omstrEditorTesting = editor.testing();
  await renderer.relayer(opened.session);
  editor.showUnderlayText();
  editor.requestFrame();
  editor.requestCheck();
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) window.location.reload();
  });
  document.body.dataset.ready = "true";
}

function refusedWhileSourced(project: ProjectSession): string[] {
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
}

declare global {
  interface GestureEvent extends UIEvent {
    readonly scale: number;
    readonly clientX: number;
    readonly clientY: number;
  }
  interface Window {
    omstrEditorTesting?: ReturnType<Editor["testing"]>;
    omstrEditorProbe?: { refusedWhileSourced(): string[] };
  }
}

registerServiceWorker("/sw.js");
void openEditor();
