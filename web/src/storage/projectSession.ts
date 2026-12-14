import { ProjectFile } from "../pkg/omstr_wasm.js";
import { Autosaver, type AutosaveState } from "./autosave";
import { claimProjectLock, type HeldProjectLock } from "./locks";
import type { MetaChange, ProjectId, ProjectMeta, ProjectStore } from "./projectStore";
import { parseProjectSummary, type ProjectSummary } from "./projectSummary";

export type SessionMode = "writable" | "readOnly";

export type DocumentSource = () => Uint8Array;

export type SessionEvents = {
  onAutosave(state: AutosaveState): void;
  onModeChange(mode: SessionMode): void;
};

const unheardEvents: SessionEvents = { onAutosave: () => undefined, onModeChange: () => undefined };

export class ProjectSession {
  private autosaver: Autosaver | null = null;
  private lock: HeldProjectLock | null = null;
  private cancelWaiting: (() => void) | null = null;
  private closed = false;
  private changes = 0;
  private documentSource: DocumentSource | null = null;

  private constructor(
    private readonly store: ProjectStore,
    readonly id: ProjectId,
    private file: ProjectFile,
    private currentMeta: ProjectMeta,
    private readonly events: SessionEvents,
    readonly openedToRead = false,
  ) {}

  static async openToRead(store: ProjectStore, id: ProjectId): Promise<ProjectSession> {
    const stored = await store.read(id);
    return new ProjectSession(store, id, ProjectFile.from_project_json(stored.projectJson), stored.meta, unheardEvents, true);
  }

  static async open(store: ProjectStore, id: ProjectId, events: SessionEvents): Promise<ProjectSession> {
    const claim = await claimProjectLock(id);
    try {
      const stored = await store.read(id);
      const session = new ProjectSession(store, id, ProjectFile.from_project_json(stored.projectJson), stored.meta, events);
      if (claim.held) {
        session.becomeWritable(claim.lock);
      } else {
        session.cancelWaiting = claim.cancel;
        claim.waiting.then(
          (lock) => void session.takeOverFromAnotherTab(lock),
          () => undefined,
        );
      }
      return session;
    } catch (error) {
      if (claim.held) claim.lock.release();
      else claim.cancel();
      throw error;
    }
  }

  get mode(): SessionMode {
    return this.lock ? "writable" : "readOnly";
  }

  get meta(): ProjectMeta {
    return this.currentMeta;
  }

  get summary(): ProjectSummary {
    this.refuseWhenSourced("summary");
    return parseProjectSummary(this.file.summary());
  }

  get revision(): number {
    return this.changes;
  }

  get hasUnsavedChanges(): boolean {
    return this.autosaver?.hasUnsavedChanges ?? false;
  }

  projectJson(): Uint8Array {
    this.refuseWhenSourced("projectJson");
    return this.file.project_json();
  }

  projectJsonAsRead(): Uint8Array {
    return this.file.project_json();
  }

  changeEventName(name: string): void {
    this.refuseWhenSourced("changeEventName");
    this.refuseWhenOpenedToRead("changeEventName");
    this.file.change_event_name(name);
    this.changes += 1;
    this.autosaver?.changed();
  }

  relinkUnderlay(underlayId: string, fileName: string): void {
    this.refuseWhenSourced("relinkUnderlay");
    this.refuseWhenOpenedToRead("relinkUnderlay");
    this.file.relink_underlay(underlayId, fileName);
    this.changes += 1;
    this.autosaver?.changed();
  }

  alignMapScale(underlayId: string, map: Uint8Array): { from: number; to: number } | null {
    this.refuseWhenSourced("alignMapScale");
    const change = this.file.align_map_scale(underlayId, map);
    if (!change) return null;
    this.changes += 1;
    this.autosaver?.changed();
    return { from: change[0], to: change[1] };
  }

  takeDocumentFrom(source: DocumentSource | null): void {
    this.refuseWhenOpenedToRead("takeDocumentFrom");
    this.documentSource = source;
  }

  documentChanged(): void {
    this.changes += 1;
    this.autosaver?.changed();
  }

  async saveNow(): Promise<void> {
    if (!this.autosaver) return;
    if (!this.autosaver.hasUnsavedChanges) this.autosaver.changed();
    await this.autosaver.flush();
  }

  async updateMeta(change: MetaChange): Promise<ProjectMeta> {
    this.refuseWhenOpenedToRead("updateMeta");
    this.currentMeta = await this.store.updateMeta(this.id, change);
    return this.currentMeta;
  }

  async putMap(underlayId: string, bytes: Uint8Array): Promise<ProjectMeta> {
    this.refuseWhenOpenedToRead("putMap");
    this.changes += 1;
    this.currentMeta = await this.store.putMap(this.id, underlayId, bytes, { changedSinceExport: true });
    return this.currentMeta;
  }

  readMap(underlayId: string): Promise<Uint8Array | null> {
    return this.store.readMap(this.id, underlayId);
  }

  async close(): Promise<void> {
    if (this.closed) return;
    this.closed = true;
    try {
      await this.autosaver?.stop();
    } finally {
      this.release();
    }
  }

  async closeForRemoval(): Promise<void> {
    this.closed = true;
    this.autosaver?.discard();
  }

  release(): void {
    this.cancelWaiting?.();
    this.lock?.release();
    this.lock = null;
    this.file.free();
  }

  private refuseWhenOpenedToRead(name: string): void {
    if (this.openedToRead) throw new Error(`読むだけに開いたプロジェクトなので、${name} は使えない`);
  }

  private refuseWhenSourced(name: string): void {
    if (this.documentSource) throw new Error(`文書は編集のページが持っているので、${name} は使えない`);
  }

  private becomeWritable(lock: HeldProjectLock): void {
    this.lock = lock;
    this.cancelWaiting = null;
    this.autosaver = new Autosaver(() => this.writeProject(), (state) => this.events.onAutosave(state));
    this.events.onModeChange("writable");
  }

  private async takeOverFromAnotherTab(lock: HeldProjectLock): Promise<void> {
    if (this.closed) {
      lock.release();
      return;
    }
    try {
      const stored = await this.store.read(this.id);
      const reread = ProjectFile.from_project_json(stored.projectJson);
      this.file.free();
      this.file = reread;
      this.currentMeta = stored.meta;
      this.becomeWritable(lock);
    } catch {
      lock.release();
      this.events.onModeChange("readOnly");
    }
  }

  private async writeProject(): Promise<void> {
    if (this.documentSource) return this.writeSourcedProject(this.documentSource());
    const projectJson = this.file.project_json();
    this.currentMeta = await this.store.saveProject(this.id, projectJson, {
      savedAt: new Date().toISOString(),
      changedSinceExport: true,
      summary: parseProjectSummary(this.file.summary()),
    });
  }

  private async writeSourcedProject(projectJson: Uint8Array): Promise<void> {
    const sourced = ProjectFile.from_project_json(projectJson);
    let summary: ProjectSummary;
    try {
      summary = parseProjectSummary(sourced.summary());
    } finally {
      sourced.free();
    }
    this.currentMeta = await this.store.saveProject(this.id, projectJson, {
      savedAt: new Date().toISOString(),
      changedSinceExport: true,
      summary,
    });
  }
}
