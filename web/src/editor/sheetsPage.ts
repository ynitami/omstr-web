import { addButton, button, checkbox, formRow, infoButton, muted, pageBox, rowMenu, sectionCaption, segmented, select, textField, type InfoState, type RowAction } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, OpenSheetJson, RowActionJson, SelectedWindowJson, SheetRowJson, SheetsPageJson, WindowRowJson, WindowSizeJson } from "./wasmTypes";

export type SheetsActions = {
  addSheet(): void;
  openSheet(id: string): void;
  runSheetAction(id: string, index: number): void;
  renameSheet(name: string): void;
  setPaper(size: string, orientation: string): void;
  setDrawsTitle(draws: boolean): void;
  setDrawsCutLines(draws: boolean): void;
  addWindow(): void;
  selectWindow(id: string | null): void;
  runWindowAction(id: string, index: number): void;
  setCourse(course: string): void;
  setRange(range: string): void;
  setShape(shape: string): void;
  setSizing(sizing: string): void;
  resize(which: string, text: string): void;
  rotate(text: string): void;
  northUp(): void;
  move(axis: string, text: string): void;
  setOmitsNorthLines(omits: boolean): void;
  openNorthLines(): void;
  toggleInfo(topic: string): void;
};

function rowActions(actions: RowActionJson[], testid: (index: number) => string, perform: (index: number) => void): RowAction[] {
  return actions.map((action, index) => ({ title: action.title, testid: testid(index), destructive: action.destructive, enabled: action.enabled, perform: () => perform(index) }));
}

function noticeTag(text: string): HTMLElement {
  return Object.assign(document.createElement("span"), { className: "notice-tag", textContent: text });
}

function sheetSettings(row: SheetRowJson, actions: SheetsActions): HTMLElement {
  const settings = row.settings!;
  const name = textField("sheet-name", row.name, "", (text) => actions.renameSheet(text));
  name.setAttribute("aria-label", "シートの名前");
  const paper = document.createElement("div");
  paper.className = "segmented-pair";
  paper.append(
    segmented("sheet-paper-size", settings.sizes, settings.size, (size) => actions.setPaper(size, settings.orientation)),
    segmented("sheet-paper-orientation", settings.orientations, settings.orientation, (orientation) => actions.setPaper(settings.size, orientation)),
  );
  const title = checkbox("見出し", settings.drawsTitle, "sheet-draws-title", (draws) => actions.setDrawsTitle(draws));
  title.title = "シート名・縮尺・窓の一覧と窓の番号";
  const drawn = document.createElement("div");
  drawn.append(title, checkbox("切り取り線", settings.drawsCutLines, "sheet-draws-cut-lines", (draws) => actions.setDrawsCutLines(draws)));
  return pageBox({ nested: true, testid: "sheet-settings" }, formRow("名前", name), formRow("紙", paper), formRow("描く", drawn));
}

function sheetRow(row: SheetRowJson, actions: SheetsActions): HTMLElement {
  const item = document.createElement("div");
  item.className = "sheet-row";
  item.dataset.open = String(row.settings !== null);
  const open = button("", `sheet-row-${row.name}`, () => actions.openSheet(row.id));
  open.className = "sheet-row-button";
  const name = Object.assign(document.createElement("span"), { className: "sheet-row-name", textContent: row.name });
  const summary = Object.assign(document.createElement("span"), { className: "muted", textContent: row.summary });
  summary.dataset.testid = `sheet-summary-${row.name}`;
  const detail = document.createElement("span");
  detail.append(summary);
  if (row.notices > 0) detail.append(Object.assign(document.createElement("span"), { className: "muted", textContent: "・" }), noticeTag(`注意 ${row.notices}`));
  open.append(name, detail);
  const line = document.createElement("div");
  line.className = "sheet-row-line";
  line.append(open, rowMenu(`sheet-menu-${row.name}`, `${row.name} の操作`, rowActions(row.actions, () => "sheet-delete", (index) => actions.runSheetAction(row.id, index))));
  item.append(line);
  if (row.settings !== null) item.append(sheetSettings(row, actions));
  return item;
}

