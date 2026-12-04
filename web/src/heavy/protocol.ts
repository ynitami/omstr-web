import type { FontResponse } from "../fonts/japaneseFonts";

export type JapaneseFontLoad =
  | { loaded: true; regular: FontResponse; bold: FontResponse; fetchMs: number; readMs: number }
  | { loaded: false; error: string };

export type MapText = {
  glyphs: number;
  missing: number;
  needsJapanese: boolean;
  japaneseFonts: JapaneseFontLoad | null;
};

export type OpenedMap = {
  version: number;
  objectCount: number;
  symbolCount: number;
  colorCount: number;
  diagnostics: string[];
  floatsPerVertex: number;
  vertices: Float32Array;
  ranges: Uint32Array;
  colors: Float32Array;
  relativeExtent: [number, number, number, number];
  origin: [number, number];
  layerChunks: Uint32Array;
  chunkRanges: Uint32Array;
  chunkBounds: Float32Array;
  chunkOpacities: Float32Array;
  purpleSplit: number;
  text: MapText;
  timings: { fontsMs: number; tessellateMs: number; totalMs: number };
};

export type HeavyTasks = {
  coreVersion: { input: null; output: string };
  openMap: { input: { bytes: ArrayBuffer }; output: OpenedMap };
};

export type HeavyTaskName = keyof HeavyTasks;
export type HeavyTaskInput<T extends HeavyTaskName> = HeavyTasks[T]["input"];
export type HeavyTaskOutput<T extends HeavyTaskName> = HeavyTasks[T]["output"];

export type HeavyTaskResult<T extends HeavyTaskName> = {
  output: HeavyTaskOutput<T>;
  transfer?: Transferable[];
};

export type HeavyRequest<T extends HeavyTaskName = HeavyTaskName> = {
  task: T;
  input: HeavyTaskInput<T>;
};

export type HeavyResponse<T extends HeavyTaskName = HeavyTaskName> =
  | { ok: true; output: HeavyTaskOutput<T> }
  | { ok: false; error: string };
