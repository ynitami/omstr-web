import { parseCourse, type PrototypeCourse } from "./course";

export const PROTOTYPE_FOLDER = "v-prototype";
const MAP_FILE = "map.ocd";
const COURSE_FILE = "course.json";

export type SavedEntry = { key: string; course: PrototypeCourse };
export type SavedProject = { course: PrototypeCourse; mapBytes: ArrayBuffer };

export type StoreAvailability = { usable: true; store: PrototypeStore } | { usable: false; reason: string };

const describe = (error: unknown) => (error instanceof Error ? `${error.name}: ${error.message}` : String(error));

export async function openPrototypeStore(): Promise<StoreAvailability> {
  if (!navigator.storage?.getDirectory) return { usable: false, reason: "このブラウザには OPFS がありません" };
  try {
    const root = await navigator.storage.getDirectory();
    const folder = await root.getDirectoryHandle(PROTOTYPE_FOLDER, { create: true });
    return { usable: true, store: new PrototypeStore(folder) };
  } catch (error) {
    return { usable: false, reason: describe(error) };
  }
}

async function writeFile(folder: FileSystemDirectoryHandle, name: string, data: BufferSource | string) {
  const handle = await folder.getFileHandle(name, { create: true });
  const writable = await handle.createWritable();
  await writable.write(data);
  await writable.close();
}

async function readFile(folder: FileSystemDirectoryHandle, name: string): Promise<File> {
  return (await folder.getFileHandle(name)).getFile();
}

export class PrototypeStore {
  constructor(private readonly folder: FileSystemDirectoryHandle) {}

  async save(course: PrototypeCourse, mapBytes: ArrayBuffer): Promise<string> {
    const key = encodeURIComponent(course.mapName);
    const entry = await this.folder.getDirectoryHandle(key, { create: true });
    await writeFile(entry, MAP_FILE, mapBytes);
    await writeFile(entry, COURSE_FILE, JSON.stringify(course));
    return key;
  }

  async list(): Promise<SavedEntry[]> {
    const entries: SavedEntry[] = [];
    for await (const [key, handle] of this.folder.entries()) {
      if (handle.kind !== "directory") continue;
      try {
        const course = parseCourse(await (await readFile(handle as FileSystemDirectoryHandle, COURSE_FILE)).text());
        entries.push({ key, course });
      } catch {
        continue;
      }
    }
    return entries.sort((a, b) => a.course.mapName.localeCompare(b.course.mapName));
  }

  async load(key: string): Promise<SavedProject> {
    const entry = await this.folder.getDirectoryHandle(key);
    const course = parseCourse(await (await readFile(entry, COURSE_FILE)).text());
    const mapBytes = await (await readFile(entry, MAP_FILE)).arrayBuffer();
    return { course, mapBytes };
  }
}
