import { CanvasProbe, CanvasSession, MapDocument } from "../pkg/omstr_wasm.js";
import type { CanvasView, MapPoint } from "../canvas/coordinates";
import { viewportOf } from "../canvas/mapRenderer";
import type { OverlayItem } from "../canvas/overlayPainter";
import type {
  CardPointsJson,
  ClassesPageJson,
  DescriptionGridJson,
  DockSlotJson,
  EditorStateJson,
  FindingArrivalJson,
  HitTestJson,
  LetterKeyJson,
  MapMenuItemJson,
  MapMenuJson,
  PageMenuGroupJson,
  RegistrationBandJson,
  UnderlayFactsJson,
} from "./wasmTypes";

export function editorStateOf(session: CanvasSession): EditorStateJson {
  return JSON.parse(session.editor_state());
}

export function cardPointsOf(session: CanvasSession): CardPointsJson {
  return JSON.parse(session.card_points());
}

export function descriptionGridOf(session: CanvasSession, column: string, query: string): DescriptionGridJson {
  return JSON.parse(session.description_grid(column, query));
}

export function hitTestAt(session: CanvasSession, x: number, y: number, tolerance: number): HitTestJson {
  return JSON.parse(session.hit_test(x, y, tolerance));
}

export function openMenuAt(session: CanvasSession, x: number, y: number, tolerance: number): MapMenuJson | null {
  return JSON.parse(session.open_menu(x, y, tolerance));
}

export function pressLetterKey(session: CanvasSession, key: string): LetterKeyJson {
  return JSON.parse(session.letter_key(key));
}

export function dockTableOf(stage: number, paper: boolean): DockSlotJson[] {
  return JSON.parse(CanvasSession.dock_table(stage, paper));
}

export function pageMenu(): PageMenuGroupJson[] {
  return JSON.parse(CanvasSession.page_menu());
}

export function goToFinding(session: CanvasSession, id: number): FindingArrivalJson {
  return JSON.parse(session.go_to_finding(id));
}

export function classesPageOf(session: CanvasSession, assignmentClass: string | null): ClassesPageJson {
  return JSON.parse(session.classes_page(assignmentClass ?? undefined));
}

export function treeChipMenuOf(session: CanvasSession, chip: number): MapMenuItemJson[] {
  return JSON.parse(session.tree_chip_menu(chip));
}

export function registrationBandOf(session: CanvasSession): RegistrationBandJson | null {
  return JSON.parse(session.registration_band());
}

export function ocadUnderlayFacts(bytes: Uint8Array): UnderlayFactsJson {
  const map = new MapDocument(bytes);
  try {
    return JSON.parse(map.underlay_facts());
  } finally {
    map.free();
  }
}

export function overlayWithoutKeptLayouts(session: CanvasSession, view: CanvasView, hover: MapPoint | null): OverlayItem[] {
  return JSON.parse(CanvasProbe.overlay_without_kept_layouts(session, view.pointsPerMm, new Float64Array(viewportOf(view)), new Float64Array(hover ? [hover.x, hover.y] : [])));
}

export function plusesAgainstRebuilt(session: CanvasSession, tolerance: number): { kept: number[][]; rebuilt: number[][] } {
  return JSON.parse(CanvasProbe.pluses_against_rebuilt(session, tolerance)) as { kept: number[][]; rebuilt: number[][] };
}

export function layersAgainstRebuilt(session: CanvasSession): { drawn: string[]; differing: string[] } {
  return JSON.parse(CanvasProbe.layers_against_rebuilt(session));
}

export function traceBendCounts(session: CanvasSession, from: string, to: string, points: MapPoint[], mapPerPoint: number): number[] {
  return Array.from(CanvasProbe.trace_bend_counts(session, from, to, new Float64Array(points.flatMap((point) => [point.x, point.y])), mapPerPoint));
}
