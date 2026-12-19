import init, { ProjectFile, underlay_kind_of } from "../pkg/omstr_wasm.js";
import { showAboutThisBuild } from "../app/aboutThisBuild";
import { registerServiceWorker } from "../app/serviceWorkerRegistration";
import { runInWorker } from "../heavy/runInWorker";
import { contentHash } from "../heavy/underlays";
import type { MapBytes } from "../heavy/protocol";
import type { AutosaveState } from "../storage/autosave";
import { openDeviceStore, type DeviceProjectStore } from "../storage/deviceStore";
import { withProjectLockIfFree } from "../storage/locks";
import { MemoryProjectStore } from "../storage/memoryStore";
import {
  mapScaleChangeMessage,
  PERSIST_DENIED_MESSAGE,
  PERSIST_GRANTED_MESSAGE,
  projectFileMessage,
  STORAGE_MESSAGES,
} from "../storage/messages";
import { projectFileProblemOf, type ProjectFileOutcome } from "../storage/projectFileProblem";
import { ProjectSession } from "../storage/projectSession";
import type { FileStamp, MetaChange, ProjectId, ProjectListing, ProjectMeta, ProjectStore } from "../storage/projectStore";
import { parseProjectSummary, type ProjectSummary } from "../storage/projectSummary";
import { ProjectRuns, runNameOf } from "../storage/runStore";
import {
  ARCHIVE_EXTENSION,
  canOpenWithHandle,
  canSaveInPlace,
  ensureWritePermission,
  pickArchiveWithHandle,
  pickSaveTarget,
  recalledHandle,
  rememberHandle,
  stampOf,
  writeOver,
} from "../storage/saveHandles";
import { StorageProblem, storageProblemOf } from "../storage/storageProblem";
import { lookUpMap, pickedFilesOf, selectionOf, type MapLookup } from "../storage/swiftFolder";
import { editorUrl } from "../routes";
import { ImportProgress } from "./importProgress";

function field<T extends HTMLElement = HTMLElement>(testId: string): T {
  const element = document.querySelector<T>(`[data-testid="${testId}"]`);
  if (!element) throw new Error(`画面に ${testId} がありません`);
  return element;
}

const storageStatus = field("storage-status");
const persistStatus = field("persist-status");
const archiveInput = field<HTMLInputElement>("archive-file");
const openWithHandleButton = field<HTMLButtonElement>("open-archive-with-handle");
const newProjectButton = field<HTMLButtonElement>("new-project");
const swiftFolderInput = field<HTMLInputElement>("swift-folder");
const dropZone = field("drop-zone");
const importStatus = field("import-status");
const listStatus = field("list-status");
const listCount = field("list-count");
const projectList = field<HTMLUListElement>("project-list");
const openedPanel = field("opened-project");
const openedName = field("opened-name");
const openedMode = field("opened-mode");
const openedEventName = field("opened-event-name");
const openedCourseCount = field("opened-course-count");
const autosaveStatus = field("autosave-status");
const exportReminder = field("export-reminder");
const openedUnderlays = field<HTMLUListElement>("opened-underlays");
const openedStatus = field("opened-status");
const exportButton = field<HTMLButtonElement>("export-download");
const confirmExportedButton = field<HTMLButtonElement>("confirm-exported");
const saveInPlaceButton = field<HTMLButtonElement>("save-in-place");
const saveAsButton = field<HTMLButtonElement>("save-as");
const saveNowButton = field<HTMLButtonElement>("save-now");
const closeButton = field<HTMLButtonElement>("close-project");
const importProgress = new ImportProgress({
  root: field("import-progress"),
  name: field("import-progress-name"),
  steps: field<HTMLOListElement>("import-progress-steps"),
  bar: field<HTMLProgressElement>("import-progress-bar"),
  detail: field("import-progress-detail"),
});

let store: ProjectStore | null = null;
let deviceStore: DeviceProjectStore | null = null;
let session: ProjectSession | null = null;
let persistAsked = false;
let importsDone = 0;
let downloadedRevision: { session: ProjectSession; revision: number } | null = null;

function importFinished(): void {
  importsDone += 1;
  importStatus.dataset.done = String(importsDone);
}

