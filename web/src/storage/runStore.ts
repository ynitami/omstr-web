import { readBytes, readJson, writeFile, type DeviceProjectStore } from "./deviceStore";
import { withRunsLock } from "./locks";
import type { ProjectId } from "./projectStore";
import { StorageProblem } from "./storageProblem";

export const RUNS_FOLDER = "runs";
export const RUN_FILE = "run.json";
export const TRACK_FILE = "track.gpx";
export const PLAN_FILE = "plan.json";
export const RUN_VERSION = 1;

export type JsonValue = null | boolean | number | string | JsonValue[] | { [key: string]: JsonValue };

export type RunId = string;

export type RunOffset = { rightM: number; upM: number };

export type RunPassage = { index: number; time: string };

export type RunInfo = {
  runVersion: number;
  name: string;
  courseId: string;
  addedAt: string;
  sequence: JsonValue[] | null;
  offset: RunOffset | null;
  passages: RunPassage[];
  trackSeenLegs: string[];
};

export type StoredRun = { id: RunId; info: RunInfo };

export type RunListing = { runs: StoredRun[]; unreadable: RunId[] };

export type NewRun = { name: string; courseId: string; gpx: Uint8Array };

export type PlanChange = (current: string | null) => string | Promise<string>;

export function runNameOf(fileName: string): string {
  const dot = fileName.lastIndexOf(".");
  return dot > 0 ? fileName.slice(0, dot) : fileName;
}

