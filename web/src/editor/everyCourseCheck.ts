import type { CheckUnderlaySource, EveryCourseReport } from "../heavy/protocol";
import { runInWorker } from "../heavy/runInWorker";
import type { CheckSources } from "../canvas/openSession";

export type CheckFonts = { regular: Uint8Array; bold: Uint8Array } | null;
export type CheckHold = { inWorkerMs: number; beforeShowingMs: number };

export function checkSourcesOf(sources: CheckSources): CheckUnderlaySource[] {
  return [...sources].map(([id, ocad]) => ({ id, ocad }));
}

export class EveryCourseCheck {
  private latest = 0;
  private running: AbortController | null = null;
  private stopped = false;
  private readonly holds: CheckHold[] = [];

  constructor(private readonly show: (report: EveryCourseReport | null) => void) {}

  request(projectJson: Uint8Array, fonts: CheckFonts, underlays: CheckUnderlaySource[]): void {
    if (this.stopped) return;
    this.running?.abort();
    const running = new AbortController();
    this.running = running;
    const ticket = ++this.latest;
    const hold = this.holds.shift() ?? { inWorkerMs: 0, beforeShowingMs: 0 };
    this.show(null);
    runInWorker("checkEveryCourse", { projectJson, fonts, underlays, holdMs: hold.inWorkerMs }, [], running.signal).then(
      async (report) => {
        if (hold.beforeShowingMs > 0) await new Promise((resolve) => setTimeout(resolve, hold.beforeShowingMs));
        if (ticket === this.latest) this.show(report);
      },
      () => undefined,
    );
  }

  stop(): void {
    this.stopped = true;
    this.latest += 1;
    this.running?.abort();
    this.running = null;
  }

  holdNext(hold: CheckHold): void {
    this.holds.push(hold);
  }
}
