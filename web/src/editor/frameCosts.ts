export const COST_NAMES = ["hover_moved", "drag_to", "white_triangles", "state", "chrome.render", "relayer", "overlay", "paint", "webgl"] as const;
export type CostName = (typeof COST_NAMES)[number];
export type CostTotals = Record<CostName, number>;

function emptyTotals(): CostTotals {
  return Object.fromEntries(COST_NAMES.map((name) => [name, 0])) as CostTotals;
}

export class FrameCosts {
  private totals = emptyTotals();
  private workSinceFrame = 0;
  private frameWorks: number[] = [];

  handling<T>(run: () => T): T {
    const start = performance.now();
    try {
      return run();
    } finally {
      this.workSinceFrame += performance.now() - start;
    }
  }

  async relayering<T>(run: () => Promise<T>): Promise<T> {
    const start = performance.now();
    try {
      return await this.measureAsync("relayer", run);
    } finally {
      this.workSinceFrame += performance.now() - start;
    }
  }

  async drawing(run: () => Promise<void>): Promise<void> {
    const start = performance.now();
    await run();
    this.frameWorks.push(this.workSinceFrame + performance.now() - start);
    this.workSinceFrame = 0;
  }

  measure<T>(name: CostName, run: () => T): T {
    const start = performance.now();
    try {
      return run();
    } finally {
      this.totals[name] += performance.now() - start;
    }
  }

  async measureAsync<T>(name: CostName, run: () => Promise<T>): Promise<T> {
    const start = performance.now();
    try {
      return await run();
    } finally {
      this.totals[name] += performance.now() - start;
    }
  }

  taken(): CostTotals {
    return { ...this.totals };
  }

  works(): number[] {
    return [...this.frameWorks];
  }

  reset(): void {
    this.totals = emptyTotals();
    this.workSinceFrame = 0;
    this.frameWorks = [];
  }
}