function isJsonValue(value: unknown): value is JsonValue {
  if (value === null || typeof value === "boolean" || typeof value === "string") return true;
  if (typeof value === "number") return Number.isFinite(value);
  if (Array.isArray(value)) return value.every(isJsonValue);
  if (typeof value === "object") return Object.values(value).every(isJsonValue);
  return false;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function offsetOf(value: unknown): RunOffset | null | undefined {
  if (value === undefined || value === null) return null;
  if (!isRecord(value) || !isFiniteNumber(value.rightM) || !isFiniteNumber(value.upM)) return undefined;
  return { rightM: value.rightM, upM: value.upM };
}

function passagesOf(value: unknown): RunPassage[] | undefined {
  if (value === undefined || value === null) return [];
  if (!Array.isArray(value)) return undefined;
  const passages: RunPassage[] = [];
  for (const passage of value) {
    if (!isRecord(passage) || !Number.isInteger(passage.index) || (passage.index as number) < 0 || typeof passage.time !== "string") return undefined;
    passages.push({ index: passage.index as number, time: passage.time });
  }
  return passages;
}

function trackSeenLegsOf(value: unknown): string[] | undefined {
  if (value === undefined || value === null) return [];
  if (!Array.isArray(value) || !value.every((legKey) => typeof legKey === "string")) return undefined;
  return [...value];
}

export function runInfoOf(value: Record<string, unknown>): RunInfo | null {
  const { runVersion, name, courseId, addedAt, sequence } = value;
  if (runVersion !== RUN_VERSION) return null;
  if (typeof name !== "string" || typeof courseId !== "string" || typeof addedAt !== "string") return null;
  const checkedSequence = sequence === null ? null : Array.isArray(sequence) && sequence.every(isJsonValue) ? sequence : undefined;
  if (checkedSequence === undefined) return null;
  const offset = offsetOf(value.offset);
  const passages = passagesOf(value.passages);
  const trackSeenLegs = trackSeenLegsOf(value.trackSeenLegs);
  if (offset === undefined || passages === undefined || trackSeenLegs === undefined) return null;
  return { runVersion, name, courseId, addedAt, sequence: checkedSequence, offset, passages, trackSeenLegs };
}

export function roundedOffset(offset: RunOffset): RunOffset {
  const tenth = (metres: number) => Math.round(metres * 10) / 10;
  return { rightM: tenth(offset.rightM), upM: tenth(offset.upM) };
}

function withPassage(passages: RunPassage[], index: number, time: string | null): RunPassage[] {
  const others = passages.filter((passage) => passage.index !== index);
  const changed = time === null ? others : [...others, { index, time }];
  return changed.sort((a, b) => a.index - b.index);
}

const isNotFound = (error: unknown) => error instanceof DOMException && error.name === "NotFoundError";

async function folderOrNull(parent: FileSystemDirectoryHandle, name: string): Promise<FileSystemDirectoryHandle | null> {
  try {
    return await parent.getDirectoryHandle(name);
  } catch (error) {
    if (isNotFound(error)) return null;
    throw error;
  }
}

async function runFolder(project: FileSystemDirectoryHandle, id: RunId): Promise<FileSystemDirectoryHandle> {
  const runs = await folderOrNull(project, RUNS_FOLDER);
  const folder = runs && (await folderOrNull(runs, id));
  if (!folder) throw new StorageProblem("runMissing", id);
  return folder;
}

async function readRunInfo(folder: FileSystemDirectoryHandle, id: RunId): Promise<RunInfo> {
  let info: RunInfo | null = null;
  try {
    info = runInfoOf(await readJson(folder, RUN_FILE));
  } catch (error) {
    if (!(error instanceof SyntaxError) && !isNotFound(error)) throw error;
  }
  if (!info) throw new StorageProblem("runMissing", `${id}/${RUN_FILE}`);
  return info;
}

function runJson({ offset, passages, trackSeenLegs, ...rest }: RunInfo): string {
  const written = { ...rest, ...(offset === null ? {} : { offset }), ...(passages.length === 0 ? {} : { passages }), ...(trackSeenLegs.length === 0 ? {} : { trackSeenLegs }) };
  return `${JSON.stringify(written, null, 2)}\n`;
}

export class ProjectRuns {
  constructor(
    private readonly store: DeviceProjectStore,
    readonly projectId: ProjectId,
  ) {}

  list(): Promise<RunListing> {
    return this.store.inProjectFolder(this.projectId, async (project) => {
      const listing: RunListing = { runs: [], unreadable: [] };
      const runs = await folderOrNull(project, RUNS_FOLDER);
      if (!runs) return listing;
      for await (const [id, handle] of runs.entries()) {
        if (handle.kind !== "directory") continue;
        try {
          listing.runs.push({ id, info: await readRunInfo(await runs.getDirectoryHandle(id), id) });
        } catch (error) {
          if (!(error instanceof StorageProblem)) throw error;
          listing.unreadable.push(id);
        }
      }
      listing.runs.sort((a, b) => a.info.addedAt.localeCompare(b.info.addedAt) || a.id.localeCompare(b.id));
      listing.unreadable.sort();
      return listing;
    });
  }

  add(run: NewRun): Promise<StoredRun> {
    return withRunsLock(this.projectId, () =>
      this.store.inProjectFolder(this.projectId, async (project) => {
        const runs = await project.getDirectoryHandle(RUNS_FOLDER, { create: true });
        const id = crypto.randomUUID();
        const folder = await runs.getDirectoryHandle(id, { create: true });
        const info: RunInfo = { runVersion: RUN_VERSION, name: run.name, courseId: run.courseId, addedAt: new Date().toISOString(), sequence: null, offset: null, passages: [], trackSeenLegs: [] };
        try {
          await writeFile(folder, TRACK_FILE, run.gpx);
          await writeFile(folder, RUN_FILE, runJson(info));
        } catch (error) {
          await runs.removeEntry(id, { recursive: true }).catch(() => undefined);
          throw error;
        }
        return { id, info };
      }),
    );
  }

  read(id: RunId): Promise<StoredRun> {
    return this.store.inProjectFolder(this.projectId, async (project) => ({ id, info: await readRunInfo(await runFolder(project, id), id) }));
  }

  readTrack(id: RunId): Promise<Uint8Array> {
    return this.store.inProjectFolder(this.projectId, async (project) => {
      const folder = await runFolder(project, id);
      try {
        return await readBytes(folder, TRACK_FILE);
      } catch (error) {
        if (isNotFound(error)) throw new StorageProblem("runMissing", `${id}/${TRACK_FILE}`);
        throw error;
      }
    });
  }

  confirmSequence(id: RunId, sequence: JsonValue[]): Promise<StoredRun> {
    return this.changeRun(id, (info) => ({ ...info, sequence, passages: [], trackSeenLegs: [] }));
  }

  setOffset(id: RunId, offset: RunOffset | null): Promise<StoredRun> {
    return this.changeRun(id, (info) => ({ ...info, offset: offset === null ? null : roundedOffset(offset) }));
  }

  setPassage(id: RunId, index: number, time: string | null): Promise<StoredRun> {
    return this.changeRun(id, (info) => ({ ...info, passages: withPassage(info.passages, index, time) }));
  }

  addTrackSeenLegs(id: RunId, legKeys: string[]): Promise<StoredRun> {
    return this.changeRun(id, (info) => ({ ...info, trackSeenLegs: [...new Set([...info.trackSeenLegs, ...legKeys])] }));
  }

  private changeRun(id: RunId, change: (info: RunInfo) => RunInfo): Promise<StoredRun> {
    return withRunsLock(this.projectId, () =>
      this.store.inProjectFolder(this.projectId, async (project) => {
        const folder = await runFolder(project, id);
        const info = change(await readRunInfo(folder, id));
        await writeFile(folder, RUN_FILE, runJson(info));
        return { id, info };
      }),
    );
  }

  readPlan(): Promise<string | null> {
    return this.store.inProjectFolder(this.projectId, (project) => readPlanIn(project));
  }

  updatePlan(change: PlanChange): Promise<string> {
    return withRunsLock(this.projectId, () =>
      this.store.inProjectFolder(this.projectId, async (project) => {
        const updated = await change(await readPlanIn(project));
        await writeFile(project, PLAN_FILE, updated);
        return updated;
      }),
    );
  }
}

async function readPlanIn(project: FileSystemDirectoryHandle): Promise<string | null> {
  try {
    return new TextDecoder().decode(await readBytes(project, PLAN_FILE));
  } catch (error) {
    if (isNotFound(error)) return null;
    throw error;
  }
}
