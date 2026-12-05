import { Camera, type Extent } from "../bench/camera";
import { MapRenderer } from "../bench/renderer";
import { textureTileLimit, UnderlayRenderer, type UnderlayDisplayFields, type UploadedUnderlay } from "../bench/underlayRenderer";
import type { AffineFields, OpenedMap, OpenedUnderlay } from "../heavy/protocol";
import type { MapPoint } from "./course";

const CLICK_TOLERANCE_CSS_PX = 4;
const CONTROL_RADIUS_MM = 3;
const COURSE_COLOR = "rgb(166, 38, 255)";

export type ShownMap = { absoluteExtent: Extent; layerCount: number };

type ShownUnderlay = { uploaded: UploadedUnderlay; toReference: AffineFields; display: UnderlayDisplayFields };

export class MapView {
  private readonly camera = new Camera();
  private readonly renderer: MapRenderer;
  private readonly underlayRenderer: UnderlayRenderer;
  private underlay: ShownUnderlay | null = null;
  private readonly overlay: CanvasRenderingContext2D;
  private origin: [number, number] = [0, 0];
  private controls: readonly MapPoint[] = [];
  private shown = false;
  private frameRequested = false;
  private press: { pointerId: number; startX: number; startY: number; lastX: number; lastY: number; dragging: boolean } | null =
    null;

  constructor(
    private readonly mapCanvas: HTMLCanvasElement,
    private readonly overlayCanvas: HTMLCanvasElement,
    private readonly onPlace: (point: MapPoint) => void,
  ) {
    this.renderer = new MapRenderer(mapCanvas);
    this.underlayRenderer = new UnderlayRenderer(this.renderer.gl);
    const overlay = overlayCanvas.getContext("2d");
    if (!overlay) throw new Error("2D の描画が使えません");
    this.overlay = overlay;
    this.listen();
    new ResizeObserver(() => this.requestFrame()).observe(mapCanvas);
  }

  show(map: OpenedMap): ShownMap {
    this.renderer.upload({
      vertices: map.vertices,
      floatsPerVertex: map.floatsPerVertex,
      ranges: map.ranges,
      colors: map.colors,
      layerChunks: map.layerChunks,
      chunkRanges: map.chunkRanges,
      chunkBounds: map.chunkBounds,
      chunkOpacities: map.chunkOpacities,
    });
    this.origin = map.origin;
    const [minX, minY, maxX, maxY] = map.relativeExtent;
    this.syncCanvasSize();
    this.camera.fit({ minX, minY, maxX, maxY });
    this.shown = true;
    this.requestFrame();
    const [originX, originY] = map.origin;
    return {
      absoluteExtent: { minX: minX + originX, minY: minY + originY, maxX: maxX + originX, maxY: maxY + originY },
      layerCount: map.ranges.length / 2,
    };
  }

  get tileLimit() {
    return textureTileLimit(this.renderer.gl);
  }

  showUnderlay(opened: OpenedUnderlay, display: UnderlayDisplayFields) {
    if (this.underlay) this.underlayRenderer.release(this.underlay.uploaded);
    this.underlay = { uploaded: this.underlayRenderer.upload(opened), toReference: opened.toReference, display };
    if (!this.shown) {
      const [minX, minY, maxX, maxY] = opened.referenceBounds;
      this.syncCanvasSize();
      this.camera.fit({ minX: minX - this.origin[0], minY: minY - this.origin[1], maxX: maxX - this.origin[0], maxY: maxY - this.origin[1] });
      this.shown = true;
    }
    this.requestFrame();
  }

  setUnderlayDisplay(display: UnderlayDisplayFields) {
    if (!this.underlay) return;
    this.underlay = { ...this.underlay, display };
    this.requestFrame();
  }

  showControls(controls: readonly MapPoint[]) {
    this.controls = controls;
    this.requestFrame();
  }

  private devicePixelRatio() {
    return window.devicePixelRatio || 1;
  }

