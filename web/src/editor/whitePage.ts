import { button, formRow, infoButton, noticeLine, pageBox, rowMenu, sectionCaption, type InfoState, type RowAction } from "./pageForm";
import type { PageView } from "./sidebar";
import type {
  ChoiceJson,
  EditorStateJson,
  LengthJson,
  MapMenuItemJson,
  MaskEditRowJson,
  MaskListJson,
  MaskPanelJson,
  MaskRowJson,
  MaskSectionFormJson,
  WhitePageJson,
  WhiteSettingsJson,
} from "./wasmTypes";

export type WhiteActions = {
  clickRow(element: number, upper: boolean, shift: boolean): void;
  selectSection(id: string): void;
  moveRows(up: boolean, extending: boolean): void;
  returnInList(): void;
  deleteSection(): void;
  escape(): void;
  rowMenu(element: number): MapMenuItemJson[];
  runRowAction(element: number, index: number): void;
  showRows(style: string): void;
  reselectRows(): void;
  dismissNote(): void;
  removeSection(id: string): void;
  moveSectionEnd(id: string, end: "first" | "last", row: string): void;
  setSectionStyle(id: string, style: string): void;
  setSectionSize(id: string, value: number): void;
  setSectionUnit(id: string, unit: string): void;
  setOpacity(percent: number): void;
  setWhiteContent(content: string): void;
  openMapSymbols(): void;
  setKeepClearValue(value: number): void;
  setKeepClearUnit(unit: string): void;
  chooseEditTool(operation: string, shape: string): void;
  selectEdit(id: string): void;
  setEditEnabled(id: string, enabled: boolean): void;
  moveEdit(id: string, upward: boolean): void;
  removeEdit(id: string): void;
  stopDrawingHidden(): void;
  toggleInfo(topic: string): void;
};

const ROW_HEIGHT = 22;
const VISIBLE_ROWS = 12;

function select(testid: string, label: string, choices: ChoiceJson[], chosen: string, change: (value: string) => void): HTMLSelectElement {
  const picker = document.createElement("select");
  picker.dataset.testid = testid;
  picker.setAttribute("aria-label", label);
  picker.append(...choices.map((choice) => Object.assign(document.createElement("option"), { value: choice.value, textContent: choice.title })));
  picker.value = chosen;
  picker.addEventListener("change", () => change(picker.value));
  return picker;
}

function segmented(testid: string, choices: ChoiceJson[], chosen: string, change: (value: string) => void): HTMLElement {
  const group = document.createElement("div");
  group.className = "segmented";
  group.dataset.testid = testid;
  group.append(
    ...choices.map((choice) => {
      const option = button(choice.title, `${testid}-${choice.value}`, () => {
        if (choice.value !== chosen) change(choice.value);
      });
      option.setAttribute("aria-pressed", String(choice.value === chosen));
      return option;
    }),
  );
  return group;
}

function muted(text: string, testid: string): HTMLElement {
  const note = Object.assign(document.createElement("p"), { className: "page-note", textContent: text });
  note.dataset.testid = testid;
  return note;
}

function lengthField(testid: string, length: LengthJson, units: ChoiceJson[], info: HTMLElement, setValue: (value: number) => void, setUnit: (unit: string) => void): HTMLElement {
  const field = document.createElement("input");
  field.type = "text";
  field.inputMode = "decimal";
  field.className = "number-field";
  field.value = length.text;
  field.dataset.testid = testid;
  field.setAttribute("aria-label", length.title);
  field.addEventListener("change", () => {
    const value = Number(field.value);
    if (field.value.trim() !== "" && value > 0) setValue(value);
    else field.value = length.text;
  });
  const unit = select(`length-unit-${length.title}`, "単位", units, length.unit, setUnit);
  return formRow(length.title, field, unit, info);
}

