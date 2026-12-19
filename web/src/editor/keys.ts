export type KeyAction =
  | { kind: "space" }
  | { kind: "delete" }
  | { kind: "return" }
  | { kind: "escape" }
  | { kind: "arrow"; dx: number; dy: number }
  | { kind: "courseStep"; offset: number }
  | { kind: "undo" }
  | { kind: "redo" }
  | { kind: "save" }
  | { kind: "exportCourse" }
  | { kind: "exportEveryCourse" }
  | { kind: "find" }
  | { kind: "zoom"; factor: number }
  | { kind: "actualSize" }
  | { kind: "stage"; stage: number }
  | { kind: "fit" }
  | { kind: "letter"; key: string };

const SHIFT_STEP = 10;
const ARROWS: Record<string, [number, number]> = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] };
const STAGE_KEYS = ["1", "2", "3", "4"];
const FIT_KEY = "9";

export function isTextField(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement;
}

function commandAction(event: KeyboardEvent): KeyAction | null {
  const key = event.key.toLowerCase();
  if (key === "z") return event.shiftKey ? { kind: "redo" } : { kind: "undo" };
  if (key === "s" && !event.shiftKey) return { kind: "save" };
  if (key === "e") return event.shiftKey ? { kind: "exportEveryCourse" } : { kind: "exportCourse" };
  if (key === "f" && !event.shiftKey) return { kind: "find" };
  if (key === "+" || key === "=" || key === ";") return { kind: "zoom", factor: 2 };
  if (key === "-") return { kind: "zoom", factor: 0.5 };
  if (key === "0") return { kind: "actualSize" };
  if (event.key === "ArrowUp") return { kind: "courseStep", offset: -1 };
  if (event.key === "ArrowDown") return { kind: "courseStep", offset: 1 };
  return null;
}

export function keyAction(event: KeyboardEvent): KeyAction | null {
  if (event.metaKey || event.ctrlKey) return event.altKey ? null : commandAction(event);
  if (event.key === " ") return { kind: "space" };
  if (event.key === "Delete" || event.key === "Backspace") return { kind: "delete" };
  if (event.key === "Enter") return { kind: "return" };
  if (event.key === "Escape") return { kind: "escape" };
  const arrow = ARROWS[event.key];
  if (arrow) {
    const step = event.shiftKey ? SHIFT_STEP : 1;
    return { kind: "arrow", dx: arrow[0] * step, dy: arrow[1] * step };
  }
  if (event.altKey) return null;
  if (STAGE_KEYS.includes(event.key)) return { kind: "stage", stage: Number(event.key) };
  if (event.key === FIT_KEY) return { kind: "fit" };
  if (/^.$/su.test(event.key)) return { kind: "letter", key: event.key };
  return null;
}
