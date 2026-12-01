export type Extent = { minX: number; minY: number; maxX: number; maxY: number };

export class Camera {
  centerX = 0;
  centerY = 0;
  pxPerMm = 1;
  widthPx = 1;
  heightPx = 1;
  private minPxPerMm = 0.01;
  private maxPxPerMm = 100;

  resize(widthPx: number, heightPx: number) {
    this.widthPx = widthPx;
    this.heightPx = heightPx;
  }

  fitScale(extent: Extent): number {
    const w = Math.max(extent.maxX - extent.minX, 1);
    const h = Math.max(extent.maxY - extent.minY, 1);
    return Math.min(this.widthPx / w, this.heightPx / h) * 0.95;
  }

  fit(extent: Extent) {
    const scale = this.fitScale(extent);
    this.centerX = (extent.minX + extent.maxX) / 2;
    this.centerY = (extent.minY + extent.maxY) / 2;
    this.pxPerMm = scale;
    this.minPxPerMm = scale / 4;
    this.maxPxPerMm = Math.max(scale * 64, 60);
  }

  set(centerX: number, centerY: number, pxPerMm: number) {
    this.centerX = centerX;
    this.centerY = centerY;
    this.pxPerMm = pxPerMm;
  }

  screenToMap(xPx: number, yPx: number): [number, number] {
    return [
      this.centerX + (xPx - this.widthPx / 2) / this.pxPerMm,
      this.centerY - (yPx - this.heightPx / 2) / this.pxPerMm,
    ];
  }

  panBy(dxPx: number, dyPx: number) {
    this.centerX -= dxPx / this.pxPerMm;
    this.centerY += dyPx / this.pxPerMm;
  }

  zoomAt(xPx: number, yPx: number, factor: number) {
    const [mx, my] = this.screenToMap(xPx, yPx);
    this.pxPerMm = Math.min(this.maxPxPerMm, Math.max(this.minPxPerMm, this.pxPerMm * factor));
    const [nx, ny] = this.screenToMap(xPx, yPx);
    this.centerX += mx - nx;
    this.centerY += my - ny;
  }
}
