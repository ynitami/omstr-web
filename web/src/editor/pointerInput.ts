import { mapPoint, pickTolerance, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { ClickCounter } from "./clickCount";
import { EDGE_INTERVAL_MS, edgeStep, isStill } from "./edgeScroll";
import type { Editor } from "./editor";
import { elements } from "./editorElements";

const PRESS_SHIFT = 1;
const PRESS_OPTION = 2;
const LEFT_BUTTON = 0;
const PRECISE_ZOOM_PER_DELTA = 0.01;
const COARSE_ZOOM_PER_DELTA = 0.1;
const COARSE_PAN_PER_DELTA = 10;

type Press = { pointerId: number; start: ScreenPoint; origin: MapPoint; panning: boolean; inRust: boolean };

export class PointerInput {
  private press: Press | null = null;
  private controlClickOpenedMenu = false;
  private gestureScale = 1;
  private readonly clicks = new ClickCounter();
  private edgeTimer: number | null = null;
  private edgePoint: ScreenPoint | null = null;

  constructor(private readonly editor: Editor) {}

  bind(): void {
    const { mapCanvas } = elements;
    const { costs } = this.editor;
    mapCanvas.addEventListener("pointerdown", (event) => costs.handling(() => this.pointerDown(event)));
    mapCanvas.addEventListener("pointermove", (event) => costs.handling(() => this.pointerMoved(event)));
    mapCanvas.addEventListener("pointerleave", () => this.hoverLeft());
    mapCanvas.addEventListener("wheel", (event) => costs.handling(() => this.wheel(event)), { passive: false });
    mapCanvas.addEventListener("gesturestart", (event) => this.gestureStarted(event as GestureEvent), { passive: false });
    mapCanvas.addEventListener("gesturechange", (event) => this.gestureChanged(event as GestureEvent), { passive: false });
    mapCanvas.addEventListener("pointerup", () => {
      this.controlClickOpenedMenu = false;
      this.finishPress();
    });
    mapCanvas.addEventListener("pointercancel", () => this.finishPress());
    mapCanvas.addEventListener("lostpointercapture", () => this.finishPress());
    window.addEventListener("blur", () => this.finishPress());
    mapCanvas.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      if (this.controlClickOpenedMenu) {
        this.controlClickOpenedMenu = false;
        return;
      }
      void this.editor.menu.open(event);
    });
    document.addEventListener("pointerdown", (event) => {
      const { menu } = this.editor;
      if (menu.isOpen && !menu.contains(event.target) && event.target !== mapCanvas) menu.close();
    });
  }

  private pointerDown(event: PointerEvent): void {
    const { editor } = this;
    if (editor.menu.isOpen) {
      editor.menu.close();
      if (event.button === LEFT_BUTTON && !event.ctrlKey) return;
    }
    if (event.button !== LEFT_BUTTON) return;
    const clickCount = this.clicks.count(event);
    if (event.ctrlKey) {
      event.preventDefault();
      this.controlClickOpenedMenu = true;
      void editor.menu.open(event);
      return;
    }
    elements.mapCanvas.focus();
    elements.mapCanvas.setPointerCapture(event.pointerId);
    const { screen, map } = editor.mapAt(event);
    const press: Press = { pointerId: event.pointerId, start: screen, origin: { ...editor.view.centre }, panning: editor.spaceHeld, inRust: false };
    this.press = press;
    if (press.panning || editor.state.paper) return;
    const modifiers = (event.shiftKey ? PRESS_SHIFT : 0) | (event.altKey ? PRESS_OPTION : 0);
    const tolerance = pickTolerance(editor.view.canvasView);
    press.inRust = editor.document.edit((session) => {
      session.press_with(map.x, map.y, tolerance, clickCount, modifiers);
      return true;
    }) ?? false;
    editor.refresh();
  }

  private pointerMoved(event: PointerEvent): void {
    const { editor } = this;
    const press = this.press;
    const { screen, map } = editor.mapAt(event);
    if (!press) return this.hoverMoved(map);
    if (press.pointerId !== event.pointerId) return;
    if (!press.panning && press.inRust) {
      press.panning = editor.costs.measure("drag_to", () => editor.document.edit((session) => session.drag_to(map.x, map.y))) ?? false;
      editor.costs.measure("white_triangles", () => editor.renderer.refreshWhite(editor.session));
      if (!press.panning) {
        editor.refresh();
        this.followTraceToEdge(screen);
        return;
      }
    }
    if (press.panning) {
      editor.view.setViewport({ x: press.origin.x - (screen.x - press.start.x) / editor.view.pointsPerMm, y: press.origin.y + (screen.y - press.start.y) / editor.view.pointsPerMm }, editor.view.pointsPerMm);
      editor.requestFrame();
    }
  }

  private hoverMoved(map: MapPoint): void {
    const { editor } = this;
    if (editor.state.paper) return;
    editor.hoverAt = map;
    const tolerance = pickTolerance(editor.view.canvasView);
    editor.costs.measure("hover_moved", () => editor.document.look((session) => session.hover_moved(map.x, map.y, tolerance)));
    editor.chrome.renderStatus(editor.costs.measure("state", () => editor.document.state()));
    editor.requestFrame();
  }

  private hoverLeft(): void {
    const { editor } = this;
    if (this.press) return;
    editor.hoverAt = null;
    editor.document.look((session) => session.hover_left());
    editor.chrome.renderStatus(editor.document.state());
    editor.requestFrame();
  }

  private wheel(event: WheelEvent): void {
    const { editor } = this;
    event.preventDefault();
    const { screen } = editor.mapAt(event);
    if (event.metaKey || event.altKey || event.ctrlKey) {
      const perDelta = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? PRECISE_ZOOM_PER_DELTA : COARSE_ZOOM_PER_DELTA;
      editor.view.zoomBy(Math.exp(-event.deltaY * perDelta), screen);
    } else {
      const scale = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? 1 : COARSE_PAN_PER_DELTA;
      editor.view.panByScreen(-event.deltaX * scale, -event.deltaY * scale);
    }
    editor.requestFrame();
  }

  private gestureStarted(event: GestureEvent): void {
    event.preventDefault();
    this.gestureScale = 1;
  }

  private gestureChanged(event: GestureEvent): void {
    event.preventDefault();
    const { screen } = this.editor.mapAt(event);
    this.editor.view.zoomBy(event.scale / this.gestureScale, screen);
    this.gestureScale = event.scale;
    this.editor.requestFrame();
  }

  private followTraceToEdge(screen: ScreenPoint): void {
    if (!this.editor.state.tracing || isStill(edgeStep(screen, this.editor.unobstructed()))) return this.stopEdgeScroll();
    this.edgePoint = screen;
    if (this.edgeTimer !== null) return;
    this.edgeTimer = window.setInterval(() => this.editor.costs.handling(() => this.scrollTraceAlongEdge()), EDGE_INTERVAL_MS);
  }

  private scrollTraceAlongEdge(): void {
    const { editor } = this;
    const point = this.edgePoint;
    if (!point || !this.press || !editor.state.tracing) return this.stopEdgeScroll();
    const step = edgeStep(point, editor.unobstructed());
    if (isStill(step)) return this.stopEdgeScroll();
    const { centre, pointsPerMm } = editor.view;
    editor.view.setViewport({ x: centre.x + step.x / pointsPerMm, y: centre.y - step.y / pointsPerMm }, pointsPerMm);
    const map = mapPoint(editor.view.canvasView, point);
    editor.document.edit((session) => session.drag_to(map.x, map.y));
    editor.refresh();
  }

  private stopEdgeScroll(): void {
    if (this.edgeTimer !== null) window.clearInterval(this.edgeTimer);
    this.edgeTimer = null;
    this.edgePoint = null;
  }

  private finishPress(): void {
    this.stopEdgeScroll();
    const press = this.press;
    if (!press) return;
    this.press = null;
    if (elements.mapCanvas.hasPointerCapture(press.pointerId)) elements.mapCanvas.releasePointerCapture(press.pointerId);
    if (press.inRust) this.editor.document.edit((session) => session.release());
    this.editor.refresh();
  }
}

declare global {
  interface GestureEvent extends UIEvent {
    readonly scale: number;
    readonly clientX: number;
    readonly clientY: number;
  }
}
