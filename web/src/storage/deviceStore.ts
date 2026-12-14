import { withLayoutExclusive, withLayoutShared, withProjectFiles } from "./locks";
import {
  newMeta,
  sortedListings,
  type MetaChange,
  type NewProject,
  type ProjectId,
  type ProjectListing,
  type ProjectMeta,
  type ProjectStore,
  type StoredProject,
} from "./projectStore";
import { StorageProblem, storageProblemOf } from "./storageProblem";

export const DEVICE_FOLDER = "omstr";
export const LAYOUT_FILE = "layout.json";
export const LAYOUT_VERSION = 1;
export const PROJECTS_FOLDER = "projects";
export const META_FILE = "meta.json";
export const MAPS_FOLDER = "maps";

export type LayoutMigration = { from: number; migrate(folder: FileSystemDirectoryHandle): Promise<void> };

export const LAYOUT_MIGRATIONS: readonly LayoutMigration[] = [];

export type WriteFaults = {
  afterProjectFile?: () => Promise<void>;
  afterFirstMap?: () => Promise<void>;
};

export type DeviceStoreOpening = { usable: true; store: DeviceProjectStore } | { usable: false; problem: StorageProblem };

const projectFileName = (generation: number) => `project-${generation}.json`;
const mapFileName = (underlayId: string) => `map-${encodeURIComponent(underlayId)}`;

function generationOf(projectFile: string): number {
  const match = /^project-(\d+)\.json$/.exec(projectFile);
  return match ? Number(match[1]) : 0;
}

export async function writeFile(folder: FileSystemDirectoryHandle, name: string, data: Uint8Array | string): Promise<void> {
  const handle = await folder.getFileHandle(name, { create: true });
  const writable = await handle.createWritable();
  try {
    await writable.write(typeof data === "string" ? data : new Uint8Array(data));
    await writable.close();
  } catch (error) {
    await writable.abort().catch(() => undefined);
    throw error;
  }
}

export async function readBytes(folder: FileSystemDirectoryHandle, name: string): Promise<Uint8Array> {
  return new Uint8Array(await (await (await folder.getFileHandle(name)).getFile()).arrayBuffer());
}

export async function readJson(folder: FileSystemDirectoryHandle, name: string): Promise<Record<string, unknown>> {
  const text = await (await (await folder.getFileHandle(name)).getFile()).text();
  const parsed: unknown = JSON.parse(text);
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) throw new SyntaxError(`${name} is not an object`);
  return parsed as Record<string, unknown>;
}

async function readLayoutVersion(folder: FileSystemDirectoryHandle): Promise<{ version: number; layout: Record<string, unknown> } | null> {
  try {
    const layout = await readJson(folder, LAYOUT_FILE);
    const version = layout.layoutVersion;
    if (typeof version !== "number" || !Number.isInteger(version)) throw new StorageProblem("writeFailed", "layoutVersion is not an integer");
    return { version, layout };
  } catch (error) {
    if (error instanceof DOMException && error.name === "NotFoundError") return null;
    throw error;
  }
}

async function folderNames(folder: FileSystemDirectoryHandle): Promise<string[]> {
  const names: string[] = [];
  for await (const [name, handle] of folder.entries()) if (handle.kind === "directory") names.push(name);
  return names;
}

async function hasFile(folder: FileSystemDirectoryHandle, name: string): Promise<boolean> {
  try {
    await folder.getFileHandle(name);
    return true;
  } catch {
    return false;
  }
}

