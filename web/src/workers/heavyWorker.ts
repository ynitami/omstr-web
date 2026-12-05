import init, { core_version, MapDocument } from "../pkg/omstr_wasm.js";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { openUnderlay } from "./underlayRaster";
import { readArchive, readSwiftProject, writeArchive } from "./projectFiles";
import type { HeavyRequest, HeavyResponse, HeavyTaskName, HeavyTaskResult, HeavyTasks, JapaneseFontLoad, OpenedMap } from "../heavy/protocol";

type TaskTable = { [K in HeavyTaskName]: (input: HeavyTasks[K]["input"]) => HeavyTaskResult<K> | Promise<HeavyTaskResult<K>> };

const describe = (error: unknown) => (error instanceof Error ? error.message : String(error));

async function giveJapaneseFonts(document: MapDocument): Promise<JapaneseFontLoad> {
  try {
    const fonts = await fetchJapaneseFonts();
    const started = performance.now();
    document.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes);
    const readMs = performance.now() - started;
    return { loaded: true, regular: fonts.regular.response, bold: fonts.bold.response, fetchMs: fonts.fetchMs, readMs };
  } catch (error) {
    return { loaded: false, error: describe(error) };
  }
}

async function openMap({ bytes }: { bytes: ArrayBuffer }): Promise<HeavyTaskResult<"openMap">> {
  const started = performance.now();
  const document = new MapDocument(new Uint8Array(bytes));
  const needsJapanese = document.needs_japanese_fonts();
  const japaneseFonts = needsJapanese ? await giveJapaneseFonts(document) : null;
  const fontsDone = performance.now();
  const mesh = document.tessellate();
  const tessellated = performance.now();
  const [minX, minY, maxX, maxY] = mesh.extent();
  const [originX, originY] = mesh.origin();
  const output: OpenedMap = {
    version: document.version(),
    objectCount: document.object_count(),
    symbolCount: document.symbol_count(),
    colorCount: document.color_count(),
    diagnostics: document.diagnostics(),
    floatsPerVertex: mesh.floats_per_vertex(),
    vertices: mesh.vertices_view().slice(),
    ranges: mesh.layer_ranges(),
    colors: mesh.layer_colors(),
    relativeExtent: [minX, minY, maxX, maxY],
    origin: [originX, originY],
    layerChunks: mesh.layer_chunks(),
    chunkRanges: mesh.chunk_ranges(),
    chunkBounds: mesh.chunk_bounds(),
    chunkOpacities: mesh.chunk_opacities(),
    purpleSplit: document.purple_split(),
    text: { glyphs: document.text_glyph_count(), missing: document.missing_characters(), needsJapanese, japaneseFonts },
    timings: { fontsMs: fontsDone - started, tessellateMs: tessellated - fontsDone, totalMs: performance.now() - started },
  };
  mesh.free();
  document.free();
  return { output, transfer: [output.vertices.buffer] };
}

const tasks: TaskTable = {
  coreVersion: () => ({ output: core_version() }),
  openMap,
  openUnderlay,
  readArchive,
  writeArchive,
  readSwiftProject,
};

addEventListener(
  "message",
  async (event: MessageEvent<HeavyRequest>) => {
    try {
      await init();
      const run = tasks[event.data.task] as (input: unknown) => HeavyTaskResult<HeavyTaskName> | Promise<HeavyTaskResult<HeavyTaskName>>;
      const { output, transfer = [] } = await run(event.data.input);
      postMessage({ ok: true, output } as HeavyResponse, { transfer });
    } catch (error) {
      postMessage({ ok: false, error: error instanceof Error ? error.message : String(error) } satisfies HeavyResponse);
    }
  },
  { once: true },
);