function sheetsPanel(page: SheetsPageJson, info: InfoState, actions: SheetsActions): HTMLElement[] {
  const parts: HTMLElement[] = [sectionCaption("シート", infoButton("sheets", info, (topic) => actions.toggleInfo(topic)), addButton("シートを足す", "sheet-add", () => actions.addSheet()))];
  if (page.rows.length === 0) parts.push(muted("シートは 1 枚の紙に地図の窓を並べて刷ります", "sheets-empty"));
  parts.push(...page.rows.map((row) => sheetRow(row, actions)));
  const shown = [pageBox({ testid: "sheets-panel" }, ...parts)];
  if (page.courseWindowsLine !== null) shown.push(muted(page.courseWindowsLine, "course-windows-line"));
  return shown;
}

function windowRow(row: WindowRowJson, actions: SheetsActions): HTMLElement {
  const item = button("", `window-row-${row.number}`, () => actions.selectWindow(row.id));
  item.className = "window-row";
  item.setAttribute("aria-selected", String(row.selected));
  item.role = "option";
  const number = Object.assign(document.createElement("span"), { className: "window-row-number", textContent: String(row.number) });
  const name = Object.assign(document.createElement("span"), { className: "window-row-name", textContent: row.name });
  if (row.detail !== null) {
    const text = document.createElement("span");
    text.className = "window-row-text";
    const detail = Object.assign(document.createElement("span"), { className: "muted", textContent: row.detail });
    const second = document.createElement("span");
    second.append(detail);
    if (row.noticed) second.append(noticeTag("注意"));
    text.append(name, second);
    item.append(number, text);
  } else {
    item.append(number, name);
    if (row.noticed) item.append(noticeTag("注意"));
    if (row.size !== null) item.append(Object.assign(document.createElement("span"), { className: "muted", textContent: row.size }));
    item.append(Object.assign(document.createElement("span"), { className: "muted", textContent: row.degrees }));
  }
  item.addEventListener("contextmenu", (event) => event.preventDefault());
  return item;
}

function textInput(testid: string, value: string, label: string, commit: (text: string) => void): HTMLInputElement {
  const field = textField(testid, value, "", (text) => {
    commit(text);
    field.value = value;
  });
  field.inputMode = "decimal";
  field.className = "number-field";
  field.setAttribute("aria-label", label);
  return field;
}

function unit(text: string): HTMLElement {
  return Object.assign(document.createElement("span"), { className: "muted", textContent: text });
}

function sizeRow(size: WindowSizeJson, actions: SheetsActions): HTMLElement {
  let row: HTMLElement;
  if (size.kind === "fitted") row = formRow("", muted(size.text, "window-size-text"));
  else if (size.kind === "diameter") row = formRow("直径", textInput("window-diameter", size.value, "直径", (text) => actions.resize("diameter", text)), unit("mm"));
  else row = formRow("幅・高さ", textInput("window-width", size.width, "幅", (text) => actions.resize("width", text)), textInput("window-height", size.height, "高さ", (text) => actions.resize("height", text)), unit("mm"));
  row.dataset.testid = "window-size";
  return row;
}

function northLineSection(window: SelectedWindowJson, info: InfoState, actions: SheetsActions): HTMLElement | null {
  const line = window.northLine;
  if (line === null) return null;
  const section = document.createElement("div");
  if (line.kind === "notice") {
    section.className = "window-north-line-notice";
    section.dataset.testid = "window-north-line-notice";
    const title = Object.assign(document.createElement("strong"), { className: "notice-title", textContent: line.title });
    const sentence = Object.assign(document.createElement("p"), { textContent: "回した地図に磁北線が出ています（北が分かります）" });
    const omit = document.createElement("div");
    omit.append(button("このコースの磁北線を描かない", "omit-north-lines", () => actions.setOmitsNorthLines(true)), infoButton("omit-north-lines", info, (topic) => actions.toggleInfo(topic)));
    const changed = muted(line.changed, "changed-windows");
    changed.style.whiteSpace = "pre-line";
    section.append(title, sentence, omit, changed);
    return section;
  }
  section.dataset.testid = "window-omits-north-lines";
  const open = button("磁北線を開く →", "open-north-line-page", () => actions.openNorthLines());
  open.className = "link";
  const buttons = document.createElement("div");
  buttons.append(button("描くに戻す", "draw-north-lines", () => actions.setOmitsNorthLines(false)), open);
  section.append(muted(line.text, "omitting-window-text"), buttons);
  return section;
}

