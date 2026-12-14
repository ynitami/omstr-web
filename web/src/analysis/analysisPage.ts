import type { CanvasSession } from "../pkg/omstr_wasm.js";
import { backingSize, screenPoint, type MapPoint } from "../canvas/coordinates";
import type { MapRenderer } from "../canvas/mapRenderer";
import { MapView, type MapRect } from "../canvas/mapView";
import { paintOverlay } from "../canvas/overlayPainter";
import { HeavyTaskError } from "../heavy/runInWorker";
import { STORAGE_MESSAGES } from "../storage/messages";
import type { ProjectSession } from "../storage/projectSession";
import { runNameOf, type ProjectRuns, type RunId, type RunListing, type StoredRun } from "../storage/runStore";
import { StorageProblem } from "../storage/storageProblem";
import { analysisOverlay, CANDIDATE_COLORS, cssColorOf, type AnalysisScene } from "./analysisOverlay";
import { elements } from "./analysisElements";
import { delayText, elapsedText, legName, metresText, secondsText } from "./analysisText";
import { choosePlanCandidate, confirmedSequenceOf, storedSequenceOf } from "./trackAnswers";
import type {
  CandidateKindName,
  CandidateLegJson,
  JudgedLegJson,
  PlanControlJson,
  ProposedControlJson,
  TrackJudgmentAnswerJson,
  TrackMapJson,
  TrackOverviewJson,
  TrackProblemJson,
} from "./trackTypes";
import { candidatesFor, judgeRun, proposeSequence, type TrackSources } from "./trackWork";

export type AnalysisContext = {
  project: ProjectSession;
  runs: ProjectRuns;
  overview: TrackOverviewJson;
  sources: TrackSources;
  renderer: MapRenderer;
  session: CanvasSession;
};

type Judged = Extract<TrackJudgmentAnswerJson, { kind: "judged" }>;
type Phase = "noRun" | "sequence" | "legs";
type LegRow = { legKey: string; from: string; to: string; timeS: number | null; planned: boolean; candidateLabel: string | null };

const WHEEL_ZOOM = 1 / 400;
const LEG_MARGIN = 0.25;
const LEG_MINIMUM_SPAN_MM = 20;
const NO_OBSTRUCTIONS = { left: 0, right: 0, top: 0, bottom: 0 };

