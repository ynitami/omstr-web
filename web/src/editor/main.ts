import init from "../pkg/omstr_wasm.js";
import { registerServiceWorker } from "../app/serviceWorkerRegistration";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { MapRenderer } from "../canvas/mapRenderer";
import { onceLoader, openSession, type OpenedSession } from "../canvas/openSession";
import { openDeviceStore } from "../storage/deviceStore";
import { ProjectSession } from "../storage/projectSession";
import { STORAGE_MESSAGES } from "../storage/messages";
import { projectsUrl, readProjectId } from "../routes";
import { Editor } from "./editor";
import { EditorDocument } from "./editorDocument";
import { FrameCosts } from "./frameCosts";
import { elements } from "./editorElements";
import { outlineShown } from "./outlinePreference";
import { rememberedPlace } from "./placeMemory";
import { editorProbe, editorTesting } from "./testingHook";

const SAVE_STATE_TEXTS = { saved: "保存済み", waiting: "保存待ち", saving: "保存中", failed: "保存できませんでした" } as const;

const MISSING_REASONS = {
  missing: "URL にプロジェクトの id がありません。",
  malformed: "URL のプロジェクトの id の形が違います。",
  notOnDevice: "このブラウザの端末内に、この id のプロジェクトはありません。",
  unreadable: "このプロジェクトを読めませんでした。",
  noDeviceStorage: STORAGE_MESSAGES.deviceStorageUnavailable,
} as const;

function showMissing(reason: keyof typeof MISSING_REASONS): void {
  elements.editorRoot.hidden = true;
  elements.missing.hidden = false;
  elements.missingReason.textContent = MISSING_REASONS[reason];
  elements.missingBack.href = projectsUrl();
  document.body.dataset.ready = "missing";
}

async function openEditor(): Promise<void> {
  const reading = readProjectId(window.location);
  if (reading.kind !== "found") return showMissing(reading.kind);
  const opening = await openDeviceStore(() => undefined);
  if (!opening.usable) return showMissing("noDeviceStorage");
  const store = opening.store;
  const listings = await store.list();
  if (!listings.some((listing) => listing.id === reading.id)) return showMissing("notOnDevice");
  await init();
  let editor: Editor | null = null;
  let project: ProjectSession;
  try {
    project = await ProjectSession.open(store, reading.id, {
      onAutosave: (state) => {
        elements.saveState.textContent = SAVE_STATE_TEXTS[state.status];
      },
      onModeChange: (mode) => {
        if (mode === "writable" && editor) void editor.takeOver();
        else editor?.refresh();
      },
    });
  } catch {
    return showMissing("unreadable");
  }
  const fonts = onceLoader(fetchJapaneseFonts);
  elements.editorRoot.hidden = false;
  const renderer = await MapRenderer.start(() => elements.mapCanvas, fonts);
  let opened: OpenedSession;
  try {
    opened = await openSession(project, renderer);
  } catch {
    elements.editorRoot.hidden = true;
    project.release();
    return showMissing("unreadable");
  }
  const place = rememberedPlace(project.id);
  opened.session.restore_place(place?.stage, place !== null, place?.course ?? undefined);
  const document_ = new EditorDocument(opened.session, () => project.mode === "writable", () => editor?.documentChanged());
  const frameCosts = import.meta.env.VITE_OMSTR_TESTING === "1" ? new FrameCosts() : null;
  editor = new Editor(project, document_, renderer, fonts, opened.sources, {}, frameCosts ?? undefined);
  project.takeDocumentFrom(() => document_.session.committed_project());
  if (frameCosts) window.omstrEditorProbe = editorProbe(project, editor, frameCosts);
  editor.showMissingCharacters(opened.missingCharacters);
  editor.showOutline(outlineShown());
  editor.start();
  window.omstrEditorTesting = editorTesting(editor);
  await renderer.relayer(opened.session);
  editor.showUnderlayText();
  editor.requestFrame();
  editor.requestCheck();
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) window.location.reload();
  });
  document.body.dataset.ready = "true";
}

registerServiceWorker("/sw.js");
void openEditor();
