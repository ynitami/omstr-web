import type { CanvasSession } from "../pkg/omstr_wasm.js";
import { runInWorker } from "../heavy/runInWorker";
import type { LayerJson, LayerScene, SceneRequest } from "./layerScene";

type PendingScene = { underlay: string; name: string; request: SceneRequest };
type SceneJob = PendingScene & { hidden: boolean };

export type SceneBuilding = { layers: LayerJson[]; scenesBuilt: number; rounds: number };

export const MAX_SCENE_ROUNDS = 8;

async function buildScene(session: CanvasSession, ocad: Uint8Array, job: { underlay: string; request: SceneRequest }) {
  return runInWorker("underlayScene", { project: session.project(), underlay: job.underlay, ocad, request: JSON.stringify(job.request) });
}

export async function loadOcadUnderlay(session: CanvasSession, scene: LayerScene, underlay: string, ocad: Uint8Array) {
  const built = await buildScene(session, ocad, { underlay, request: { kind: "whole" } });
  session.load_ocad_underlay(underlay, ocad, Float64Array.from(built.nativeBounds));
  if (built.mesh && built.wholeName) scene.addMesh(underlay, built.wholeName, built.mesh);
}

function jobsOf(session: CanvasSession, scene: LayerScene, layers: LayerJson[], ocad: ReadonlyMap<string, Uint8Array>, empty: ReadonlySet<string>): SceneJob[] {
  const pending = (JSON.parse(session.pending_scenes()) as PendingScene[]).map((scene) => ({ ...scene, hidden: true }));
  const named = new Set([...pending.map((job) => job.name), ...empty]);
  const missing: SceneJob[] = [];
  for (const layer of layers) {
    const content = layer.content;
    if (content.kind !== "underlay" || !ocad.has(content.underlay)) continue;
    const name = content.scene.name;
    if (content.scene.request.kind === "whole") scene.forgetOtherWholeScenes(content.underlay, name);
    if (scene.meshes.has(name) || named.has(name)) continue;
    named.add(name);
    missing.push({ underlay: content.underlay, name, request: content.scene.request, hidden: false });
  }
  return [...pending, ...missing];
}

export async function buildMissingScenes(session: CanvasSession, scene: LayerScene, ocad: ReadonlyMap<string, Uint8Array>): Promise<SceneBuilding> {
  let scenesBuilt = 0;
  const empty = new Set<string>();
  for (let rounds = 1; ; rounds++) {
    const layers = JSON.parse(session.layers()) as LayerJson[];
    const jobs = jobsOf(session, scene, layers, ocad, empty);
    if (jobs.length === 0) return { layers, scenesBuilt, rounds };
    if (rounds > MAX_SCENE_ROUNDS) throw new Error(`場面を ${MAX_SCENE_ROUNDS} 回作っても頼みが残る: ${jobs.map((job) => job.name).join(" ")}`);
    for (const job of jobs) {
      const bytes = ocad.get(job.underlay);
      if (!bytes) throw new Error(`下絵 ${job.underlay} の OCAD が無い`);
      const built = await buildScene(session, bytes, job);
      scenesBuilt++;
      if (built.mesh) scene.addMesh(job.underlay, job.name, built.mesh);
      else if (!job.hidden) empty.add(job.name);
      if (job.hidden) session.finish_scene(job.name, built.mesh !== null);
    }
  }
}
