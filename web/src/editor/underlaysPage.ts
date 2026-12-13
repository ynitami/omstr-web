import type { EditorStateJson, UnderlayRowJson } from "./wasmTypes";
import type { PageView } from "./sidebar";

export type UnderlayActions = {
  addFile(file: File): void;
  relinkFile(id: string, file: File): void;
  remove(id: string): void;
  acceptExtent(id: string): void;
  startRegistration(id: string): void;
  setDisplay(id: string, dimPercent: number, grayscale: boolean): void;
  setPurpleBlend(id: string, multiply: boolean): void;
  setLowerPurplePosition(id: string, position: number): void;
  reducedTo(id: string): [width: number, height: number] | undefined;
};

const ACCEPTED = ".ocd,.pdf,.png,.jpg,.jpeg,.tif,.tiff,image/png,image/jpeg,image/tiff,application/pdf";

function filePicker(testid: string, onFile: (file: File) => void): HTMLInputElement {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ACCEPTED;
  input.hidden = true;
  input.dataset.testid = testid;
  input.addEventListener("change", () => {
    const file = input.files?.[0];
    input.value = "";
    if (file) onFile(file);
  });
  return input;
}

function button(text: string, testid: string, action: () => void): HTMLButtonElement {
  const made = document.createElement("button");
  made.type = "button";
  made.textContent = text;
  made.dataset.testid = testid;
  made.addEventListener("click", action);
  return made;
}

function formRow(label: string, ...content: HTMLElement[]): HTMLElement {
  const row = document.createElement("div");
  row.className = "form-row";
  const caption = document.createElement("span");
  caption.className = "form-label";
  caption.textContent = label;
  const value = document.createElement("div");
  value.className = "form-value";
  value.append(...content);
  row.append(caption, value);
  return row;
}

function statusBlock(row: UnderlayRowJson, actions: UnderlayActions): HTMLElement | null {
  const { status } = row;
  if (status.kind === "loaded" || status.kind === "loading") return null;
  const block = document.createElement("div");
  block.className = `underlay-status ${status.kind}`;
  block.dataset.testid = "underlay-status";
  const text = document.createElement("p");
  text.textContent = status.text;
  block.append(text);
  if (row.status.kind === "missing") {
    const picker = filePicker("underlay-relink-file", (file) => actions.relinkFile(row.id, file));
    block.append(button("場所を指定…", "underlay-relink", () => picker.click()), picker);
  }
  if (row.status.kind === "changedExtent") {
    block.append(button("このまま使う", "underlay-accept-extent", () => actions.acceptExtent(row.id)), button("対応点で合わせ直す", "underlay-reregister", () => actions.startRegistration(row.id)));
  }
  return block;
}

function purpleRows(row: UnderlayRowJson, actions: UnderlayActions): HTMLElement[] {
  if (row.kind !== "ocad") return [];
  const blend = document.createElement("select");
  blend.dataset.testid = "underlay-purple-blend";
  blend.append(Object.assign(document.createElement("option"), { value: "insert", textContent: "色の間に差し込む" }), Object.assign(document.createElement("option"), { value: "multiply", textContent: "一番上に乗算" }));
  blend.value = row.purpleBlend;
  blend.addEventListener("change", () => actions.setPurpleBlend(row.id, blend.value === "multiply"));
  const rows = [formRow("紫の重ね方", blend)];
  if (row.purpleBlend === "insert") {
    const position = document.createElement("select");
    position.dataset.testid = "underlay-purple-position";
    position.append(
      Object.assign(document.createElement("option"), { value: "0", textContent: "すべての色の上" }),
      ...row.colors.map((name, index) => Object.assign(document.createElement("option"), { value: String(index + 1), textContent: `${index + 1}. ${name} の下` })),
    );
    position.value = String(row.lowerPurplePosition);
    position.addEventListener("change", () => actions.setLowerPurplePosition(row.id, Number(position.value)));
    rows.push(formRow("紫の位置", position));
  }
  return rows;
}

function underlayRow(row: UnderlayRowJson, actions: UnderlayActions): HTMLElement {
  const box = document.createElement("section");
  box.className = "page-box underlay-row";
  box.dataset.testid = "underlay-row";
  box.dataset.id = row.id;
  box.dataset.status = row.status.kind;
  box.dataset.reference = String(row.reference);
  const head = document.createElement("div");
  head.className = "underlay-head";
  const name = document.createElement("strong");
  name.className = "underlay-name";
  name.textContent = row.name;
  name.title = row.name;
  head.append(name);
  if (row.reference) {
    const reference = document.createElement("span");
    reference.className = "muted";
    reference.textContent = "基準";
    head.append(reference);
  }
  const menu = document.createElement("details");
  menu.className = "row-menu";
  const summary = document.createElement("summary");
  summary.textContent = "…";
  summary.setAttribute("aria-label", "下絵の操作");
  summary.dataset.testid = "underlay-menu";
  menu.append(summary, button("外す", "underlay-remove", () => actions.remove(row.id)));
  head.append(menu);
  const dim = document.createElement("input");
  dim.type = "range";
  dim.min = "0";
  dim.max = "90";
  dim.value = String(row.dimPercent);
  dim.dataset.testid = "underlay-dim";
  const dimValue = document.createElement("span");
  dimValue.className = "muted";
  dimValue.textContent = `${Math.round(row.dimPercent)} %`;
  dim.addEventListener("change", () => actions.setDisplay(row.id, Number(dim.value), row.grayscale));
  const grayscale = document.createElement("input");
  grayscale.type = "checkbox";
  grayscale.checked = row.grayscale;
  grayscale.dataset.testid = "underlay-grayscale";
  grayscale.addEventListener("change", () => actions.setDisplay(row.id, row.dimPercent, grayscale.checked));
  const grayLabel = document.createElement("label");
  grayLabel.append(grayscale, " グレースケール");
  const parts: HTMLElement[] = [head];
  const status = statusBlock(row, actions);
  if (status) parts.push(status);
  const reduced = actions.reducedTo(row.id);
  if (reduced) {
    const note = document.createElement("p");
    note.className = "muted";
    note.dataset.testid = "underlay-reduced";
    note.textContent = `画素が多すぎるので、${reduced[0]}×${reduced[1]} 画素に縮めて描きました`;
    parts.push(note);
  }
  parts.push(formRow("薄く", dim, dimValue), formRow("表示", grayLabel), ...purpleRows(row, actions));
  if (!row.reference) parts.push(formRow("", button("対応点で合わせる", "underlay-register", () => actions.startRegistration(row.id))));
  box.append(...parts);
  return box;
}

export function underlaysPageView(actions: UnderlayActions): PageView {
  let shown = "";
  return (body, state: EditorStateJson) => {
    const key = JSON.stringify([state.underlays, state.underlays.map((row) => actions.reducedTo(row.id) ?? null)]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const caption = document.createElement("div");
    caption.className = "section-caption";
    const title = document.createElement("h3");
    title.textContent = "下絵";
    const picker = filePicker("underlay-file", (file) => actions.addFile(file));
    const add = button("＋", "underlay-add", () => picker.click());
    add.title = "下絵を足す…";
    add.setAttribute("aria-label", "下絵を足す…");
    caption.append(title, add, picker);
    body.replaceChildren(caption, ...state.underlays.map((row) => underlayRow(row, actions)));
  };
}
