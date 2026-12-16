export function elapsedText(seconds: number | null): string {
  if (seconds === null) return "—";
  const whole = Math.round(Math.abs(seconds));
  const sign = seconds < 0 && whole > 0 ? "-" : "";
  return `${sign}${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export function secondsRangeText(fromS: number, toS: number): string {
  return `${fromS.toFixed(1)}–${toS.toFixed(1)} 秒`;
}

export function metresText(metres: number): string {
  return `${Math.round(metres)} m`;
}

export function legName(order: number | null, from: string, to: string): string {
  const name = `${from}→${to}`;
  return order === null ? name : `区間 ${order}: ${name}`;
}

export function controlLabel(order: number, last: number, code: string): string {
  if (order === 0) return "S";
  if (order === last) return "F";
  return `${order}(${code})`;
}

export type OffsetSource = "estimated" | "manual" | "none";

function directionText(metres: number, positive: string, negative: string): string | null {
  const whole = Math.round(Math.abs(metres));
  if (whole === 0) return null;
  return `${metres > 0 ? positive : negative}に ${whole} m`;
}

export function offsetAmountText(rightM: number, upM: number): string {
  const parts = [directionText(rightM, "右", "左"), directionText(upM, "上", "下")].filter((part): part is string => part !== null);
  return parts.length === 0 ? "ずれなし" : parts.join("・");
}

export function offsetText(source: OffsetSource, rightM: number, upM: number): string {
  const amount = offsetAmountText(rightM, upM);
  if (source === "manual") return `手で直した: ${amount}`;
  if (source === "none" || amount === "ずれなし") return "ずれなし";
  return `自動: ${amount}`;
}

export type PassageState = "detected" | "suspect" | "manual" | "missing";

const PASSAGE_STATE_TEXT: Record<PassageState, string> = {
  detected: "取れています",
  suspect: "疑わしい",
  manual: "手で直した",
  missing: "取れていません",
};

export function passageText(code: string, state: PassageState): string {
  return `${code} の通過: ${PASSAGE_STATE_TEXT[state]}`;
}

export const NO_PASSAGE_TEXT = "通過が取れていません";

export function legTimeText(timeS: number | null, ends: (PassageState | null)[]): string {
  if (timeS === null && ends.includes("missing")) return NO_PASSAGE_TEXT;
  return elapsedText(timeS);
}

export function passageNotice(before: string | null, after: string | null): string {
  const seen = before !== null && after !== null ? `前後 2 区間（${before} と ${after}）` : before !== null ? `前の 1 区間（${before}）` : `後ろの 1 区間（${after ?? ""}）`;
  return `通過を直すと、${seen}の軌跡が見えます。見たあとに線を決めると「軌跡を見て決めた」になります。`;
}
