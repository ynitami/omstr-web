import { ACTUAL_SIZE_POINTS_PER_MM } from "../canvas/mapView";
import type { Editor } from "./editor";
import { elements } from "./editorElements";
import { isTextField, keyAction, type KeyAction } from "./keys";
import { pressLetterKey } from "./sessionAnswers";

export class KeyInput {
  constructor(private readonly editor: Editor) {}

  bind(): void {
    window.addEventListener("keydown", (event) => this.keyDown(event));
    window.addEventListener("keyup", (event) => {
      if (event.key === " " && this.editor.spaceHeld) this.holdSpace(false);
    });
  }

  private keyDown(event: KeyboardEvent): void {
    if (event.defaultPrevented || elements.confirmDialog.open) return;
    if (event.key === "Escape" && this.escapeOffTheCanvas(event.target)) {
      event.preventDefault();
      return;
    }
    if (isTextField(event.target)) return;
    if (event.ctrlKey && event.metaKey && !event.altKey && event.key.toLowerCase() === "s") {
      event.preventDefault();
      this.editor.toggleOutline();
      return;
    }
    if (this.stepsPage(event)) {
      event.preventDefault();
      return;
    }
    if (event.target instanceof HTMLButtonElement && (event.key === " " || event.key === "Enter")) return;
    const action = keyAction(event);
    if (!action) return;
    if (this.run(action)) event.preventDefault();
  }

  private escapeOffTheCanvas(target: EventTarget | null): boolean {
    if (!(target instanceof Node)) return false;
    const { editor } = this;
    if (elements.mapCard.contains(target) && isTextField(target)) {
      editor.document.look((session) => session.escape("card"));
      editor.refresh();
      return true;
    }
    if (elements.sidebar.contains(target)) {
      if (editor.state.page.openInfo !== null) {
        editor.document.look((session) => session.close_info());
        editor.refresh();
      }
      return true;
    }
    return false;
  }

  private stepsPage(event: KeyboardEvent): boolean {
    const { outline } = elements;
    if (!(event.target instanceof Node && outline.contains(event.target))) return false;
    if ((event.key !== "ArrowUp" && event.key !== "ArrowDown") || event.metaKey || event.ctrlKey) return false;
    this.editor.document.look((session) => session.step_page(event.key === "ArrowUp" ? -1 : 1));
    this.editor.refresh();
    outline.querySelector<HTMLElement>('.page-row[aria-current="page"]')?.focus();
    return true;
  }

  private holdSpace(held: boolean): void {
    this.editor.spaceHeld = held;
    elements.mapCanvas.dataset.hand = String(held);
    this.editor.chrome.renderStatus(this.editor.state);
  }

  private run(action: KeyAction): boolean {
    const { editor } = this;
    switch (action.kind) {
      case "space":
        this.holdSpace(true);
        return true;
      case "escape":
        if (editor.menu.isOpen) {
          editor.menu.close();
          return true;
        }
        editor.document.look((session) => session.escape("canvas"));
        break;
      case "delete":
        editor.document.edit((session) => session.delete_key());
        break;
      case "return":
        editor.document.edit((session) => session.return_key());
        break;
      case "arrow":
        editor.document.edit((session) => session.arrow_key(action.dx, action.dy));
        break;
      case "courseStep":
        editor.document.look((session) => session.step_course(action.offset));
        break;
      case "undo":
        editor.document.edit((session) => session.undo());
        break;
      case "redo":
        editor.document.edit((session) => session.redo());
        break;
      case "save":
        void editor.saveNow();
        return true;
      case "exportCourse":
        void editor.exportCoursePdf(false);
        return true;
      case "exportEveryCourse":
        void editor.exportCoursePdf(true);
        return true;
      case "find":
        return editor.document.look((session) => session.can_search_symbols()) === true && editor.mapSymbols.focusSearch();
      case "zoom":
        editor.view.zoomBy(action.factor, { x: editor.view.cssWidth / 2, y: editor.view.cssHeight / 2 });
        editor.requestFrame();
        return true;
      case "actualSize":
        editor.view.setViewport(editor.view.centre, ACTUAL_SIZE_POINTS_PER_MM);
        editor.requestFrame();
        return true;
      case "stage":
        editor.enterStage(action.stage);
        return true;
      case "fit":
        editor.fitAll();
        return true;
      case "letter": {
        const result = editor.document.edit((session) => pressLetterKey(session, action.key));
        if (!result?.taken) return false;
        editor.failure = result.failure;
        break;
      }
    }
    editor.refresh();
    return true;
  }
}
