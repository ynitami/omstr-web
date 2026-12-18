import type { CoursePdfRequest, PdfUnderlaySource } from "../heavy/protocol";
import { runInWorker } from "../heavy/runInWorker";
import { underlaysOf } from "../canvas/mapRenderer";
import type { CanvasSession } from "../pkg/omstr_wasm.js";

export const NO_COURSE_TO_EXPORT = "コースを選んでから書き出してください";
export const NO_SHEET_TO_EXPORT = "紙を開いてから書き出してください";

export type CoursePdfFonts = CoursePdfRequest["fonts"];

export type CoursePdfSources = {
  session: CanvasSession;
  readMap: (underlayId: string) => Promise<Uint8Array | null>;
  isLoaded: (underlayId: string) => boolean;
  fonts: () => Promise<CoursePdfFonts>;
};

export type CoursePdfOutcome = { kind: "written"; notice: string | null } | { kind: "failed"; text: string };

async function underlaySources(sources: CoursePdfSources): Promise<PdfUnderlaySource[]> {
  const found: PdfUnderlaySource[] = [];
  for (const underlay of underlaysOf(sources.session)) {
    if (!sources.isLoaded(underlay.id)) continue;
    const bytes = await sources.readMap(underlay.id);
    if (bytes) found.push({ id: underlay.id, kind: underlay.kind, bytes });
  }
  return found;
}

function download(bytes: Uint8Array, name: string, type: string): void {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
}

export async function coursePdfRequest<T extends CoursePdfRequest["target"]>(sources: CoursePdfSources, target: T): Promise<CoursePdfRequest & { target: T }> {
  const projectJson = sources.session.committed_project();
  return { projectJson, fonts: await sources.fonts(), underlays: await underlaySources(sources), target };
}

export async function exportCoursePdf(sources: CoursePdfSources, target: CoursePdfRequest["target"]): Promise<CoursePdfOutcome> {
  try {
    const request = await coursePdfRequest(sources, target);
    const written = await runInWorker("writeCoursePdf", request);
    download(written.bytes, written.name, written.name.endsWith(".zip") ? "application/zip" : "application/pdf");
    return { kind: "written", notice: written.notice };
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    return { kind: "failed", text: target.kind === "assignment" ? reason : `PDF を書き出せませんでした: ${reason}` };
  }
}
