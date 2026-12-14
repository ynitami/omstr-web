export function elapsedText(seconds: number | null): string {
  if (seconds === null) return "—";
  const whole = Math.round(Math.abs(seconds));
  const sign = seconds < 0 && whole > 0 ? "-" : "";
  return `${sign}${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export function delayText(seconds: number | null): string {
  if (seconds === null) return "—";
  return `${seconds > 0 ? "+" : ""}${seconds.toFixed(1)} 秒`;
}

export function secondsText(seconds: number): string {
  return `${seconds.toFixed(1)} 秒`;
}

export function metresText(metres: number): string {
  return `${Math.round(metres)} m`;
}

export function legName(from: string, to: string): string {
  return `${from}→${to}`;
}
