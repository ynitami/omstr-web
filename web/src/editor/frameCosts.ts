import type { CanvasView, MapPoint } from "../canvas/coordinates";
import type { FrameStats } from "../canvas/compositor";
import type { OverlayItem } from "../canvas/overlayPainter";

export type DrawnOverlay = { view: CanvasView; hoverAt: MapPoint | null; items: OverlayItem[] };

export interface FrameWatch {
  measure<T>(name: CostName, run: () => T): T;
  measureAsync<T>(name: CostName, run: () => Promise<T>): Promise<T>;
  handling<T>(run: () => T): T;
  relayering<T>(run: () => Promise<T>): Promise<T>;
  drawing(run: () => Promise<void>): Promise<void>;
  drawn(overlay: DrawnOverlay): void;
  rendered(stats: FrameStats): void;
}

export const UNWATCHED_FRAMES: FrameWatch = {
  measure: (_name, run) => run(),
  measureAsync: (_name, run) => run(),
  handling: (run) => run(),
  relayering: (run) => run(),
  drawing: (run) => run(),
  drawn: () => undefined,
  rendered: () => undefined,
};

export const COST_NAMES = ["hover_moved", "drag_to", "white_triangles", "state", "chrome.render", "relayer", "card", "overlay", "paint", "webgl"] as const;
export type CostName = (typeof COST_NAMES)[number];
export type CostTotals = Record<CostName, number>;

function emptyTotals(): CostTotals {
  return Object.fromEntries(COST_NAMES.map((name) => [name, 0])) as CostTotals;
}

export class FrameCosts implements FrameWatch {
  private totals = emptyTotals();
  lastDrawn: DrawnOverlay | null = null;
  private workSinceFrame = 0;
  private frameWorks: number[] = [];
  private clipsPainted = 0;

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

  drawn(overlay: DrawnOverlay): void {
    this.lastDrawn = overlay;
  }

  rendered(stats: FrameStats): void {
    this.clipsPainted += stats.clipsPainted;
  }

  paintedClips(): number {
    return this.clipsPainted;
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
    this.clipsPainted = 0;
  }
}
