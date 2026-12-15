import type { EveryCourseReport } from "../heavy/protocol";
import { ruleSetDot } from "./findingsPage";
import type { EditorStateJson, OutlinePageJson, StageRowJson } from "./wasmTypes";

export const ANALYSIS_TITLE = "走りを振り返る";

export type OutlineActions = {
  enterStage(stage: number): void;
  showPage(name: string): void;
  openFindings(): void;
  openAnalysis(): void;
};

function keepText(element: Element, text: string): void {
  if (element.textContent !== text) element.textContent = text;
}

export class Outline {
  private readonly stageRows = new Map<number, HTMLButtonElement>();
  private readonly pageRows = new Map<string, HTMLButtonElement>();
  private readonly findingsRow: HTMLButtonElement;
  private readonly analysisRow: HTMLButtonElement;
  private readonly divider = document.createElement("hr");

  constructor(
    private readonly root: HTMLElement,
    private readonly actions: OutlineActions,
  ) {
    this.divider.className = "outline-divider";
    this.findingsRow = this.button("outline-findings", "findings-row", () => actions.openFindings());
    const flag = document.createElement("span");
    flag.className = "flag";
    flag.textContent = "⚑";
    const title = document.createElement("span");
    title.textContent = "検査";
    const notices = document.createElement("span");
    notices.className = "notices";
    const dot = document.createElement("span");
    dot.className = "dot-slot";
    this.findingsRow.append(flag, title, notices, dot);
    this.analysisRow = this.button("outline-analysis", "findings-row", () => actions.openAnalysis());
    const analysisTitle = document.createElement("span");
    analysisTitle.textContent = ANALYSIS_TITLE;
    this.analysisRow.append(analysisTitle);
  }

  private button(testId: string, className: string, action: () => void): HTMLButtonElement {
    const row = document.createElement("button");
    row.type = "button";
    row.className = className;
    row.dataset.testid = testId;
    row.addEventListener("click", action);
    return row;
  }

  render(state: EditorStateJson, report: EveryCourseReport | null, ruleSetDismissed: boolean): void {
    const rows: HTMLElement[] = [];
    for (const stage of state.stages) {
      const stageRow = this.stageRow(stage.number);
      this.fillStageRow(stageRow, stage, state.stage, report);
      rows.push(stageRow);
      const pages = state.page.outline.find((entry) => entry.stage === stage.number)?.pages ?? [];
      for (const page of pages) {
        const row = this.pageRow(page.name);
        this.fillPageRow(row, page, state.page.name);
        rows.push(row);
      }
    }
    rows.push(this.divider, this.findingsRow, this.analysisRow);
    this.findingsRow.setAttribute("aria-current", state.page.name === "findings" ? "page" : "false");
    const notices = state.findings.notices;
    keepText(this.findingsRow.querySelector(".notices")!, notices > 0 ? `注意 ${notices}` : "");
    const dot = ruleSetDot(state.findings, ruleSetDismissed, "outline-findings-dot");
    this.findingsRow.querySelector(".dot-slot")!.replaceChildren(...(dot ? [dot] : []));
    if (rows.length !== this.root.children.length || rows.some((row, index) => this.root.children[index] !== row)) this.root.replaceChildren(...rows);
  }

  private stageRow(stage: number): HTMLButtonElement {
    const existing = this.stageRows.get(stage);
    if (existing) return existing;
    const row = this.button(`stage-row-${stage}`, "stage-row", () => this.actions.enterStage(stage));
    const number = document.createElement("span");
    number.className = "number";
    number.textContent = String(stage);
    row.append(number, document.createElement("span"));
    this.stageRows.set(stage, row);
    return row;
  }

  private fillStageRow(row: HTMLButtonElement, stage: StageRowJson, current: number, report: EveryCourseReport | null): void {
    row.title = `${stage.numberedTitle}（${stage.number}）`;
    row.setAttribute("aria-current", String(current === stage.number));
    keepText(row.children[1], stage.title);
    const progress = report?.stages.find((entry) => entry.number === stage.number);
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

  private pageRow(name: string): HTMLButtonElement {
    const existing = this.pageRows.get(name);
    if (existing) return existing;
    const row = this.button(`outline-page-${name}`, "page-row", () => this.actions.showPage(name));
    const title = document.createElement("span");
    title.className = "title";
    row.append(title);
    this.pageRows.set(name, row);
    return row;
  }

  private fillPageRow(row: HTMLButtonElement, page: OutlinePageJson, current: string): void {
    row.setAttribute("aria-current", page.name === current ? "page" : "false");
    keepText(row.querySelector(".title")!, page.title);
    this.toggleMark(row, "changed", page.changed, () => {
      const dot = document.createElement("span");
      dot.className = "changed";
      dot.dataset.testid = `outline-changed-${page.name}`;
      dot.setAttribute("aria-label", "既定から変えています");
      return dot;
    });
    this.toggleMark(row, "all-courses", page.allCourses, () => {
      const mark = document.createElement("span");
      mark.className = "all-courses";
      mark.textContent = "全";
      mark.setAttribute("aria-label", "全コース共通");
      return mark;
    });
  }

  private toggleMark(row: HTMLElement, className: string, shown: boolean, make: () => HTMLElement): void {
    const existing = row.querySelector(`.${className}`);
    if (shown && !existing) row.append(make());
    if (!shown) existing?.remove();
  }
}
