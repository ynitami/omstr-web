import { CanvasProbe, CanvasSession, MapDocument } from "../pkg/omstr_wasm.js";
import type { CanvasView, MapPoint } from "../canvas/coordinates";
import { viewportOf, type WhiteJson } from "../canvas/mapRenderer";
import type { OverlayItem } from "../canvas/overlayPainter";
import type {
  MapSymbolsPageJson,
  PaperMapChoiceJson,
  PaperMapQuestionJson,
  SymbolTreeOutcomeJson,
  CardPointsJson,
  ClassesPageJson,
  DescriptionGridJson,
  DescriptionSymbolPictureJson,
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

export function descriptionSymbolPictures(): DescriptionSymbolPictureJson[] {
  return JSON.parse(CanvasSession.description_symbol_pictures());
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

export function mapSymbolsPageOf(session: CanvasSession, query: { search: string; showsUnused: boolean; opened: string[] }): MapSymbolsPageJson | null {
  return JSON.parse(session.map_symbols_page(query.search, query.showsUnused, JSON.stringify(query.opened))) as MapSymbolsPageJson | null;
}

export function symbolTreeKeyOf(session: CanvasSession, key: string, cursor: { item: string | null; column: string }, query: { search: string; showsUnused: boolean; opened: string[] }): SymbolTreeOutcomeJson {
  return JSON.parse(session.symbol_tree_key(key, cursor.item ?? undefined, cursor.column, query.search, query.showsUnused, JSON.stringify(query.opened))) as SymbolTreeOutcomeJson;
}

export function whiteOf(session: CanvasSession): { white: WhiteJson; triangles: number[] } {
  return { white: JSON.parse(session.white()) as WhiteJson, triangles: Array.from(session.white_triangles()) };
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

export function maskRowMenuOf(session: CanvasSession, element: number): MapMenuItemJson[] {
  return JSON.parse(session.mask_row_menu(element));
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

export function windowTagsOf(session: CanvasSession, pointsPerMm: number): { text: string; selected: boolean }[] {
  return (JSON.parse(session.window_tags(pointsPerMm)) as { text: string; selected: boolean }[]).map(({ text, selected }) => ({ text, selected }));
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

export function paperMapQuestionOf(session: CanvasSession, kind: string, fileName: string, pixelsPerMillimetre: number | null): PaperMapQuestionJson {
  return JSON.parse(session.paper_map_question(kind, fileName, pixelsPerMillimetre ?? undefined)) as PaperMapQuestionJson;
}

export function paperMapChoiceOf(session: CanvasSession, kind: string, scale: string, dpi: string): PaperMapChoiceJson | null {
  return JSON.parse(session.paper_map_choice(kind, scale, dpi)) as PaperMapChoiceJson | null;
}