const describe = (error: unknown) => (error instanceof Error ? error.message : String(error));
const timeText = (iso: string | null) => (iso ? new Date(iso).toLocaleString("ja-JP") : "まだありません");

function problemText(error: unknown): string {
  const fileProblem = projectFileProblemOf(error);
  if (fileProblem) return projectFileMessage(fileProblem);
  const problem = storageProblemOf(error);
  return STORAGE_MESSAGES[problem.kind];
}

function unwrap<T>(outcome: ProjectFileOutcome<T>): T {
  if (!outcome.ok) throw new ImportRefused(projectFileMessage(outcome.problem), outcome.problem.kind);
  return outcome.value;
}

class ImportRefused extends Error {
  constructor(
    message: string,
    readonly kind: string,
  ) {
    super(message);
  }
}

function stripExtension(name: string): string {
  return name.replace(/\.(omstrz|zip|omstr)$/i, "") || name;
}

async function askToPersist(): Promise<void> {
  if (persistAsked || !navigator.storage?.persist) return;
  persistAsked = true;
  try {
    const granted = await navigator.storage.persist();
    showPersist(granted);
  } catch {
    showPersist(false);
  }
}

function showPersist(granted: boolean): void {
  persistStatus.textContent = granted ? PERSIST_GRANTED_MESSAGE : PERSIST_DENIED_MESSAGE;
  persistStatus.dataset.persisted = String(granted);
  persistStatus.classList.toggle("warn", !granted);
}

function requireStore(): ProjectStore {
  if (!store) throw new StorageProblem("newerLayout");
  return store;
}

function reminderText(meta: ProjectMeta): string {
  if (!meta.changedSinceExport) return `書き出した後の変更はありません（最後に書き出したのは ${timeText(meta.exportedAt)}）`;
  const started =
    meta.exportStartedAt && (!meta.exportedAt || meta.exportStartedAt > meta.exportedAt)
      ? `。${timeText(meta.exportStartedAt)} に書き出しを始めましたが、保存できたかは確かめていません`
      : "";
  return `書き出していない変更があります（最後に書き出したのは ${timeText(meta.exportedAt)}）${started}`;
}

let latestListRefresh = 0;

async function refreshList(): Promise<void> {
  const refresh = ++latestListRefresh;
  if (!store) {
    projectList.replaceChildren();
    return;
  }
  let listings: ProjectListing[];
  try {
    listings = await store.list();
  } catch (error) {
    if (refresh !== latestListRefresh) return;
    projectList.replaceChildren();
    listStatus.textContent = problemText(error);
    return;
  }
  if (refresh !== latestListRefresh) return;
  listCount.textContent = listings.length === 0 ? "端末内にプロジェクトはありません。" : `${listings.length} 件`;
  projectList.replaceChildren(...listings.map(({ id, meta }) => listItem(id, meta)));
}

function listItem(id: ProjectId, meta: ProjectMeta): HTMLLIElement {
  const item = document.createElement("li");
  item.dataset.projectId = id;
  const name = document.createElement("strong");
  name.dataset.testid = "project-name";
  name.textContent = meta.name;
  const facts = document.createElement("div");
  facts.className = "note";
  facts.dataset.testid = "project-facts";
  const presentMaps = Object.keys(meta.maps).length;
  facts.textContent = `大会名 ${meta.summary.eventName}・コース ${meta.summary.courseCount}・下絵 ${meta.summary.underlays.length}（地図あり ${presentMaps}）・保存 ${timeText(meta.savedAt)}`;
  const reminder = document.createElement("div");
  reminder.dataset.testid = "unexported";
  reminder.className = meta.changedSinceExport ? "warn" : "note";
  reminder.textContent = reminderText(meta);
  const open = button("開く", "open-project", () => openProject(id));
  const rename = button("名前を変える", "rename-project", () => renameProject(id, meta.name));
  const remove = button("消す", "remove-project", () => removeProject(id, meta.name));
  item.append(name, facts, reminder, open, editEntry(id), rename, remove);
  return item;
}

function editEntry(id: ProjectId): HTMLElement {
  if (store?.where === "device") return button("編集で開く", "edit-project", () => openInEditor(id));
  const reason = document.createElement("span");
  reason.className = "note";
  reason.dataset.testid = "edit-unavailable";
  reason.textContent = "端末内に保存できないので、編集のページでは開けません。";
  return reason;
}

