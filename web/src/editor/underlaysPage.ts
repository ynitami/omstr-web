import type { EditorStateJson, MapScaleJson, UnderlayRowJson } from "./wasmTypes";
import { addButton, button, filePicker, formRow, noticeLine, pageBox, rowMenu, sectionCaption } from "./pageForm";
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
  setMapScale(text: string): void;
  adoptMapScale(): void;
};

function mapScaleBox(mapScale: MapScaleJson, actions: UnderlayActions): HTMLElement {
  const field = document.createElement("input");
  field.type = "text";
  field.inputMode = "numeric";
  field.className = "number-field";
  field.dataset.testid = "map-scale";
  field.setAttribute("aria-label", "地図の縮尺");
  field.value = String(mapScale.scale);
  field.addEventListener("change", () => {
    actions.setMapScale(field.value);
    field.value = String(mapScale.scale);
  });
  const rows = [formRow("地図の縮尺", Object.assign(document.createElement("span"), { className: "muted", textContent: "1:" }), field)];
  if (mapScale.disagreement) {
    const notice = noticeLine(mapScale.disagreement.text, "warning", "map-scale-disagreement");
    notice.append(" ", button(mapScale.disagreement.adopt, "map-scale-adopt", () => actions.adoptMapScale()));
    rows.push(notice);
  }
  return pageBox({ testid: "map-scale-box" }, ...rows);
}

const ACCEPTED = ".ocd,.pdf,.png,.jpg,.jpeg,.tif,.tiff,image/png,image/jpeg,image/tiff,application/pdf";

function statusBlock(row: UnderlayRowJson, actions: UnderlayActions, picker: HTMLInputElement): HTMLElement | null {
  const { status } = row;
  if (status.kind === "loaded" || status.kind === "loading") return null;
  const block = document.createElement("div");
  block.className = `underlay-status ${status.kind}`;
  block.dataset.testid = "underlay-status";
  const text = document.createElement("p");
  text.textContent = status.text;
  block.append(text);
  if (row.status.kind === "missing") block.append(button("場所を指定…", "underlay-relink", () => picker.click()));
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
  const box = pageBox({ testid: "underlay-row" });
  box.classList.add("underlay-row");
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
  const picker = filePicker("underlay-relink-file", ACCEPTED, (file) => actions.relinkFile(row.id, file));
  head.append(
    rowMenu("underlay-menu", "下絵の操作", [
      { title: "ファイルを選び直す…", testid: "underlay-replace", perform: () => picker.click() },
      { title: "外す", testid: "underlay-remove", destructive: true, perform: () => actions.remove(row.id) },
    ]),
    picker,
  );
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
  const status = statusBlock(row, actions, picker);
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
    const key = JSON.stringify([state.underlays, state.mapScale, state.underlays.map((row) => actions.reducedTo(row.id) ?? null)]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const picker = filePicker("underlay-file", ACCEPTED, (file) => actions.addFile(file));
    const caption = sectionCaption("下絵", addButton("下絵を足す…", "underlay-add", () => picker.click()), picker);
    body.replaceChildren(caption, mapScaleBox(state.mapScale, actions), ...state.underlays.map((row) => underlayRow(row, actions)));
  };
}
