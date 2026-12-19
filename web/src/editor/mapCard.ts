import { screenPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { cardFrame, revealShift, sampled, type CardSurroundings, type Offset, type Rect } from "./cardPlacement";
import { descriptionCell } from "./coursePages";
import { descriptionGrid } from "./descriptionGrid";
import { button } from "./pageForm";
import type { CardDescriptionJson, CardJson, CardPointsJson, DescriptionCellJson, DescriptionGridJson, LegCardJson, SectionCardJson, SplitCardJson, TraceCardJson } from "./wasmTypes";

export const CARD_WIDTH = 300;
export const MAP_INSET = 12;
const CARD_CELL = 40;

export type CardActions = {
  close(): void;
  makeFinish(): void;
  removeFromCourse(): void;
  addToCourse(): void;
  deleteControl(question: string): void;
  deleteGroup(): void;
  deleteSubject(): void;
  goToStage(): void;
  applySection(): void;
  toggleSplit(): void;
  openSplits(): void;
  setAlongPath(which: "subject" | "previous", along: boolean): void;
  setMarked(which: "subject" | "previous", marked: boolean): void;
  straighten(): void;
  clearGaps(): void;
  setOnlyCurrentCourse(only: boolean): void;
  chooseTraceTolerance(name: string): void;
  setCode(text: string): string | null;
  selectField(column: string): void;
  chooseSymbol(column: string, id: string): void;
  typedSymbol(column: string, query: string): string | null;
  clearField(column: string): void;
  setDimensions(text: string): void;
  setInstructionLength(text: string): void;
  moveControl(step: number): void;
  grid(column: string, query: string): DescriptionGridJson;
  escape(): void;
};

const DESCRIPTION_COLUMNS = ["C", "D", "E", "F", "G", "H"];

function codeField(description: CardDescriptionJson, actions: CardActions): HTMLElement {
  const box = document.createElement("div");
  box.className = "card-code";
  const input = document.createElement("input");
  input.type = "text";
  input.value = description.code;
  input.dataset.testid = "card-code";
  input.setAttribute("aria-label", "コード");
  const refusal = line("", "card-refusal", "card-code-refusal");
  refusal.hidden = true;
  const commit = () => {
    if (input.value === description.code) return;
    const reason = actions.setCode(input.value);
    refusal.textContent = reason ?? "";
    refusal.hidden = reason === null;
  };
  input.addEventListener("input", () => {
    refusal.hidden = true;
  });
  input.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    commit();
  });
  input.addEventListener("blur", commit);
  box.append(line("コード", "card-caption"), input, refusal);
  return box;
}

function cellButton(cell: DescriptionCellJson, selected: boolean, warns: boolean, actions: CardActions): HTMLElement {
  const press = document.createElement("button");
  press.type = "button";
  press.className = "cell-button";
  press.dataset.testid = `description-column-${cell.column}`;
  press.setAttribute("aria-pressed", String(selected));
  press.append(descriptionCell(cell, { warns, selected, size: cell.wide ? undefined : CARD_CELL }));
  press.addEventListener("click", () => actions.selectField(cell.column));
  press.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    const empty = cell.symbol === null && cell.text === null;
    const menu = document.createElement("div");
    menu.className = "cell-menu";
    menu.dataset.testid = "description-cell-menu";
    const clear = button("欄を消す", `description-clear-${cell.column}`, () => actions.clearField(cell.column));
    clear.disabled = empty;
    menu.append(clear);
    press.parentElement?.querySelector(".cell-menu")?.remove();
    press.after(menu);
    clear.focus();
  });
  return press;
}

function fieldGrid(column: string, description: CardDescriptionJson, actions: CardActions): HTMLElement {
  return descriptionGrid({
    grid: (query) => actions.grid(column, query),
    typed: (query) => actions.typedSymbol(column, query),
    choose: (id) => actions.chooseSymbol(column, id),
    clear: () => actions.clearField(column),
    escape: () => actions.escape(),
    moveControl: description.movesBetweenControls ? (step) => actions.moveControl(step) : null,
  });
}