async function prepareLayout(folder: FileSystemDirectoryHandle): Promise<void> {
  const found = await readLayoutVersion(folder);
  if (found && found.version > LAYOUT_VERSION) throw new StorageProblem("newerLayout", `layoutVersion ${found.version}`);
  let layout = found?.layout ?? {};
  let version = found?.version ?? LAYOUT_VERSION;
  while (version < LAYOUT_VERSION) {
    const migration = LAYOUT_MIGRATIONS.find((step) => step.from === version);
    if (!migration) throw new StorageProblem("writeFailed", `no layout migration from ${version}`);
    await migration.migrate(folder);
    version = migration.from + 1;
    layout = { ...layout, layoutVersion: version };
    await writeFile(folder, LAYOUT_FILE, `${JSON.stringify(layout, null, 2)}\n`);
  }
  if (!found) await writeFile(folder, LAYOUT_FILE, `${JSON.stringify({ ...layout, layoutVersion: LAYOUT_VERSION }, null, 2)}\n`);
  const projects = await folder.getDirectoryHandle(PROJECTS_FOLDER, { create: true });
  for (const name of await folderNames(projects)) {
    if (!(await hasFile(await projects.getDirectoryHandle(name), META_FILE))) await projects.removeEntry(name, { recursive: true });
  }
}

const PROTOTYPE_FOLDER = "v-prototype";

async function forgetPrototype(root: FileSystemDirectoryHandle): Promise<void> {
  await root.removeEntry(PROTOTYPE_FOLDER, { recursive: true }).catch(() => undefined);
}

export async function openDeviceStore(onWaitingForOtherTabs: () => void): Promise<DeviceStoreOpening> {
  if (!navigator.storage?.getDirectory) return { usable: false, problem: new StorageProblem("deviceStorageUnavailable", "no OPFS") };
  let folder: FileSystemDirectoryHandle;
  try {
    const root = await navigator.storage.getDirectory();
    await forgetPrototype(root);
    folder = await root.getDirectoryHandle(DEVICE_FOLDER, { create: true });
  } catch (error) {
    return { usable: false, problem: new StorageProblem("deviceStorageUnavailable", error instanceof Error ? `${error.name}: ${error.message}` : String(error)) };
  }
  try {
    await withLayoutExclusive(() => prepareLayout(folder), onWaitingForOtherTabs);
  } catch (error) {
    return { usable: false, problem: storageProblemOf(error) };
  }
  return { usable: true, store: new DeviceProjectStore(folder) };
}

export class DeviceProjectStore implements ProjectStore {
  readonly where = "device" as const;
  readonly layoutVersion = LAYOUT_VERSION;
  faults: WriteFaults = {};

  constructor(private readonly folder: FileSystemDirectoryHandle) {}

  private async underLayout<T>(work: (projects: FileSystemDirectoryHandle) => Promise<T>): Promise<T> {
    try {
      return await withLayoutShared(async () => {
        const found = await readLayoutVersion(this.folder);
        if (!found || found.version !== LAYOUT_VERSION) throw new StorageProblem("layoutChangedByNewerTab", `layoutVersion ${found?.version}`);
        return work(await this.folder.getDirectoryHandle(PROJECTS_FOLDER));
      });
    } catch (error) {
      throw storageProblemOf(error);
    }
  }

  private async projectFolder(projects: FileSystemDirectoryHandle, id: ProjectId): Promise<{ folder: FileSystemDirectoryHandle; meta: ProjectMeta }> {
    const folder = await projects.getDirectoryHandle(id);
    const meta = (await readJson(folder, META_FILE)) as ProjectMeta;
    return { folder, meta };
  }

  private inProject<T>(id: ProjectId, mode: LockMode, work: (found: { folder: FileSystemDirectoryHandle; meta: ProjectMeta }) => Promise<T>): Promise<T> {
    return this.underLayout((projects) => withProjectFiles(id, mode, async () => work(await this.projectFolder(projects, id))));
  }

  inProjectFolder<T>(id: ProjectId, work: (folder: FileSystemDirectoryHandle) => Promise<T>): Promise<T> {
    return this.inProject(id, "shared", ({ folder }) => work(folder));
  }