async function openInEditor(id: ProjectId): Promise<void> {
  await closeProject();
  window.location.assign(editorUrl(id));
}

function button(label: string, testId: string, action: () => Promise<void>): HTMLButtonElement {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = label;
  element.dataset.testid = testId;
  element.addEventListener("click", () => void action());
  return element;
}

async function onProject<T>(id: ProjectId, work: (target: ProjectStore) => Promise<T>, viaSession: (open: ProjectSession) => Promise<T>): Promise<T> {
  if (session?.id === id && session.mode === "writable") return viaSession(session);
  if (session?.id === id) throw new StorageProblem("openInAnotherTab");
  const target = requireStore();
  return withProjectLockIfFree(id, () => work(target));
}

async function renameProject(id: ProjectId, current: string): Promise<void> {
  const name = window.prompt("一覧に出す名前（大会名は変わりません）", current)?.trim();
  if (!name || name === current) return;
  try {
    await onProject(
      id,
      (target) => target.updateMeta(id, { name }),
      (open) => open.updateMeta({ name }),
    );
    listStatus.textContent = `名前を「${name}」に変えました。`;
  } catch (error) {
    listStatus.textContent = problemText(error);
  }
  await refreshList();
  if (session?.id === id) renderSession();
}

async function removeProject(id: ProjectId, name: string): Promise<void> {
  if (!window.confirm(`「${name}」を端末から消しますか？ 書き出していない変更は戻せません。`)) return;
  try {
    if (session?.id === id) {
      if (session.mode !== "writable") throw new StorageProblem("openInAnotherTab");
      const closing = session;
      await closing.closeForRemoval();
      await requireStore().remove(id);
      closing.release();
      session = null;
      openedPanel.hidden = true;
    } else {
      const target = requireStore();
      await withProjectLockIfFree(id, () => target.remove(id));
    }
    listStatus.textContent = `「${name}」を消しました。`;
  } catch (error) {
    listStatus.textContent = problemText(error);
  }
  await refreshList();
}

async function openProject(id: ProjectId): Promise<void> {
  await closeProject();
  try {
    session = await ProjectSession.open(requireStore(), id, {
      onAutosave: (state) => {
        showAutosave(state);
        if (state.status === "saved") void refreshList();
      },
      onModeChange: () => renderSession(),
    });
    openedStatus.textContent = "";
    renderSession();
  } catch (error) {
    listStatus.textContent = problemText(error);
  }
}

async function closeProject(): Promise<void> {
  const closing = session;
  session = null;
  openedPanel.hidden = true;
  if (closing) await closing.close();
}

function showAutosave(state: AutosaveState): void {
  autosaveStatus.dataset.status = state.status;
  switch (state.status) {
    case "saved":
      autosaveStatus.textContent = "端末に保存しました";
      autosaveStatus.className = "";
      break;
    case "waiting":
      autosaveStatus.textContent = "変更があります。少し待ってから端末に保存します";
      autosaveStatus.className = "";
      break;
    case "saving":
      autosaveStatus.textContent = "端末に保存しています…";
      autosaveStatus.className = "";
      break;
    case "failed":
      autosaveStatus.textContent = `端末に保存できませんでした。${problemText(state.error)} 次の変更か「今すぐ端末に保存」で書き直します。`;
      autosaveStatus.className = "warn";
      break;
  }
  if (session) exportReminder.textContent = reminderText(session.meta);
}

function underlayState(summary: ProjectSummary, meta: ProjectMeta): { id: string; kind: string; relativePath: string; present: boolean }[] {
  return summary.underlays.map((underlay) => ({ ...underlay, present: underlay.id in meta.maps }));
}

