import type { CanvasSession, MarkMesh } from "../pkg/omstr_wasm.js";
import { Camera } from "../bench/camera";
import type { UnderlayRenderer, UploadedUnderlay } from "../bench/underlayRenderer";
import type { AffineFields, UnderlaySceneMesh } from "../heavy/protocol";
import type { CanvasCompositor, CompositeLayer, LayerBlend, LayerWhitening, MarkBatch, MeshBand } from "./compositor";

export type SceneRequest = { kind: "whole" } | { kind: "hidden"; hiddenKind: string; generation: number; codes: string[] } | { kind: "northLines"; generation: number };
export type UnderlaySceneJson = { name: string; request: SceneRequest };

export type LayerJson = {
  id: string;
  generation: number;
  extent: [number, number, number, number] | null;
  opacity: number;
  blend: LayerBlend;
  whitening: LayerWhitening;
  clips: boolean;
  content: { kind: "underlay"; underlay: string; scene: UnderlaySceneJson; positions: [number, number] | null } | { kind: "marks"; count: number };
};

export type RasterSource = { uploaded: UploadedUnderlay; toReference: AffineFields; display: { dimPercent: number; grayscale: boolean } };

type MadeMesh = { underlay: string; generation: number };

type CachedMarks = { generation: number; batch: MarkBatch };

export type SceneCounters = { markLayersMade: number; meshesMade: number; meshesMadeByUnderlay: Record<string, number>; meshNames: string[] };

export function meshBand(compositor: CanvasCompositor, mesh: UnderlaySceneMesh): MeshBand {
  const ranges = mesh.layerRanges;
  const colors = mesh.layerColors;
  const layerChunks = mesh.layerChunks;
  const chunkRanges = mesh.chunkRanges;
  const chunkOpacities = mesh.chunkOpacities;
  const layers: MeshBand["layers"] = [];
  for (let index = 0; index < ranges.length / 2; index++) {
    const chunks = [];
    const first = layerChunks[index * 2];
    for (let chunk = first; chunk < first + layerChunks[index * 2 + 1]; chunk++) {
      chunks.push({ first: chunkRanges[chunk * 2], count: chunkRanges[chunk * 2 + 1], opacity: colors[index * 4 + 3] * chunkOpacities[chunk] });
    }
    layers.push({ rgb: [colors[index * 4], colors[index * 4 + 1], colors[index * 4 + 2]], chunks });
  }
  return { buffer: compositor.uploadVertices(mesh.vertices), layers, origin: mesh.origin };
}

export function markBatch(compositor: CanvasCompositor, mesh: MarkMesh): MarkBatch {
  return { buffer: compositor.uploadVertices(mesh.vertices()), ranges: mesh.ranges(), colors: mesh.colors(), multiplies: mesh.multiplies() };
}

export function sampleBaseLevel(gl: WebGL2RenderingContext, uploaded: UploadedUnderlay) {
  for (const tile of uploaded.tiles) {
    gl.bindTexture(gl.TEXTURE_2D, tile.texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  }
  gl.bindTexture(gl.TEXTURE_2D, null);
}

export class LayerScene {
  private marks = new Map<string, CachedMarks>();
  readonly meshes = new Map<string, MeshBand>();
  private readonly madeAt = new Map<string, MadeMesh>();
  readonly rasters = new Map<string, RasterSource>();
  counters: SceneCounters = { markLayersMade: 0, meshesMade: 0, meshesMadeByUnderlay: {}, meshNames: [] };
  withoutText = false;

  constructor(
    private readonly compositor: CanvasCompositor,
    private readonly underlayRenderer: UnderlayRenderer,
  ) {}

  addMesh(underlay: string, name: string, mesh: UnderlaySceneMesh, generation: number) {
    const old = this.meshes.get(name);
    if (old) this.compositor.gl.deleteBuffer(old.buffer);
    this.meshes.set(name, meshBand(this.compositor, mesh));
    this.madeAt.set(name, { underlay, generation });
    this.counters.meshesMade++;
    this.counters.meshNames.push(name);
    this.counters.meshesMadeByUnderlay[underlay] = (this.counters.meshesMadeByUnderlay[underlay] ?? 0) + 1;
  }

  forgetUnderlay(underlay: string) {
    this.forgetMeshes((name) => name === underlay || name.startsWith(`${underlay}:`));
  }

  forgetSupersededMeshes(named: ReadonlySet<string>, generationOf: (underlay: string) => number) {
    const superseded = new Set<string>();
    for (const [name, made] of this.madeAt) {
      const current = generationOf(made.underlay);
      if (named.has(name)) made.generation = current;
      else if (made.generation < current) superseded.add(name);
    }
    this.forgetMeshes((name) => superseded.has(name));
  }

  private forgetMeshes(matches: (name: string) => boolean) {
    for (const [name, mesh] of this.meshes) {
      if (!matches(name)) continue;
      this.compositor.gl.deleteBuffer(mesh.buffer);
      this.meshes.delete(name);
      this.madeAt.delete(name);
    }
  }

  private marksOf(session: CanvasSession, layer: LayerJson): MarkBatch {
    const key = this.withoutText ? `${layer.id} without text` : layer.id;
    const cached = this.marks.get(key);
    if (cached && cached.generation === layer.generation) return cached.batch;
    if (cached) this.compositor.gl.deleteBuffer(cached.batch.buffer);
    const mesh = session.layer_marks(layer.id, this.withoutText);
    const batch = markBatch(this.compositor, mesh);
    mesh.free();
    this.marks.set(key, { generation: layer.generation, batch });
    this.counters.markLayersMade++;
    return batch;
  }

  layers(session: CanvasSession, list: readonly LayerJson[]): CompositeLayer[] {
    return list.map((layer) => ({
      id: layer.id,
      opacity: layer.opacity,
      blend: layer.blend,
      whitening: layer.whitening,
      clip: layer.clips ? { key: `${layer.id}:${layer.generation}`, triangles: () => session.layer_clip_triangles(layer.id) } : undefined,
      paint: this.painting(session, layer),
    }));
  }

  private painting(session: CanvasSession, layer: LayerJson): CompositeLayer["paint"] {
    const content = layer.content;
    if (content.kind === "marks") {
      const batch = this.marksOf(session, layer);
      return (painter) => painter.marks(batch);
    }
    const mesh = this.meshes.get(content.scene.name);
    if (mesh) return (painter) => painter.meshBand(mesh, content.positions);
    const raster = this.rasters.get(content.underlay);
    if (raster) {
      return (painter) => {
        const view = painter.view;
        const camera = Object.assign(new Camera(), { centerX: view.centre.x, centerY: view.centre.y, pxPerMm: view.pixelsPerMm, widthPx: view.width, heightPx: view.height });
        this.underlayRenderer.draw(camera, [0, 0], { width: view.width, height: view.height }, raster.uploaded, { toReference: raster.toReference, display: raster.display });
      };
    }
    return () => {};
  }
}