function rowLine(row: MaskRowJson, actions: WhiteActions, openMenu: (element: number, at: HTMLElement) => void, focusList: () => void): HTMLElement {
  const line = document.createElement("div");
  line.className = "mask-row";
  line.dataset.testid = `mask-row-${row.element}`;
  line.role = "option";
  line.setAttribute("aria-label", row.code === "" ? row.order : `${row.order} ${row.code}`);
  line.setAttribute("aria-description", row.value);
  const selected = row.chosen || row.sections.some((section) => section.selected);
  line.setAttribute("aria-selected", String(selected));
  if (row.chosen) line.classList.add("chosen");
  if (row.control === null) line.classList.add("not-a-control");
  const covering = row.sections.slice(0, 2);
  const gutter = document.createElement("span");
  gutter.className = "mask-gutter";
  for (const [index, section] of covering.entries()) {
    const bar = document.createElement("span");
    bar.className = section.selected ? "mask-bar selected" : "mask-bar";
    bar.dataset.half = covering.length > 1 ? (index === 0 ? "upper" : "lower") : "whole";
    gutter.append(bar);
  }
  if (!row.chosen && covering.some((section) => section.selected)) {
    line.classList.add(covering.length > 1 ? (covering[0].selected ? "section-upper" : "section-lower") : "section");
  }
  const order = document.createElement("span");
  order.className = "mask-order";
  order.textContent = row.order;
  if (row.sections.some((section) => section.starts && section.selected)) order.classList.add("strong");
  if (row.visitsAgain) {
    const again = document.createElement("span");
    again.className = "mask-again";
    again.textContent = "2回目";
    order.append(again);
  }
  const code = document.createElement("span");
  code.className = "mask-code";
  code.textContent = row.code;
  const shapes = document.createElement("span");
  shapes.className = "mask-shapes";
  for (const [index, section] of row.sections.filter((each) => each.starts).entries()) {
    if (index > 0) shapes.append("・");
    const name = document.createElement("span");
    name.textContent = section.style;
    name.title = section.help;
    name.dataset.testid = `mask-shape-${section.id}`;
    if (section.selected) name.className = "strong";
    name.addEventListener("click", (event) => {
      event.stopPropagation();
      actions.selectSection(section.id);
    });
    shapes.append(name);
  }
  line.append(gutter, order, code, shapes);
  line.addEventListener("click", (event) => {
    focusList();
    const box = line.getBoundingClientRect();
    actions.clickRow(row.element, event.clientY - box.top < box.height / 2, event.shiftKey);
  });
  line.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    openMenu(row.element, line);
  });
  return line;
}

function rowsPanel(name: string, clash: string | null, actions: WhiteActions): HTMLElement[] {
  const chosen = Object.assign(document.createElement("p"), { className: "page-value", textContent: `${name} を選んでいます` });
  chosen.dataset.testid = "mask-rows-chosen";
  const window = button("ウィンドウで見せる", "mask-show-window", () => actions.showRows("window"));
  const corridor = button("コリドーで見せる", "mask-show-corridor", () => actions.showRows("corridor"));
  window.disabled = clash !== null;
  corridor.disabled = clash !== null;
  const parts: HTMLElement[] = [chosen, window, corridor];
  if (clash !== null) parts.push(noticeLine(clash, "warning", "mask-rows-clash"));
  return parts;
}

function sectionForm(form: MaskSectionFormJson, page: WhitePageJson, info: InfoState, actions: WhiteActions): HTMLElement[] {
  const title = Object.assign(document.createElement("strong"), { textContent: form.name });
  title.dataset.testid = "mask-section-title";
  const menu = rowMenu("mask-section-menu", "マスク区間の操作", [
    { title: "マスク区間を消す", testid: "mask-section-remove", destructive: true, perform: () => actions.removeSection(form.id) },
  ]);
  const head = document.createElement("div");
  head.className = "mask-section-head";
  head.append(title, menu);
  const arrow = Object.assign(document.createElement("span"), { className: "muted", textContent: "→" });
  const ends = document.createElement("span");
  ends.className = "mask-section-ends";
  ends.append(
    select("mask-section-始め", "始め", form.ends, form.first, (row) => actions.moveSectionEnd(form.id, "first", row)),
    arrow,
    select("mask-section-終わり", "終わり", form.ends, form.last, (row) => actions.moveSectionEnd(form.id, "last", row)),
  );
  return [
    head,
    formRow("区間", ends),
    formRow("形", segmented("mask-section-style", page.styles, form.style, (style) => actions.setSectionStyle(form.id, style))),
    lengthField(
      "mask-section-size",
      form.size,
      page.units,
      infoButton(form.sizeInfo, info, (topic) => actions.toggleInfo(topic)),
      (value) => actions.setSectionSize(form.id, value),
      (unit) => actions.setSectionUnit(form.id, unit),
    ),
  ];
}