function descriptionSection(description: CardDescriptionJson, actions: CardActions): HTMLElement {
  const section = document.createElement("div");
  section.className = "card-description";
  section.dataset.testid = "description-panel";
  const notes = document.createElement("div");
  notes.className = "card-notes";
  if (description.codeSharingNote !== null) notes.append(line(description.codeSharingNote, "card-note", "card-code-shared"));
  notes.append(line("定義は、このコントロールを通るすべてのコースに共通", "card-note"));
  const head = document.createElement("div");
  head.className = "card-row card-code-row";
  head.append(codeField(description, actions), notes);
  const cells = document.createElement("div");
  cells.className = "card-cells";
  for (const cell of description.cells) {
    const column = document.createElement("div");
    column.className = "card-cell";
    column.append(line(cell.column, "card-cell-name"), cellButton(cell, description.selectedField === cell.column, description.warns && cell.column === "D", actions));
    cells.append(column);
  }
  section.append(head, cells);
  const field = description.selectedField;
  if (field !== null && DESCRIPTION_COLUMNS.includes(field)) {
    if (field === "F") section.append(dimensionsField(description, actions));
    section.append(fieldGrid(field, description, actions));
  }
  return section;
}

function dimensionsField(description: CardDescriptionJson, actions: CardActions): HTMLElement {
  const input = document.createElement("input");
  input.type = "text";
  input.placeholder = "1.5 や 2|3";
  input.value = description.dimensions ?? "";
  input.dataset.testid = "description-size";
  input.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    actions.setDimensions(input.value);
  });
  return row(line("寸法", "card-caption"), input, line("記号でない値は文字で入れます", "card-note"));
}

function instructionRow(description: CardDescriptionJson, actions: CardActions): HTMLElement | null {
  const instruction = description.instruction;
  if (instruction === null) return null;
  const box = document.createElement("div");
  box.className = "card-instruction";
  box.dataset.testid = "card-instruction";
  const empty = instruction.cell.symbol === null && instruction.cell.text === null;
  const length = document.createElement("input");
  length.type = "text";
  length.placeholder = "長さ";
  length.value = instruction.length ?? "";
  length.disabled = empty;
  length.dataset.testid = "description-instruction-length";
  length.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    actions.setInstructionLength(length.value);
  });
  box.append(line(instruction.caption, "card-caption"), row(cellButton(instruction.cell, description.selectedField === instruction.cell.column, false, actions), length, line("m", "card-unit")));
  if (description.selectedField === instruction.cell.column) box.append(fieldGrid(instruction.cell.column, description, actions));
  return box;
}

function collapsedDetails(title: string, field: string, actions: CardActions): HTMLElement {
  const press = document.createElement("button");
  press.type = "button";
  press.className = "card-collapsed";
  press.dataset.testid = "card-collapsed-details";
  press.append(Object.assign(document.createElement("span"), { textContent: `▸ ${title}` }), Object.assign(document.createElement("span"), { className: "card-note", textContent: "欄を選ぶ間は畳む" }));
  press.addEventListener("click", () => actions.selectField(field));
  return press;
}

function controlDetails(card: CardJson, actions: CardActions): HTMLElement[] {
  const description = card.description;
  const field = description?.selectedField ?? null;
  const instruction = description?.instruction ?? null;
  const leg = card.leg;
  if (field !== null && DESCRIPTION_COLUMNS.includes(field)) {
    if (!leg && !instruction) return [];
    const parts = [leg ? `前のレッグ ${leg.title}` : null, instruction ? instruction.caption : null].filter((part): part is string => part !== null);
    return [collapsedDetails(parts.join("・"), field, actions)];
  }
  const parts: HTMLElement[] = [];
  const instructionPart = description ? instructionRow(description, actions) : null;
  if (instructionPart) parts.push(instructionPart);
  if (leg) parts.push(field === null ? legEditor(leg, "previous", actions) : collapsedDetails(`前のレッグ ${leg.title}`, field, actions));
  return parts;
}

type MapPoints = { anchor: MapPoint | null; keepsVisible: MapPoint[]; keepsVisibleFirst: MapPoint[] };

function pointOf([x, y]: number[]): MapPoint {
  return { x, y };
}

function pointsOf(json: CardPointsJson): MapPoints {
  return { anchor: json.anchor ? pointOf(json.anchor) : null, keepsVisible: json.keepsVisible.map(pointOf), keepsVisibleFirst: json.keepsVisibleFirst.map(pointOf) };
}