function renderSession(): void {
  const open = session;
  if (!open) {
    openedPanel.hidden = true;
    return;
  }
  const summary = open.summary;
  const writable = open.mode === "writable";
  openedPanel.hidden = false;
  openedPanel.dataset.projectId = open.id;
  openedPanel.dataset.mode = open.mode;
  openedName.textContent = open.meta.name;
  openedMode.textContent = writable ? "このタブで編集できます。" : STORAGE_MESSAGES.openInAnotherTab;
  openedMode.className = writable ? "note" : "warn";
  openedEventName.textContent = summary.eventName;
  openedCourseCount.textContent = String(summary.courseCount);
  exportReminder.textContent = reminderText(open.meta);
  openedUnderlays.replaceChildren();
  for (const underlay of underlayState(summary, open.meta)) {
    const item = document.createElement("li");
    item.dataset.underlayId = underlay.id;
    item.dataset.present = String(underlay.present);
    const text = document.createElement("span");
    text.textContent = `${underlay.id}（${underlay.kind}、${underlay.relativePath}）: ${underlay.present ? "地図あり" : "地図が無い"}`;
    item.append(text);
    if (!underlay.present && writable) {
      const input = document.createElement("input");
      input.type = "file";
      input.dataset.testid = `add-map-${underlay.id}`;
      input.addEventListener("change", () => {
        const file = input.files?.[0];
        if (file) void addMap(underlay.id, file);
      });
      const label = document.createElement("label");
      label.append(" 地図のファイルを足す ", input);
      item.append(label);
    }
    openedUnderlays.append(item);
  }
  for (const control of [saveNowButton, confirmExportedButton]) control.disabled = !writable;
  saveInPlaceButton.hidden = !canSaveInPlace();
  saveAsButton.hidden = !canSaveInPlace();
  saveInPlaceButton.disabled = !writable;
  saveAsButton.disabled = !writable;
}

type HashCheck = { matches: true } | { matches: false; expected: string; actual: string };

async function checkMapFile(underlay: { kind: string; contentHash: string | null }, fileName: string, bytes: Uint8Array): Promise<{ kindMatches: boolean; hash: HashCheck }> {
  const kind = underlay_kind_of(fileName);
  const actual = await contentHash(bytes.slice().buffer);
  const hash: HashCheck = !underlay.contentHash || underlay.contentHash === actual ? { matches: true } : { matches: false, expected: underlay.contentHash, actual };
  return { kindMatches: kind === underlay.kind, hash };
}

function confirmDifferentMap(underlayId: string, fileName: string): boolean {
  return window.confirm(
    `下絵 ${underlayId} の地図「${fileName}」の中身が、プロジェクトを保存したときの地図と違います（hash が違います）。この地図を使いますか？`,
  );
}

async function addMap(underlayId: string, file: File): Promise<void> {
  const open = session;
  if (!open || open.mode !== "writable") return;
  const underlay = open.summary.underlays.find((candidate) => candidate.id === underlayId);
  if (!underlay) return;
  const bytes = new Uint8Array(await file.arrayBuffer());
  const check = await checkMapFile(underlay, file.name, bytes);
  if (!check.kindMatches) {
    openedStatus.textContent = `「${file.name}」は下絵 ${underlayId} の種類（${underlay.kind}）のファイルではないので足しませんでした。`;
    return;
  }
  if (!check.hash.matches && !confirmDifferentMap(underlayId, file.name)) {
    openedStatus.textContent = `「${file.name}」は足しませんでした。`;
    return;
  }
  try {
    await open.putMap(underlayId, bytes);
    open.relinkUnderlay(underlayId, file.name);
    const scaleChange = open.alignMapScale(underlayId, bytes);
    await open.saveNow();
    openedStatus.textContent = `下絵 ${underlayId} に「${file.name}」を足しました。${mapScaleChangeMessage(scaleChange)}`;
  } catch (error) {
    openedStatus.textContent = problemText(error);
  }
  renderSession();
  await refreshList();
}

async function archiveOfSession(open: ProjectSession): Promise<Uint8Array> {
  if (open.mode === "writable" && open.hasUnsavedChanges) await open.saveNow();
  const maps: MapBytes[] = [];
  const underlaysOfTheProject = new Set(open.summary.underlays.map((underlay) => underlay.id));
  for (const underlayId of Object.keys(open.meta.maps).filter((id) => underlaysOfTheProject.has(id))) {
    const bytes = await open.readMap(underlayId);
    if (bytes) maps.push({ id: underlayId, bytes });
  }
  const projectJson = open.projectJson();
  return unwrap(await runInWorker("writeArchive", { projectJson, maps }, [projectJson.buffer, ...maps.map((map) => map.bytes.buffer)]));
}