class AnswerProblem extends Error {
  constructor(readonly problem: TrackProblemJson) {
    super(problem.text);
  }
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

function numberCell(text: string): HTMLTableCellElement {
  return textElement("td", text, "number");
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
  private dragFrom: { x: number; y: number } | null = null;

  constructor(private readonly context: AnalysisContext) {}

  get candidates(): CandidateLegJson[] | null {
    return this.candidateLegs;
  }

  get judged(): Judged | null {
    return this.judgment;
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
    const { runGpx, runPicker, confirmSequence, mapCanvas } = elements;
    runGpx.addEventListener("change", () => {
      const file = runGpx.files?.[0];
      if (file) void this.addRun(file);
    });
    runPicker.addEventListener("change", () => {
      const run = this.listing.runs.find((candidate) => candidate.id === runPicker.value);
      if (run) void this.work(() => this.openRun(run));
    });
    confirmSequence.addEventListener("click", () => void this.work(() => this.confirmSequence()));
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
      this.dragFrom = { x: event.clientX, y: event.clientY };
      mapCanvas.setPointerCapture(event.pointerId);
    });
    mapCanvas.addEventListener("pointermove", (event) => {
      if (!this.dragFrom) return;
      this.view.panByScreen(event.clientX - this.dragFrom.x, event.clientY - this.dragFrom.y);
      this.dragFrom = { x: event.clientX, y: event.clientY };
      this.requestFrame();
    });
    const endDrag = () => {
      this.dragFrom = null;
    };
    mapCanvas.addEventListener("pointerup", endDrag);
    mapCanvas.addEventListener("pointercancel", endDrag);
  }

  private fillCourses(): void {
    const { runCourse } = elements;
    runCourse.replaceChildren(...this.context.overview.courses.map(({ id, name }) => Object.assign(document.createElement("option"), { value: id, textContent: name })));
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
    const answer = await proposeSequence(this.context.sources, { courseId: run.info.courseId, runName: run.info.name }, gpx);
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
      const answer = await proposeSequence(this.context.sources, { courseId, runName: name }, gpx);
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
    await this.loadLegs(confirmed, sequence);
  }

  private async loadLegs(run: StoredRun, sequence: PlanControlJson[]): Promise<void> {
    const { runs, sources } = this.context;
    const [gpx, plan] = await Promise.all([runs.readTrack(run.id), runs.readPlan()]);
    const [candidates, judgment] = await Promise.all([
      candidatesFor(sources, { courseId: run.info.courseId, sequence }),
      judgeRun(sources, { courseId: run.info.courseId, runName: run.info.name, sequence }, gpx, plan),
    ]);
    if (this.run?.id !== run.id) return;
    this.proposal = null;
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
    const { runs, sources } = this.context;
    const [gpx, plan] = await Promise.all([runs.readTrack(run.id), runs.readPlan()]);
    const judgment = await judgeRun(sources, { courseId: run.info.courseId, runName: run.info.name, sequence }, gpx, plan);
    if (this.run?.id === run.id) this.acceptJudgment(judgment);
  }

  private selectLeg(legKey: string): void {
    const planned = this.judgment?.legs.find((leg) => leg.legKey === legKey)?.planned ?? false;
    this.selectedLeg = legKey;
    this.choosing = !planned;
    this.fitLeg(legKey);
    this.render();
  }

  private fitLeg(legKey: string): void {
    const candidate = this.candidateLegs?.find((leg) => leg.legKey === legKey);
    const judged = this.judgment?.legs.find((leg) => leg.legKey === legKey);
    const ends = candidate ? [candidate.fromAt, candidate.toAt] : judged ? [judged.fromAt, judged.toAt] : [];
    const lines = this.choosing ? (candidate?.candidates.flatMap((line) => line.points) ?? []) : [...(judged?.planLine ?? []), ...(judged?.track ?? [])];
    const points = [...ends, ...lines];
    if (points.length === 0) return;
    this.view.fit(rectAround(points), NO_OBSTRUCTIONS);
  }

  private async choose(leg: CandidateLegJson, name: CandidateKindName, points: MapPoint[]): Promise<void> {
    const trackSeen = this.shownTracks.has(leg.legKey) || (this.judgment?.legs.some((judged) => judged.legKey === leg.legKey && judged.planned && judged.track.length > 0) ?? false);
    await this.context.runs.updatePlan((current) => {
      const answer = choosePlanCandidate(current, { from: leg.from, to: leg.to, candidate: name, points, trackSeen });
      if (answer.kind === "problem") throw new AnswerProblem(answer.problem);
      return answer.planJson;
    });
    this.choosing = false;
    await this.rejudge();
    this.fitLeg(leg.legKey);
  }

  private get phase(): Phase {
    if (!this.run) return "noRun";
    return confirmedSequenceOf(this.run) === null ? "sequence" : "legs";
  }

  private scene(): AnalysisScene {
    if (this.phase === "sequence" && this.proposal) return { kind: "proposal", controls: this.proposal, kept: this.kept };
    if (this.phase !== "legs") return { kind: "empty" };
    const candidateLeg = this.candidateLegs?.find((leg) => leg.legKey === this.selectedLeg);
    if (this.selectedLeg !== null && this.choosing) return candidateLeg ? { kind: "candidates", leg: candidateLeg } : { kind: "empty" };
    if (!this.judgment) return { kind: "empty" };
    return { kind: "judged", legs: this.judgment.legs, mistakes: this.judgment.mistakes, selected: this.selectedLeg };
  }

  render(): void {
    const { root, status, runProblem } = elements;
    root.dataset.phase = this.phase;
    root.dataset.busy = String(this.busy > 0);
    status.hidden = this.busy === 0;
    status.textContent = this.busy > 0 ? "計算しています…" : "";
    runProblem.textContent = this.problem ?? "";
    this.renderNotices();
    this.renderRuns();
    this.renderSequence();
    this.renderLegs();
    this.renderResults();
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

  private renderSequence(): void {
    const { sequenceReview, sequenceList, confirmSequence } = elements;
    const proposal = this.phase === "sequence" ? this.proposal : null;
    sequenceReview.hidden = proposal === null;
    if (proposal !== this.listedProposal) {
      this.listedProposal = proposal;
      sequenceList.replaceChildren(...(proposal ?? []).map((control, index) => this.sequenceRow(control, index)));
    }
    confirmSequence.disabled = this.busy > 0 || this.keptSequence().length < 2;
  }

  private sequenceRow(control: ProposedControlJson, index: number): HTMLLIElement {
    const row = document.createElement("li");
    row.dataset.testid = "sequence-row";
    row.dataset.code = control.code;
    row.dataset.how = control.how;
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
    if (this.judgment) return this.judgment.legs;
    return (this.candidateLegs ?? []).map((leg) => ({ legKey: leg.legKey, from: leg.from, to: leg.to, timeS: null, planned: false, candidateLabel: null }));
  }

  private renderLegs(): void {
    const { legs, legList } = elements;
    legs.hidden = this.phase !== "legs";
    if (legs.hidden) {
      legList.replaceChildren();
      elements.legDetail.replaceChildren();
      return;
    }
    legList.replaceChildren(
      ...this.legRows().map((leg) => {
        const row = button("leg-row", "", () => this.selectLeg(leg.legKey));
        row.className = "leg-row";
        row.dataset.legKey = leg.legKey;
        row.dataset.planned = String(leg.planned);
        row.setAttribute("aria-current", String(leg.legKey === this.selectedLeg));
        row.append(textElement("span", legName(leg.from, leg.to), "key"), textElement("span", elapsedText(leg.timeS)), textElement("span", leg.planned ? (leg.candidateLabel ?? "プランあり") : "プラン待ち", "state"));
        return row;
      }),
    );
    this.renderLegDetail();
  }

  private renderLegDetail(): void {
    const { legDetail } = elements;
    const selected = this.legRows().find((leg) => leg.legKey === this.selectedLeg);
    if (!selected) {
      legDetail.replaceChildren(textElement("p", "区間を押すと、候補のルートを出します。", "note"));
      return;
    }
    const heading = textElement("h2", `${legName(selected.from, selected.to)} の${this.choosing ? "候補" : "プラン"}`);
    if (!this.choosing) {
      legDetail.replaceChildren(heading, textElement("p", `選んだ線: ${selected.candidateLabel ?? "—"}`, "note"), button("rechoose", "選び直す", () => this.startChoosing()));
      return;
    }
    const candidateLeg = this.candidateLegs?.find((leg) => leg.legKey === selected.legKey);
    const parts: HTMLElement[] = [heading];
    if (!candidateLeg || candidateLeg.candidates.length === 0) parts.push(textElement("p", "この区間には候補のルートを出せません。", "note"));
    else parts.push(...candidateLeg.candidates.map((candidate, index) => this.candidateBox(candidateLeg, candidate, index)));
    if (selected.planned) parts.push(button("cancel-choosing", "やめる", () => this.stopChoosing()));
    legDetail.replaceChildren(...parts);
  }

  private candidateBox(leg: CandidateLegJson, candidate: CandidateLegJson["candidates"][number], index: number): HTMLElement {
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
      const choice = button("candidate-choose", `${label}として選ぶ`, () => void this.work(() => this.choose(leg, kind, candidate.points)));
      choice.dataset.kind = kind;
      choice.disabled = this.busy > 0;
      names.append(choice);
    }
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

  private renderResults(): void {
    const { results, pending, totalTime, legTable, mistakeTable, planWarnings, pendingList } = elements;
    const judgment = this.phase === "legs" ? this.judgment : null;
    results.hidden = judgment === null;
    pending.hidden = judgment === null;
    totalTime.textContent = judgment?.totalS != null ? `全体のタイム ${elapsedText(judgment.totalS)}` : "";
    legTable.tBodies[0].replaceChildren(...(judgment?.legs.filter((leg) => leg.planned).map((leg) => this.legTableRow(leg)) ?? []));
    mistakeTable.tBodies[0].replaceChildren(
      ...(judgment?.mistakes.map((mistake) => {
        const row = document.createElement("tr");
        row.dataset.testid = "mistake-row";
        row.dataset.legKey = mistake.legKey;
        row.dataset.kind = mistake.kind;
        row.dataset.detail = mistake.detail ?? "";
        row.dataset.fromS = String(mistake.fromS);
        row.dataset.toS = String(mistake.toS);
        row.dataset.lossS = String(mistake.estimatedLossS);
        const leg = judgment.legs.find((candidate) => candidate.legKey === mistake.legKey);
        row.append(
          textElement("td", leg ? legName(leg.from, leg.to) : mistake.legKey),
          textElement("td", mistake.kindLabel),
          textElement("td", mistake.detailLabel ?? "—"),
          numberCell(`${mistake.fromS.toFixed(1)}–${mistake.toS.toFixed(1)} 秒`),
          numberCell(secondsText(mistake.estimatedLossS)),
        );
        return row;
      }) ?? []),
    );
    planWarnings.replaceChildren(...(judgment?.warnings.map((text) => textElement("li", text)) ?? []));
    pendingList.replaceChildren(
      ...(judgment?.pending.map((leg) => {
        const row = button("pending-row", "", () => this.selectLeg(leg.legKey));
        row.className = "leg-row";
        row.dataset.legKey = leg.legKey;
        row.dataset.timeS = String(leg.timeS);
        row.dataset.expectedS = String(leg.expectedS ?? "");
        row.dataset.delayS = String(leg.delayS ?? "");
        row.dataset.reason = leg.reason;
        row.append(textElement("span", legName(leg.from, leg.to), "key"), textElement("span", `遅れ ${delayText(leg.delayS)}`), textElement("span", leg.reasonLabel, "state"));
        return row;
      }) ?? []),
    );
  }

  private legTableRow(leg: JudgedLegJson): HTMLTableRowElement {
    const row = document.createElement("tr");
    row.dataset.testid = "leg-table-row";
    row.dataset.legKey = leg.legKey;
    row.dataset.candidate = leg.candidate ?? "";
    row.dataset.timeS = String(leg.timeS ?? "");
    row.dataset.expectedS = String(leg.expectedS ?? "");
    row.dataset.delayS = String(leg.delayS ?? "");
    row.append(textElement("td", legName(leg.from, leg.to)), textElement("td", leg.candidateLabel ?? "—"), numberCell(elapsedText(leg.timeS)), numberCell(elapsedText(leg.expectedS)), numberCell(delayText(leg.delayS)));
    return row;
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
    paintOverlay(overlayCanvas.getContext("2d")!, view, ratio, items);
    this.overlayKinds = items.map((item) => item.kind);
    this.trackLegs = analysis.trackLegs;
    for (const legKey of analysis.trackLegs) this.shownTracks.add(legKey);
    document.body.dataset.frames = String(Number(document.body.dataset.frames ?? "0") + 1);
  }
}
