import { descriptionGrid } from "./descriptionGrid";
import { descriptionSymbolPicture } from "./descriptionSymbolPicture";
import { button, checkbox, formRow, infoButton, numberField, pageBox, sectionCaption, textField } from "./pageForm";
import type { PageView } from "./sidebar";
import type { ControlRowJson, DescriptionCellJson, DescriptionGridJson, EditorStateJson, SplitRangeMarkJson } from "./wasmTypes";

export type CoursePageActions = {
  selectControlRow(id: string): void;
  setShowsPoolControls(shows: boolean): void;
  renameCourse(name: string): void;
  setPrintScale(scale: number): void;
  setClimb(text: string): void;
  setSymbolSize(text: string): void;
  setFinishInstructionLength(text: string): void;
  toggleInfo(topic: string): void;
  finishGrid(query: string): DescriptionGridJson;
  typedFinishInstruction(query: string): string | null;
  chooseFinishInstruction(id: string): void;
  clearFinishInstruction(): void;
};

const DESCRIPTION_COLUMNS = ["C", "D", "E", "F", "G", "H"];

const LIST_CELL = 20;
const LIST_WIDE_CELL = 15;

export function descriptionCell(cell: DescriptionCellJson, options: { warns?: boolean; selected?: boolean; testid?: string; size?: number } = {}): HTMLElement {
  const box = document.createElement("span");
  box.className = cell.wide ? "description-cell wide" : "description-cell";
  box.dataset.column = cell.column;
  if (options.testid) box.dataset.testid = options.testid;
  if (cell.symbol !== null) box.dataset.symbol = cell.symbol;
  if (options.warns) box.dataset.warns = "true";
  if (options.selected) box.dataset.selected = "true";
  box.title = cell.help;
  box.setAttribute("aria-label", options.warns ? `${cell.label}、定義が足りません` : cell.label);
  const picture = cell.symbol === null ? null : descriptionSymbolPicture(cell.symbol, (options.size ?? (cell.wide ? LIST_WIDE_CELL : LIST_CELL)) - 2);
  if (picture) box.append(picture);
  else box.textContent = cell.symbol ?? cell.text ?? (options.warns ? "!" : "");
  return box;
}

function controlRow(row: ControlRowJson, actions: CoursePageActions): HTMLElement {
  const press = document.createElement("button");
  press.type = "button";
  press.className = "control-row";
  press.dataset.testid = `control-row-${row.id}`;
  press.dataset.selected = String(row.selected);
  press.setAttribute("aria-pressed", String(row.selected));
  const line = document.createElement("span");
  line.className = "control-row-line";
  const mark = Object.assign(document.createElement("span"), { className: "order", textContent: row.mark, title: row.kindTitle });
  const code = Object.assign(document.createElement("span"), { className: "code", textContent: row.code });
  const leg = Object.assign(document.createElement("span"), { className: "leg", textContent: row.legMetres === null ? "" : `${Math.round(row.legMetres)} m` });
  line.append(mark, code, leg);
  if (row.kind !== "finish") {
    const cells = document.createElement("span");
    cells.className = "cells";
    cells.append(...row.cells.map((cell) => descriptionCell(cell, { warns: row.warns && cell.column === "D" })));
    line.append(cells);
  } else if (row.instruction !== null) {
    line.append(descriptionCell(row.instruction, { testid: "control-list-finish-instruction" }));
  }
  press.append(line);
  if (row.kind !== "finish" && row.instruction !== null && (row.instruction.symbol !== null || row.instruction.text !== null)) {
    const after = document.createElement("span");
    after.className = "control-row-instruction";
    after.append(descriptionCell(row.instruction));
    press.append(after);
  }
  press.addEventListener("click", () => actions.selectControlRow(row.id));
  return press;
}

function insertionMark(title: string): HTMLElement {
  const mark = document.createElement("div");
  mark.className = "insertion-mark";
  mark.dataset.testid = "control-list-insertion";
  mark.title = `次に足す位置: ${title}`;
  mark.setAttribute("aria-label", "次に足す位置");
  return mark;
}

function splitDivider(mark: SplitRangeMarkJson): HTMLElement {
  const divider = Object.assign(document.createElement("div"), { className: "split-divider", textContent: `分割範囲 ${mark.number}` });
  divider.style.color = mark.color;
  divider.dataset.testid = `control-list-split-${mark.number}`;
  return divider;
}

function listHeader(): HTMLElement {
  const header = document.createElement("div");
  header.className = "control-list-header";
  const columns = document.createElement("span");
  columns.className = "cells";
  columns.setAttribute("aria-label", "定義");
  columns.append(...DESCRIPTION_COLUMNS.map((column) => Object.assign(document.createElement("span"), { className: "description-cell head", textContent: column })));
  header.append(
    Object.assign(document.createElement("span"), { className: "order", textContent: "順" }),
    Object.assign(document.createElement("span"), { className: "code", textContent: "コード" }),
    Object.assign(document.createElement("span"), { className: "leg", textContent: "レッグ" }),
    columns,
  );
  return header;
}

