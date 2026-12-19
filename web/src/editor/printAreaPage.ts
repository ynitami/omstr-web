import { button, formRow, infoButton, muted, noticeLine, pageBox, sectionCaption, segmented, type InfoState } from "./pageForm";
import type { PageView } from "./sidebar";
import type { DescriptionTableJson, EditorStateJson, PrintFrameJson } from "./wasmTypes";

export type PrintAreaActions = {
  choosePaper(size: string, orientation: string): void;
  moveFrame(): void;
  reset(): void;
  stepCell(larger: boolean): void;
  removeDescriptions(): void;
  toggleInfo(topic: string): void;
};

function framePanel(frame: PrintFrameJson, actions: PrintAreaActions): HTMLElement {
  const paper = document.createElement("div");
  paper.className = "segmented-pair";
  paper.append(
    segmented("print-paper-size", frame.sizes, frame.size, (size) => actions.choosePaper(size, frame.orientation)),
    segmented("print-paper-orientation", frame.orientations, frame.orientation, (orientation) => actions.choosePaper(frame.size, orientation)),
  );
  const title = muted(frame.title, "print-area-title");
  const move = button(frame.moving ? "枠の中を地図で引いてください" : "地図で枠を動かす", "print-area-move", () => actions.moveFrame());
  move.disabled = frame.moving;
  const reset = button("最初の枠に戻す", "print-area-reset", () => actions.reset());
  reset.disabled = !frame.canReset;
  const buttons = document.createElement("div");
  buttons.className = "button-row";
  buttons.append(move, reset);
  const parts: HTMLElement[] = [sectionCaption("印刷範囲"), formRow("用紙", paper), formRow("", title), formRow("", buttons)];
  if (frame.note !== null) parts.push(muted(frame.note, "print-area-note"));
  if (frame.warning !== null) parts.push(noticeLine(frame.warning, "warning", "print-area-warning"));
  return pageBox({ testid: "print-area-panel" }, ...parts);
}

function descriptionPanel(description: DescriptionTableJson, info: InfoState, actions: PrintAreaActions): HTMLElement {
  const parts: HTMLElement[] = [sectionCaption("定義表", infoButton("description-table", info, (topic) => actions.toggleInfo(topic))), muted(description.summary, "description-summary")];
  if (description.cell !== null) {
    const smaller = button("−", "description-cell-smaller", () => actions.stepCell(false));
    smaller.disabled = !description.canShrink;
    smaller.setAttribute("aria-label", "欄を小さく");
    const larger = button("＋", "description-cell-larger", () => actions.stepCell(true));
    larger.disabled = !description.canGrow;
    larger.setAttribute("aria-label", "欄を大きく");
    const cell = Object.assign(document.createElement("span"), { textContent: description.cell });
    cell.dataset.testid = "description-cell";
    const stepper = document.createElement("div");
    stepper.className = "button-row";
    stepper.append(smaller, cell, larger);
    parts.push(formRow("欄の大きさ", stepper), formRow("", button("外す", "description-remove", () => actions.removeDescriptions())));
  }
  return pageBox({ testid: "description-panel" }, ...parts);
}

export function printAreaPageView(actions: PrintAreaActions): PageView {
  let shown = "";
  return (body: HTMLElement, state: EditorStateJson) => {
    const page = state.printArea;
    if (!page) {
      shown = "";
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.openInfo]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const parts: HTMLElement[] = [];
    if (page.frame !== null) parts.push(framePanel(page.frame, actions));
    parts.push(descriptionPanel(page.description, info, actions));
    body.replaceChildren(...parts);
  };
}
