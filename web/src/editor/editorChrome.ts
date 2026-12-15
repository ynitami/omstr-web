import { CanvasSession } from "../pkg/omstr_wasm.js";
import type { Editor } from "./editor";
import { elements } from "./editorElements";
import { ruleSetDot } from "./findingsPage";
import { ANALYSIS_TITLE } from "./outline";
import { pageMenu, registrationBandOf } from "./sessionAnswers";
import type { EditorStateJson } from "./wasmTypes";

const ALL_CONTROLS_TITLE = "すべてのコントロール";
const ANALYSIS_MENU_VALUE = "openAnalysis";

export class EditorChrome {
  constructor(private readonly editor: Editor) {}

  bind(): void {
    const { editor } = this;
    const { coursePicker, addCourseButton, undoButton, redoButton, showMapButton, showPaperButton, backButton, mapCanvas, saveNowButton, revertButton } = elements;
    saveNowButton.addEventListener("click", () => {
      elements.saveMenu.open = false;
      void editor.saveNow();
    });
    revertButton.addEventListener("click", () => {
      elements.saveMenu.open = false;
      void editor.revert();
    });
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
    this.bindRegistrationBand();
    this.bindPages();
  }

  private bindRegistrationBand(): void {
    const { editor } = this;
    const { registrationApply, registrationUndoPair, registrationCancel, mapCanvas } = elements;
    registrationApply.addEventListener("click", () => {
      editor.changeUnderlays((session) => session.apply_registration());
      mapCanvas.focus();
    });
    registrationUndoPair.addEventListener("click", () => {
      editor.changeUnderlays((session) => session.undo_registration_pair());
      mapCanvas.focus();
    });
    registrationCancel.addEventListener("click", () => {
      editor.changeUnderlays((session) => session.cancel_registration());
      mapCanvas.focus();
    });
  }

  private bindPages(): void {
    const { editor } = this;
    const { findingsButton, outlineToggle, pageMenu: menu, mapCanvas } = elements;
    findingsButton.addEventListener("click", () => {
      editor.openFindings();
      mapCanvas.focus();
    });
    outlineToggle.addEventListener("click", () => editor.toggleOutline());
    this.renderPageMenu();
    menu.addEventListener("change", () => {
      const name = menu.value;
      if (name === "") return;
      if (name === ANALYSIS_MENU_VALUE) {
        menu.value = editor.state.page.name;
        editor.openAnalysis();
        return;
      }
      if (name === "findings") editor.openFindings();
      else editor.showPage(name);
      mapCanvas.focus();
    });
  }

  private renderPageMenu(): void {
    const groups = pageMenu().map((group) => {
      const options = group.pages.map(({ name, title }) => Object.assign(document.createElement("option"), { value: name, textContent: title }));
      if (group.title === null) return options;
      const optgroup = document.createElement("optgroup");
      optgroup.label = group.title;
      optgroup.append(...options);
      return [optgroup];
    });
    const analysis = Object.assign(document.createElement("option"), { value: ANALYSIS_MENU_VALUE, textContent: ANALYSIS_TITLE });
    analysis.dataset.testid = "page-menu-analysis";
    elements.pageMenu.replaceChildren(...groups.flat(), analysis);
  }

  render(): void {
    const { editor } = this;
    const { state } = editor;
    const writable = editor.document.writable;
    const { projectName, readOnlyBadge, saveState, addCourseButton, undoButton, redoButton, showMapButton, showPaperButton, hint, editorRoot } = elements;
    projectName.textContent = editor.project.meta.name;
    readOnlyBadge.hidden = writable;
    saveState.hidden = !writable;
    elements.saveMenu.hidden = !writable;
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
    this.renderOutline(state);
    editor.sidebar.render(state);
    elements.pageMenu.value = state.page.name;
    elements.findingsButton.setAttribute("aria-pressed", String(state.page.name === "findings"));
    this.renderDock(state);
    this.renderLegend(state);
    this.renderStatus(state);
    this.renderRegistrationBand();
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

  renderOutline(state: EditorStateJson): void {
    this.editor.outline.render(state, this.editor.report, this.editor.ruleSetNoticeDismissed);
    const dot = ruleSetDot(state.findings, this.editor.ruleSetNoticeDismissed, "top-findings-dot");
    elements.findingsButton.replaceChildren(state.findings.buttonTitle, ...(dot ? [dot] : []));
    elements.outline.dataset.pageTable = CanvasSession.page_table();
  }

  private renderRegistrationBand(): void {
    const band = this.editor.document.look((session) => registrationBandOf(session));
    const { registrationBand, registrationSummary, registrationApply } = elements;
    registrationBand.hidden = band === null;
    registrationSummary.textContent = band?.text ?? "";
    registrationApply.disabled = !band?.canApply;
    registrationBand.dataset.pairs = JSON.stringify(band?.pairs ?? []);
    registrationBand.dataset.pending = JSON.stringify(band?.pending ?? null);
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

  private renderLegend(state: EditorStateJson): void {
    const shown = JSON.stringify(state.legend);
    const legend = elements.dockLegend;
    if (legend.dataset.shown === shown) return;
    legend.dataset.shown = shown;
    legend.hidden = state.legend.length === 0;
    legend.replaceChildren(
      ...state.legend.map(({ gesture, effect }) => {
        const item = document.createElement("span");
        item.className = "legend-item";
        item.dataset.testid = "legend-item";
        item.append(Object.assign(document.createElement("span"), { className: "legend-gesture", textContent: gesture }), Object.assign(document.createElement("span"), { className: "legend-effect", textContent: effect }));
        return item;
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
