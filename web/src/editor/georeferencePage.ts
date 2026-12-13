import { addButton, button, formRow, infoButton, pageBox, rowMenu, sectionCaption } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, GeoreferencePageJson, GeoreferenceRowJson } from "./wasmTypes";

export type GeoreferenceActions = {
  setManual(manual: boolean): void;
  startPoint(): void;
  addPoint(text: string): string | null;
  removePoint(id: string): void;
  toggleInfo(topic: string): void;
};

function modePicker(page: GeoreferencePageJson, actions: GeoreferenceActions): HTMLElement {
  const picker = document.createElement("span");
  picker.className = "segmented";
  picker.role = "group";
  picker.setAttribute("aria-label", "緯度経度の求め方");
  for (const [manual, title, testid] of [[false, "自動", "georeference-automatic"], [true, "手動", "georeference-manual"]] as const) {
    const choice = button(title, testid, () => {
      if (page.manual !== manual) actions.setManual(manual);
    });
    choice.setAttribute("aria-pressed", String(page.manual === manual));
    picker.append(choice);
  }
  return picker;
}

function pointRow(row: GeoreferenceRowJson, index: number, actions: GeoreferenceActions): HTMLElement {
  const line = document.createElement("div");
  line.className = "georeference-row";
  line.dataset.testid = `georeference-row-${index + 1}`;
  const number = Object.assign(document.createElement("span"), { className: "muted", textContent: String(index + 1) });
  const coordinate = Object.assign(document.createElement("span"), { className: "coordinate", textContent: row.coordinate });
  coordinate.dataset.testid = `georeference-coordinate-${index + 1}`;
  const residual = Object.assign(document.createElement("span"), { className: "caption-note", textContent: row.residual ?? "" });
  residual.dataset.testid = `georeference-residual-${index + 1}`;
  const menu = rowMenu(`georeference-menu-${index + 1}`, "点の操作", [
    { title: "消す", testid: `georeference-remove-${index + 1}`, destructive: true, perform: () => actions.removePoint(row.id) },
  ]);
  line.append(number, coordinate, residual, menu);
  return line;
}

export function georeferencePageView(actions: GeoreferenceActions): PageView {
  let shown = "";
  let typed = "";
  return (body, state: EditorStateJson) => {
    const page = state.georeference;
    const key = JSON.stringify([page, state.page.openInfo]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const status = Object.assign(document.createElement("p"), { className: "caption-note", textContent: page.status });
    status.dataset.testid = "georeference-status";
    const boxes = [pageBox({}, formRow("求め方", modePicker(page, actions)), formRow("", status))];
    if (page.manual) {
      const caption = sectionCaption(
        "緯度経度の点",
        infoButton("georeference-points", info, (topic) => actions.toggleInfo(topic)),
        addButton("地図に点を置く", "georeference-add", () => actions.startPoint()),
      );
      const list = document.createElement("div");
      list.className = "georeference-list";
      list.dataset.testid = "georeference-points";
      list.append(...page.rows.map((row, index) => pointRow(row, index, actions)));
      const content: HTMLElement[] = [caption, list];
      if (page.pending !== null || page.placing) {
        const hint = Object.assign(document.createElement("p"), { textContent: page.pending === null ? "地図で点を置いてください" : "地図で置いた点" });
        hint.dataset.testid = "georeference-pending";
        const field = document.createElement("input");
        field.type = "text";
        field.placeholder = "35.6812, 139.7671";
        field.value = typed;
        field.dataset.testid = "georeference-coordinate";
        const add = button("追加", "georeference-add-point", () => {
          if (actions.addPoint(field.value) === null) typed = "";
        });
        add.disabled = page.pending === null;
        field.addEventListener("input", () => {
          typed = field.value;
        });
        field.addEventListener("keydown", (event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          add.click();
        });
        content.push(hint, formRow("緯度, 経度", field), formRow("", add));
      }
      boxes.push(pageBox({}, ...content));
    }
    body.replaceChildren(...boxes);
  };
}
