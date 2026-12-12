import { CanvasSession } from "../pkg/omstr_wasm.js";
import type { FetchedJapaneseFonts } from "../fonts/japaneseFonts";
import { type MapRenderer, underlaysOf } from "../canvas/mapRenderer";
import type { ProjectSession } from "../storage/projectSession";

export type JapaneseFontLoader = () => Promise<FetchedJapaneseFonts>;

export function onceLoader(load: JapaneseFontLoader): JapaneseFontLoader {
  let loading: Promise<FetchedJapaneseFonts> | null = null;
  return () => {
    loading ??= load();
    loading.catch(() => {
      loading = null;
    });
    return loading;
  };
}

export type OpenedSession = { session: CanvasSession; missingCharacters: number };

export async function openSession(project: ProjectSession, renderer: MapRenderer): Promise<OpenedSession> {
  const session = new CanvasSession(project.projectJson());
  renderer.begin();
  for (const underlay of underlaysOf(session)) {
    const bytes = await project.readMap(underlay.id);
    if (!bytes) continue;
    if (underlay.kind === "ocad") await renderer.addOcadUnderlay(session, underlay.id, bytes);
    else await renderer.addRasterUnderlay(session, underlay, bytes.slice().buffer);
  }
  const needed = session.characters_needing_japanese();
  try {
    if (needed > 0) await renderer.useJapaneseFonts(session);
    else await renderer.useJapaneseFontsIfMissing(session);
    return { session, missingCharacters: 0 };
  } catch {
    return { session, missingCharacters: needed };
  }
}
