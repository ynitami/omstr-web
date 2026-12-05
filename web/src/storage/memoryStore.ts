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
import { StorageProblem } from "./storageProblem";

type Held = { meta: ProjectMeta; projectJson: Uint8Array; maps: Map<string, Uint8Array> };

export class MemoryProjectStore implements ProjectStore {
  readonly where = "memory" as const;
  readonly layoutVersion = 0;
  private readonly projects = new Map<ProjectId, Held>();

  private held(id: ProjectId): Held {
    const found = this.projects.get(id);
    if (!found) throw new StorageProblem("projectMissing", id);
    return found;
  }

  async list(): Promise<ProjectListing[]> {
    return sortedListings([...this.projects].map(([id, held]) => ({ id, meta: held.meta })));
  }

  async create(project: NewProject): Promise<ProjectListing> {
    const id = crypto.randomUUID();
    const maps = Object.fromEntries([...project.maps.keys()].map((underlayId) => [underlayId, underlayId]));
    const meta = newMeta(project, new Date().toISOString(), "project.json", maps);
    this.projects.set(id, { meta, projectJson: project.projectJson.slice(), maps: new Map(project.maps) });
    return { id, meta };
  }

  async read(id: ProjectId): Promise<StoredProject> {
    const held = this.held(id);
    return { meta: held.meta, projectJson: held.projectJson.slice() };
  }

  async readMap(id: ProjectId, underlayId: string): Promise<Uint8Array | null> {
    return this.held(id).maps.get(underlayId) ?? null;
  }

  async saveProject(id: ProjectId, projectJson: Uint8Array, change: MetaChange): Promise<ProjectMeta> {
    const held = this.held(id);
    held.projectJson = projectJson.slice();
    held.meta = { ...held.meta, ...change };
    return held.meta;
  }

  async updateMeta(id: ProjectId, change: MetaChange): Promise<ProjectMeta> {
    const held = this.held(id);
    held.meta = { ...held.meta, ...change };
    return held.meta;
  }

  async putMap(id: ProjectId, underlayId: string, bytes: Uint8Array, change: MetaChange): Promise<ProjectMeta> {
    const held = this.held(id);
    held.maps.set(underlayId, bytes);
    held.meta = { ...held.meta, ...change, maps: { ...held.meta.maps, [underlayId]: underlayId } };
    return held.meta;
  }

  async remove(id: ProjectId): Promise<void> {
    this.projects.delete(id);
  }
}