async function exportDownload(): Promise<void> {
  const open = session;
  if (!open) return;
  try {
    const bytes = await archiveOfSession(open);
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([new Uint8Array(bytes)], { type: "application/zip" }));
    link.download = `${open.meta.name}${ARCHIVE_EXTENSION}`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
    if (open.mode === "writable") await open.updateMeta({ exportStartedAt: new Date().toISOString() });
    downloadedRevision = { session: open, revision: open.revision };
    confirmExportedButton.hidden = false;
    openedStatus.textContent = "書き出しを始めました。ダウンロードしたファイルを保存できたら「書き出したファイルを保存できた」を押してください。";
  } catch (error) {
    openedStatus.textContent = error instanceof ImportRefused ? error.message : problemText(error);
  }
  renderSession();
  await refreshList();
}

async function confirmExported(): Promise<void> {
  const open = session;
  if (!open || open.mode !== "writable") return;
  const exportedAt = open.meta.exportStartedAt ?? new Date().toISOString();
  const changedAfterDownload = downloadedRevision?.session !== open || downloadedRevision.revision !== open.revision;
  await open.updateMeta(changedAfterDownload ? { exportedAt } : { exportedAt, changedSinceExport: false });
  downloadedRevision = null;
  confirmExportedButton.hidden = true;
  openedStatus.textContent = changedAfterDownload
    ? "書き出したことを記録しました。書き出しを始めたあとに変えた所はまだ書き出していないので、表示は残します。"
    : "書き出したことを記録しました。";
  renderSession();
  await refreshList();
}

async function saveToFile(chooseNew: boolean): Promise<void> {
  const open = session;
  if (!open || open.mode !== "writable") return;
  try {
    let key = chooseNew ? null : open.meta.saveHandleKey;
    let handle = key ? await recalledHandle(key) : null;
    let expected: FileStamp | null = handle ? open.meta.saveFileStamp : null;
    if (!handle) {
      handle = await pickSaveTarget(`${open.meta.name}${ARCHIVE_EXTENSION}`);
      if (!handle) return;
      key = await rememberHandle(handle);
      expected = null;
    }
    await ensureWritePermission(handle);
    const bytes = await archiveOfSession(open);
    const stamp = await writeOver(handle, bytes, expected);
    const change: MetaChange = { saveHandleKey: key, saveFileStamp: stamp, exportedAt: new Date().toISOString(), changedSinceExport: false };
    await open.updateMeta(change);
    openedStatus.textContent = `「${handle.name}」に保存しました。`;
  } catch (error) {
    openedStatus.textContent = error instanceof ImportRefused ? error.message : problemText(error);
  }
  renderSession();
  await refreshList();
}

async function createProject(
  name: string,
  projectJson: Uint8Array,
  summary: ProjectSummary,
  maps: Map<string, Uint8Array>,
  changedSinceExport: boolean,
  handle: FileSystemFileHandle | null,
): Promise<ProjectId> {
  const saveHandleKey = handle ? await rememberHandle(handle) : null;
  const saveFileStamp = handle ? await stampOf(handle) : null;
  const created = await requireStore().create({ name, projectJson, summary, maps, changedSinceExport, saveHandleKey, saveFileStamp });
  return created.id;
}

const NEW_PROJECT_NAME = "新しい大会";

async function createNewProject(): Promise<void> {
  newProjectButton.disabled = true;
  try {
    const file = ProjectFile.new_project(NEW_PROJECT_NAME);
    const projectJson = file.project_json();
    const summary = parseProjectSummary(file.summary());
    file.free();
    const id = await createProject(NEW_PROJECT_NAME, projectJson, summary, new Map(), true, null);
    listStatus.textContent = `「${NEW_PROJECT_NAME}」を作りました。編集のページの「下絵を足す…」で地図を足せます。`;
    await refreshList();
    if (store?.where === "device") await openInEditor(id);
    else await openProject(id);
  } catch (error) {
    listStatus.textContent = problemText(error);
    await refreshList();
  } finally {
    newProjectButton.disabled = false;
  }
}

