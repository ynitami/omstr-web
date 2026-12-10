import init, { build_underlay_scene, CheckUnderlays, core_version, MapDocument } from "../pkg/omstr_wasm.js";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { openUnderlay } from "./underlayRaster";
import { readArchive, readSwiftProject, writeArchive } from "./projectFiles";
import type { BuiltUnderlayScene, EveryCourseReport, EveryCourseRequest, HeavyRequest, HeavyResponse, HeavyTaskName, HeavyTaskResult, HeavyTasks, JapaneseFontLoad, OpenedMap, RectFields, UnderlaySceneRequest } from "../heavy/protocol";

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

function underlayScene({ project, underlay, ocad, request }: UnderlaySceneRequest): HeavyTaskResult<"underlayScene"> {
  const built = build_underlay_scene(project, underlay, ocad, request);
  const [minX, minY, maxX, maxY] = built.bounds();
  const bounds: RectFields = [minX, minY, maxX, maxY];
  const mesh = built.take_mesh();
  built.free();
  if (!mesh) return { output: { bounds, mesh: null } };
  const [originX, originY] = mesh.origin();
  const output: BuiltUnderlayScene = {
    bounds,
    mesh: {
      vertices: mesh.vertices_view().slice(),
      layerRanges: mesh.layer_ranges(),
      layerColors: mesh.layer_colors(),
      layerChunks: mesh.layer_chunks(),
      chunkRanges: mesh.chunk_ranges(),
      chunkOpacities: mesh.chunk_opacities(),
      origin: [originX, originY],
    },
  };
  mesh.free();
  return { output, transfer: [output.mesh!.vertices.buffer] };
}

async function checkEveryCourse(input: EveryCourseRequest): Promise<HeavyTaskResult<"checkEveryCourse">> {
  if (input.holdMs > 0) await new Promise((resolve) => setTimeout(resolve, input.holdMs));
  const underlays = new CheckUnderlays();
  try {
    for (const source of input.underlays) {
      if (source.ocad) underlays.add_ocad(source.id, source.ocad);
      else underlays.add_other(source.id);
    }
    return { output: JSON.parse(underlays.check(input.projectJson, input.fonts?.regular, input.fonts?.bold)) as EveryCourseReport };
  } finally {
    underlays.free();
  }
}

const tasks: TaskTable = {
  coreVersion: () => ({ output: core_version() }),
  openMap,
  openUnderlay,
  readArchive,
  writeArchive,
  readSwiftProject,
  underlayScene,
  checkEveryCourse,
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