export function controlsPageView(actions: CoursePageActions): PageView {
  let shown = "";
  return (body, state: EditorStateJson) => {
    const key = JSON.stringify(state.controls);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const page = state.controls;
    const summary = Object.assign(document.createElement("span"), { className: "caption-note", textContent: page.summary ?? "" });
    summary.dataset.testid = "control-list-summary";
    const caption = sectionCaption("コースの順", summary);
    const list = document.createElement("div");
    list.className = "control-list";
    list.dataset.testid = "control-list";
    if (page.rows.length === 0) {
      list.append(Object.assign(document.createElement("p"), { className: "muted", textContent: "まだコントロールがありません" }));
    } else {
      list.append(listHeader());
      if (page.insertionBeforeFirst) list.append(insertionMark(page.insertionTitle));
      for (const row of page.rows) {
        list.append(controlRow(row, actions));
        if (row.splitAfter) list.append(splitDivider(row.splitAfter));
        if (row.insertionAfter) list.append(insertionMark(page.insertionTitle));
      }
    }
    const pool = pageBox({}, checkbox("このコースに無いコントロールも出す", page.showsPoolControls, "show-pool-controls", (shows) => actions.setShowsPoolControls(shows)));
    body.replaceChildren(pageBox({}, caption, list), pool);
  };
}

function scalePicker(state: NonNullable<EditorStateJson["courseSettings"]>, actions: CoursePageActions): HTMLSelectElement {
  const picker = document.createElement("select");
  picker.dataset.testid = "course-print-scale";
  picker.append(...state.printScales.map((scale) => Object.assign(document.createElement("option"), { value: String(scale), textContent: `1:${scale}` })));
  picker.value = String(state.printScale);
  picker.addEventListener("change", () => actions.setPrintScale(Number(picker.value)));
  return picker;
}

function symbolSizeField(percent: number, actions: CoursePageActions): HTMLElement {
  const wrap = numberField("course-symbol-size", String(percent), "%", (text) => {
    actions.setSymbolSize(text);
    if (field.isConnected) field.value = String(percent);
  });
  const field = wrap.querySelector("input")!;
  return wrap;
}

export function courseSettingsPageView(actions: CoursePageActions): PageView {
  let shown = "";
  let choosing = false;
  let latest: EditorStateJson | null = null;
  let render: (body: HTMLElement, state: EditorStateJson) => void = () => undefined;
  const rerender = (body: HTMLElement) => {
    shown = "";
    if (latest) render(body, latest);
  };
  render = (body, state: EditorStateJson) => {
    latest = state;
    const settings = state.courseSettings;
    const key = JSON.stringify([settings, state.page.openInfo, choosing]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    if (settings === null) {
      body.replaceChildren();
      return;
    }
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const rows = [
      formRow("名前", textField("course-name", settings.name, "コース名", (name) => actions.renameCourse(name))),
      formRow("印刷縮尺", scalePicker(settings, actions)),
      formRow("記号の大きさ", symbolSizeField(settings.symbolSizePercent, actions)),
      formRow("登距離", numberField("course-climb", settings.climb === null ? "" : settings.climb.toFixed(0), "m", (text) => actions.setClimb(text))),
    ];
    if (settings.lengthMetres !== null) {
      const length = Object.assign(document.createElement("span"), { textContent: `${Math.round(settings.lengthMetres)} m` });
      length.dataset.testid = "course-length";
      rows.push(formRow("距離", length, infoButton("course-length", info, (topic) => actions.toggleInfo(topic))));
    }
    const parts = [pageBox({ testid: "course-settings" }, ...rows)];
    if (settings.finishInstruction !== null) {
      const cell = document.createElement("button");
      cell.type = "button";
      cell.className = "cell-button";
      cell.dataset.testid = "finish-instruction";
      cell.setAttribute("aria-pressed", String(choosing));
      cell.append(descriptionCell(settings.finishInstruction, { selected: choosing }));
      cell.addEventListener("click", () => {
        choosing = !choosing;
        rerender(body);
      });
      const empty = settings.finishInstruction.symbol === null && settings.finishInstruction.text === null;
      cell.addEventListener("contextmenu", (event) => {
        event.preventDefault();
        cell.parentElement?.querySelector(".cell-menu")?.remove();
        const clear = button("欄を消す", "description-clear-finish", () => actions.clearFinishInstruction());
        clear.disabled = empty;
        const menu = Object.assign(document.createElement("div"), { className: "cell-menu" });
        menu.dataset.testid = "description-cell-menu";
        menu.append(clear);
        cell.after(menu);
        clear.focus();
      });
      const length = numberField("finish-instruction-length", settings.finishLength === null ? "" : settings.finishLength.toFixed(0), "m", (text) => actions.setFinishInstructionLength(text));
      length.querySelector("input")!.disabled = empty;
      parts.push(
        pageBox(
          { testid: "finish-instruction-section" },
          sectionCaption("フィニッシュまでの指示", infoButton("finish-instruction", info, (topic) => actions.toggleInfo(topic))),
          formRow("記号", cell),
          formRow("長さ", length),
          ...(choosing
            ? [
                descriptionGrid({
                  grid: (query) => actions.finishGrid(query),
                  typed: (query) => actions.typedFinishInstruction(query),
                  choose: (id) => {
                    choosing = false;
                    actions.chooseFinishInstruction(id);
                  },
                  clear: () => actions.clearFinishInstruction(),
                  escape: () => {
                    choosing = false;
                    rerender(body);
                  },
                  moveControl: null,
                }),
              ]
            : []),
        ),
      );
    }
    body.replaceChildren(...parts);
  };
  return (body, state) => render(body, state);
}