async function importArchive(file: File, handle: FileSystemFileHandle | null = null): Promise<void> {
  importStatus.textContent = `「${file.name}」を取り込んでいます…`;
  importStatus.dataset.kind = "";
  importProgress.start(file.name, ["read", "check", "save", "open"]);
  void askToPersist();
  try {
    const bytes = await file.arrayBuffer();
    importProgress.at("check");
    const read = unwrap(await runInWorker("readArchive", { bytes }, [bytes]));
    const maps = new Map(read.maps.map((map) => [map.id, map.bytes]));
    importProgress.at("save", maps.size > 0 ? `地図 ${maps.size} 枚と一緒に保存しています` : "");
    const id = await createProject(stripExtension(file.name), read.projectJson, read.summary, maps, false, handle);
    const missing = read.summary.underlays.filter((underlay) => !maps.has(underlay.id)).length;
    importStatus.textContent = `「${file.name}」を取り込みました。${missing > 0 ? `地図の無い下絵が ${missing} あります。` : ""}${mapScaleChangeMessage(read.mapScaleChange)}`;
    importStatus.dataset.kind = "imported";
    await refreshList();
    importProgress.at("open");
    await openProject(id);
  } catch (error) {
    importStatus.textContent = error instanceof ImportRefused ? error.message : problemText(error);
    importStatus.dataset.kind = error instanceof ImportRefused ? error.kind : storageProblemOf(error).kind;
    await refreshList();
  } finally {
    importProgress.finish();
    importFinished();
  }
}

const MISSING_REASONS: Record<Exclude<MapLookup, { found: true }>["reason"], string> = {
  absolute: "保存したときの場所が絶対パスで書いてあり、選んだフォルダの中を指していません",
  outsideSelection: "選んだフォルダの外を指しています",
  notFound: "選んだフォルダの中にありません",
  ambiguous: "大文字小文字だけが違うファイルが二つ以上あり、一つに決められません",
};

async function importSwiftFolder(list: FileList): Promise<void> {
  const files = pickedFilesOf(list);
  const selection = selectionOf(files);
  importStatus.dataset.kind = "";
  if (selection.packages.length === 0) {
    importStatus.textContent = "選んだフォルダの中に Swift 版のプロジェクト（.omstr）が見つかりません。";
    importStatus.dataset.kind = "noPackage";
    importFinished();
    return;
  }
  void askToPersist();
  const lines: string[] = [];
  let lastImported: ProjectId | null = null;
  for (const [index, swiftPackage] of selection.packages.entries()) {
    const position = selection.packages.length > 1 ? `（${selection.packages.length} 件中 ${index + 1} 件目）` : "";
    importProgress.start(`${swiftPackage.packagePath}${position}`, ["read", "maps", "save"]);
    try {
      const bytes = await swiftPackage.projectFile.arrayBuffer();
      const read = unwrap(await runInWorker("readSwiftProject", { bytes }, [bytes]));
      const maps = new Map<string, Uint8Array>();
      const missing: string[] = [];
      const underlayCount = read.summary.underlays.length;
      for (const [underlayIndex, underlay] of read.summary.underlays.entries()) {
        importProgress.at("maps", `地図 ${underlayCount} 枚のうち ${underlayIndex + 1} 枚目を確かめています`, { done: underlayIndex, total: underlayCount });
        const lookup = lookUpMap(files, selection, swiftPackage, underlay.relativePath);
        if (!lookup.found) {
          missing.push(`${underlay.relativePath}（${MISSING_REASONS[lookup.reason]}）`);
          continue;
        }
        const mapBytes = new Uint8Array(await lookup.file.arrayBuffer());
        const check = await checkMapFile(underlay, lookup.file.name, mapBytes);
        if (!check.kindMatches) {
          missing.push(`${underlay.relativePath}（下絵の種類と違うファイルです）`);
          continue;
        }
        if (!check.hash.matches && !confirmDifferentMap(underlay.id, lookup.path)) {
          missing.push(`${underlay.relativePath}（中身が違うので使いませんでした）`);
          continue;
        }
        maps.set(underlay.id, mapBytes);
      }
      importProgress.at("save");
      const aligned = unwrap(await runInWorker("alignMapScale", { projectJson: read.projectJson, maps: [...maps].map(([id, bytes]) => ({ id, bytes })) }));
      lastImported = await createProject(stripExtension(swiftPackage.packageName), aligned.projectJson, read.summary, maps, true, null);
      lines.push(
        `「${swiftPackage.packagePath}」を取り込みました。${missing.length > 0 ? `地図が無い下絵: ${missing.join("、")}。あとで地図のファイルを足せます。` : ""}${mapScaleChangeMessage(aligned.mapScaleChange)}`,
      );
    } catch (error) {
      const message = error instanceof ImportRefused ? error.message : problemText(error);
      lines.push(`「${swiftPackage.packagePath}」は取り込めませんでした。${message}`);
      importStatus.dataset.kind = error instanceof ImportRefused ? error.kind : storageProblemOf(error).kind;
    }
  }
  importProgress.finish();
  if (selection.selectedPackageItself) lines.push(".omstr のフォルダそのものを選ぶと隣の地図に届きません。地図と一緒に入っている親のフォルダを選ぶと、地図も取り込めます。");
  if (selection.packages.length > 1) lines.push(`${selection.packages.length} 件の .omstr を、それぞれ別のプロジェクトとして取り込みました。`);
  importStatus.textContent = lines.join("\n");
  if (!importStatus.dataset.kind) importStatus.dataset.kind = "imported";
  await refreshList();
  if (lastImported && selection.packages.length === 1) await openProject(lastImported);
  importFinished();
}

