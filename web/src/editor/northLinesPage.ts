import { button, checkbox, formRow, infoButton, lengthField, muted, noticeLine, pageBox, sectionCaption, segmented, select, type InfoState } from "./pageForm";
import type { PageView } from "./sidebar";
import type { CourseNorthLinesJson, DrawnNorthLinesJson, EditorStateJson, NorthLineUnderlayJson } from "./wasmTypes";

export type NorthLinesActions = {
  setOmits(omits: boolean): void;
  openMapSymbols(): void;
  setMode(underlay: string, mode: string): void;
  setCode(underlay: string, code: string, on: boolean): void;
  setExtent(extent: string): void;
  setLength(which: "spacing" | "lineWidth", value: number): void;
  setUnit(which: "spacing" | "lineWidth", unit: string): void;
  setAngle(degrees: number): void;
  setReference(reference: string): void;
  setPurpleSide(side: string): void;
  setColor(color: string): void;
  stopDrawingHidden(): void;
  toggleInfo(topic: string): void;
};

function courseBox(course: CourseNorthLinesJson, info: InfoState, actions: NorthLinesActions): HTMLElement {
  const choices = [
    { value: "draw", title: "描く" },
    { value: "omit", title: "描かない" },
  ];
  const parts: HTMLElement[] = [
    sectionCaption("このコース"),
    formRow("磁北線", segmented("course-north-lines", choices, course.omits ? "omit" : "draw", (value) => actions.setOmits(value === "omit")), infoButton("course-north-lines", info, (topic) => actions.toggleInfo(topic))),
  ];
  if (course.omits) {
    const omitted = document.createElement("div");
    omitted.dataset.testid = "omitted-north-lines";
    const rows = document.createElement("div");
    rows.className = "omitted-north-line-rows";
    rows.append(...course.omittedRows.map((row) => Object.assign(document.createElement("p"), { className: "page-value", textContent: row })));
    omitted.append(formRow("描かない記号", rows), formRow("引く磁北線", Object.assign(document.createElement("span"), { textContent: "このコースでは引きません" })));
    parts.push(omitted);
  }
  if (course.hidden !== null) {
    const link = button("地図の記号を開く →", "north-lines-open-map-symbols", () => actions.openMapSymbols());
    link.className = "link";
    const hidden = formRow("", muted(course.hidden, "north-lines-hidden-text"), link);
    hidden.dataset.testid = "north-lines-hidden-everywhere";
    parts.push(hidden);
  }
  return pageBox({ testid: "course-north-line-box" }, ...parts);
}

function underlayBox(underlay: NorthLineUnderlayJson, info: InfoState, actions: NorthLinesActions): HTMLElement {
  const title = document.createElement("p");
  title.className = "north-line-underlay-title";
  title.append(Object.assign(document.createElement("strong"), { textContent: underlay.name }), " ", Object.assign(document.createElement("span"), { className: "muted", textContent: "OCAD の下絵" }));
  const value: HTMLElement[] = [select(`north-line-mode-${underlay.id}`, "下絵の線", underlay.modes, underlay.mode, (mode) => actions.setMode(underlay.id, mode)), infoButton("north-line-symbols", info, (topic) => actions.toggleInfo(topic))];
  const details: HTMLElement[] = [];
  if (underlay.note !== null) details.push(muted(underlay.note, `north-line-note-${underlay.id}`));
  for (const option of underlay.options) details.push(checkbox(option.title, option.on, `north-line-code-${option.code}`, (on) => actions.setCode(underlay.id, option.code, on)));
  return pageBox({ testid: `north-line-underlay-${underlay.id}` }, title, formRow("下絵の線", ...value), ...details);
}

function angleField(drawn: DrawnNorthLinesJson, actions: NorthLinesActions): HTMLInputElement {
  const field = document.createElement("input");
  field.type = "text";
  field.inputMode = "decimal";
  field.className = "number-field";
  field.value = drawn.angle;
  field.dataset.testid = "drawn-north-angle";
  field.setAttribute("aria-label", "角度");
  field.addEventListener("change", () => {
    const value = Number(field.value);
    if (field.value.trim() !== "" && Number.isFinite(value)) actions.setAngle(value);
    else field.value = drawn.angle;
  });
  return field;
}

function drawnBox(drawn: DrawnNorthLinesJson, info: InfoState, actions: NorthLinesActions): HTMLElement {
  const extent: HTMLElement[] = [select("drawn-north-lines", "引く磁北線", drawn.extents, drawn.extent, (value) => actions.setExtent(value)), infoButton("drawn-north-lines", info, (topic) => actions.toggleInfo(topic))];
  const parts: HTMLElement[] = [formRow("引く線", ...extent)];
  if (drawn.omitted !== null) parts.push(formRow("", muted(drawn.omitted, "drawn-north-lines-omitted")));
  if (drawn.drawn) {
    const none = document.createElement("span");
    parts.push(
      lengthField("drawn-north-spacing", drawn.spacing, drawn.units, none.cloneNode() as HTMLElement, (value) => actions.setLength("spacing", value), (unit) => actions.setUnit("spacing", unit)),
      lengthField("drawn-north-width", drawn.lineWidth, drawn.units, none.cloneNode() as HTMLElement, (value) => actions.setLength("lineWidth", value), (unit) => actions.setUnit("lineWidth", unit)),
      formRow("角度", angleField(drawn, actions), Object.assign(document.createElement("span"), { className: "muted", textContent: "度" }), select("drawn-north-reference", "基準", drawn.references, drawn.reference, (value) => actions.setReference(value))),
      formRow("紫との順", segmented("drawn-north-purple", drawn.purpleSides, drawn.purpleSide, (value) => actions.setPurpleSide(value))),
    );
    const color = document.createElement("input");
    color.type = "color";
    color.value = drawn.color;
    color.dataset.testid = "drawn-north-color";
    color.setAttribute("aria-label", "色");
    color.addEventListener("change", () => actions.setColor(color.value));
    parts.push(formRow("色", color));
  }
  return pageBox({ testid: "drawn-north-line-box" }, ...parts);
}

export function northLinesPageView(actions: NorthLinesActions): PageView {
  let shown = "";
  return (body: HTMLElement, state: EditorStateJson) => {
    const page = state.northLines;
    if (!page) {
      shown = "";
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.openInfo]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const parts: HTMLElement[] = [];
    if (page.drawingHiddenNotice !== null) {
      const notice = noticeLine(page.drawingHiddenNotice, "notice", "drawing-hidden-notice");
      notice.append(" ", button("隠して見る", "hide-again", () => actions.stopDrawingHidden()));
      parts.push(notice);
    }
    if (page.notOcad !== null) parts.push(noticeLine(page.notOcad, "notice", "north-lines-not-ocad"));
    if (page.undetermined !== null) parts.push(noticeLine(page.undetermined, "warning", "north-lines-undetermined"));
    const shared = [...page.underlays.map((underlay) => underlayBox(underlay, info, actions)), drawnBox(page.drawn, info, actions)];
    if (page.course !== null) {
      const caption = sectionCaption("全コース共通");
      caption.dataset.testid = "north-lines-shared";
      parts.push(courseBox(page.course, info, actions), caption, ...shared);
    } else parts.push(...shared);
    body.replaceChildren(...parts);
  };
}