function panelContent(panel: MaskPanelJson, page: WhitePageJson, info: InfoState, actions: WhiteActions): HTMLElement[] {
  switch (panel.kind) {
    case "rows":
      return rowsPanel(panel.name, panel.clash, actions);
    case "section":
      return sectionForm(panel.form, page, info, actions);
    case "guide":
      return [muted(panel.text, "mask-guide")];
  }
}

function noteLine(list: MaskListJson, actions: WhiteActions): HTMLElement[] {
  if (list.note === null) return [];
  const note = document.createElement("div");
  note.className = "mask-note";
  const text = Object.assign(document.createElement("p"), { textContent: list.note.text });
  text.dataset.testid = "mask-note";
  note.append(text);
  if (list.note.reselect !== null) note.append(button(list.note.reselect, "mask-note-reselect", () => actions.reselectRows()));
  const close = button("×", "mask-note-close", () => actions.dismissNote());
  close.setAttribute("aria-label", "知らせを閉じる");
  note.append(close);
  return [note];
}

function whiteSettings(white: WhiteSettingsJson, page: WhitePageJson, info: InfoState, actions: WhiteActions): HTMLElement {
  const slider = document.createElement("input");
  slider.type = "range";
  slider.min = "0";
  slider.max = "100";
  slider.step = "5";
  slider.value = String(white.opacity);
  slider.dataset.testid = "white-opacity";
  slider.setAttribute("aria-label", "濃さ");
  const percent = Object.assign(document.createElement("span"), { className: "muted", textContent: `${Math.trunc(white.opacity)} %` });
  percent.dataset.testid = "white-opacity-value";
  slider.addEventListener("input", () => {
    percent.textContent = `${slider.value} %`;
  });
  slider.addEventListener("change", () => actions.setOpacity(Number(slider.value)));
  const content: HTMLElement[] = [segmented("white-content", white.contents, white.content, (value) => actions.setWhiteContent(value))];
  if (white.listEmptyNotice !== null) {
    const empty = document.createElement("div");
    empty.dataset.testid = "white-list-empty";
    empty.append(muted(white.listEmptyNotice, "white-list-empty-text"), button("地図の記号を開く →", "white-open-map-symbols", () => actions.openMapSymbols()));
    content.push(empty);
  }
  return pageBox(
    { testid: "white-settings" },
    sectionCaption("このコースの白"),
    formRow("濃さ", slider, percent, infoButton(white.opacityInfo, info, (topic) => actions.toggleInfo(topic))),
    formRow("白の部分", ...content),
    lengthField(
      "keep-clear",
      white.keepClear,
      page.units,
      infoButton("keep-clear", info, (topic) => actions.toggleInfo(topic)),
      (value) => actions.setKeepClearValue(value),
      (unit) => actions.setKeepClearUnit(unit),
    ),
  );
}

