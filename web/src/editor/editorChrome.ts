import type { Editor } from "./editor";
import { elements } from "./editorElements";
import type { EditorStateJson, StageRowJson } from "./wasmTypes";

const ALL_CONTROLS_TITLE = "すべてのコントロール";

function keepText(element: Element, text: string): void {
  if (element.textContent !== text) element.textContent = text;
}

export class EditorChrome {
  private readonly stageRows = new Map<number, HTMLButtonElement>();

  constructor(private readonly editor: Editor) {}

  bind(): void {
    const { editor } = this;
    const { coursePicker, addCourseButton, undoButton, redoButton, showMapButton, showPaperButton, backButton, mapCanvas } = elements;
    coursePicker.addEventListener("change", () => {
      const course = coursePicker.value;
      editor.document.look((session) => session.choose_course(course === "" ? undefined : course));
      editor.refresh();
      mapCanvas.focus();
    });
    addCourseButton.addEventListener("click", () => {
      editor.document.edit((session) => session.add_course());
      editor.refresh();
    });
    undoButton.addEventListener("click", () => {
      editor.document.edit((session) => session.undo());
      editor.refresh();
    });
    redoButton.addEventListener("click", () => {
      editor.document.edit((session) => session.redo());
      editor.refresh();
    });
    showMapButton.addEventListener("click", () => {
      editor.document.look((session) => session.show_map());
      editor.refresh();
    });
    showPaperButton.addEventListener("click", () => {
      editor.hoverAt = null;
      editor.document.look((session) => {
        session.hover_left();
        session.show_paper_view();
      });
      editor.refresh();
    });
    backButton.addEventListener("click", () => {
      backButton.disabled = true;
      void editor.leave();
    });
  }

  render(): void {
    const { editor } = this;
    const { state } = editor;
    const writable = editor.document.writable;
    const { projectName, readOnlyBadge, saveState, addCourseButton, undoButton, redoButton, showMapButton, showPaperButton, hint, editorRoot } = elements;
    projectName.textContent = editor.project.meta.name;
    readOnlyBadge.hidden = writable;
    saveState.hidden = !writable;
    document.body.dataset.mode = editor.project.mode;
    this.renderCourses(state);
    addCourseButton.disabled = !writable;
    undoButton.disabled = !writable || state.undo.count === 0;
    undoButton.title = state.undo.name ? `取り消す: ${state.undo.name}（⌘Z）` : "取り消す（⌘Z）";
    redoButton.disabled = !writable || state.redo.count === 0;
    redoButton.title = state.redo.name ? `やり直す: ${state.redo.name}（⇧⌘Z）` : "やり直す（⇧⌘Z）";
    showMapButton.setAttribute("aria-pressed", String(!state.paper));
    showPaperButton.setAttribute("aria-pressed", String(state.paper));
    showPaperButton.disabled = !state.canShowPaper;
    this.renderStages(state);
    this.renderDock(state);
    this.renderStatus(state);
    hint.textContent = editor.failure ?? state.message?.text ?? state.pressNote ?? state.tool.modeTitle;
    editorRoot.dataset.stage = String(state.stage);
    editorRoot.dataset.paper = String(state.paper);
  }

  renderStatus(state: EditorStateJson): void {
    elements.canvasStatus.replaceChildren(
      ...state.status.lines.map((line) => {
        const item = document.createElement("li");
        item.textContent = line;
        return item;
      }),
    );
    elements.mapCanvas.style.cursor = this.editor.spaceHeld ? "grab" : state.status.cursor;
  }

  renderStages(state: EditorStateJson): void {
    const { outline } = elements;
    const rows = state.stages.map((stage) => this.stageRow(stage.number));
    if (rows.length !== outline.children.length || rows.some((row, index) => outline.children[index] !== row)) outline.replaceChildren(...rows);
    state.stages.forEach((stage, index) => this.fillStageRow(rows[index], stage, state.stage));
  }

  private renderCourses(state: EditorStateJson): void {
    const options = [{ id: "", name: ALL_CONTROLS_TITLE }, ...state.courses].map(({ id, name }) => {
      const option = document.createElement("option");
      option.value = id;
      option.textContent = name;
      return option;
    });
    elements.coursePicker.replaceChildren(...options);
    elements.coursePicker.value = state.course ?? "";
  }

  private stageRow(stage: number): HTMLButtonElement {
    const existing = this.stageRows.get(stage);
    if (existing) return existing;
    const row = document.createElement("button");
    row.type = "button";
    row.className = "stage-row";
    row.dataset.testid = `stage-row-${stage}`;
    const number = document.createElement("span");
    number.className = "number";
    number.textContent = String(stage);
    row.append(number, document.createElement("span"));
    row.addEventListener("click", () => {
      this.editor.enterStage(stage);
      elements.mapCanvas.focus();
    });
    this.stageRows.set(stage, row);
    return row;
  }

  private fillStageRow(row: HTMLButtonElement, stage: StageRowJson, current: number): void {
    row.title = `${stage.numberedTitle}（${stage.number}）`;
    row.setAttribute("aria-current", String(current === stage.number));
    keepText(row.children[1], stage.title);
    const progress = this.editor.report?.stages.find((entry) => entry.number === stage.number);
    row.dataset.checked = String(progress !== undefined);
    const badge = progress && progress.warnings > 0 ? String(progress.warnings) : progress?.complete === true ? "✓" : null;
    const shown = row.querySelector<HTMLElement>(".badge");
    if (badge === null) {
      shown?.remove();
      return;
    }
    const mark = shown ?? row.appendChild(document.createElement("span"));
    mark.className = progress!.warnings > 0 ? "badge warning" : "badge done";
    mark.dataset.testid = `stage-badge-${stage.number}`;
    keepText(mark, badge);
  }

  private renderDock(state: EditorStateJson): void {
    elements.dock.replaceChildren(
      ...state.dock.map((slot) => {
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.testid = "dock-slot";
        button.dataset.slot = slot.name;
        button.dataset.pinned = String(state.pinnedSlot === slot.name);
        button.title = slot.title;
        button.textContent = slot.label;
        button.setAttribute("aria-pressed", String(state.tool.slot === slot.name));
        button.addEventListener("click", () => this.chooseSlot(slot.name));
        button.addEventListener("dblclick", () => this.pinSlot(slot.name));
        return button;
      }),
    );
  }

  private chooseSlot(name: string): void {
    this.editor.failure = this.editor.document.look((session) => session.choose_slot(name)) ?? null;
    this.editor.refresh();
    elements.mapCanvas.focus();
  }

  private pinSlot(name: string): void {
    this.editor.failure = this.editor.document.look((session) => session.pin_slot(name)) ?? null;
    this.editor.refresh();
    elements.mapCanvas.focus();
  }
}
