import { addButton, button, checkbox, formRow, infoButton, noticeLine, numberField, pageBox, rowMenu, sectionCaption, textField } from "./pageForm";
import type { PageView } from "./sidebar";
import type { CustomColorRowJson, CustomObjectEditorJson, CustomPageJson, CustomSymbolRowJson, CustomTierJson, EditorStateJson } from "./wasmTypes";

export type CustomActions = {
  addColor(): void;
  renameColor(id: string, name: string): void;
  setColorRgb(id: string, rgb: string): void;
  setColorTier(id: string, tier: string): void;
  shiftColor(id: string, upward: boolean): void;
  removeColor(id: string): void;
  addSymbol(shape: string): void;
  removeSymbol(id: string): void;
  renameSymbol(id: string, name: string): void;
  placeSymbol(id: string): void;
  setSymbolColor(id: string, part: string, color: string): void;
  setSymbolNumber(id: string, part: string, value: number): void;
  setSymbolToggle(id: string, part: string, on: boolean): void;
  setSymbolFont(id: string, fontName: string): void;
  setTextDraft(text: string): void;
  setObjectText(text: string): void;
  setObjectAlignment(alignment: string): void;
  setObjectRotation(degrees: number): void;
  setObjectOnEveryCourse(every: boolean): void;
  setObjectOnCourse(course: string, shown: boolean): void;
  removeObject(): void;
  toggleInfo(topic: string): void;
};

function select(testid: string, options: { value: string; label: string }[], chosen: string, change: (value: string) => void): HTMLSelectElement {
  const picker = document.createElement("select");
  picker.dataset.testid = testid;
  picker.append(...options.map((option) => Object.assign(document.createElement("option"), { value: option.value, textContent: option.label })));
  picker.value = chosen;
  picker.addEventListener("change", () => change(picker.value));
  return picker;
}

function muted(text: string): HTMLElement {
  return Object.assign(document.createElement("p"), { className: "caption-note", textContent: text });
}

function colorRow(color: CustomColorRowJson, tiers: CustomTierJson[], actions: CustomActions): HTMLElement {
  const line = document.createElement("div");
  line.className = "custom-color-row";
  line.dataset.testid = `custom-color-${color.name}`;
  const swatch = document.createElement("input");
  swatch.type = "color";
  swatch.value = color.rgb;
  swatch.dataset.testid = `custom-color-rgb-${color.name}`;
  swatch.addEventListener("change", () => actions.setColorRgb(color.id, swatch.value));
  const name = textField(`custom-color-name-${color.name}`, color.name, "名前", (text) => {
    if (text !== color.name) actions.renameColor(color.id, text);
  });
  const tier = select(
    `custom-color-tier-${color.name}`,
    tiers.map((each) => ({ value: each.name, label: each.shortLabel })),
    color.tier,
    (value) => actions.setColorTier(color.id, value),
  );
  tier.title = `段: ${tiers.find((each) => each.name === color.tier)?.label ?? ""}`;
  const menu = rowMenu(`custom-color-menu-${color.name}`, "色の操作", [
    { title: "上へ（後に描く）", testid: `custom-color-raise-${color.name}`, enabled: color.canRaise, perform: () => actions.shiftColor(color.id, true) },
    { title: "下へ（先に描く）", testid: `custom-color-lower-${color.name}`, enabled: color.canLower, perform: () => actions.shiftColor(color.id, false) },
    { title: "色を消す", testid: `custom-color-remove-${color.name}`, destructive: true, perform: () => actions.removeColor(color.id) },
  ]);
  line.append(swatch, name, tier, menu);
  return line;
}

function symbolSettings(symbol: CustomSymbolRowJson, page: CustomPageJson, actions: CustomActions): HTMLElement[] {
  const rows: HTMLElement[] = [
    formRow(
      "名前",
      textField(`custom-symbol-name-${symbol.name}`, symbol.name, "名前", (text) => {
        if (text !== symbol.name) actions.renameSymbol(symbol.id, text);
      }),
    ),
  ];
  for (const choice of symbol.colors) {
    const options = [...(choice.optional ? [{ value: "", label: "なし" }] : []), ...page.colors.map((color) => ({ value: color.id, label: color.name }))];
    rows.push(formRow(choice.title, select(`custom-symbol-${choice.part}`, options, choice.chosen ?? "", (value) => actions.setSymbolColor(symbol.id, choice.part, value))));
  }
  if (symbol.fontName !== null) {
    rows.push(
      formRow(
        "フォント",
        textField("custom-symbol-font", symbol.fontName, "フォント", (text) => {
          if (text !== symbol.fontName) actions.setSymbolFont(symbol.id, text);
        }),
      ),
    );
  }
  for (const number of symbol.numbers) {
    rows.push(
      formRow(
        number.title,
        numberField(`custom-number-${number.part}`, String(number.value), number.unit, (text) => {
          const value = Number(text);
          if (Number.isFinite(value) && value > 0) actions.setSymbolNumber(symbol.id, number.part, value);
        }),
      ),
    );
  }
  for (const toggle of symbol.toggles) rows.push(checkbox(toggle.title, toggle.on, `custom-symbol-${toggle.part}`, (on) => actions.setSymbolToggle(symbol.id, toggle.part, on)));
  if (symbol.textDraft !== null) {
    const draft = textField("custom-text-draft", symbol.textDraft, "置く文字", () => {});
    draft.addEventListener("input", () => actions.setTextDraft(draft.value));
    rows.push(formRow("置く文字", draft));
  }
  return rows;
}

