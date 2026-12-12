import { CanvasSession } from "../pkg/omstr_wasm.js";
import type { DockSlotJson, EditorStateJson, HitTestJson, LetterKeyJson, MapMenuJson } from "./wasmTypes";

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
