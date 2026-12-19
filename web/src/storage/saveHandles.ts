import { StorageProblem } from "./storageProblem";
import type { FileStamp } from "./projectStore";

const DATABASE = "omstr-save-handles";
const STORE = "handles";

export const ARCHIVE_EXTENSION = ".omz";
const EARLIER_ARCHIVE_EXTENSION = ".omstrz";

type ArchiveTypes = { description: string; accept: Record<string, string[]> }[];
const archiveTypes = (extensions: string[]): ArchiveTypes => [{ description: "omstr のプロジェクト", accept: { "application/zip": extensions } }];
const SAVE_TYPES = archiveTypes([ARCHIVE_EXTENSION]);
const OPEN_TYPES = archiveTypes([ARCHIVE_EXTENSION, EARLIER_ARCHIVE_EXTENSION]);

type PermissionMode = { mode: "readwrite" };
type PermissionedHandle = FileSystemFileHandle & {
  queryPermission?: (options: PermissionMode) => Promise<PermissionState>;
  requestPermission?: (options: PermissionMode) => Promise<PermissionState>;
};

type PickerWindow = Window & {
  showSaveFilePicker?: (options: { suggestedName: string; types: ArchiveTypes }) => Promise<FileSystemFileHandle>;
  showOpenFilePicker?: (options: { types: ArchiveTypes; multiple: false }) => Promise<FileSystemFileHandle[]>;
};

const pickers = () => window as PickerWindow;

export function canSaveInPlace(): boolean {
  return typeof pickers().showSaveFilePicker === "function";
}

export function canOpenWithHandle(): boolean {
  return typeof pickers().showOpenFilePicker === "function";
}

function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function inStore<T>(mode: IDBTransactionMode, work: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const database = await openDatabase();
  try {
    return await new Promise<T>((resolve, reject) => {
      const transaction = database.transaction(STORE, mode);
      const request = work(transaction.objectStore(STORE));
      transaction.oncomplete = () => resolve(request.result);
      transaction.onerror = () => reject(transaction.error);
      transaction.onabort = () => reject(transaction.error);
    });
  } finally {
    database.close();
  }
}

export async function rememberHandle(handle: FileSystemFileHandle): Promise<string> {
  const key = crypto.randomUUID();
  await inStore("readwrite", (store) => store.put(handle, key));
  return key;
}

export async function recalledHandle(key: string): Promise<FileSystemFileHandle | null> {
  const found = await inStore<unknown>("readonly", (store) => store.get(key));
  return found instanceof FileSystemFileHandle ? found : null;
}

export async function forgetHandle(key: string): Promise<void> {
  await inStore("readwrite", (store) => store.delete(key));
}

export async function stampOf(handle: FileSystemFileHandle): Promise<FileStamp> {
  const file = await handle.getFile();
  return { lastModified: file.lastModified, size: file.size };
}

export async function pickSaveTarget(suggestedName: string): Promise<FileSystemFileHandle | null> {
  const picker = pickers().showSaveFilePicker;
  if (!picker) throw new StorageProblem("saveFileUnavailable");
  try {
    return await picker({ suggestedName, types: SAVE_TYPES });
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") return null;
    throw error;
  }
}

export async function pickArchiveWithHandle(): Promise<FileSystemFileHandle | null> {
  const picker = pickers().showOpenFilePicker;
  if (!picker) throw new StorageProblem("saveFileUnavailable");
  try {
    const [handle] = await picker({ types: OPEN_TYPES, multiple: false });
    return handle ?? null;
  } catch (error) {
    if (error instanceof DOMException && error.name === "AbortError") return null;
    throw error;
  }
}

export async function ensureWritePermission(handle: FileSystemFileHandle): Promise<void> {
  const permissioned = handle as PermissionedHandle;
  if (!permissioned.queryPermission) return;
  let state = await permissioned.queryPermission({ mode: "readwrite" });
  if (state === "prompt" && permissioned.requestPermission) state = await permissioned.requestPermission({ mode: "readwrite" });
  if (state !== "granted") throw new StorageProblem("saveFilePermissionDenied", state);
}

export async function writeOver(handle: FileSystemFileHandle, bytes: Uint8Array, expected: FileStamp | null): Promise<FileStamp> {
  if (expected) {
    const current = await stampOf(handle);
    if (current.lastModified !== expected.lastModified || current.size !== expected.size) throw new StorageProblem("saveFileChangedElsewhere");
  }
  const writable = await handle.createWritable();
  try {
    await writable.write(new Uint8Array(bytes));
    await writable.close();
  } catch (error) {
    await writable.abort().catch(() => undefined);
    throw error;
  }
  return stampOf(handle);
}