function symbolRow(symbol: CustomSymbolRowJson, open: boolean, page: CustomPageJson, actions: CustomActions, toggle: () => void): HTMLElement {
  const wrap = document.createElement("div");
  wrap.className = "custom-symbol-row";
  wrap.dataset.testid = `custom-symbol-${symbol.name}`;
  const line = document.createElement("div");
  line.className = "custom-symbol-line";
  const opener = button(`${open ? "▾" : "▸"} ${symbol.name}`, `custom-symbol-open-${symbol.name}`, toggle);
  opener.setAttribute("aria-expanded", String(open));
  const shape = Object.assign(document.createElement("span"), { className: "muted", textContent: symbol.shapeLabel });
  const place = button("置く", `custom-place-${symbol.shape}`, () => actions.placeSymbol(symbol.id));
  place.setAttribute("aria-pressed", String(symbol.placing));
  const menu = rowMenu(`custom-symbol-menu-${symbol.name}`, "記号の操作", [
    { title: "記号を消す", testid: `custom-symbol-remove-${symbol.name}`, destructive: true, perform: () => actions.removeSymbol(symbol.id) },
  ]);
  line.append(opener, shape, place, menu);
  wrap.append(line);
  if (open) wrap.append(pageBox({ nested: true }, ...symbolSettings(symbol, page, actions)));
  return wrap;
}

function objectEditor(object: CustomObjectEditorJson, actions: CustomActions): HTMLElement {
  const menu = rowMenu("custom-object-menu", "オブジェクトの操作", [
    { title: "オブジェクトを消す", testid: "custom-object-remove", destructive: true, perform: () => actions.removeObject() },
  ]);
  const rows: HTMLElement[] = [];
  if (object.text !== null) {
    const text = document.createElement("textarea");
    text.value = object.text;
    text.rows = 2;
    text.dataset.testid = "custom-object-text";
    const commit = button("文字を確定", "custom-object-commit-text", () => actions.setObjectText(text.value));
    commit.disabled = true;
    text.addEventListener("input", () => {
      commit.disabled = text.value === object.text;
    });
    rows.push(formRow("文字", text, commit));
    const alignment = document.createElement("span");
    alignment.className = "segmented";
    alignment.role = "group";
    alignment.setAttribute("aria-label", "揃え");
    for (const choice of object.alignments) {
      const press = button(choice.label, `custom-object-align-${choice.name}`, () => {
        if (choice.name !== object.alignment) actions.setObjectAlignment(choice.name);
      });
      press.setAttribute("aria-pressed", String(choice.name === object.alignment));
      alignment.append(press);
    }
    rows.push(formRow("揃え", alignment));
  }
  rows.push(
    formRow(
      "回転",
      numberField("custom-object-rotation", String(object.rotationDegrees), "度（左回り）", (value) => {
        const degrees = Number(value);
        if (Number.isFinite(degrees)) actions.setObjectRotation(degrees);
      }),
    ),
  );
  rows.push(checkbox("全コースに出す", object.allCourses, "custom-object-every-course", (every) => actions.setObjectOnEveryCourse(every)));
  for (const course of object.courses) rows.push(checkbox(course.name, course.shown, `custom-object-course-${course.id}`, (shown) => actions.setObjectOnCourse(course.id, shown)));
  const box = pageBox({ testid: "custom-selected-object" }, sectionCaption(object.caption, menu), ...rows);
  return box;
}

export function customPageView(actions: CustomActions): PageView {
  let shown = "";
  const opened = new Set<string>();
  const render = (body: HTMLElement, state: EditorStateJson, force: boolean) => {
    const page = state.custom;
    if (!page) return body.replaceChildren();
    const key = JSON.stringify([page, state.page.openInfo, [...opened]]);
    if (!force && key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const colors = pageBox(
      { testid: "custom-colors" },
      sectionCaption("色", infoButton("custom-colors", info, (topic) => actions.toggleInfo(topic)), addButton("色を足す", "custom-add-color", () => actions.addColor())),
      ...(page.colors.length === 0 ? [muted("まだありません")] : page.colors.map((color) => colorRow(color, page.tiers, actions))),
    );
    const boxes: HTMLElement[] = [colors];
    if (page.belowUnderlayNotice !== null) boxes.push(noticeLine(page.belowUnderlayNotice, "warning", "custom-below-underlay-notice"));
    const addSymbol = rowMenu(
      "custom-add-symbol",
      "記号を足す",
      page.shapes.map((shape) => ({ title: shape.label, testid: `custom-add-symbol-${shape.name}`, perform: () => actions.addSymbol(shape.name) })),
    );
    addSymbol.classList.add("add-menu");
    boxes.push(
      pageBox(
        { testid: "custom-symbols" },
        sectionCaption("記号", addSymbol),
        ...(page.symbols.length === 0
          ? [muted("まだありません")]
          : page.symbols.map((symbol) =>
              symbolRow(symbol, opened.has(symbol.id) || symbol.placing, page, actions, () => {
                if (opened.has(symbol.id)) opened.delete(symbol.id);
                else opened.add(symbol.id);
                render(body, state, true);
              }),
            )),
      ),
    );
    if (page.selected !== null) boxes.push(objectEditor(page.selected, actions));
    if (page.substitutedFonts.length > 0) {
      const list = document.createElement("div");
      list.dataset.testid = "custom-font-substitutions";
      list.append(...page.substitutedFonts.map((line) => muted(line)));
      boxes.push(pageBox({ testid: "custom-fonts" }, sectionCaption("置き換えたフォント"), list));
    }
    body.replaceChildren(...boxes);
  };
  return (body, state) => render(body, state, false);
}
