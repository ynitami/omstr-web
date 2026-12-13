import { MapDocument } from "../pkg/omstr_wasm.js";

export type OcadUnderlayFacts = { nativeBounds: [number, number, number, number]; mapScale: number | null; lowerPurplePosition: number };

export function ocadUnderlayFacts(bytes: Uint8Array): OcadUnderlayFacts {
  const map = new MapDocument(bytes);
  try {
    return JSON.parse(map.underlay_facts()) as OcadUnderlayFacts;
  } finally {
    map.free();
  }
}