  private syncCanvasSize() {
    const dpr = this.devicePixelRatio();
    const width = Math.round(this.mapCanvas.clientWidth * dpr);
    const height = Math.round(this.mapCanvas.clientHeight * dpr);
    for (const canvas of [this.mapCanvas, this.overlayCanvas]) {
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
      }
    }
    if (this.camera.widthPx !== width || this.camera.heightPx !== height) this.camera.resize(width, height);
  }

  private devicePoint(event: { clientX: number; clientY: number }) {
    const rect = this.overlayCanvas.getBoundingClientRect();
    const dpr = this.devicePixelRatio();
    return { x: (event.clientX - rect.left) * dpr, y: (event.clientY - rect.top) * dpr };
  }

  private toAbsolute(devicePx: { x: number; y: number }): MapPoint {
    const [relativeX, relativeY] = this.camera.screenToMap(devicePx.x, devicePx.y);
    return { x: relativeX + this.origin[0], y: relativeY + this.origin[1] };
  }

  private toDevice(point: MapPoint) {
    const camera = this.camera;
    return {
      x: camera.widthPx / 2 + (point.x - this.origin[0] - camera.centerX) * camera.pxPerMm,
      y: camera.heightPx / 2 - (point.y - this.origin[1] - camera.centerY) * camera.pxPerMm,
    };
  }

  private requestFrame() {
    if (this.frameRequested) return;
    this.frameRequested = true;
    requestAnimationFrame(() => {
      this.frameRequested = false;
      this.syncCanvasSize();
      this.drawMap();
      this.drawCourse();
    });
  }

  private drawMap() {
    if (!this.underlay) {
      this.renderer.draw(this.camera);
      return;
    }
    this.renderer.draw(this.camera, { layers: [] });
    const gl = this.renderer.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.camera.widthPx, this.camera.heightPx);
    this.underlayRenderer.draw(this.camera, this.origin, { width: this.camera.widthPx, height: this.camera.heightPx }, this.underlay.uploaded, this.underlay);
    this.renderer.draw(this.camera, { clear: false });
  }

  private drawCourse() {
    const context = this.overlay;
    context.clearRect(0, 0, this.overlayCanvas.width, this.overlayCanvas.height);
    if (!this.shown || this.controls.length === 0) return;
    const radius = CONTROL_RADIUS_MM * this.camera.pxPerMm;
    const centers = this.controls.map((point) => this.toDevice(point));
    context.strokeStyle = COURSE_COLOR;
    context.fillStyle = COURSE_COLOR;
    context.lineWidth = Math.max(1.5, 0.35 * this.camera.pxPerMm);
    context.font = `${Math.max(12, 4 * this.camera.pxPerMm)}px sans-serif`;
    centers.forEach((center, index) => {
      context.beginPath();
      context.arc(center.x, center.y, radius, 0, Math.PI * 2);
      context.stroke();
      context.fillText(String(index + 1), center.x + radius * 1.1, center.y - radius * 1.1);
    });
    for (let i = 1; i < centers.length; i++) {
      const from = centers[i - 1];
      const to = centers[i];
      const length = Math.hypot(to.x - from.x, to.y - from.y);
      if (length <= radius * 2) continue;
      const ux = (to.x - from.x) / length;
      const uy = (to.y - from.y) / length;
      context.beginPath();
      context.moveTo(from.x + ux * radius, from.y + uy * radius);
      context.lineTo(to.x - ux * radius, to.y - uy * radius);
      context.stroke();
    }
  }

  private listen() {
    const canvas = this.overlayCanvas;
    canvas.addEventListener("pointerdown", (event) => {
      if (!this.shown || event.button !== 0) return;
      canvas.setPointerCapture(event.pointerId);
      this.press = {
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        lastX: event.clientX,
        lastY: event.clientY,
        dragging: false,
      };
    });
    canvas.addEventListener("pointermove", (event) => {
      const press = this.press;
      if (!press || press.pointerId !== event.pointerId) return;
      if (!press.dragging && Math.hypot(event.clientX - press.startX, event.clientY - press.startY) > CLICK_TOLERANCE_CSS_PX) {
        press.dragging = true;
      }
      if (!press.dragging) return;
      const dpr = this.devicePixelRatio();
      this.camera.panBy((event.clientX - press.lastX) * dpr, (event.clientY - press.lastY) * dpr);
      press.lastX = event.clientX;
      press.lastY = event.clientY;
      this.requestFrame();
    });
    canvas.addEventListener("pointerup", (event) => {
      const press = this.press;
      if (!press || press.pointerId !== event.pointerId) return;
      this.press = null;
      if (!press.dragging) this.onPlace(this.toAbsolute(this.devicePoint(event)));
    });
    canvas.addEventListener("pointercancel", () => {
      this.press = null;
    });
    canvas.addEventListener(
      "wheel",
      (event) => {
        event.preventDefault();
        if (!this.shown) return;
        const point = this.devicePoint(event);
        const unit = event.deltaMode === 1 ? 16 : 1;
        this.camera.zoomAt(point.x, point.y, Math.exp(-event.deltaY * unit * (event.ctrlKey ? 0.01 : 0.002)));
        this.requestFrame();
      },
      { passive: false },
    );
  }
}