  list(): Promise<ProjectListing[]> {
    return this.underLayout(async (projects) => {
      const listings: ProjectListing[] = [];
      for (const id of await folderNames(projects)) {
        try {
          listings.push({ id, meta: (await this.projectFolder(projects, id)).meta });
        } catch {
          continue;
        }
      }
      return sortedListings(listings);
    });
  }

  create(project: NewProject): Promise<ProjectListing> {
    return this.underLayout(async (projects) => {
      const id = crypto.randomUUID();
      const folder = await projects.getDirectoryHandle(id, { create: true });
      try {
        const mapsFolder = await folder.getDirectoryHandle(MAPS_FOLDER, { create: true });
        const maps: Record<string, string> = {};
        for (const [underlayId, bytes] of project.maps) {
          await writeFile(mapsFolder, mapFileName(underlayId), bytes);
          maps[underlayId] = mapFileName(underlayId);
          if (Object.keys(maps).length === 1) await this.faults.afterFirstMap?.();
        }
        const projectFile = projectFileName(1);
        await writeFile(folder, projectFile, project.projectJson);
        const meta = newMeta(project, new Date().toISOString(), projectFile, maps);
        await writeFile(folder, META_FILE, JSON.stringify(meta, null, 2));
        return { id, meta };
      } catch (error) {
        await projects.removeEntry(id, { recursive: true }).catch(() => undefined);
        throw error;
      }
    });
  }

  read(id: ProjectId): Promise<StoredProject> {
    return this.inProject(id, "shared", async ({ folder, meta }) => ({ meta, projectJson: await readBytes(folder, meta.projectFile) }));
  }

  readMap(id: ProjectId, underlayId: string): Promise<Uint8Array | null> {
    return this.inProject(id, "shared", async ({ folder, meta }) => {
      const name = meta.maps[underlayId];
      if (!name) return null;
      return readBytes(await folder.getDirectoryHandle(MAPS_FOLDER), name);
    });
  }

  saveProject(id: ProjectId, projectJson: Uint8Array, change: MetaChange): Promise<ProjectMeta> {
    return this.inProject(id, "exclusive", async ({ folder, meta }) => {
      const projectFile = projectFileName(generationOf(meta.projectFile) + 1);
      await writeFile(folder, projectFile, projectJson);
      await this.faults.afterProjectFile?.();
      const updated: ProjectMeta = { ...meta, ...change, projectFile };
      await writeFile(folder, META_FILE, JSON.stringify(updated, null, 2));
      for await (const [name, handle] of folder.entries()) {
        if (handle.kind === "file" && name !== projectFile && /^project-\d+\.json$/.test(name)) await folder.removeEntry(name).catch(() => undefined);
      }
      return updated;
    });
  }

  updateMeta(id: ProjectId, change: MetaChange): Promise<ProjectMeta> {
    return this.inProject(id, "exclusive", async ({ folder, meta }) => {
      const updated: ProjectMeta = { ...meta, ...change };
      await writeFile(folder, META_FILE, JSON.stringify(updated, null, 2));
      return updated;
    });
  }

  putMap(id: ProjectId, underlayId: string, bytes: Uint8Array, change: MetaChange): Promise<ProjectMeta> {
    return this.inProject(id, "exclusive", async ({ folder, meta }) => {
      const mapsFolder = await folder.getDirectoryHandle(MAPS_FOLDER, { create: true });
      await writeFile(mapsFolder, mapFileName(underlayId), bytes);
      const updated: ProjectMeta = { ...meta, ...change, maps: { ...meta.maps, [underlayId]: mapFileName(underlayId) } };
      await writeFile(folder, META_FILE, JSON.stringify(updated, null, 2));
      return updated;
    });
  }

  remove(id: ProjectId): Promise<void> {
    return this.underLayout((projects) =>
      withProjectFiles(id, "exclusive", async () => {
        const folder = await projects.getDirectoryHandle(id);
        await folder.removeEntry(META_FILE);
        await projects.removeEntry(id, { recursive: true });
      }),
    );
  }
}