function line(text: string, className: string, testid?: string): HTMLElement {
  const made = document.createElement("p");
  made.className = className;
  made.textContent = text;
  if (testid) made.dataset.testid = testid;
  return made;
}

function row(...children: HTMLElement[]): HTMLElement {
  const made = document.createElement("div");
  made.className = "card-row";
  made.append(...children);
  return made;
}

function legEditor(leg: LegCardJson, which: "subject" | "previous", actions: CardActions): HTMLElement {
  const box = document.createElement("div");
  box.className = "card-leg";
  box.dataset.testid = which === "subject" ? "card-leg" : "card-previous-leg";
  if (which === "previous") box.append(line(`前のレッグ ${leg.title}`, "card-caption"));
  if (leg.metres !== null) box.append(line(`長さ ${Math.round(leg.metres)} m`, "card-length", `card-leg-length-${which}`));
  const measure = document.createElement("select");
  measure.dataset.testid = `card-leg-measure-${which}`;
  measure.setAttribute("aria-label", "距離の測り方");
  measure.append(Object.assign(document.createElement("option"), { value: "straight", textContent: "直線" }), Object.assign(document.createElement("option"), { value: "alongPath", textContent: "線に沿う" }));
  measure.value = leg.alongPath ? "alongPath" : "straight";
  measure.addEventListener("change", () => actions.setAlongPath(which, measure.value === "alongPath"));
  const marked = document.createElement("input");
  marked.type = "checkbox";
  marked.checked = leg.marked;
  marked.dataset.testid = `card-leg-marked-${which}`;
  marked.addEventListener("change", () => actions.setMarked(which, marked.checked));
  const markedLabel = document.createElement("label");
  markedLabel.append(marked, " マークトルート");
  box.append(row(Object.assign(document.createElement("span"), { textContent: "距離の測り方" }), measure), row(markedLabel));
  if (leg.showsShape) {
    const clear = button("切れ目をすべて消す", "card-leg-clear-gaps", () => actions.clearGaps());
    clear.disabled = !leg.hasGaps;
    box.append(row(button("直線に戻す", "card-leg-straighten", () => actions.straighten()), clear));
  }
  return box;
}

function traceBody(trace: TraceCardJson, actions: CardActions): HTMLElement[] {
  const tolerances = row(
    ...trace.tolerances.map((tolerance) => {
      const choose = button(tolerance.title, `trace-tolerance-${tolerance.name}`, () => actions.chooseTraceTolerance(tolerance.name));
      choose.setAttribute("aria-pressed", String(tolerance.chosen));
      if (tolerance.chosen) choose.className = "prominent";
      return choose;
    }),
  );
  const parts = [line("なぞった形への沿い方", "card-caption"), tolerances, line(trace.summary, "card-line", "trace-summary")];
  if (trace.notice !== null) {
    const notice = line(trace.notice, "card-note", "trace-notices");
    notice.title = trace.noticeDetail ?? "";
    parts.push(notice);
  }
  parts.push(line("次の操作までは、なぞった跡から作り直せます。取り消し（⌘Z）1 回でなぞる前に戻ります", "card-note"));
  return parts;
}

function sectionBody(section: SectionCardJson, actions: CardActions): HTMLElement[] {
  const apply = button(section.button, "card-section", () => actions.applySection());
  apply.disabled = !section.enabled;
  const parts = [line(section.bendNote, "card-note", "card-section-bend-note"), row(apply)];
  if (section.refusal !== null) parts.push(line(section.refusal, "card-note", "card-section-refusal"));
  parts.push(row(button("マーク・なぞり直しは段階 2 で →", "card-go-to-stage", () => actions.goToStage())));
  return parts;
}

