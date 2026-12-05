import type { ProjectSummary } from "./projectSummary";

export type ProjectId = string;

export type FileStamp = { lastModified: number; size: number };

export type ProjectMeta = {
  name: string;
  createdAt: string;
  savedAt: string;
  exportedAt: string | null;
  exportStartedAt: string | null;
  changedSinceExport: boolean;
  projectFile: string;
  maps: Record<string, string>;
  summary: ProjectSummary;
  saveHandleKey: string | null;
  saveFileStamp: FileStamp | null;
  [unknownKey: string]: unknown;
};

export type MetaChange = Partial<Omit<ProjectMeta, "projectFile" | "maps" | "createdAt">>;

export type ProjectListing = { id: ProjectId; meta: ProjectMeta };

export type NewProject = {
  name: string;
  projectJson: Uint8Array;
  summary: ProjectSummary;
  maps: ReadonlyMap<string, Uint8Array>;
  saveHandleKey: string | null;
  saveFileStamp: FileStamp | null;
  changedSinceExport: boolean;
};

export type StoredProject = { meta: ProjectMeta; projectJson: Uint8Array };

export type StoreWhere = "device" | "memory";

export interface ProjectStore {
  readonly where: StoreWhere;
  readonly layoutVersion: number;
  list(): Promise<ProjectListing[]>;
  create(project: NewProject): Promise<ProjectListing>;
  read(id: ProjectId): Promise<StoredProject>;
  readMap(id: ProjectId, underlayId: string): Promise<Uint8Array | null>;
  saveProject(id: ProjectId, projectJson: Uint8Array, change: MetaChange): Promise<ProjectMeta>;
  updateMeta(id: ProjectId, change: MetaChange): Promise<ProjectMeta>;
  putMap(id: ProjectId, underlayId: string, bytes: Uint8Array, change: MetaChange): Promise<ProjectMeta>;
  remove(id: ProjectId): Promise<void>;
}

export function newMeta(project: NewProject, now: string, projectFile: string, maps: Record<string, string>): ProjectMeta {
  return {
    name: project.name,
    createdAt: now,
    savedAt: now,
    exportedAt: null,
    exportStartedAt: null,
    changedSinceExport: project.changedSinceExport,
    projectFile,
    maps,
    summary: project.summary,
    saveHandleKey: project.saveHandleKey,
    saveFileStamp: project.saveFileStamp,
  };
}

export function sortedListings(listings: ProjectListing[]): ProjectListing[] {
  return listings.sort((a, b) => b.meta.savedAt.localeCompare(a.meta.savedAt) || a.id.localeCompare(b.id));
}
