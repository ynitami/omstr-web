import { CanvasSession, MapDocument } from "../pkg/omstr_wasm.js";
import type { FindingDestinationJson } from "../heavy/protocol";
import type {
  DockSlotJson,
  EditorStateJson,
  FindingArrivalJson,
  HitTestJson,
  LetterKeyJson,
  MapMenuJson,
  PageMenuGroupJson,
  RegistrationBandJson,
  UnderlayFactsJson,
} from "./wasmTypes";

export function editorStateOf(session: CanvasSession): EditorStateJson {
  return JSON.parse(session.editor_state());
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

export function goToFinding(session: CanvasSession, destination: FindingDestinationJson): FindingArrivalJson {
  return JSON.parse(session.go_to_finding(JSON.stringify(destination)));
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