function editRow(edit: MaskEditRowJson, index: number, actions: WhiteActions): HTMLElement {
  const line = document.createElement("div");
  line.className = edit.selected ? "mask-edit-row selected" : "mask-edit-row";
  line.dataset.testid = `mask-edit-${index + 1}`;
  const enabled = document.createElement("input");
  enabled.type = "checkbox";
  enabled.checked = edit.enabled;
  enabled.title = "有効・無効を切り替えます";
  enabled.dataset.testid = `mask-edit-enabled-${index + 1}`;
  enabled.addEventListener("change", () => actions.setEditEnabled(edit.id, enabled.checked));
  const pick = button("", `mask-edit-select-${index + 1}`, () => actions.selectEdit(edit.id));
  pick.className = "mask-edit-pick";
  const operation = Object.assign(document.createElement("span"), { textContent: edit.operation });
  if (!edit.enabled) operation.className = "muted";
  if (edit.selected) operation.classList.add("strong");
  const shape = Object.assign(document.createElement("span"), { className: "muted", textContent: edit.shape });
  pick.append(operation, shape);
  const menu = rowMenu(`mask-edit-menu-${index + 1}`, "手修正の操作", [
    { title: "上へ", testid: `mask-edit-up-${index + 1}`, enabled: !edit.first, perform: () => actions.moveEdit(edit.id, true) },
    { title: "下へ", testid: `mask-edit-down-${index + 1}`, enabled: !edit.last, perform: () => actions.moveEdit(edit.id, false) },
    { title: "消す", testid: `mask-edit-remove-${index + 1}`, destructive: true, perform: () => actions.removeEdit(edit.id) },
  ]);
  line.append(enabled, pick, menu);
  return line;
}

function editsBox(page: WhitePageJson, info: InfoState, actions: WhiteActions): HTMLElement {
  const add = rowMenu(
    "mask-draw",
    "手修正を足す",
    page.editTools.map((tool) => ({ title: tool.title, testid: `mask-draw-${tool.operation}-${tool.shape}`, perform: () => actions.chooseEditTool(tool.operation, tool.shape) })),
  );
  add.classList.add("add-menu");
  add.title = "手修正を地図に描く";
  if (page.editTools.length === 0) add.dataset.disabled = "true";
  const rows: HTMLElement[] = page.edits.map((edit, index) => editRow(edit, index, actions));
  if (page.noEdits !== null) rows.unshift(muted(page.noEdits, "mask-edits-empty"));
  return pageBox({ testid: "mask-edits" }, sectionCaption("手修正", infoButton("mask-edits", info, (topic) => actions.toggleInfo(topic)), add), ...rows);
}

