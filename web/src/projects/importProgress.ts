export type ImportStep = "read" | "check" | "maps" | "save" | "open";

const STEP_LABELS: Record<ImportStep, string> = {
  read: "ファイルを読む",
  check: "中身を確かめる",
  maps: "地図を確かめる",
  save: "端末に保存",
  open: "開く",
};

export type ImportProgressParts = {
  root: HTMLElement;
  name: HTMLElement;
  steps: HTMLOListElement;
  bar: HTMLProgressElement;
  detail: HTMLElement;
};

export type PartDone = { done: number; total: number };

export class ImportProgress {
  private steps: readonly ImportStep[] = [];

  constructor(private readonly parts: ImportProgressParts) {}

  start(name: string, steps: readonly ImportStep[]): void {
    this.steps = steps;
    this.parts.name.textContent = name;
    this.parts.steps.replaceChildren(
      ...steps.map((step) => {
        const item = document.createElement("li");
        item.dataset.step = step;
        item.textContent = STEP_LABELS[step];
        return item;
      }),
    );
    this.parts.root.hidden = false;
    document.body.setAttribute("aria-busy", "true");
    const [first] = steps;
    if (first) this.at(first);
  }

  at(step: ImportStep, detail = "", within: PartDone | null = null): void {
    const current = this.steps.indexOf(step);
    for (const item of this.parts.steps.children) {
      const index = this.steps.indexOf((item as HTMLElement).dataset.step as ImportStep);
      (item as HTMLElement).dataset.state = index < current ? "done" : index === current ? "current" : "waiting";
    }
    const share = within && within.total > 0 ? within.done / within.total : 0;
    this.parts.bar.value = (current + share) / this.steps.length;
    this.parts.detail.textContent = detail;
    this.parts.root.dataset.step = step;
  }

  finish(): void {
    this.parts.root.hidden = true;
    delete this.parts.root.dataset.step;
    document.body.removeAttribute("aria-busy");
  }
}
