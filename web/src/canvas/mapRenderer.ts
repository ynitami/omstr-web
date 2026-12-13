import type { CanvasSession } from "../pkg/omstr_wasm.js";
import { textureTileLimit, UnderlayRenderer } from "../bench/underlayRenderer";
import { openUnderlay } from "../heavy/underlays";
import type { AffineFields } from "../heavy/protocol";
import { CanvasCompositor, type FrameView, type WhiteSource } from "./compositor";
import type { CanvasView, MapPoint } from "./coordinates";
import { LayerScene, sampleBaseLevel, type LayerJson } from "./layerScene";
import { buildMissingScenes, loadOcadUnderlay } from "./underlayScenes";
import type { OverlayItem } from "./overlayPainter";

export type UnderlayInfo = { id: string; kind: "ocad" | "pdf" | "image"; relativePath: string; pixelsPerMillimetre: number | null; toReference: AffineFields; dimPercent: number; grayscale: boolean };
export type JapaneseFonts = { regular: { bytes: Uint8Array }; bold: { bytes: Uint8Array } };
export type WhiteJson = { opacity: number; generation: number; change: WhiteSource["change"]; bounds: [number, number, number, number] | null } | null;

const WEBGL_START_ATTEMPTS = 10;
const MISSING_GLYPHS = "字形の無い字";

export function underlaysOf(session: CanvasSession): UnderlayInfo[] {
  return JSON.parse(session.underlays()) as UnderlayInfo[];
}

export function viewportOf(view: CanvasView): [number, number, number, number] {
  const halfWidth = view.cssWidth / 2 / view.pointsPerMm;
  const halfHeight = view.cssHeight / 2 / view.pointsPerMm;
  return [view.centre.x - halfWidth, view.centre.y - halfHeight, view.centre.x + halfWidth, view.centre.y + halfHeight];
}

export class MapRenderer {
  private sceneOf: LayerScene;
  private layerList: LayerJson[] = [];
  private ocadBytes = new Map<string, Uint8Array>();
  private fontsGivenTo: CanvasSession | null = null;
  scenesBuilt = 0;
  japaneseFontLoads = 0;

  private constructor(
    readonly gl: WebGL2RenderingContext,
    readonly compositor: CanvasCompositor,
    readonly underlayRenderer: UnderlayRenderer,
    readonly webglStartAttempts: number,
    private readonly loadJapaneseFonts: () => Promise<JapaneseFonts>,
  ) {
    this.sceneOf = new LayerScene(compositor, underlayRenderer);
  }

  static async start(canvasFor: () => HTMLCanvasElement, loadJapaneseFonts: () => Promise<JapaneseFonts>): Promise<MapRenderer> {
    for (let attempt = 1; ; attempt++) {
      const gl = canvasFor().getContext("webgl2", { antialias: false, alpha: false, premultipliedAlpha: true })!;
      try {
        return new MapRenderer(gl, new CanvasCompositor(gl), new UnderlayRenderer(gl), attempt, loadJapaneseFonts);
      } catch (error) {
        gl.getExtension("WEBGL_lose_context")?.loseContext();
        if (attempt >= WEBGL_START_ATTEMPTS) throw error;
        await new Promise((resolve) => setTimeout(resolve, 200 * attempt));
      }
    }
  }

  get scene(): LayerScene {
    return this.sceneOf;
  }

  get layers(): LayerJson[] {
    return this.layerList;
  }

  readonly reducedRasters = new Map<string, [width: number, height: number]>();

  get loadedUnderlays(): string[] {
    return [...this.ocadBytes.keys(), ...this.sceneOf.rasters.keys()].sort();
  }

  begin(): void {
    this.sceneOf = new LayerScene(this.compositor, this.underlayRenderer);
    this.layerList = [];
    this.ocadBytes = new Map();
    this.scenesBuilt = 0;
    this.compositor.setWhite(null);
  }

  async addOcadUnderlay(session: CanvasSession, underlay: string, bytes: Uint8Array): Promise<void> {
    await loadOcadUnderlay(session, this.sceneOf, underlay, bytes);
    this.ocadBytes.set(underlay, bytes);
    this.scenesBuilt++;
  }

  get tileLimit(): number {
    return textureTileLimit(this.gl);
  }

