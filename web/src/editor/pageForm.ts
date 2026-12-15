import type { ChoiceJson, LengthJson } from "./wasmTypes";

export const PAGE_STYLE = {
  labelWidth: 84,
  numberWidth: 64,
  columnSpacing: 8,
  boxPadding: 10,
  nestedPadding: 8,
  labelFont: "12px system-ui, -apple-system, sans-serif",
} as const;

let measuring: CanvasRenderingContext2D | null = null;

export function naturalLabelWidth(label: string): number {
  if (label === "") return 0;
  measuring ??= document.createElement("canvas").getContext("2d");
  if (!measuring) return PAGE_STYLE.labelWidth;
  measuring.font = PAGE_STYLE.labelFont;
  return Math.min(Math.ceil(measuring.measureText(label).width) + 1, PAGE_STYLE.labelWidth);
}

export type RowAction = { title: string; testid: string; destructive?: boolean; enabled?: boolean; perform(): void };

export function button(text: string, testid: string, action: () => void): HTMLButtonElement {
  const made = document.createElement("button");
  made.type = "button";
  made.textContent = text;
  made.dataset.testid = testid;
  made.addEventListener("click", action);
  return made;
}

export function filePicker(testid: string, accept: string, onFile: (file: File) => void): HTMLInputElement {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = accept;
  input.hidden = true;
  input.dataset.testid = testid;
  input.addEventListener("change", () => {
    const file = input.files?.[0];
    input.value = "";
    if (file) onFile(file);
  });
  return input;
}

export function formRow(label: string, ...content: HTMLElement[]): HTMLElement {
  const row = document.createElement("div");
  row.className = "form-row";
  row.dataset.form = "row";
  row.dataset.labelWidth = String(naturalLabelWidth(label));
  const caption = document.createElement("span");
  caption.className = "form-label";
  caption.textContent = label;
  const value = document.createElement("div");
  value.className = "form-value";
  value.append(...content);
  row.append(caption, value);
  return row;
}

export function pageBox(options: { nested?: boolean; testid?: string }, ...content: HTMLElement[]): HTMLElement {
  const box = document.createElement("section");
  box.className = options.nested ? "page-box nested" : "page-box";
  box.dataset.form = "box";
  if (options.testid) box.dataset.testid = options.testid;
  box.append(...content);
  if (options.nested) fitLabelColumn(box);
  return box;
}

export function fitLabelColumn(box: HTMLElement): void {
  const widths = [...box.querySelectorAll<HTMLElement>(":scope > .form-row")].map((row) => Number(row.dataset.labelWidth ?? "0"));
  const widest = Math.max(0, ...widths);
  if (widest > 0) box.style.setProperty("--label-column", `${widest}px`);
}

export function sectionCaption(title: string, ...accessories: HTMLElement[]): HTMLElement {
  const caption = document.createElement("div");
  caption.className = "section-caption";
  caption.dataset.form = "caption";
  const heading = document.createElement("h3");
  heading.textContent = title;
  caption.append(heading, ...accessories);
  return caption;
}

export function addButton(help: string, testid: string, action: () => void): HTMLButtonElement {
  const add = button("＋", testid, action);
  add.className = "add-button";
  add.title = help;
  add.setAttribute("aria-label", help);
  return add;
}

export function numberField(testid: string, value: string, unit: string, commit: (text: string) => void): HTMLElement {
  const field = document.createElement("input");
  field.type = "text";
  field.inputMode = "decimal";
  field.className = "number-field";
  field.value = value;
  field.dataset.testid = testid;
  field.addEventListener("change", () => commit(field.value));
  const wrap = document.createElement("span");
  wrap.className = "number-with-unit";
  const unitText = document.createElement("span");
  unitText.className = "muted";
  unitText.dataset.testid = `unit-${testid}`;
  unitText.textContent = unit;
  wrap.append(field, unitText);
  return wrap;
}

export function textField(testid: string, value: string, placeholder: string, commit: (text: string) => void): HTMLInputElement {
  const field = document.createElement("input");
  field.type = "text";
  field.value = value;
  field.placeholder = placeholder;
  field.dataset.testid = testid;
  field.addEventListener("change", () => commit(field.value));
  return field;
}

export function checkbox(title: string, checked: boolean, testid: string, change: (checked: boolean) => void): HTMLElement {
  const input = document.createElement("input");
  input.type = "checkbox";
  input.checked = checked;
  input.dataset.testid = testid;
  input.addEventListener("change", () => change(input.checked));
  const label = document.createElement("label");
  label.className = "form-checkbox";
  label.append(input, ` ${title}`);
  return formRow("", label);
}

export type InfoState = { openInfo: string | null; infoText: string | null };

export function infoButton(topic: string, state: InfoState, toggle: (topic: string) => void): HTMLElement {
  const wrap = document.createElement("span");
  wrap.className = "info";
  const open = state.openInfo === topic;
  const press = button("ⓘ", `info-${topic}`, () => toggle(topic));
  press.className = "info-button";
  press.setAttribute("aria-label", "説明");
  press.setAttribute("aria-expanded", String(open));
  wrap.append(press);
  if (open && state.infoText !== null) {
    const note = document.createElement("div");
    note.className = "info-note";
    note.role = "note";
    note.dataset.testid = "info-note";
    note.textContent = state.infoText;
    wrap.append(note);
  }
  return wrap;
}

export function rowMenu(testid: string, label: string, actions: RowAction[]): HTMLElement {
  const menu = document.createElement("details");
  menu.className = "row-menu";
  menu.dataset.form = "row-menu";
  const summary = document.createElement("summary");
  summary.textContent = "…";
  summary.setAttribute("aria-label", label);
  summary.dataset.testid = testid;
  const items = document.createElement("div");
  items.className = "row-menu-items";
  items.role = "menu";
  for (const action of actions) {
    const item = button(action.title, action.testid, () => {
      menu.open = false;
      action.perform();
    });
    item.role = "menuitem";
    item.disabled = action.enabled === false;
    if (action.destructive) item.dataset.destructive = "true";
    items.append(item);
  }
  menu.append(summary, items);
  return menu;
}

export function noticeLine(text: string, tone: "warning" | "notice", testid: string): HTMLElement {
  const line = document.createElement("p");
  line.className = `notice-line ${tone}`;
  line.dataset.testid = testid;
  line.textContent = text;
  return line;
}

export function select(testid: string, label: string, choices: ChoiceJson[], chosen: string, change: (value: string) => void): HTMLSelectElement {
  const picker = document.createElement("select");
  picker.dataset.testid = testid;
  picker.setAttribute("aria-label", label);
  picker.append(...choices.map((choice) => Object.assign(document.createElement("option"), { value: choice.value, textContent: choice.title })));
  picker.value = chosen;
  picker.addEventListener("change", () => change(picker.value));
  return picker;
}

export function segmented(testid: string, choices: ChoiceJson[], chosen: string, change: (value: string) => void): HTMLElement {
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

export function muted(text: string, testid: string): HTMLElement {
  const note = Object.assign(document.createElement("p"), { className: "page-note", textContent: text });
  note.dataset.testid = testid;
  return note;
}

export function lengthField(testid: string, length: LengthJson, units: ChoiceJson[], info: HTMLElement, setValue: (value: number) => void, setUnit: (unit: string) => void): HTMLElement {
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
