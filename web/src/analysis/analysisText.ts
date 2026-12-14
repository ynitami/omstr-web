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