function selectedWindow(window: SelectedWindowJson, info: InfoState, actions: SheetsActions): HTMLElement {
  const header = document.createElement("div");
  header.className = "section-caption";
  header.append(
    Object.assign(document.createElement("h3"), { textContent: `窓 ${window.number}` }),
    rowMenu("window-menu", `窓 ${window.number} の操作`, rowActions(window.actions, (index) => ["window-up", "window-down", "window-delete"][index] ?? `window-action-${index}`, (index) => actions.runWindowAction(window.id, index))),
  );
  const course = select("window-course", "コース", window.courses, window.course, (value) => actions.setCourse(value));
  course.title = "分岐のあるコースは窓に入れられません";
  for (const [index, choice] of window.courses.entries()) course.options[index].disabled = !choice.enabled;
  const range = select("window-range", "分割範囲", window.ranges, window.range, (value) => actions.setRange(value));
  range.disabled = window.rangeHelp !== null;
  range.title = window.rangeHelp ?? "";
  const sizing = select("window-sizing", "大きさの決め方", window.sizings, window.sizing, (value) => actions.setSizing(value));
  for (const [index, choice] of window.sizings.entries()) sizing.options[index].disabled = !choice.enabled;
  sizing.title = window.sizingHelp ?? "";
  const northUp = button("北を上に", "window-north-up", () => actions.northUp());
  northUp.disabled = !window.northUpEnabled;
  const position = formRow("位置", textInput("window-x", window.x, "横", (text) => actions.move("x", text)), textInput("window-y", window.y, "縦", (text) => actions.move("y", text)), unit("mm"), infoButton("window-position", info, (topic) => actions.toggleInfo(topic)));
  position.dataset.testid = "window-position";
  const parts: HTMLElement[] = [
    header,
    formRow("コース", course),
    formRow("分割範囲", range),
    formRow("形", segmented("window-shape", window.shapes, window.shape, (value) => actions.setShape(value))),
    formRow("大きさ", sizing),
    sizeRow(window.size, actions),
    formRow("向き", textInput("window-rotation", window.rotation, "向き", (text) => actions.rotate(text)), unit("°"), northUp),
    position,
    formRow("縮尺", Object.assign(document.createElement("span"), { textContent: window.scale })),
  ];
  const north = northLineSection(window, info, actions);
  if (north) parts.push(north);
  return pageBox({ nested: true, testid: "selected-window" }, ...parts);
}

function windowList(sheet: OpenSheetJson, info: InfoState, actions: SheetsActions): HTMLElement {
  const add = addButton(sheet.addHelp, "window-add", () => actions.addWindow());
  add.disabled = !sheet.canAdd;
  const parts: HTMLElement[] = [sectionCaption(sheet.title, infoButton("windows", info, (topic) => actions.toggleInfo(topic)), add)];
  if (sheet.windows.length === 0) parts.push(muted(sheet.addTitle, "window-add-title"));
  else {
    const list = document.createElement("div");
    list.className = "window-list";
    list.role = "listbox";
    list.dataset.testid = "window-list";
    list.append(...sheet.windows.map((row) => windowRow(row, actions)));
    parts.push(list);
  }
  if (sheet.selected !== null) parts.push(selectedWindow(sheet.selected, info, actions));
  return pageBox({ testid: "window-list-panel" }, ...parts);
}

function noticeList(sheet: OpenSheetJson, actions: SheetsActions): HTMLElement | null {
  if (sheet.notices.length === 0) return null;
  const rows = sheet.notices.map((notice, index) => {
    const row = button("", `sheet-notice-${index}`, () => {
      if (notice.window !== null) actions.selectWindow(notice.window);
    });
    row.className = "sheet-notice";
    row.append(noticeTag(notice.tag), Object.assign(document.createElement("span"), { textContent: notice.message }));
    return row;
  });
  return pageBox({ testid: "sheet-notices" }, sectionCaption("このシートの注意"), ...rows);
}

export function sheetsPageView(actions: SheetsActions): PageView {
  let shown = "";
  return (body: HTMLElement, state: EditorStateJson) => {
    const page = state.sheets;
    if (!page) {
      shown = "";
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.panels, state.page.openInfo]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const parts: HTMLElement[] = [];
    if (state.page.panels.includes("sheets")) parts.push(...sheetsPanel(page, info, actions));
    if (state.page.panels.includes("sheet") && page.open !== null) {
      parts.push(windowList(page.open, info, actions));
      const notices = noticeList(page.open, actions);
      if (notices) parts.push(notices);
    }
    body.replaceChildren(...parts);
  };
}