function splitSection(split: SplitCardJson, actions: CardActions): HTMLElement {
  const box = document.createElement("div");
  box.className = "card-split";
  box.dataset.testid = "card-split-section";
  const toggle = document.createElement("input");
  toggle.type = "checkbox";
  toggle.checked = split.checked;
  toggle.disabled = split.refusal !== null;
  toggle.dataset.testid = "card-split";
  toggle.addEventListener("change", () => actions.toggleSplit());
  const label = document.createElement("label");
  label.title = split.refusal ?? "";
  label.append(toggle, " ここでコースを分ける");
  box.append(row(label));
  if (split.range !== null) {
    box.style.border = `1px solid ${split.range.color}`;
    box.style.background = `color-mix(in srgb, ${split.range.color} 10%, transparent)`;
  }
  if (split.explanation !== null) box.append(line(split.explanation, "card-note", "card-split-explanation"));
  if (split.note !== null) box.append(line(split.note, "card-note", "card-split-note"));
  if (split.checked) {
    const detail = button("分割範囲を開く →", "card-split-detail", () => actions.openSplits());
    detail.className = "link";
    box.append(row(detail));
  }
  return box;
}

function cardBody(card: CardJson, actions: CardActions): HTMLElement[] {
  if (card.kind === "trace") return card.trace ? traceBody(card.trace, actions) : [];
  if (card.kind === "otherStage") {
    const go = button(`段階 ${card.ownerStage} で直す →`, "card-go-to-stage", () => actions.goToStage());
    go.className = "prominent";
    return [...card.lines.map((text) => line(text, "card-note", "card-line")), row(go, button("閉じる", "card-dismiss", () => actions.close()))];
  }
  if (card.kind === "group") return [row(button("削除", "card-delete-group", () => actions.deleteGroup()))];
  if (card.kind === "section") return card.section ? sectionBody(card.section, actions) : [];
  if (card.kind !== "selection") return [];
  switch (card.subject) {
    case "control": {
      const finish = button("ゴールにする", "card-make-finish", () => actions.makeFinish());
      finish.disabled = card.finishRefusal !== null;
      finish.title = card.finishRefusal ?? "このコントロールの種類をゴールに替えます";
      const parts: HTMLElement[] = [];
      if (card.description) parts.push(descriptionSection(card.description, actions));
      parts.push(...controlDetails(card, actions));
      if (card.split) parts.push(splitSection(card.split, actions));
      parts.push(row(finish), row(button("このコースから外す", "card-remove-from-course", () => actions.removeFromCourse())));
      return parts;
    }
    case "poolControl": {
      const parts: HTMLElement[] = [];
      if (card.description) parts.push(descriptionSection(card.description, actions));
      if (card.canAddToCourse) parts.push(row(button("このコースに入れる", "card-add-to-course", () => actions.addToCourse())));
      const question = card.deleteQuestion ?? "";
      parts.push(row(button("コントロールを消す…", "card-delete-control", () => actions.deleteControl(question))));
      return parts;
    }
    case "leg":
      return card.leg ? [legEditor(card.leg, "subject", actions)] : [];
    case "special": {
      const parts: HTMLElement[] = [];
      if (card.onlyCurrentCourse !== null) {
        const only = document.createElement("input");
        only.type = "checkbox";
        only.checked = card.onlyCurrentCourse;
        only.dataset.testid = "card-special-only-current";
        only.addEventListener("change", () => actions.setOnlyCurrentCourse(only.checked));
        const label = document.createElement("label");
        label.append(only, " このコースだけに出す");
        parts.push(row(label));
      }
      parts.push(row(button("削除", "card-delete", () => actions.deleteSubject())));
      return parts;
    }
    case "custom":
      return [row(button("削除", "card-delete", () => actions.deleteSubject()))];
    case "group":
      return [];
  }
}

export type CardWork = { pointFetches: number; placements: number };

export class MapCardView {
  private shown = "";
  private subjectKey = "";
  private points: MapPoints | null = null;
  private pointsKey = "";
  private revealPending = false;
  private offset: Offset = { x: 0, y: 0 };
  private drag: Offset = { x: 0, y: 0 };
  private placed = "";
  private held = false;
  readonly work: CardWork = { pointFetches: 0, placements: 0 };

  constructor(
    private readonly root: HTMLElement,
    private readonly actions: CardActions,
    private readonly fetchPoints: () => CardPointsJson,
    private readonly moved: () => void,
  ) {
    root.addEventListener("pointerdown", () => {
      this.held = true;
    }, true);
    const release = () => {
      if (!this.held) return;
      this.held = false;
      this.moved();
    };
    window.addEventListener("pointerup", release, true);
    window.addEventListener("pointercancel", release, true);
  }

