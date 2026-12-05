export type AutosaveState =
  | { status: "saved" }
  | { status: "waiting" }
  | { status: "saving" }
  | { status: "failed"; error: unknown };

export const AUTOSAVE_DELAY_MS = 1500;

export class Autosaver {
  private dirty = false;
  private timer: ReturnType<typeof setTimeout> | null = null;
  private running: Promise<void> | null = null;
  private stopped = false;

  constructor(
    private readonly save: () => Promise<void>,
    private readonly onState: (state: AutosaveState) => void,
    private readonly delayMs = AUTOSAVE_DELAY_MS,
  ) {
    document.addEventListener("visibilitychange", this.onHidden);
    window.addEventListener("pagehide", this.onPageHide);
  }

  get hasUnsavedChanges(): boolean {
    return this.dirty;
  }

  changed(): void {
    if (this.stopped) return;
    this.dirty = true;
    this.onState({ status: "waiting" });
    this.schedule();
  }

  async flush(): Promise<void> {
    if (this.timer !== null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
    while (this.running) await this.running;
    if (!this.dirty || this.stopped) return;
    this.dirty = false;
    this.onState({ status: "saving" });
    this.running = this.save().then(
      () => {
        if (!this.dirty) this.onState({ status: "saved" });
      },
      (error: unknown) => {
        this.dirty = true;
        this.onState({ status: "failed", error });
      },
    );
    try {
      await this.running;
    } finally {
      this.running = null;
    }
  }

  async stop(): Promise<void> {
    await this.flush();
    this.stopped = true;
    if (this.timer !== null) clearTimeout(this.timer);
    document.removeEventListener("visibilitychange", this.onHidden);
    window.removeEventListener("pagehide", this.onPageHide);
  }

  discard(): void {
    this.stopped = true;
    this.dirty = false;
    if (this.timer !== null) clearTimeout(this.timer);
    document.removeEventListener("visibilitychange", this.onHidden);
    window.removeEventListener("pagehide", this.onPageHide);
  }

  private schedule(): void {
    if (this.timer !== null) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = null;
      void this.flush();
    }, this.delayMs);
  }

  private readonly onHidden = () => {
    if (document.visibilityState === "hidden") void this.flush();
  };

  private readonly onPageHide = () => {
    void this.flush();
  };
}