  syncUnderlays(session: CanvasSession): void {
    const present = new Map(underlaysOf(session).map((underlay) => [underlay.id, underlay]));
    for (const id of this.ocadBytes.keys()) if (!present.has(id)) this.ocadBytes.delete(id);
    for (const [id, raster] of this.sceneOf.rasters) {
      const underlay = present.get(id);
      if (!underlay) {
        this.sceneOf.rasters.delete(id);
        continue;
      }
      raster.toReference = underlay.toReference;
      raster.display = { dimPercent: underlay.dimPercent, grayscale: underlay.grayscale };
    }
  }

  async addRasterUnderlay(session: CanvasSession, underlay: UnderlayInfo, bytes: ArrayBuffer): Promise<number[]> {
    const opened = await openUnderlay({
      bytes,
      fileName: underlay.relativePath.split("/").pop()!,
      pdfPage: 0,
      pixelsPerMillimetre: underlay.pixelsPerMillimetre,
      toReference: underlay.toReference,
      tileLimit: this.tileLimit,
    });
    if (opened.reduced) this.reducedRasters.set(underlay.id, [opened.rasterWidth, opened.rasterHeight]);
    else this.reducedRasters.delete(underlay.id);
    const [width, height] = opened.imageSize ?? [opened.rasterWidth, opened.rasterHeight];
    session.load_raster_underlay(underlay.id, width, height);
    const uploaded = this.underlayRenderer.upload(opened);
    sampleBaseLevel(this.gl, uploaded);
    this.sceneOf.rasters.set(underlay.id, { uploaded, toReference: underlay.toReference, display: { dimPercent: underlay.dimPercent, grayscale: underlay.grayscale } });
    return [...opened.nativeBounds];
  }

  async useJapaneseFontsIfMissing(session: CanvasSession): Promise<void> {
    if (this.lacksGlyphs(session)) await this.useJapaneseFonts(session);
  }

  async useJapaneseFonts(session: CanvasSession): Promise<void> {
    if (this.fontsGivenTo === session) return;
    const fonts = await this.loadJapaneseFonts();
    session.use_japanese_fonts(fonts.regular.bytes, fonts.bold.bytes);
    this.fontsGivenTo = session;
    this.japaneseFontLoads++;
  }

  private lacksGlyphs(session: CanvasSession): boolean {
    try {
      session.window_tags(1);
      session.split_tags(1);
      session.hit_test(0, 0, 1);
      for (const layer of JSON.parse(session.layers()) as LayerJson[]) if (layer.content.kind === "marks") session.layer_marks(layer.id, false).free();
      return session.custom_missing_glyphs() > 0;
    } catch (error) {
      if (String(error).includes("Missing") || String(error).includes(MISSING_GLYPHS)) return true;
      throw error;
    }
  }

  whiteOf(session: CanvasSession): WhiteSource | null {
    const white = JSON.parse(session.white()) as WhiteJson;
    return white ? { opacity: white.opacity, generation: white.generation, change: white.change, triangles: session.white_triangles() } : null;
  }

  async relayer(session: CanvasSession) {
    this.syncUnderlays(session);
    const building = await buildMissingScenes(session, this.sceneOf, this.ocadBytes);
    this.layerList = building.layers;
    this.scenesBuilt += building.scenesBuilt;
    this.compositor.setWhite(this.whiteOf(session));
    return building;
  }

  refreshWhite(session: CanvasSession): void {
    this.compositor.setWhite(this.whiteOf(session));
  }

  draw(session: CanvasSession, view: FrameView, destination: WebGLFramebuffer | null): void {
    this.compositor.render(view, this.sceneOf.layers(session, this.layerList), destination);
  }

  async overlayItems(session: CanvasSession, view: CanvasView, hover: MapPoint | null, findings: MapPoint[] = []): Promise<OverlayItem[]> {
    const hoverAt = hover ? [hover.x, hover.y] : [];
    const findingPoints = findings.flatMap((point) => [point.x, point.y]);
    const read = () => JSON.parse(session.overlay(view.pointsPerMm, viewportOf(view), new Float64Array(hoverAt), new Float64Array(findingPoints))) as OverlayItem[];
    try {
      return read();
    } catch (error) {
      if (!String(error).includes(MISSING_GLYPHS)) throw error;
      await this.useJapaneseFonts(session);
      return read();
    }
  }
}
