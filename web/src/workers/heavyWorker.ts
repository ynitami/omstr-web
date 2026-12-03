import init, { core_version, MapDocument } from "../pkg/omstr_wasm.js";
import type { HeavyRequest, HeavyResponse, HeavyTaskName, HeavyTaskResult, HeavyTasks, OpenedMap } from "../heavy/protocol";

type TaskTable = { [K in HeavyTaskName]: (input: HeavyTasks[K]["input"]) => HeavyTaskResult<K> };

function openMap({ bytes }: { bytes: ArrayBuffer }): HeavyTaskResult<"openMap"> {
  const document = new MapDocument(new Uint8Array(bytes));
  const mesh = document.tessellate();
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
  };
  mesh.free();
  document.free();
  return { output, transfer: [output.vertices.buffer] };
}

const tasks: TaskTable = {
  coreVersion: () => ({ output: core_version() }),
  openMap,
};

addEventListener(
  "message",
  async (event: MessageEvent<HeavyRequest>) => {
    try {
      await init();
      const run = tasks[event.data.task] as (input: unknown) => HeavyTaskResult<HeavyTaskName>;
      const { output, transfer = [] } = run(event.data.input);
      postMessage({ ok: true, output } as HeavyResponse, { transfer });
    } catch (error) {
      postMessage({ ok: false, error: error instanceof Error ? error.message : String(error) } satisfies HeavyResponse);
    }
  },
  { once: true },
);