export function whitePageView(actions: WhiteActions): PageView {
  let shown = "";
  let revealed: number | null = null;
  let menuFor: number | null = null;
  let listFocused = false;
  const render = (body: HTMLElement, state: EditorStateJson, force: boolean) => {
    const page = state.white;
    if (!page) {
      shown = "";
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.openInfo, menuFor]);
    if (!force && key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const parts: HTMLElement[] = [];
    if (page.drawingHiddenNotice !== null) {
      const notice = noticeLine(page.drawingHiddenNotice, "notice", "drawing-hidden-notice");
      notice.append(" ", button("隠して見る", "hide-again", () => actions.stopDrawingHidden()));
      parts.push(notice);
    }
    if (page.overviewNotice !== null) parts.push(noticeLine(page.overviewNotice, "notice", "white-overview"));
    if (page.notices.length > 0) {
      const notices = document.createElement("div");
      notices.dataset.testid = "mask-notices";
      notices.append(
        ...page.notices.map((notice) => {
          const line = noticeLine(notice.text, "warning", "mask-notice");
          line.addEventListener("click", () => actions.selectEdit(notice.edit));
          return line;
        }),
      );
      parts.push(notices);
    }
    if (page.ocadNotice !== null) parts.push(noticeLine(page.ocadNotice, "notice", "white-ocad"));
    let scrollTarget: HTMLElement | null = null;
    let listBox: HTMLElement | null = null;
    if (page.list !== null) {
      const list = page.list;
      const rows = document.createElement("div");
      rows.className = "mask-rows";
      rows.style.height = `${Math.min(Math.max(list.rows.length, 1), VISIBLE_ROWS) * ROW_HEIGHT}px`;
      const header = document.createElement("div");
      header.className = "mask-row mask-header";
      header.append(document.createElement("span"), ...["順", "コード", "形"].map((text) => Object.assign(document.createElement("span"), { textContent: text })));
      const box = document.createElement("div");
      box.className = "mask-list";
      box.tabIndex = 0;
      box.role = "listbox";
      box.setAttribute("aria-label", "コースの並び");
      box.dataset.testid = "mask-list";
      listBox = box;
      const focusList = () => {
        box.focus();
        listFocused = true;
      };
      const openMenu = (element: number) => {
        if (actions.rowMenu(element).length === 0) return;
        menuFor = element;
        render(body, state, true);
        const closeOutside = (event: PointerEvent) => {
          if (event.target instanceof Element && event.target.closest("[data-testid='mask-row-menu']")) return;
          document.removeEventListener("pointerdown", closeOutside, true);
          menuFor = null;
          render(body, state, true);
        };
        document.addEventListener("pointerdown", closeOutside, true);
      };
      for (const row of list.rows) {
        const line = rowLine(row, actions, openMenu, focusList);
        if (row.element === list.reveal) scrollTarget = line;
        rows.append(line);
        if (menuFor === row.element) rows.append(rowActions(row.element, actions, () => {
          menuFor = null;
          render(body, state, true);
        }));
      }
      box.append(header, rows);
      box.addEventListener("focus", () => {
        listFocused = true;
      });
      box.addEventListener("blur", () => {
        listFocused = false;
      });
      box.addEventListener("keydown", (event) => {
        const handled = listKey(event, actions);
        if (handled) {
          event.preventDefault();
          event.stopPropagation();
        }
      });
      parts.push(
        pageBox(
          { testid: "mask-sections" },
          sectionCaption("マスク区間", infoButton("mask-sections", info, (topic) => actions.toggleInfo(topic))),
          ...list.troubles.map((trouble) => noticeLine(trouble, "warning", "mask-trouble")),
          box,
          pageBox({ nested: true, testid: "mask-panel" }, ...panelContent(list.panel, page, info, actions), ...noteLine(list, actions)),
        ),
      );
    }
    if (page.white !== null) parts.push(whiteSettings(page.white, page, info, actions));
    parts.push(editsBox(page, info, actions));
    const restoreFocus = listFocused;
    const scrolled = body.querySelector<HTMLElement>(".mask-rows")?.scrollTop ?? 0;
    body.replaceChildren(...parts);
    const rowsBox = body.querySelector<HTMLElement>(".mask-rows");
    if (rowsBox) rowsBox.scrollTop = scrolled;
    if (restoreFocus && listBox) listBox.focus();
    const reveal = page.list?.reveal ?? null;
    if (reveal !== revealed) {
      revealed = reveal;
      scrollTarget?.scrollIntoView({ block: "nearest" });
    }
  };
  return (body, state) => render(body, state, false);
}

function listKey(event: KeyboardEvent, actions: WhiteActions): boolean {
  switch (event.key) {
    case "ArrowUp":
    case "ArrowDown":
      actions.moveRows(event.key === "ArrowUp", event.shiftKey);
      return true;
    case "Enter":
      actions.returnInList();
      return true;
    case "Backspace":
    case "Delete":
      actions.deleteSection();
      return true;
    case "Escape":
      actions.escape();
      return true;
    default:
      return false;
  }
}

function rowActions(element: number, actions: WhiteActions, close: () => void): HTMLElement {
  const items: RowAction[] = actions.rowMenu(element).map((item) => ({
    title: item.title,
    testid: `mask-row-action-${item.index}`,
    enabled: item.enabled,
    destructive: item.destructive,
    perform: () => {
      close();
      actions.runRowAction(element, item.index);
    },
  }));
  const menu = document.createElement("div");
  menu.className = "row-menu-items mask-row-menu";
  menu.role = "menu";
  menu.dataset.testid = "mask-row-menu";
  for (const action of items) {
    const item = button(action.title, action.testid, () => action.perform());
    item.role = "menuitem";
    item.disabled = action.enabled === false;
    if (action.destructive) item.dataset.destructive = "true";
    menu.append(item);
  }
  return menu;
}