async function openWithHandle(): Promise<void> {
  try {
    const handle = await pickArchiveWithHandle();
    if (handle) await importArchive(await handle.getFile(), handle);
  } catch (error) {
    importStatus.textContent = problemText(error);
  }
}

function wireInputs(): void {
  archiveInput.addEventListener("change", () => {
    const file = archiveInput.files?.[0];
    if (file) void importArchive(file).finally(() => (archiveInput.value = ""));
  });
  swiftFolderInput.addEventListener("change", () => {
    const list = swiftFolderInput.files;
    if (list && list.length > 0) void importSwiftFolder(list).finally(() => (swiftFolderInput.value = ""));
  });
  openWithHandleButton.hidden = !canOpenWithHandle();
  openWithHandleButton.addEventListener("click", () => void openWithHandle());
  newProjectButton.addEventListener("click", () => void createNewProject());
  for (const target of [document.body]) {
    target.addEventListener("dragover", (event) => {
      event.preventDefault();
      dropZone.classList.add("over");
    });
    target.addEventListener("dragleave", () => dropZone.classList.remove("over"));
    target.addEventListener("drop", (event) => {
      event.preventDefault();
      dropZone.classList.remove("over");
      const file = event.dataTransfer?.files[0];
      if (file) void importArchive(file);
    });
  }
  exportButton.addEventListener("click", () => void exportDownload());
  confirmExportedButton.addEventListener("click", () => void confirmExported());
  saveInPlaceButton.addEventListener("click", () => void saveToFile(false));
  saveAsButton.addEventListener("click", () => void saveToFile(true));
  saveNowButton.addEventListener("click", () => void session?.saveNow());
  closeButton.addEventListener("click", () => void closeProject().then(refreshList));
}

type Testing = {
  changeEventName(name: string): void;
  flushAutosave(): Promise<void>;
  failNextSave(name: string): void;
  holdNextSave(): void;
  failImportAfterFirstMap(name: string): void;
  holdImportAfterFirstMap(): void;
  readProjectJson(bytes: Uint8Array): string;
  encoded(bytes: Uint8Array): string;
  timeProjectJson(bytes: Uint8Array, runs: number): number[];
  openedProjectJson(): string | null;
  addRun(id: ProjectId, fileName: string, courseId: string, gpx: Uint8Array): Promise<string>;
  writePlan(id: ProjectId, planJson: string): Promise<void>;
  readonly where: string | null;
};

function throwing(name: string): () => Promise<void> {
  return async () => {
    throw new DOMException(`omstr test fault ${name}`, name);
  };
}

function runsOf(id: ProjectId): ProjectRuns {
  if (!deviceStore) throw new StorageProblem("deviceStorageUnavailable");
  return new ProjectRuns(deviceStore, id);
}

