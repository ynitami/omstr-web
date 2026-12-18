import type { PaperPicture, PaperPictureRequest } from "../heavy/protocol";
import { runInWorker } from "../heavy/runInWorker";

export type PaperPictureKey = { document: number; sheet: string; pixelsPerMillimetre: number; underlays: [id: string, generation: number][] };

export type BuiltPaperPicture = { key: PaperPictureKey; picture: PaperPicture; builtMs: number };
export type PaperPictureRecord = { key: PaperPictureKey; builtMs: number; timings: PaperPicture["timings"]; wasmMemoryBytes: number; width: number; height: number };

export function sameKey(a: PaperPictureKey | null, b: PaperPictureKey | null): boolean {
  return a !== null && b !== null && JSON.stringify(a) === JSON.stringify(b);
}

export class PaperPictures {
  private shown: BuiltPaperPicture | null = null;
  private building: PaperPictureKey | null = null;
  private readonly holds: number[] = [];
  readonly built: PaperPictureRecord[] = [];

  constructor(private readonly ready: () => void) {}

  image(sheet: string): BuiltPaperPicture | null {
    return this.shown?.key.sheet === sheet ? this.shown : null;
  }

  get isBuilding(): boolean {
    return this.building !== null;
  }

  request(key: PaperPictureKey, pdf: () => Promise<PaperPictureRequest["pdf"]>): void {
    if (sameKey(this.shown?.key ?? null, key) || sameKey(this.building, key)) return;
    this.building = key;
    const holdMs = this.holds.shift() ?? 0;
    const started = performance.now();
    void pdf()
      .then((request) => runInWorker("paperPicture", { pdf: request, pixelsPerMillimetre: key.pixelsPerMillimetre, holdMs }))
      .then(
        (picture) => {
          if (!sameKey(this.building, key)) {
            picture.bitmap.close();
            return;
          }
          this.building = null;
          this.shown?.picture.bitmap.close();
          this.shown = { key, picture, builtMs: performance.now() - started };
          this.built.push({ key, builtMs: this.shown.builtMs, timings: picture.timings, wasmMemoryBytes: picture.wasmMemoryBytes, width: picture.bitmap.width, height: picture.bitmap.height });
          this.ready();
        },
        () => {
          if (sameKey(this.building, key)) this.building = null;
          this.ready();
        },
      );
  }

  clear(): void {
    this.building = null;
    this.shown?.picture.bitmap.close();
    this.shown = null;
  }

  holdNext(ms: number): void {
    this.holds.push(ms);
  }
}
