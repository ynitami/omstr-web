export class FrameWindow {
  private samples: number[] = [];

  constructor(private readonly capacity: number) {}

  add(ms: number) {
    this.samples.push(ms);
    if (this.samples.length > this.capacity) this.samples.shift();
  }

  clear() {
    this.samples = [];
  }

  get count() {
    return this.samples.length;
  }

  get average() {
    return this.samples.length ? this.samples.reduce((a, b) => a + b, 0) / this.samples.length : 0;
  }

  get worst() {
    return this.samples.length ? Math.max(...this.samples) : 0;
  }
}

export function summarize(intervals: number[]) {
  const sorted = [...intervals].sort((a, b) => a - b);
  const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] ?? 0;
  const average = intervals.reduce((a, b) => a + b, 0) / Math.max(intervals.length, 1);
  return {
    frames: intervals.length,
    averageMs: round(average),
    fps: round(1000 / Math.max(average, 0.001)),
    medianMs: round(at(0.5)),
    p95Ms: round(at(0.95)),
    worstMs: round(sorted[sorted.length - 1] ?? 0),
    framesOver20ms: intervals.filter((ms) => ms > 20).length,
    framesOver33ms: intervals.filter((ms) => ms > 33.4).length,
  };
}

export function round(value: number, digits = 1) {
  const f = 10 ** digits;
  return Math.round(value * f) / f;
}
