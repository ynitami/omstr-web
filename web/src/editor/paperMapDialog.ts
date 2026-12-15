import type { PaperMapChoiceJson, PaperMapQuestionJson } from "./wasmTypes";

export type PaperMapAnswer = (scale: string, dpi: string) => PaperMapChoiceJson | null;

export function askPaperMap(dialog: HTMLDialogElement, question: PaperMapQuestionJson, answer: PaperMapAnswer): Promise<PaperMapChoiceJson | null> {
  const part = <T extends HTMLElement>(testid: string) => dialog.querySelector<T>(`[data-testid=${testid}]`)!;
  const scale = part<HTMLInputElement>("paper-map-scale");
  const dpi = part<HTMLInputElement>("paper-map-dpi");
  const explanation = part<HTMLElement>("paper-map-explanation");
  part<HTMLElement>("paper-map-title").textContent = question.title;
  explanation.textContent = question.explanation;
  scale.value = question.scale;
  part<HTMLElement>("paper-map-dpi-row").hidden = question.dotsPerInch === null;
  dpi.value = question.dotsPerInch ?? "";
  return new Promise((resolve) => {
    const place = (event: Event) => {
      const submitter = (event as SubmitEvent).submitter as HTMLButtonElement | null;
      if (submitter?.value !== "place") return;
      const choice = answer(scale.value, dpi.value);
      if (choice) return;
      event.preventDefault();
      explanation.textContent = question.refusal;
    };
    const form = dialog.querySelector("form")!;
    form.addEventListener("submit", place);
    dialog.addEventListener(
      "close",
      () => {
        form.removeEventListener("submit", place);
        resolve(dialog.returnValue === "place" ? answer(scale.value, dpi.value) : null);
      },
      { once: true },
    );
    dialog.returnValue = "";
    dialog.showModal();
  });
}
