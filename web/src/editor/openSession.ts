import { CanvasSession } from "../pkg/omstr_wasm.js";
import type { FetchedJapaneseFonts } from "../fonts/japaneseFonts";
import { contentHash } from "../heavy/underlays";
import { type MapRenderer, type UnderlayInfo, underlaysOf } from "../canvas/mapRenderer";
import type { ProjectSession } from "../storage/projectSession";
import type { CheckSources } from "./everyCourseCheck";
import { ocadUnderlayFacts } from "./sessionAnswers";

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

export type OpenedSession = { session: CanvasSession; missingCharacters: number; sources: CheckSources };

export async function loadUnderlay(session: CanvasSession, renderer: MapRenderer, underlay: UnderlayInfo, bytes: Uint8Array, sources: CheckSources): Promise<void> {
  const hash = await contentHash(bytes.slice().buffer);
  try {
    if (underlay.kind === "ocad") {
      const facts = ocadUnderlayFacts(bytes);
      await renderer.addOcadUnderlay(session, underlay.id, bytes);
      session.underlay_file_read(underlay.id, Float64Array.from(facts.nativeBounds), hash);
      sources.set(underlay.id, bytes);
    } else {
      const native = await renderer.addRasterUnderlay(session, underlay, bytes.slice().buffer);
      session.underlay_file_read(underlay.id, Float64Array.from(native), hash);
      sources.set(underlay.id, null);
    }
  } catch (error) {
    sources.delete(underlay.id);
    session.underlay_file_unreadable(underlay.id, error instanceof Error ? error.message : String(error));
  }
}

export async function openSession(project: ProjectSession, renderer: MapRenderer): Promise<OpenedSession> {
  const session = new CanvasSession(project.projectJsonAsRead());
  const sources: CheckSources = new Map();
  renderer.begin();
  for (const underlay of underlaysOf(session)) {
    const bytes = await project.readMap(underlay.id);
    if (bytes) await loadUnderlay(session, renderer, underlay, bytes, sources);
    else session.underlay_file_missing(underlay.id);
  }
  const needed = session.characters_needing_japanese();
  try {
    if (needed > 0) await renderer.useJapaneseFonts(session);
    else await renderer.useJapaneseFontsIfMissing(session);
    return { session, missingCharacters: 0, sources };
  } catch {
    return { session, missingCharacters: needed, sources };
  }
}
