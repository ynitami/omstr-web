function element<T extends HTMLElement>(testId: string): T {
  return document.querySelector<T>(`[data-testid="${testId}"]`)!;
}

export const elements = {
  editorRoot: element<HTMLDivElement>("editor"),
  missing: element<HTMLElement>("editor-missing"),
  missingReason: element<HTMLParagraphElement>("editor-missing-reason"),
  missingBack: element<HTMLAnchorElement>("editor-missing-back"),
  mapArea: element<HTMLDivElement>("map-area"),
  mapCanvas: element<HTMLCanvasElement>("map-canvas"),
  overlayCanvas: element<HTMLCanvasElement>("map-overlay"),
  mapMenu: element<HTMLDivElement>("map-menu"),
  hint: element<HTMLParagraphElement>("map-hint"),
  dock: element<HTMLDivElement>("dock"),
  dockArea: element<HTMLDivElement>("dock-area"),
  canvasStatus: element<HTMLUListElement>("canvas-status"),
  outline: element<HTMLElement>("outline"),
  projectName: element<HTMLSpanElement>("project-name"),
  coursePicker: element<HTMLSelectElement>("course-picker"),
  addCourseButton: element<HTMLButtonElement>("add-course"),
  undoButton: element<HTMLButtonElement>("undo"),
  redoButton: element<HTMLButtonElement>("redo"),
  showMapButton: element<HTMLButtonElement>("show-map"),
  showPaperButton: element<HTMLButtonElement>("show-paper"),
  readOnlyBadge: element<HTMLSpanElement>("read-only"),
  saveState: element<HTMLSpanElement>("save-state"),
  editorStatus: element<HTMLParagraphElement>("editor-status"),
  backButton: element<HTMLButtonElement>("back-to-list"),
  confirmDialog: element<HTMLDialogElement>("confirm-dialog"),
};