  render(card: CardJson | null, revision: number): void {
    const key = JSON.stringify(card);
    if (key !== this.shown) {
      this.shown = key;
      this.root.hidden = card === null;
      this.root.replaceChildren(...(card ? this.content(card) : []));
      this.placed = "";
    }
    const subject = card ? `${card.kind} ${card.title}` : "";
    if (subject !== this.subjectKey) {
      this.subjectKey = subject;
      this.revealPending = card !== null;
    }
    const pointsKey = card ? `${key} ${revision}` : "";
    if (pointsKey !== this.pointsKey) {
      this.pointsKey = pointsKey;
      this.points = card ? this.loadPoints() : null;
    }
  }

  private loadPoints(): MapPoints {
    this.work.pointFetches += 1;
    return pointsOf(this.fetchPoints());
  }

  private content(card: CardJson): HTMLElement[] {
    const header = document.createElement("div");
    header.className = "card-header";
    header.dataset.testid = "card-header";
    const title = Object.assign(document.createElement("h3"), { className: "card-title", textContent: card.title });
    title.dataset.testid = "card-title";
    const close = button("×", "card-close", () => this.actions.close());
    close.className = "card-close";
    close.title = "閉じる（Esc）";
    close.setAttribute("aria-label", "閉じる");
    header.append(title, close);
    this.bindDrag(header);
    return [header, ...cardBody(card, this.actions)];
  }

  private bindDrag(header: HTMLElement): void {
    header.addEventListener("pointerdown", (down) => {
      if (down.button !== 0 || (down.target instanceof HTMLElement && down.target.closest("button"))) return;
      this.held = false;
      down.preventDefault();
      header.setPointerCapture(down.pointerId);
      const move = (event: PointerEvent) => {
        this.drag = { x: event.clientX - down.clientX, y: event.clientY - down.clientY };
        this.moved();
      };
      const end = (event: PointerEvent) => {
        this.offset = { x: this.offset.x + event.clientX - down.clientX, y: this.offset.y + event.clientY - down.clientY };
        this.drag = { x: 0, y: 0 };
        header.removeEventListener("pointermove", move);
        header.removeEventListener("pointerup", end);
        header.removeEventListener("pointercancel", end);
        this.moved();
      };
      header.addEventListener("pointermove", move);
      header.addEventListener("pointerup", end);
      header.addEventListener("pointercancel", end);
    });
  }

  private surroundings(view: CanvasView, visible: Rect): CardSurroundings | null {
    if (!this.points) return null;
    this.fitWithin(visible);
    const box = this.root.getBoundingClientRect();
    const toScreen = (point: MapPoint) => screenPoint(view, point);
    return {
      size: { width: box.width, height: box.height },
      visible,
      keptVisible: sampled(this.points.keepsVisible.map(toScreen)),
      keptVisibleFirst: sampled(this.points.keepsVisibleFirst.map(toScreen)),
    };
  }

  private fitWithin(visible: Rect): void {
    const tallest = `${Math.max(0, Math.floor(visible.height))}px`;
    if (this.root.style.maxHeight !== tallest) this.root.style.maxHeight = tallest;
  }

  revealShift(view: CanvasView, visible: Rect): ScreenPoint | null {
    if (!this.revealPending || this.root.hidden) return null;
    this.revealPending = false;
    const anchor = this.points?.anchor;
    const around = this.surroundings(view, visible);
    if (!anchor || !around) return null;
    return revealShift(screenPoint(view, anchor), around, this.offset);
  }

  place(view: CanvasView, visible: Rect): void {
    if (this.held) return;
    const anchor = this.points?.anchor;
    const around = this.surroundings(view, visible);
    if (this.root.hidden || !anchor || !around) return;
    this.work.placements += 1;
    const frame = cardFrame(screenPoint(view, anchor), around, { x: this.offset.x + this.drag.x, y: this.offset.y + this.drag.y });
    const placed = `${Math.round(frame.x)} ${Math.round(frame.y)}`;
    if (placed === this.placed) return;
    this.placed = placed;
    this.root.style.transform = `translate(${Math.round(frame.x)}px, ${Math.round(frame.y)}px)`;
  }
}
