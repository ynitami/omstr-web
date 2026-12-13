import init from "../pkg/omstr_wasm.js";
import { MapRenderer } from "../canvas/mapRenderer";
import { onceLoader, openSession, type OpenedSession } from "../canvas/openSession";
import { fetchJapaneseFonts } from "../fonts/japaneseFonts";
import { openDeviceStore } from "../storage/deviceStore";
import { STORAGE_MESSAGES } from "../storage/messages";
import { ProjectSession } from "../storage/projectSession";
import { ProjectRuns } from "../storage/runStore";
import { editorUrl, projectsUrl, readProjectId } from "../routes";
import { elements } from "./analysisElements";
import { AnalysisPage } from "./analysisPage";
import { analysisTesting } from "./testingHook";
import { trackOverviewOf } from "./trackAnswers";
import type { TrackOverviewJson } from "./trackTypes";
import { trackMapSourceOf } from "./trackWork";

const COURSE_STAGE = 2;

const MISSING_REASONS = {
  missing: "URL にプロジェクトの id がありません。",
  malformed: "URL のプロジェクトの id の形が違います。",
  notOnDevice: "このブラウザの端末内に、この id のプロジェクトはありません。",
  unreadable: "このプロジェクトを読めませんでした。",
  noDeviceStorage: STORAGE_MESSAGES.deviceStorageUnavailable,
} as const;

function showMissing(reason: keyof typeof MISSING_REASONS): void {
  elements.root.hidden = true;
  elements.missing.hidden = false;
  elements.missingReason.textContent = MISSING_REASONS[reason];
  elements.missingBack.href = projectsUrl();
  document.body.dataset.ready = "missing";
}

async function openAnalysis(): Promise<void> {
  const reading = readProjectId(window.location);
  if (reading.kind !== "found") return showMissing(reading.kind);
  const opening = await openDeviceStore(() => undefined);
  if (!opening.usable) return showMissing("noDeviceStorage");
  const store = opening.store;
  const listings = await store.list();
  if (!listings.some((listing) => listing.id === reading.id)) return showMissing("notOnDevice");
  await init();
  let project: ProjectSession;
  let overview: TrackOverviewJson;
  try {
    project = await ProjectSession.openToRead(store, reading.id);
    overview = trackOverviewOf(project.projectJsonAsRead());
  } catch {
    return showMissing("unreadable");
  }
  const projectJson = project.projectJsonAsRead();
  const sources = { projectJson, map: await trackMapSourceOf(overview, (underlay) => project.readMap(underlay)) };
  const runs = new ProjectRuns(store, project.id);
  elements.backToEditor.href = editorUrl(project.id);
  elements.backToList.href = projectsUrl();
  elements.root.hidden = false;
  const renderer = await MapRenderer.start(() => elements.mapCanvas, onceLoader(fetchJapaneseFonts));
  let opened: OpenedSession;
  try {
    opened = await openSession(project, renderer);
  } catch {
    elements.root.hidden = true;
    project.release();
    return showMissing("unreadable");
  }
  opened.session.restore_place(COURSE_STAGE, true, overview.courses[0]?.id);
  await renderer.relayer(opened.session);
  const page = new AnalysisPage({ project, runs, overview, sources, renderer, session: opened.session });
  page.start();
  if (import.meta.env.VITE_OMSTR_TESTING === "1") window.omstrAnalysisTesting = analysisTesting(page);
  await page.work(() => page.loadRuns());
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) window.location.reload();
  });
  document.body.dataset.ready = "true";
}

void openAnalysis();