function testingHooks(): Testing {
  return {
    changeEventName: (name) => session?.changeEventName(name),
    flushAutosave: async () => {
      await session?.saveNow();
    },
    failNextSave: (name) => {
      if (!deviceStore) return;
      const target = deviceStore;
      const fault = throwing(name);
      target.faults.afterProjectFile = async () => {
        target.faults.afterProjectFile = undefined;
        await fault();
      };
    },
    holdNextSave: () => {
      if (!deviceStore) return;
      deviceStore.faults.afterProjectFile = () => {
        document.body.dataset.saveHeld = "true";
        return new Promise<void>(() => undefined);
      };
    },
    failImportAfterFirstMap: (name) => {
      if (!deviceStore) return;
      const target = deviceStore;
      const fault = throwing(name);
      target.faults.afterFirstMap = async () => {
        target.faults.afterFirstMap = undefined;
        await fault();
      };
    },
    holdImportAfterFirstMap: () => {
      if (!deviceStore) return;
      deviceStore.faults.afterFirstMap = () => {
        document.body.dataset.importHeld = "true";
        return new Promise<void>(() => undefined);
      };
    },
    readProjectJson: (bytes) => {
      try {
        const file = ProjectFile.from_project_json(bytes);
        file.free();
        return "ok";
      } catch (error) {
        return projectFileProblemOf(error)?.kind ?? describe(error);
      }
    },
    encoded: (bytes) => {
      const file = ProjectFile.from_project_json(bytes);
      try {
        return new TextDecoder().decode(file.project_json());
      } finally {
        file.free();
      }
    },
    timeProjectJson: (bytes, runs) => {
      const file = ProjectFile.from_project_json(bytes);
      try {
        return Array.from({ length: runs }, () => {
          const started = performance.now();
          file.project_json();
          return performance.now() - started;
        });
      } finally {
        file.free();
      }
    },
    openedProjectJson: () => (session ? new TextDecoder().decode(session.projectJson()) : null),
    addRun: async (id, fileName, courseId, gpx) => (await runsOf(id).add({ name: runNameOf(fileName), courseId, gpx })).id,
    writePlan: async (id, planJson) => {
      await runsOf(id).updatePlan(() => planJson);
    },
    get where() {
      return store?.where ?? null;
    },
  };
}

async function start(): Promise<void> {
  await init();
  void showAboutThisBuild();
  wireInputs();
  (window as Window & { omstrProjectsTesting?: Testing }).omstrProjectsTesting = testingHooks();
  const opening = await openDeviceStore(() => {
    storageStatus.textContent = STORAGE_MESSAGES.waitingForOtherTabs;
    storageStatus.dataset.state = "waiting";
  });
  if (opening.usable) {
    store = opening.store;
    deviceStore = opening.store;
    storageStatus.textContent = "このブラウザの端末内（OPFS）に保存します。";
    storageStatus.dataset.state = "device";
  } else if (opening.problem.kind === "newerLayout") {
    storageStatus.textContent = STORAGE_MESSAGES.newerLayout;
    storageStatus.dataset.state = "newerLayout";
    for (const control of [archiveInput, swiftFolderInput, openWithHandleButton]) control.disabled = true;
  } else {
    store = new MemoryProjectStore();
    storageStatus.textContent = `${STORAGE_MESSAGES[opening.problem.kind === "deviceStorageUnavailable" ? "deviceStorageUnavailable" : opening.problem.kind]}（${describe(opening.problem)}）`;
    if (opening.problem.kind !== "deviceStorageUnavailable") storageStatus.textContent += ` ${STORAGE_MESSAGES.deviceStorageUnavailable}`;
    storageStatus.dataset.state = "memory";
    storageStatus.classList.add("warn");
  }
  newProjectButton.disabled = !store;
  if (navigator.storage?.persisted && store?.where === "device") {
    const persisted = await navigator.storage.persisted().catch(() => false);
    if (persisted) showPersist(true);
    else persistStatus.textContent = "書き出しを残しておくと安心です。取り込むと、端末内のデータを守る設定（永続化）をブラウザに頼みます。";
  }
  await refreshList();
  document.body.dataset.ready = "true";
}

if (import.meta.env.PROD) {
  registerServiceWorker("/sw.js");
}

await start();
