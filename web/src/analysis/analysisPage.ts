import type { CanvasSession } from "../pkg/omstr_wasm.js";
import { backingSize, mapPoint, screenPoint, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import type { MapRenderer } from "../canvas/mapRenderer";
import { MapView, type MapRect } from "../canvas/mapView";
import { paintOverlay } from "../canvas/overlayPainter";
import { HeavyTaskError } from "../heavy/runInWorker";
import { STORAGE_MESSAGES } from "../storage/messages";
import type { ProjectSession } from "../storage/projectSession";
import { runNameOf, type ProjectRuns, type RunId, type RunListing, type RunOffset, type StoredRun } from "../storage/runStore";
import { StorageProblem } from "../storage/storageProblem";
import { analysisOverlay, CANDIDATE_COLORS, cssColorOf, paintLabels, type AnalysisScene, type MapLabel, type PlannedLine, type ShiftedTrack } from "./analysisOverlay";
import { elements } from "./analysisElements";
import {
  controlLabel,
  elapsedText,
  legName,
  legTimeText,
  metresText,
  offsetAmountText,
  offsetText,
  passageNotice,
  passageText,
  secondsRangeText,
  type PassageState,
} from "./analysisText";
import { ShapeEditing, type EditedLeg } from "./planShapeEditing";
import { AnswerProblem, choosePlanCandidate, confirmedSequenceOf, decidePlanLeg, fitPlanShape, importPlanFile, planLegsOf, planShapeOfLeg, storedSequenceOf } from "./trackAnswers";
import type {
  AlignmentJson,
  CandidateJson,
  CandidateKindName,
  CandidateLegJson,
  MistakeJson,
  MistakeKindName,
  OffsetTrackJson,
  PlanControlJson,
  PlanLegJson,
  PlanShapeHitJson,
  PlanShapeJson,
  PlanWhenName,
  PassageJson,
  PassageWindowJson,
  ProposedControlJson,
  TrackJudgeRequestJson,
  TrackJudgmentAnswerJson,
  TrackMapJson,
  TrackOverviewJson,
  TrackProblemJson,
} from "./trackTypes";
import { candidatesFor, judgeRun, offsetTracksOf, proposeSequence, type TrackSources } from "./trackWork";

export type AnalysisContext = {
  project: ProjectSession;
  runs: ProjectRuns;
  overview: TrackOverviewJson;
  sources: TrackSources;
  renderer: MapRenderer;
  session: CanvasSession;
};

type Judged = Extract<TrackJudgmentAnswerJson, { kind: "judged" }>;
type Phase = "noRun" | "sequence" | "legs" | "plan";
type LegRow = {
  legKey: string;
  order: number | null;
  from: string;
  to: string;
  fromAt: MapPoint;
  toAt: MapPoint;
  timeS: number | null;
  planned: boolean;
  lineLabel: string | null;
  when: PlanWhenName | null;
  whenLabel: string | null;
  fromPassage: PassageState | null;
  toPassage: PassageState | null;
};
type OffsetEditing = { start: AlignmentJson; metresPerMm: number; legs: OffsetTrackJson[]; dragMm: MapPoint };
type PassageEditing = { index: number; code: string; at: MapPoint; window: PassageWindowJson; legKeys: string[] };
type JudgeOverrides = Partial<Pick<TrackJudgeRequestJson, "offset" | "passageWindow">>;
type PlanMessage = { kind: "done" | "problem"; text: string };
type Gesture =
  | { kind: "pan" }
  | { kind: "track"; grabbed: MapPoint }
  | { kind: "bend"; index: number; bendAt: MapPoint; base: PlanShapeJson; grabbed: MapPoint }
  | { kind: "handle"; segment: number; end: "start" | "end"; handleAt: MapPoint; base: PlanShapeJson; grabbed: MapPoint }
  | { kind: "line"; base: PlanShapeJson; grabbed: MapPoint }
  | { kind: "placed"; index: number; bendAt: MapPoint; grabbed: MapPoint };
type Press = { downAt: ScreenPoint; last: ScreenPoint; moved: boolean; hit: PlanShapeHitJson | null; gesture: Gesture };

const WHEEL_ZOOM = 1 / 400;
const LEG_MARGIN = 0.25;
const LEG_MINIMUM_SPAN_MM = 20;
const NO_OBSTRUCTIONS = { left: 0, right: 0, top: 0, bottom: 0 };
const CLICK_SLOP_PX = 4;
const HIT_TOLERANCE_PX = 8;
const LEG_HIT_TOLERANCE_PX = 10;
const NO_OFFSET_TRACK_TEXT = "線を決めた区間の軌跡を切り出せなかったので、ずれを直せません。";
const OFFSET_UNKNOWN_TEXT = "自動（判定できなかったので量はまだ出ていません）";
const MISTAKE_GROUPS: [MistakeKindName, string][] = [
  ["exit", "脱出"],
  ["en_route", "途中"],
  ["attack", "アタック"],
  ["at_control", "コントロールでの時間"],
];
const TYPING_INPUTS = new Set(["text", "search", "email", "url", "tel", "password", "number", "date", "time", "datetime-local", "month", "week"]);

function isTypingTarget(target: EventTarget | null): boolean {
  if (target instanceof HTMLInputElement) return TYPING_INPUTS.has(target.type);
  if (target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) return true;
  return target instanceof HTMLElement && target.isContentEditable;
}

function offsetBy(point: MapPoint, from: MapPoint, to: MapPoint): MapPoint {
  return { x: point.x + (to.x - from.x), y: point.y + (to.y - from.y) };
}

function pairKey(from: string, to: string): string {
  return JSON.stringify([from, to]);
}

function distanceToSegment(point: MapPoint, from: MapPoint, to: MapPoint): number {
  const [dx, dy] = [to.x - from.x, to.y - from.y];
  const lengthSquared = dx * dx + dy * dy;
  const along = lengthSquared === 0 ? 0 : Math.min(1, Math.max(0, ((point.x - from.x) * dx + (point.y - from.y) * dy) / lengthSquared));
  return Math.hypot(point.x - (from.x + along * dx), point.y - (from.y + along * dy));
}

function distanceToPolyline(point: MapPoint, points: MapPoint[]): number {
  let nearest = Infinity;
  for (let index = 1; index < points.length; index++) nearest = Math.min(nearest, distanceToSegment(point, points[index - 1], points[index]));
  return nearest;
}

function passageStateOf(passage: PassageJson | undefined): PassageState | null {
  if (!passage) return null;
  if (passage.source === "detected") return passage.suspect ? "suspect" : "detected";
  return passage.source;
}

function isChained(legs: LegRow[]): boolean {
  return legs.every((leg, index) => index === 0 || leg.from === legs[index - 1].to);
}

function codeLabels(legs: LegRow[]): MapLabel[] {
  const controls = new Map<string, MapPoint>();
  for (const leg of legs) {
    controls.set(leg.from, leg.fromAt);
    controls.set(leg.to, leg.toAt);
  }
  return [...controls].map(([code, at]) => ({ text: code, at }));
}

function planLegsIn(planJson: string | null): PlanLegJson[] {
  const answer = planLegsOf(planJson);
  if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
  return answer.legs;
}

function problemText(error: unknown): string {
  if (error instanceof AnswerProblem) return error.problem.text;
  if (error instanceof StorageProblem) return STORAGE_MESSAGES[error.kind];
  if (error instanceof HeavyTaskError) return `計算できませんでした（${error.message}）。`;
  return `計算できませんでした（${error instanceof Error ? error.message : String(error)}）。`;
}

function textElement<K extends keyof HTMLElementTagNameMap>(tag: K, text: string, className?: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  made.textContent = text;
  if (className) made.className = className;
  return made;
}

function button(testId: string, text: string, action: () => void): HTMLButtonElement {
  const made = textElement("button", text);
  made.type = "button";
  made.dataset.testid = testId;
  made.addEventListener("click", action);
  return made;
}

function rectAround(points: MapPoint[]): MapRect {
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  const [minX, maxX, minY, maxY] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const marginX = Math.max(maxX - minX, LEG_MINIMUM_SPAN_MM) * LEG_MARGIN;
  const marginY = Math.max(maxY - minY, LEG_MINIMUM_SPAN_MM) * LEG_MARGIN;
  return [minX - marginX, minY - marginY, maxX + marginX, maxY + marginY];
}

export class AnalysisPage {
  readonly view = new MapView();
  overlayKinds: string[] = [];
  trackLegs: string[] = [];
  labels: string[] = [];
  relayering: Promise<void> = Promise.resolve();
  drawing: Promise<void> = Promise.resolve();
  private readonly shownTracks = new Set<string>();
  private listing: RunListing = { runs: [], unreadable: [] };
  private run: StoredRun | null = null;
  private proposal: ProposedControlJson[] | null = null;
  private listedProposal: ProposedControlJson[] | null = null;
  private kept: boolean[] = [];
  private candidateLegs: CandidateLegJson[] | null = null;
  private judgment: Judged | null = null;
  private selectedLeg: string | null = null;
  private choosing = false;
  private answeredMap: TrackMapJson | null = null;
  private problem: string | null = null;
  private busy = 0;
  private frameRequested = false;
  private editingShape: ShapeEditing | null = null;
  private press: Press | null = null;
  private planning: string | null = null;
  private planLegs: PlanLegJson[] = [];
  private decidedLegs = new Set<string>();
  private planMessage: PlanMessage | null = null;
  private offsetEditing: OffsetEditing | null = null;
  private passageEditing: PassageEditing | null = null;
  private selectedControl: number | null = null;
  private reviewing = false;

  constructor(private readonly context: AnalysisContext) {}

  get candidates(): CandidateLegJson[] | null {
    return this.candidateLegs;
  }

  get judged(): Judged | null {
    return this.judgment;
  }

  get editing(): ShapeEditing | null {
    return this.editingShape;
  }

  get offsetCorrection() {
    const editing = this.offsetEditing;
    if (!editing) return null;
    const tracks = this.shiftedTracks(editing).map((track) => ({ legKey: track.legKey, count: track.points.length, grab: track.points[Math.floor(track.points.length / 2)] }));
    return { start: { ...editing.start }, dragMm: { ...editing.dragMm }, metresPerMm: editing.metresPerMm, tracks };
  }

  get passageCorrection() {
    const editing = this.passageEditing;
    if (!editing) return null;
    return { index: editing.index, code: editing.code, legKeys: [...editing.legKeys], points: editing.window.points.map(({ at, time }) => ({ x: at.x, y: at.y, time })) };
  }

  start(): void {
    const { project } = this.context;
    elements.projectName.textContent = project.meta.name;
    this.fillCourses();
    const box = elements.mapArea.getBoundingClientRect();
    this.view.resize(box.width, box.height);
    this.fitCourse();
    new ResizeObserver(() => this.resized()).observe(elements.mapArea);
    this.bind();
    this.render();
  }

  private bind(): void {
    const { runGpx, runPicker, confirmSequence, mapCanvas, startPlan, planCourse, planFile } = elements;
    runGpx.addEventListener("change", () => {
      const file = runGpx.files?.[0];
      if (file) void this.addRun(file);
    });
    runPicker.addEventListener("change", () => {
      const run = this.listing.runs.find((candidate) => candidate.id === runPicker.value);
      if (run) void this.work(() => this.openRun(run));
    });
    confirmSequence.addEventListener("click", () => void this.work(() => this.confirmSequence()));
    elements.cancelReview.addEventListener("click", () => this.cancelReview());
    elements.editOffset.addEventListener("click", () => void this.work(() => this.startOffsetEditing()));
    elements.reviewSequence.addEventListener("click", () => void this.work(() => this.startReview()));
    elements.resetOffset.addEventListener("click", () => void this.work(() => this.automaticOffset()));
    startPlan.addEventListener("click", () => void this.work(() => this.startPlanning(planCourse.value)));
    planFile.addEventListener("change", () => {
      const file = planFile.files?.[0];
      if (file) void this.importPlan(file);
    });
    mapCanvas.addEventListener(
      "wheel",
      (event) => {
        event.preventDefault();
        const box = mapCanvas.getBoundingClientRect();
        this.view.zoomBy(Math.exp(-event.deltaY * WHEEL_ZOOM), { x: event.clientX - box.left, y: event.clientY - box.top });
        this.requestFrame();
      },
      { passive: false },
    );
    mapCanvas.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) return;
      this.pressed(event);
      mapCanvas.setPointerCapture(event.pointerId);
    });
    mapCanvas.addEventListener("pointermove", (event) => this.dragged(event));
    mapCanvas.addEventListener("pointerup", (event) => this.released(event));
    mapCanvas.addEventListener("pointercancel", () => {
      this.press = null;
    });
    window.addEventListener("keydown", (event) => this.keyPressed(event));
  }

  private mapPointOf(event: PointerEvent): MapPoint {
    const box = elements.mapCanvas.getBoundingClientRect();
    return mapPoint(this.view.canvasView, { x: event.clientX - box.left, y: event.clientY - box.top });
  }

  private pressed(event: PointerEvent): void {
    const at: ScreenPoint = { x: event.clientX, y: event.clientY };
    if (this.offsetEditing) {
      const grabbed = this.mapPointOf(event);
      const gesture: Gesture = this.grabsTrack(this.offsetEditing, grabbed) ? { kind: "track", grabbed } : { kind: "pan" };
      this.press = { downAt: at, last: at, moved: false, hit: null, gesture };
      return;
    }
    const editing = this.editingShape;
    if (!editing) {
      this.press = { downAt: at, last: at, moved: false, hit: null, gesture: { kind: "pan" } };
      return;
    }
    const grabbed = this.mapPointOf(event);
    const found = editing.hit(grabbed, HIT_TOLERANCE_PX / this.view.canvasView.pointsPerMm);
    const drawing = editing.mode === "draw";
    const hit: PlanShapeHitJson = drawing && (found.kind === "handle" || found.kind === "line") ? { kind: "nothing" } : found;
    const base = editing.shape;
    let gesture: Gesture = { kind: "pan" };
    if (drawing) {
      const bend = hit.kind === "bend" ? editing.shaped.bends.find((candidate) => candidate.index === hit.index) : undefined;
      if (bend) gesture = { kind: "placed", index: bend.index, bendAt: bend.at, grabbed };
    } else if (hit.kind === "handle") {
      const handle = editing.shaped.handles.find((candidate) => candidate.segment === hit.segment && candidate.end === hit.end);
      if (handle) gesture = { kind: "handle", segment: hit.segment, end: hit.end, handleAt: handle.position, base, grabbed };
    } else if (hit.kind === "bend") {
      const bend = editing.shaped.bends.find((candidate) => candidate.index === hit.index);
      if (bend) gesture = { kind: "bend", index: hit.index, bendAt: bend.at, base, grabbed };
    } else if (hit.kind === "line") {
      gesture = { kind: "line", base, grabbed };
    }
    this.press = { downAt: at, last: at, moved: false, hit, gesture };
  }

  private dragged(event: PointerEvent): void {
    const press = this.press;
    if (!press) return;
    const at: ScreenPoint = { x: event.clientX, y: event.clientY };
    if (!press.moved && Math.hypot(at.x - press.downAt.x, at.y - press.downAt.y) < CLICK_SLOP_PX) return;
    press.moved = true;
    const gesture = press.gesture;
    if (gesture.kind === "track") {
      this.dragTrack(gesture, this.mapPointOf(event));
      press.last = at;
      this.render();
      return;
    }
    const editing = this.editingShape;
    if (gesture.kind === "pan" || !editing) {
      this.view.panByScreen(at.x - press.last.x, at.y - press.last.y);
    } else {
      const current = this.mapPointOf(event);
      if (gesture.kind === "placed") {
        editing.movePlaced(gesture.index, offsetBy(gesture.bendAt, gesture.grabbed, current));
      } else if (gesture.kind === "bend") {
        if (editing.edit({ kind: "moveBend", index: gesture.index, to: offsetBy(gesture.bendAt, gesture.grabbed, current) }, gesture.base)) editing.select(gesture.index);
      } else if (gesture.kind === "handle") {
        editing.edit({ kind: "moveHandle", segment: gesture.segment, end: gesture.end, to: offsetBy(gesture.handleAt, gesture.grabbed, current), keepingSmooth: !event.altKey }, gesture.base);
      } else if (editing.edit({ kind: "bendLine", grabbed: gesture.grabbed, current }, gesture.base)) editing.select(null);
    }
    press.last = at;
    this.requestFrame();
  }

  private released(event: PointerEvent): void {
    const press = this.press;
    this.press = null;
    if (!press) return;
    if (this.offsetEditing) return;
    if (this.passageEditing) {
      if (!press.moved) this.pickPassage(this.passageEditing, this.mapPointOf(event));
      return;
    }
    const editing = this.editingShape;
    if (!editing) {
      if (!press.moved) this.pickLeg(this.mapPointOf(event));
      return;
    }
    if (!press.moved) this.clicked(editing, press.hit, this.mapPointOf(event));
    this.render();
  }

  private clicked(editing: ShapeEditing, hit: PlanShapeHitJson | null, at: MapPoint): void {
    if (hit?.kind === "bend") editing.select(hit.index);
    else if (hit?.kind === "handle" || hit?.kind === "end") return;
    else if (editing.mode === "draw") editing.place(at);
    else editing.select(null);
  }

  private keyPressed(event: KeyboardEvent): void {
    const editing = this.editingShape;
    if (!editing || editing.selectedBend === null) return;
    if (event.key !== "Delete" && event.key !== "Backspace") return;
    if (isTypingTarget(event.target)) return;
    event.preventDefault();
    if (editing.removeSelected()) this.render();
  }

  private fillCourses(): void {
    const options = () => this.context.overview.courses.map(({ id, name }) => Object.assign(document.createElement("option"), { value: id, textContent: name }));
    elements.runCourse.replaceChildren(...options());
    elements.planCourse.replaceChildren(...options());
  }

  private resized(): void {
    const box = elements.mapArea.getBoundingClientRect();
    if (box.width === this.view.cssWidth && box.height === this.view.cssHeight) return;
    this.view.resize(box.width, box.height);
    this.requestFrame();
  }

  private fitCourse(): void {
    this.view.fit(Array.from(this.context.session.fit_rect()) as MapRect, NO_OBSTRUCTIONS);
    this.requestFrame();
  }

  async work(task: () => Promise<void>): Promise<void> {
    this.busy += 1;
    this.problem = null;
    this.render();
    try {
      await task();
    } catch (error) {
      this.problem = problemText(error);
    } finally {
      this.busy -= 1;
      this.render();
    }
  }

  async loadRuns(select: RunId | null = null): Promise<void> {
    this.listing = await this.context.runs.list();
    const run = this.listing.runs.find((candidate) => candidate.id === select) ?? this.listing.runs.at(-1) ?? null;
    if (run) await this.openRun(run);
    else this.clearRun();
  }

  private clearRun(): void {
    this.run = null;
    this.proposal = null;
    this.kept = [];
    this.candidateLegs = null;
    this.judgment = null;
    this.selectedLeg = null;
    this.choosing = false;
    this.answeredMap = null;
    this.editingShape = null;
    this.press = null;
    this.planning = null;
    this.planLegs = [];
    this.decidedLegs = new Set();
    this.offsetEditing = null;
    this.passageEditing = null;
    this.selectedControl = null;
    this.reviewing = false;
  }

  private async startPlanning(courseId: string): Promise<void> {
    this.clearRun();
    this.planning = courseId;
    elements.planCourse.value = courseId;
    this.render();
    await this.showCourse(courseId);
    const { runs, sources } = this.context;
    const [candidates, plan] = await Promise.all([candidatesFor(sources, { courseId, sequence: null }), runs.readPlan()]);
    if (this.planning !== courseId) return;
    if (candidates.kind === "problem") throw new AnswerProblem(candidates.problem);
    this.candidateLegs = candidates.legs;
    this.answeredMap = candidates.map;
    this.planLegs = planLegsIn(plan);
  }

  private async importPlan(file: File): Promise<void> {
    elements.planFile.value = "";
    this.planMessage = null;
    await this.work(async () => {
      const text = await file.text();
      const outcome: { replaced: number; added: number; refusal: TrackProblemJson | null } = { replaced: 0, added: 0, refusal: null };
      try {
        await this.context.runs.updatePlan((current) => {
          const answer = importPlanFile(current, text);
          if (answer.kind === "problem") {
            outcome.refusal = answer.problem;
            throw new AnswerProblem(answer.problem);
          }
          outcome.replaced = answer.replaced;
          outcome.added = answer.added;
          return answer.planJson;
        });
      } catch (error) {
        if (outcome.refusal === null) throw error;
        this.planMessage = { kind: "problem", text: outcome.refusal.text };
        return;
      }
      this.planMessage = { kind: "done", text: `${outcome.replaced} 区間を置き換え、${outcome.added} 区間を足しました。` };
      this.editingShape = null;
      this.press = null;
      await this.reloadPlan();
    });
  }

  private async reloadPlan(): Promise<void> {
    const planning = this.planning;
    if (planning === null) return this.rejudge();
    const plan = await this.context.runs.readPlan();
    if (this.planning === planning) this.planLegs = planLegsIn(plan);
  }

  private planLegOf(from: string, to: string): PlanLegJson | undefined {
    return this.planLegs.find((leg) => leg.from === from && leg.to === to);
  }

  private plannedLines(): PlannedLine[] {
    return (this.candidateLegs ?? []).flatMap((leg) => {
      const planned = this.planLegOf(leg.from, leg.to);
      return planned ? [{ legKey: leg.legKey, fromAt: leg.fromAt, toAt: leg.toAt, points: planned.points }] : [];
    });
  }

  private async showCourse(courseId: string): Promise<void> {
    const { session, renderer } = this.context;
    session.choose_course(courseId);
    this.relayering = this.relayering.then(() => renderer.relayer(session).then(() => undefined));
    await this.relayering;
    this.fitCourse();
  }

  private async openRun(run: StoredRun): Promise<void> {
    this.clearRun();
    this.run = run;
    elements.runCourse.value = run.info.courseId;
    this.render();
    await this.showCourse(run.info.courseId);
    if (this.context.overview.georeferenceNotice !== null) return;
    const sequence = confirmedSequenceOf(run);
    if (sequence === null) await this.propose(run, await this.context.runs.readTrack(run.id));
    else await this.loadLegs(run, sequence);
  }

  private async propose(run: StoredRun, gpx: Uint8Array): Promise<void> {
    const answer = await proposeSequence(this.context.sources, { courseId: run.info.courseId, runName: run.info.name, offset: run.info.offset }, gpx);
    if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
    this.answeredMap = answer.map;
    this.proposal = answer.controls;
    this.kept = answer.controls.map(() => true);
  }

  private async addRun(file: File): Promise<void> {
    const courseId = elements.runCourse.value;
    elements.runGpx.value = "";
    await this.work(async () => {
      const gpx = new Uint8Array(await file.arrayBuffer());
      const name = runNameOf(file.name);
      const answer = await proposeSequence(this.context.sources, { courseId, runName: name, offset: null }, gpx);
      if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
      const stored = await this.context.runs.add({ name, courseId, gpx });
      this.listing = await this.context.runs.list();
      this.clearRun();
      this.run = stored;
      await this.showCourse(courseId);
      this.answeredMap = answer.map;
      this.proposal = answer.controls;
      this.kept = answer.controls.map(() => true);
    });
  }

  private keptSequence(): PlanControlJson[] {
    return (this.proposal ?? []).filter((_, index) => this.kept[index]).map((control) => control.planControl);
  }

  private async confirmSequence(): Promise<void> {
    if (!this.run) return;
    const sequence = this.keptSequence();
    if (sequence.length < 2) return;
    const confirmed = await this.context.runs.confirmSequence(this.run.id, storedSequenceOf(sequence));
    this.listing = await this.context.runs.list();
    this.run = confirmed;
    this.reviewing = false;
    await this.loadLegs(confirmed, sequence);
  }

  private async startReview(): Promise<void> {
    const run = this.run;
    if (!run || confirmedSequenceOf(run) === null) return;
    const gpx = await this.context.runs.readTrack(run.id);
    await this.propose(run, gpx);
    if (this.run?.id !== run.id) return;
    this.endCorrections();
    this.selectedLeg = null;
    this.choosing = false;
    this.editingShape = null;
    this.reviewing = true;
    this.fitCourse();
  }

  private cancelReview(): void {
    this.reviewing = false;
    this.proposal = null;
    this.fitCourse();
    this.render();
  }

  private judgeRequestOf(run: StoredRun, sequence: PlanControlJson[], overrides: JudgeOverrides = {}): TrackJudgeRequestJson {
    return { courseId: run.info.courseId, runName: run.info.name, sequence, offset: run.info.offset, passages: run.info.passages, passageWindow: null, ...overrides };
  }

  private async judgeWith(run: StoredRun, sequence: PlanControlJson[], overrides: JudgeOverrides = {}): Promise<TrackJudgmentAnswerJson> {
    const { runs, sources } = this.context;
    const [gpx, plan] = await Promise.all([runs.readTrack(run.id), runs.readPlan()]);
    const judgment = await judgeRun(sources, this.judgeRequestOf(run, sequence, overrides), gpx, plan);
    if (this.run?.id === run.id) this.decidedLegs = new Set(planLegsIn(plan).map((leg) => pairKey(leg.from, leg.to)));
    return judgment;
  }

  private async loadLegs(run: StoredRun, sequence: PlanControlJson[]): Promise<void> {
    const { sources } = this.context;
    const [candidates, judgment] = await Promise.all([candidatesFor(sources, { courseId: run.info.courseId, sequence }), this.judgeWith(run, sequence)]);
    if (this.run?.id !== run.id) return;
    this.proposal = null;
    this.fitCourse();
    if (candidates.kind === "problem") throw new AnswerProblem(candidates.problem);
    this.candidateLegs = candidates.legs;
    this.answeredMap = candidates.map;
    this.acceptJudgment(judgment);
  }

  private acceptJudgment(judgment: TrackJudgmentAnswerJson): void {
    if (judgment.kind === "problem") {
      this.judgment = null;
      throw new AnswerProblem(judgment.problem);
    }
    this.judgment = judgment;
    this.answeredMap = judgment.map;
  }

  private async rejudge(): Promise<void> {
    const run = this.run;
    const sequence = run && confirmedSequenceOf(run);
    if (!run || !sequence) return;
    const judgment = await this.judgeWith(run, sequence);
    if (this.run?.id === run.id) this.acceptJudgment(judgment);
  }

  private async savedRun(saving: Promise<StoredRun>): Promise<void> {
    const saved = await saving;
    this.listing = await this.context.runs.list();
    if (this.run?.id === saved.id) this.run = saved;
  }

  private endCorrections(): void {
    this.offsetEditing = null;
    this.passageEditing = null;
    this.selectedControl = null;
    this.press = null;
  }

  private hasPlannedLeg(): boolean {
    const sequence = this.run && confirmedSequenceOf(this.run);
    if (!sequence) return false;
    return sequence.some((control, index) => index > 0 && this.decidedLegs.has(pairKey(sequence[index - 1].code, control.code)));
  }

  private async startOffsetEditing(): Promise<void> {
    const run = this.run;
    const sequence = run && confirmedSequenceOf(run);
    if (!run || !sequence || !this.hasPlannedLeg()) return;
    const { runs, sources } = this.context;
    const [gpx, plan] = await Promise.all([runs.readTrack(run.id), runs.readPlan()]);
    const answer = await offsetTracksOf(sources, this.judgeRequestOf(run, sequence, { offset: null }), gpx, plan);
    if (this.run?.id !== run.id) return;
    if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
    if (!answer.legs.some((leg) => leg.track.length >= 2)) {
      this.problem = NO_OFFSET_TRACK_TEXT;
      return;
    }
    this.endCorrections();
    this.selectedLeg = null;
    this.choosing = false;
    this.editingShape = null;
    this.offsetEditing = { start: answer.alignment, metresPerMm: answer.metresPerMm, legs: answer.legs, dragMm: { x: 0, y: 0 } };
    this.fitCourse();
  }

  private shiftedTracks(editing: OffsetEditing): ShiftedTrack[] {
    const { x, y } = editing.dragMm;
    return editing.legs.filter((leg) => leg.track.length >= 2).map((leg) => ({ legKey: leg.legKey, points: leg.track.map((point) => ({ x: point.x + x, y: point.y + y })) }));
  }

  private grabsTrack(editing: OffsetEditing, at: MapPoint): boolean {
    const tolerance = HIT_TOLERANCE_PX / this.view.canvasView.pointsPerMm;
    return this.shiftedTracks(editing).some((track) => distanceToPolyline(at, track.points) <= tolerance);
  }

  private dragTrack(gesture: Extract<Gesture, { kind: "track" }>, current: MapPoint): void {
    const editing = this.offsetEditing;
    if (!editing) return;
    editing.dragMm = { x: editing.dragMm.x + current.x - gesture.grabbed.x, y: editing.dragMm.y + current.y - gesture.grabbed.y };
    gesture.grabbed = current;
  }

  private offsetNow(editing: OffsetEditing): RunOffset {
    return { rightM: editing.start.rightM + editing.dragMm.x * editing.metresPerMm, upM: editing.start.upM + editing.dragMm.y * editing.metresPerMm };
  }

  private async decideOffset(): Promise<void> {
    const editing = this.offsetEditing;
    const run = this.run;
    if (!editing || !run) return;
    await this.savedRun(this.context.runs.setOffset(run.id, this.offsetNow(editing)));
    this.offsetEditing = null;
    await this.rejudge();
  }

  private async automaticOffset(): Promise<void> {
    const run = this.run;
    if (!run || run.info.offset === null) return;
    await this.savedRun(this.context.runs.setOffset(run.id, null));
    this.offsetEditing = null;
    await this.rejudge();
  }

  private cancelOffset(): void {
    this.offsetEditing = null;
    this.press = null;
    this.render();
  }

  private async startPassageEditing(index: number): Promise<void> {
    const run = this.run;
    const sequence = run && confirmedSequenceOf(run);
    if (!run || !sequence) return;
    const answer = await this.judgeWith(run, sequence, { passageWindow: index });
    if (this.run?.id !== run.id) return;
    this.acceptJudgment(answer);
    if (answer.kind !== "judged" || !answer.passageWindow) return;
    const passage = answer.passages[index];
    const { legKeys } = answer.passageWindow;
    this.editingShape = null;
    this.press = null;
    this.passageEditing = { index, code: passage.code, at: passage.at, window: answer.passageWindow, legKeys };
    this.view.fit(rectAround([passage.at, ...answer.passageWindow.points.map((point) => point.at)]), NO_OBSTRUCTIONS);
    if (legKeys.some((legKey) => !run.info.trackSeenLegs.includes(legKey))) await this.savedRun(this.context.runs.addTrackSeenLegs(run.id, legKeys));
  }

  private pickPassage(editing: PassageEditing, at: MapPoint): void {
    let nearest = HIT_TOLERANCE_PX / this.view.canvasView.pointsPerMm;
    let time: string | null = null;
    for (const point of editing.window.points) {
      const distance = Math.hypot(point.at.x - at.x, point.at.y - at.y);
      if (distance <= nearest) {
        nearest = distance;
        time = point.time;
      }
    }
    if (time !== null) void this.work(() => this.savePassage(editing.index, time));
  }

  private async savePassage(index: number, time: string | null): Promise<void> {
    const run = this.run;
    if (!run) return;
    await this.savedRun(this.context.runs.setPassage(run.id, index, time));
    this.finishPassage();
    await this.rejudge();
  }

  private finishPassage(): void {
    this.passageEditing = null;
    this.press = null;
    if (this.selectedLeg !== null) this.fitLeg(this.selectedLeg);
    else this.fitCourse();
    this.render();
  }

  private passageAtOf(editing: PassageEditing): MapPoint | null {
    const time = this.judgment?.passages[editing.index]?.time;
    return editing.window.points.find((point) => point.time === time)?.at ?? null;
  }

  private selectControl(index: number): void {
    this.editingShape = null;
    this.press = null;
    this.selectedControl = index;
    this.render();
  }

  private controlAt(at: MapPoint): number | null {
    let nearest = LEG_HIT_TOLERANCE_PX / this.view.canvasView.pointsPerMm;
    let found: number | null = null;
    for (const passage of this.judgment?.passages ?? []) {
      const distance = Math.hypot(passage.at.x - at.x, passage.at.y - at.y);
      if (distance <= nearest) {
        nearest = distance;
        found = passage.index;
      }
    }
    return found;
  }

  private selectLeg(legKey: string): void {
    const planned = this.legRows().find((leg) => leg.legKey === legKey)?.planned ?? false;
    this.editingShape = null;
    this.endCorrections();
    this.selectedLeg = legKey;
    this.choosing = !planned;
    this.fitLeg(legKey);
    this.render();
  }

  private fitLeg(legKey: string): void {
    const candidate = this.candidateLegs?.find((leg) => leg.legKey === legKey);
    const judged = this.judgment?.legs.find((leg) => leg.legKey === legKey);
    const ends = candidate ? [candidate.fromAt, candidate.toAt] : judged ? [judged.fromAt, judged.toAt] : [];
    const planned = this.phase === "plan" && candidate ? (this.planLegOf(candidate.from, candidate.to)?.points ?? []) : [...(judged?.planLine ?? []), ...(judged?.track ?? [])];
    const lines = this.choosing ? (candidate?.candidates.flatMap((line) => line.points) ?? []) : planned;
    const points = [...ends, ...lines];
    if (points.length === 0) return;
    this.view.fit(rectAround(points), NO_OBSTRUCTIONS);
  }

  private trackSeenOf(leg: EditedLeg | CandidateLegJson): boolean {
    if (this.shownTracks.has(pairKey(leg.from, leg.to))) return true;
    if (this.phase === "plan") return false;
    if (this.run?.info.trackSeenLegs.includes(leg.legKey)) return true;
    return this.judgment?.legs.some((judged) => judged.legKey === leg.legKey && judged.planned && judged.track.length > 0) ?? false;
  }

  private editedLegOf(legKey: string): EditedLeg | null {
    const leg = this.candidateLegs?.find((candidate) => candidate.legKey === legKey) ?? this.judgment?.legs.find((judged) => judged.legKey === legKey);
    return leg ? { legKey: leg.legKey, from: leg.from, to: leg.to, fromAt: leg.fromAt, toAt: leg.toAt } : null;
  }

  private startEditing(editing: ShapeEditing): void {
    this.editingShape = editing;
    this.press = null;
    this.render();
  }

  private editCandidate(leg: CandidateLegJson, candidate: CandidateJson): void {
    const edited = this.editedLegOf(leg.legKey);
    if (!edited) return;
    void this.work(async () => this.startEditing(ShapeEditing.editing(edited, { kind: "candidate", candidate: candidate.kind, points: candidate.points }, fitPlanShape({ fromAt: edited.fromAt, toAt: edited.toAt, points: candidate.points }))));
  }

  private drawLine(legKey: string): void {
    const edited = this.editedLegOf(legKey);
    if (!edited) return;
    void this.work(async () => this.startEditing(ShapeEditing.drawing(edited)));
  }

  private editPlanLine(legKey: string): void {
    const edited = this.editedLegOf(legKey);
    if (!edited) return;
    void this.work(async () => {
      const plan = await this.context.runs.readPlan();
      if (this.selectedLeg !== legKey) return;
      this.startEditing(ShapeEditing.editing(edited, { kind: "plan" }, planShapeOfLeg(plan, { from: edited.from, to: edited.to, fromAt: edited.fromAt, toAt: edited.toAt })));
    });
  }

  private stopEditing(): void {
    this.editingShape = null;
    this.press = null;
    this.render();
  }

  private async decideLine(): Promise<void> {
    const editing = this.editingShape;
    if (!editing) return;
    const { leg } = editing;
    const writes = editing.start.kind !== "plan" || editing.changed;
    if (writes) await this.writeDecided(editing);
    const stillEditing = this.editingShape === editing;
    if (!stillEditing && !writes) return;
    if (stillEditing) {
      this.editingShape = null;
      this.choosing = false;
    }
    await this.reloadPlan();
    if (this.selectedLeg === leg.legKey) this.fitLeg(leg.legKey);
  }

  private async writeDecided(editing: ShapeEditing): Promise<void> {
    const { leg, start, changed, shape } = editing;
    const trackSeen = this.trackSeenOf(leg);
    const beforeRun = this.phase === "plan";
    await this.context.runs.updatePlan((current) => {
      const answer = decidePlanLeg(current, { from: leg.from, to: leg.to, start, changed, shape, trackSeen, beforeRun });
      if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
      return answer.planJson;
    });
  }

  private async choose(leg: CandidateLegJson, name: CandidateKindName, points: MapPoint[]): Promise<void> {
    const trackSeen = this.trackSeenOf(leg);
    const beforeRun = this.phase === "plan";
    await this.context.runs.updatePlan((current) => {
      const answer = beforeRun
        ? decidePlanLeg(current, { from: leg.from, to: leg.to, start: { kind: "candidate", candidate: name, points }, changed: false, shape: null, trackSeen, beforeRun })
        : choosePlanCandidate(current, { from: leg.from, to: leg.to, candidate: name, points, trackSeen });
      if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
      return answer.planJson;
    });
    if (this.selectedLeg === leg.legKey) this.choosing = false;
    await this.reloadPlan();
    if (this.selectedLeg === leg.legKey) this.fitLeg(leg.legKey);
  }

  private get phase(): Phase {
    if (this.planning !== null) return "plan";
    if (!this.run) return "noRun";
    if (this.reviewing) return "sequence";
    return confirmedSequenceOf(this.run) === null ? "sequence" : "legs";
  }

  private scene(): AnalysisScene {
    if (this.phase === "sequence" && this.proposal) return { kind: "proposal", controls: this.proposal, kept: this.kept };
    if (this.phase !== "legs" && this.phase !== "plan") return { kind: "empty" };
    if (this.offsetEditing) return { kind: "offset", tracks: this.shiftedTracks(this.offsetEditing) };
    const passage = this.passageEditing;
    if (passage) return { kind: "passage", legKeys: passage.legKeys, points: passage.window.points.map((point) => point.at), controlAt: passage.at, passageAt: this.passageAtOf(passage) };
    const editing = this.editingShape;
    if (editing) return { kind: "shape", fromAt: editing.leg.fromAt, toAt: editing.leg.toAt, shaped: editing.shaped, selectedBend: editing.selectedBend };
    const candidateLeg = this.candidateLegs?.find((leg) => leg.legKey === this.selectedLeg);
    if (this.selectedLeg !== null && this.choosing) return candidateLeg ? { kind: "candidates", leg: candidateLeg } : { kind: "empty" };
    if (this.phase === "plan") return { kind: "planned", lines: this.plannedLines(), selected: this.selectedLeg };
    if (!this.judgment) return { kind: "empty" };
    const control = this.selectedLeg === null && this.selectedControl !== null ? (this.judgment.passages[this.selectedControl]?.at ?? null) : null;
    return { kind: "judged", legs: this.judgment.legs, mistakes: this.judgment.mistakes, selected: this.selectedLeg, control };
  }

  render(): void {
    const { root, status, runProblem } = elements;
    root.dataset.phase = this.phase;
    root.dataset.busy = String(this.busy > 0);
    root.dataset.editing = this.offsetEditing ? "offset" : this.passageEditing ? "passage" : (this.editingShape?.mode ?? "");
    status.hidden = this.busy === 0;
    status.textContent = this.busy > 0 ? "計算しています…" : "";
    runProblem.textContent = this.problem ?? "";
    this.renderNotices();
    this.renderRuns();
    this.renderPlanning();
    this.renderSequence();
    this.renderLegs();
    this.requestFrame();
  }

  private renderNotices(): void {
    const { overview, sources } = this.context;
    const warnings = [overview.georeferenceNotice, overview.courseNotice];
    const mapNotices = [overview.mapNotice, sources.map.kind === "missing" ? (overview.mapUnderlay?.missingNotice ?? null) : null, this.answeredMap?.notice ?? null];
    const shown = [...new Set([...warnings, ...mapNotices].filter((text): text is string => text !== null))];
    const items = shown.map((text) => {
      const item = textElement("li", text);
      item.dataset.testid = "analysis-notice";
      item.dataset.kind = warnings.includes(text) ? "warning" : "notice";
      return item;
    });
    const contour = textElement("li", overview.contourNotice);
    contour.dataset.testid = "contour-notice";
    elements.notices.replaceChildren(...items, contour);
  }

  private renderRuns(): void {
    const { runPicker, runPickerLabel, runsNote, addRun } = elements;
    const { overview } = this.context;
    addRun.hidden = !overview.canAddRuns;
    runPickerLabel.hidden = this.listing.runs.length === 0;
    const courseName = (id: string) => overview.courses.find((course) => course.id === id)?.name ?? id;
    const options = this.listing.runs.map((run) => Object.assign(document.createElement("option"), { value: run.id, textContent: `${run.info.name}（${courseName(run.info.courseId)}）` }));
    if (options.length !== runPicker.options.length || options.some((option, index) => runPicker.options[index].value !== option.value)) runPicker.replaceChildren(...options);
    runPicker.value = this.run?.id ?? "";
    const notes: string[] = [];
    if (this.listing.runs.length === 0 && this.listing.unreadable.length === 0) notes.push("まだ走りがありません。");
    if (this.listing.unreadable.length > 0) notes.push(`読めない走りが ${this.listing.unreadable.length} 本あります。`);
    runsNote.textContent = notes.join("");
  }

  private renderPlanning(): void {
    const { planStart, startPlan, planState, planMessage } = elements;
    const { overview } = this.context;
    planStart.hidden = !overview.canAddRuns;
    startPlan.disabled = this.busy > 0;
    const courseName = overview.courses.find((course) => course.id === this.planning)?.name ?? this.planning;
    planState.hidden = this.planning === null;
    planState.textContent = this.planning === null ? "" : `${courseName} の走る前のプランを作っています。区間を押して、候補を選ぶか直すか自分で描いてください。決めた線は走る前のプランとして残り、走りを開くと判定に使います。`;
    planMessage.textContent = this.planMessage?.text ?? "";
    planMessage.dataset.kind = this.planMessage?.kind ?? "";
  }

  private renderSequence(): void {
    const { sequenceReview, sequenceList, confirmSequence } = elements;
    const proposal = this.phase === "sequence" ? this.proposal : null;
    sequenceReview.hidden = proposal === null;
    if (proposal !== this.listedProposal) {
      this.listedProposal = proposal;
      sequenceList.replaceChildren(...(proposal ?? []).map((control, index) => this.sequenceRow(control, index)));
    }
    confirmSequence.disabled = this.busy > 0 || this.keptSequence().length < 2;
    elements.cancelReview.hidden = !this.reviewing;
  }

  private sequenceRow(control: ProposedControlJson, index: number): HTMLLIElement {
    const row = document.createElement("li");
    row.dataset.testid = "sequence-row";
    row.dataset.code = control.code;
    row.dataset.how = control.how;
    if (control.elapsedS !== null) row.dataset.elapsedS = String(control.elapsedS);
    row.dataset.kept = String(this.kept[index]);
    const keep = document.createElement("input");
    keep.type = "checkbox";
    keep.checked = this.kept[index];
    keep.dataset.testid = "sequence-keep";
    keep.setAttribute("aria-label", `${control.code} を並びに残す`);
    keep.addEventListener("change", () => {
      this.kept[index] = keep.checked;
      row.dataset.kept = String(keep.checked);
      elements.confirmSequence.disabled = this.busy > 0 || this.keptSequence().length < 2;
      this.requestFrame();
    });
    const how = control.maybe ? `${control.howLabel}（かもしれない所）` : control.howLabel;
    row.append(keep, textElement("span", control.code, "code"), textElement("span", how, "how"), textElement("span", elapsedText(control.elapsedS)));
    return row;
  }

  private legRows(): LegRow[] {
    const rows = this.orderedLegRows();
    return isChained(rows) ? rows : rows.map((row) => ({ ...row, order: null }));
  }

  private orderedLegRows(): LegRow[] {
    const judgment = this.judgment;
    if (judgment) {
      return judgment.legs.map((leg, index) => ({
        ...leg,
        order: index + 1,
        fromPassage: passageStateOf(judgment.passages[index]),
        toPassage: passageStateOf(judgment.passages[index + 1]),
      }));
    }
    return (this.candidateLegs ?? []).map((leg, index) => {
      const planned = this.phase === "plan" ? this.planLegOf(leg.from, leg.to) : undefined;
      return {
        legKey: leg.legKey,
        order: index + 1,
        from: leg.from,
        to: leg.to,
        fromAt: leg.fromAt,
        toAt: leg.toAt,
        timeS: null,
        planned: planned !== undefined,
        lineLabel: planned?.lineLabel ?? null,
        when: planned?.when ?? null,
        whenLabel: planned?.whenLabel ?? null,
        fromPassage: null,
        toPassage: null,
      };
    });
  }

  private mapLabels(): MapLabel[] {
    if (this.phase === "sequence") {
      const kept = (this.proposal ?? []).filter((_, index) => this.kept[index]);
      return kept.map((control, order) => ({ text: controlLabel(order, kept.length - 1, control.code), at: control.at }));
    }
    if (this.phase !== "legs" && this.phase !== "plan") return [];
    const legs = this.legRows();
    if (legs.length === 0) return [];
    if (legs[0].order === null) return codeLabels(legs);
    const controls = [{ code: legs[0].from, at: legs[0].fromAt }, ...legs.map((leg) => ({ code: leg.to, at: leg.toAt }))];
    return controls.map((control, order) => ({ text: controlLabel(order, controls.length - 1, control.code), at: control.at }));
  }

  private legAt(at: MapPoint): string | null {
    let nearest = LEG_HIT_TOLERANCE_PX / this.view.canvasView.pointsPerMm;
    let found: string | null = null;
    for (const leg of this.legRows()) {
      const distance = distanceToSegment(at, leg.fromAt, leg.toAt);
      if (distance <= nearest) {
        nearest = distance;
        found = leg.legKey;
      }
    }
    return found;
  }

  private pickLeg(at: MapPoint): void {
    if (this.phase !== "legs" && this.phase !== "plan") return;
    if (this.selectedLeg !== null || this.selectedControl !== null) return;
    const control = this.phase === "legs" ? this.controlAt(at) : null;
    if (control !== null) return this.selectControl(control);
    const legKey = this.legAt(at);
    if (legKey !== null) this.selectLeg(legKey);
  }

  private showOverview(): void {
    this.editingShape = null;
    this.endCorrections();
    this.selectedLeg = null;
    this.choosing = false;
    this.fitCourse();
    this.render();
  }

  private renderLegs(): void {
    const { legs, legOverview, legList, legDetail } = elements;
    legs.hidden = this.phase !== "legs" && this.phase !== "plan";
    const rows = legs.hidden ? [] : this.legRows();
    const selected = rows.find((leg) => leg.legKey === this.selectedLeg);
    const correcting = this.offsetEditing !== null || this.passageEditing !== null || (selected === undefined && this.selectedControl !== null);
    legOverview.hidden = legs.hidden || selected !== undefined || correcting;
    legDetail.hidden = legs.hidden || selected === undefined || correcting;
    elements.correction.hidden = legs.hidden || !correcting;
    if (legOverview.hidden) legList.replaceChildren();
    else this.renderOverview(rows);
    if (selected && !correcting) this.renderLegDetail(selected);
    else legDetail.replaceChildren();
    if (correcting && !legs.hidden) this.renderCorrection(rows);
    else elements.correction.replaceChildren();
  }

  private renderOffsetState(): void {
    const { offsetRow, offsetState, editOffset, offsetNote, reviewSequence } = elements;
    const shown = this.phase === "legs";
    const judgment = this.judgment;
    const stored = this.run?.info.offset ?? null;
    offsetRow.hidden = !shown;
    reviewSequence.hidden = !shown;
    reviewSequence.disabled = this.busy > 0;
    offsetState.textContent = judgment ? offsetText(judgment.alignment.source, judgment.alignment.rightM, judgment.alignment.upM) : stored ? offsetText("manual", stored.rightM, stored.upM) : OFFSET_UNKNOWN_TEXT;
    const planned = this.hasPlannedLeg();
    editOffset.disabled = this.busy > 0 || !planned;
    elements.resetOffset.hidden = !shown || judgment !== null || stored === null;
    elements.resetOffset.disabled = this.busy > 0;
    offsetNote.hidden = !shown || planned;
  }

  private renderCorrection(rows: LegRow[]): void {
    const { correction } = elements;
    if (this.offsetEditing) correction.replaceChildren(...this.offsetParts(this.offsetEditing));
    else if (this.passageEditing) correction.replaceChildren(...this.passageEditingParts(this.passageEditing));
    else if (this.selectedControl !== null) correction.replaceChildren(...this.controlParts(this.selectedControl, rows));
    else correction.replaceChildren();
  }

  private offsetParts(editing: OffsetEditing): HTMLElement[] {
    const now = this.offsetNow(editing);
    const current = textElement("p", `今のずれ: ${offsetAmountText(now.rightM, now.upM)}`, "note");
    current.dataset.testid = "offset-current";
    const decide = button("decide-offset", "決める", () => void this.work(() => this.decideOffset()));
    decide.disabled = this.busy > 0;
    const automatic = button("automatic-offset", "自動に戻す", () => void this.work(() => this.automaticOffset()));
    automatic.disabled = this.busy > 0 || this.run?.info.offset == null;
    const actions = document.createElement("div");
    actions.className = "names";
    actions.append(decide, automatic, button("cancel-offset", "やめる", () => this.cancelOffset()));
    const start = editing.start.source === "none" ? "自動で推定できなかったので 0 m から始めます。" : "自動の値から始めます。";
    return [
      textElement("h3", "ずれを直す"),
      textElement("p", `線を決めた区間の軌跡だけを描きます。軌跡をドラッグすると軌跡全体が動きます。軌跡の外をドラッグすると地図が動きます。${start}`, "note"),
      current,
      actions,
    ];
  }

  private passageEditingParts(editing: PassageEditing): HTMLElement[] {
    const state = passageStateOf(this.judgment?.passages[editing.index]);
    const status = textElement("p", state ? passageText(editing.code, state) : "", "note");
    status.dataset.testid = "passage-state";
    const automatic = button("automatic-passage", "自動に戻す", () => void this.work(() => this.savePassage(editing.index, null)));
    automatic.disabled = this.busy > 0 || !(this.run?.info.passages.some((passage) => passage.index === editing.index) ?? false);
    const actions = document.createElement("div");
    actions.className = "names";
    actions.append(automatic, button("cancel-passage", "やめる", () => this.finishPassage()));
    return [
      textElement("h3", `${editing.code} の通過を直す`),
      textElement("p", "軌跡の上を押すと、押した所にいちばん近い軌跡の点の時刻を通過にします。ドラッグすると地図が動きます。", "note"),
      status,
      actions,
    ];
  }

  private controlParts(index: number, rows: LegRow[]): HTMLElement[] {
    const passage = this.judgment?.passages[index];
    if (!passage) return [button("back-to-overview", "全体へ戻る", () => this.showOverview())];
    const heading = textElement("h2", `${passage.code} の通過`);
    heading.dataset.testid = "control-heading";
    const state = passageStateOf(passage);
    const status = textElement("p", state ? passageText(passage.code, state) : "", "note");
    status.dataset.testid = "passage-state";
    return [button("back-to-overview", "全体へ戻る", () => this.showOverview()), heading, status, ...this.passageEditButton(index, passage.code, rows)];
  }

  private passageEditButton(index: number, code: string, rows: LegRow[]): HTMLElement[] {
    const shown = new Set(this.judgment?.passages[index]?.windowLegKeys ?? []);
    const names = (side: LegRow[]) => side.filter((leg) => shown.has(leg.legKey)).map((leg) => legName(leg.order, leg.from, leg.to));
    const notice = textElement("p", passageNotice(names(rows.slice(0, index)), names(rows.slice(index))), "note");
    notice.dataset.testid = "passage-notice";
    notice.dataset.index = String(index);
    const edit = button("edit-passage", `${code} の通過を直す`, () => void this.work(() => this.startPassageEditing(index)));
    edit.dataset.index = String(index);
    edit.disabled = this.busy > 0;
    return [notice, edit];
  }

  private renderOverview(rows: LegRow[]): void {
    const { totalTime, legList, planWarnings } = elements;
    const judgment = this.phase === "legs" ? this.judgment : null;
    totalTime.hidden = judgment?.totalS == null;
    totalTime.textContent = judgment?.totalS != null ? `全体のタイム ${elapsedText(judgment.totalS)}` : "";
    this.renderOffsetState();
    this.renderUntimed(judgment);
    legList.replaceChildren(...rows.map((leg) => this.legRow(leg)));
    planWarnings.replaceChildren(...(judgment?.warnings.map((text) => textElement("li", text)) ?? []));
  }

  private renderUntimed(judgment: Judged | null): void {
    const { untimedNotice, passageList } = elements;
    const untimed = judgment !== null && judgment.legs.every((leg) => leg.timeS === null);
    untimedNotice.hidden = !untimed;
    passageList.hidden = !untimed;
    passageList.replaceChildren(...(untimed ? judgment.passages.map((passage) => this.passageRow(passage)) : []));
  }

  private passageRow(passage: PassageJson): HTMLButtonElement {
    const state = passageStateOf(passage) ?? "missing";
    const row = button("passage-row", passageText(passage.code, state), () => this.selectControl(passage.index));
    row.className = "leg-row";
    row.dataset.index = String(passage.index);
    row.dataset.state = state;
    row.disabled = this.busy > 0;
    return row;
  }

  private legRow(leg: LegRow): HTMLButtonElement {
    const row = button("leg-row", "", () => this.selectLeg(leg.legKey));
    row.className = "leg-row";
    row.dataset.legKey = leg.legKey;
    row.dataset.order = leg.order === null ? "" : String(leg.order);
    row.dataset.planned = String(leg.planned);
    row.dataset.when = leg.when ?? "";
    row.dataset.timeS = leg.timeS === null ? "" : String(leg.timeS);
    row.dataset.fromPassage = leg.fromPassage ?? "";
    row.dataset.toPassage = leg.toPassage ?? "";
    row.append(textElement("span", legName(leg.order, leg.from, leg.to), "key"));
    if (this.phase === "legs") row.append(textElement("span", legTimeText(leg.timeS, [leg.fromPassage, leg.toPassage]), "time"));
    row.append(textElement("span", leg.planned ? "線を決めた" : "線はまだ", "state"));
    for (const [code, state] of [[leg.from, leg.fromPassage], [leg.to, leg.toPassage]] as const) {
      if (state === null || state === "detected") continue;
      const mark = textElement("span", passageText(code, state), "passage-mark");
      mark.dataset.testid = "passage-mark";
      mark.dataset.state = state;
      row.append(mark);
    }
    return row;
  }

  private legHeading(selected: LegRow): HTMLElement[] {
    const back = button("back-to-overview", "全体へ戻る", () => this.showOverview());
    const heading = textElement("h2", legName(selected.order, selected.from, selected.to));
    heading.dataset.testid = "leg-heading";
    if (this.phase !== "legs") return [back, heading];
    const time = textElement("p", `区間タイム ${legTimeText(selected.timeS, [selected.fromPassage, selected.toPassage])}`, "note");
    time.dataset.testid = "leg-time";
    return [back, heading, time];
  }

  private legPassageParts(selected: LegRow): HTMLElement[] {
    if (this.phase !== "legs" || !this.judgment || selected.order === null) return [];
    const rows = this.legRows();
    const fromIndex = selected.order - 1;
    return [...this.passageEditButton(fromIndex, selected.from, rows), ...this.passageEditButton(fromIndex + 1, selected.to, rows)];
  }

  private renderLegDetail(selected: LegRow): void {
    const { legDetail } = elements;
    const parts = this.legHeading(selected);
    const editing = this.editingShape;
    if (editing && editing.leg.legKey === selected.legKey) {
      legDetail.replaceChildren(...parts, ...this.editingParts(editing));
      return;
    }
    if (!this.choosing) {
      const when = selected.whenLabel ? `（${selected.whenLabel}に決めた）` : "";
      const editLine = button("edit-plan-line", "線を直す", () => this.editPlanLine(selected.legKey));
      editLine.disabled = this.busy > 0;
      const actions = document.createElement("div");
      actions.className = "names";
      actions.append(editLine, button("rechoose", "選び直す", () => this.startChoosing()));
      parts.push(textElement("p", `決めた線: ${selected.lineLabel ?? "—"}${when}`, "note"), actions);
      if (this.phase === "legs") parts.push(...this.mistakeParts(selected));
      parts.push(...this.legPassageParts(selected));
      legDetail.replaceChildren(...parts);
      return;
    }
    parts.push(textElement("h3", "候補のルート"));
    const candidateLeg = this.candidateLegs?.find((leg) => leg.legKey === selected.legKey);
    if (!candidateLeg || candidateLeg.candidates.length === 0) parts.push(textElement("p", "この区間には候補のルートを出せません。", "note"));
    else parts.push(...candidateLeg.candidates.map((candidate, index) => this.candidateBox(candidateLeg, candidate, index)));
    const draw = button("draw-line", "自分で描く", () => this.drawLine(selected.legKey));
    draw.disabled = this.busy > 0;
    parts.push(draw);
    if (selected.planned) parts.push(button("cancel-choosing", "やめる", () => this.stopChoosing()));
    parts.push(...this.legPassageParts(selected));
    legDetail.replaceChildren(...parts);
  }

  private mistakeParts(selected: LegRow): HTMLElement[] {
    const mistakes = this.judgment?.mistakes.filter((mistake) => mistake.legKey === selected.legKey) ?? [];
    const heading = textElement("h3", "実行のミス");
    return [
      heading,
      ...MISTAKE_GROUPS.map(([kind, label]) => {
        const group = document.createElement("div");
        group.className = "mistake-group";
        group.dataset.testid = "mistake-group";
        group.dataset.kind = kind;
        const rows = mistakes.filter((mistake) => mistake.kind === kind);
        group.append(textElement("h4", label));
        if (rows.length === 0) {
          const none = textElement("p", "なし", "note");
          none.dataset.testid = "mistake-none";
          group.append(none);
          return group;
        }
        const table = document.createElement("table");
        const head = document.createElement("tr");
        head.append(...["区間", "種類", "中身", "区間の中の秒"].map((text) => textElement("th", text)));
        const body = document.createElement("tbody");
        body.append(...rows.map((mistake) => this.mistakeRow(selected, mistake)));
        const thead = document.createElement("thead");
        thead.append(head);
        table.append(thead, body);
        group.append(table);
        return group;
      }),
    ];
  }

  private mistakeRow(leg: LegRow, mistake: MistakeJson): HTMLTableRowElement {
    const row = document.createElement("tr");
    row.dataset.testid = "mistake-row";
    row.dataset.legKey = mistake.legKey;
    row.dataset.kind = mistake.kind;
    row.dataset.detail = mistake.detail ?? "";
    row.dataset.fromS = String(mistake.fromS);
    row.dataset.toS = String(mistake.toS);
    row.append(
      textElement("td", legName(leg.order, leg.from, leg.to)),
      textElement("td", mistake.kindLabel),
      textElement("td", mistake.detailLabel ?? "—"),
      textElement("td", secondsRangeText(mistake.fromS, mistake.toS), "number"),
    );
    return row;
  }

  private editingParts(editing: ShapeEditing): HTMLElement[] {
    const drawing = editing.mode === "draw";
    const heading = textElement("h3", drawing ? "線を描く" : "線を直す");
    const note = drawing
      ? "地図を押すと点を置きます。ドラッグすると地図が動きます。置いた点を押して選べます。"
      : "曲げ点・方向線の端・線をドラッグして直します。曲げ点を押して選べます。";
    const decide = button("decide-line", "決める", () => void this.work(() => this.decideLine()));
    decide.disabled = this.busy > 0;
    const actions = document.createElement("div");
    actions.className = "names";
    actions.append(decide, button("cancel-line", "やめる", () => this.stopEditing()));
    if (drawing) {
      const undo = button("undo-point", "1 つ戻す", () => {
        editing.undo();
        this.render();
      });
      undo.disabled = editing.placedCount === 0;
      actions.append(undo);
    }
    const smooth = editing.selectedSmooth;
    if (smooth !== null) {
      const toggle = button("toggle-smooth", smooth ? "角" : "なめらか", () => {
        if (editing.toggleSelected()) this.render();
      });
      toggle.dataset.smooth = String(smooth);
      actions.append(
        button("remove-bend", "消す", () => {
          if (editing.removeSelected()) this.render();
        }),
        toggle,
      );
    }
    return [heading, textElement("p", note, "note"), actions];
  }

  private candidateBox(leg: CandidateLegJson, candidate: CandidateJson, index: number): HTMLElement {
    const box = document.createElement("div");
    box.className = "candidate";
    box.dataset.testid = "candidate";
    box.dataset.kind = candidate.kind;
    box.dataset.sameAs = candidate.sameAs.join(" ");
    const title = document.createElement("div");
    const swatch = textElement("span", "", "swatch");
    swatch.style.background = cssColorOf(CANDIDATE_COLORS[index % CANDIDATE_COLORS.length]);
    const same = candidate.sameAsLabels.length > 0 ? `（${candidate.sameAsLabels.join("・")}と同じ線）` : "";
    title.append(swatch, textElement("strong", candidate.label), document.createTextNode(same));
    const facts = textElement("div", `距離 ${metresText(candidate.distanceM)}・平地に直して ${metresText(candidate.equivalentM)}`, "note");
    const names = document.createElement("div");
    names.className = "names";
    const choices: [CandidateKindName, string][] = [[candidate.kind, candidate.label], ...candidate.sameAs.map((kind, at): [CandidateKindName, string] => [kind, candidate.sameAsLabels[at] ?? kind])];
    for (const [kind, label] of choices) {
      const choice = button("candidate-choose", choices.length === 1 ? "そのまま選ぶ" : `そのまま選ぶ（${label}）`, () => void this.work(() => this.choose(leg, kind, candidate.points)));
      choice.dataset.kind = kind;
      choice.disabled = this.busy > 0;
      names.append(choice);
    }
    const edit = button("candidate-edit", "直す", () => this.editCandidate(leg, candidate));
    edit.dataset.kind = candidate.kind;
    edit.disabled = this.busy > 0;
    names.append(edit);
    box.append(title, facts, names);
    return box;
  }

  private startChoosing(): void {
    if (!this.selectedLeg) return;
    this.choosing = true;
    this.fitLeg(this.selectedLeg);
    this.render();
  }

  private stopChoosing(): void {
    if (!this.selectedLeg) return;
    this.choosing = false;
    this.fitLeg(this.selectedLeg);
    this.render();
  }

  screenPointOf(point: MapPoint): MapPoint {
    return screenPoint(this.view.canvasView, point);
  }

  requestFrame(): void {
    if (this.frameRequested) return;
    this.frameRequested = true;
    requestAnimationFrame(() => {
      this.frameRequested = false;
      this.drawing = this.drawing.then(() => this.drawFrame());
    });
  }

  private async drawFrame(): Promise<void> {
    const { mapCanvas, overlayCanvas } = elements;
    const { renderer, session } = this.context;
    const view = this.view.canvasView;
    if (view.cssWidth <= 0 || view.cssHeight <= 0) return;
    const ratio = window.devicePixelRatio;
    const backing = backingSize(view, ratio);
    for (const canvas of [mapCanvas, overlayCanvas]) {
      if (canvas.width !== backing.width || canvas.height !== backing.height) {
        canvas.width = backing.width;
        canvas.height = backing.height;
      }
    }
    renderer.draw(session, { centre: view.centre, pixelsPerMm: backing.pixelsPerMm, width: backing.width, height: backing.height }, null);
    const mapItems = await renderer.overlayItems(session, view, null).catch(() => []);
    const analysis = analysisOverlay(this.scene());
    const items = [...mapItems, ...analysis.items];
    const labels = this.mapLabels();
    const context = overlayCanvas.getContext("2d")!;
    paintOverlay(context, view, ratio, items);
    paintLabels(context, view, ratio, labels);
    this.overlayKinds = items.map((item) => item.kind);
    this.labels = labels.map((label) => label.text);
    this.trackLegs = analysis.trackLegs;
    for (const legKey of analysis.trackLegs) {
      const leg = this.judgment?.legs.find((judged) => judged.legKey === legKey);
      if (leg) this.shownTracks.add(pairKey(leg.from, leg.to));
    }
    document.body.dataset.frames = String(Number(document.body.dataset.frames ?? "0") + 1);
  }
}
