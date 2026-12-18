import init, { build_underlay_scene, CheckUnderlays, core_version } from "../pkg/omstr_wasm.js";
import { openUnderlay } from "./underlayRaster";
import { alignMapScale, readArchive, readSwiftProject, writeArchive } from "./projectFiles";
import { writeCoursePdf } from "./coursePdf";
import { paperPicture } from "./paperPicture";
import { judgeTrack, proposeTrackSequence, trackCandidates } from "./trackTasks";
import type { BuiltUnderlayScene, EveryCourseReport, EveryCourseRequest, HeavyRequest, HeavyResponse, HeavyTaskName, HeavyTaskResult, HeavyTasks, RectFields, UnderlaySceneRequest } from "../heavy/protocol";

type TaskTable = { [K in HeavyTaskName]: (input: HeavyTasks[K]["input"]) => HeavyTaskResult<K> | Promise<HeavyTaskResult<K>> };

function underlayScene({ project, underlay, ocad, request }: UnderlaySceneRequest): HeavyTaskResult<"underlayScene"> {
  const built = build_underlay_scene(project, underlay, ocad, request);
  const [minX, minY, maxX, maxY] = built.native_bounds();
  const nativeBounds: RectFields = [minX, minY, maxX, maxY];
  const wholeName = built.whole_name() ?? null;
  const mesh = built.take_mesh();
  built.free();
  if (!mesh) return { output: { nativeBounds, wholeName, mesh: null } };
  const [originX, originY] = mesh.origin();
  const output: BuiltUnderlayScene = {
    nativeBounds,
    wholeName,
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
  openUnderlay,
  readArchive,
  writeArchive,
  readSwiftProject,
  alignMapScale,
  underlayScene,
  checkEveryCourse,
  proposeTrackSequence,
  trackCandidates,
  judgeTrack,
  writeCoursePdf,
  paperPicture,
};

addEventListener(
  "message",
  async (event: MessageEvent<HeavyRequest>) => {
    try {
      await init();
      const run = tasks[event.data.task] as (input: unknown) => HeavyTaskResult<HeavyTaskName> | Promise<HeavyTaskResult<HeavyTaskName>>;
      const { output, transfer = [] } = await run(event.data.input);
      postMessage({ ok: true, output }, { transfer });
    } catch (error) {
      postMessage({ ok: false, error: error instanceof Error ? error.message : String(error) } satisfies HeavyResponse);
    }
  },
  { once: true },
);
