import { MapDocument } from "../pkg/omstr_wasm.js";

type OcadNativeBounds = { nativeBounds: [number, number, number, number] };

export function ocadNativeBounds(bytes: Uint8Array): OcadNativeBounds["nativeBounds"] {
  const map = new MapDocument(bytes);
  try {
    return (JSON.parse(map.underlay_facts()) as OcadNativeBounds).nativeBounds;
  } finally {
    map.free();
  }
}
