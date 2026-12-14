import type { ProjectFileOutcome } from "../storage/projectFileProblem";
import type { ProjectSummary } from "../storage/projectSummary";

export type UnderlaySourceKind = "pdf" | "image";

export type AffineFields = [a: number, b: number, c: number, d: number, tx: number, ty: number];
export type RectFields = [minX: number, minY: number, maxX: number, maxY: number];

export const DEFAULT_IMAGE_PIXELS_PER_MILLIMETRE = 300 / 25.4;

export type UnderlayPlacing = { near: [x: number, y: number] | null };

export type UnderlayRasterRequest = {
  bytes: ArrayBuffer;
  fileName: string;
  pdfPage: number;
  pdfPixelsPerMm: number;
  pixelsPerMillimetre: number | null;
  toReference: AffineFields;
  placing: UnderlayPlacing | null;
  tileLimit: number;
  pixelLimit: number;
};

export type UnderlayTile = { x: number; y: number; width: number; height: number; bitmap: ImageBitmap };

export type OpenedUnderlay = {
  kind: UnderlaySourceKind;
  rasterWidth: number;
  rasterHeight: number;
  requestedPixels: number;
  reduced: boolean;
  nativeBounds: RectFields;
  referenceBounds: RectFields;
  mediaBoxPt: RectFields | null;
  pageRotation: number | null;
  pageCount: number | null;
  imageSize: [width: number, height: number] | null;
  filePixelsPerMillimetre: number | null;
  pixelsPerMillimetre: number | null;
  toReference: AffineFields;
  tiles: UnderlayTile[];
  timings: { decodeMs: number; totalMs: number };
};

export type MapBytes = { id: string; bytes: Uint8Array };

export type MapScaleChange = { from: number; to: number };

export type ArchiveRead = { projectJson: Uint8Array; summary: ProjectSummary; maps: MapBytes[]; mapScaleChange: MapScaleChange | null };

export type AlignedProject = { projectJson: Uint8Array; mapScaleChange: MapScaleChange | null };

export type SwiftProjectRead = { projectJson: Uint8Array; summary: ProjectSummary };

export type UnderlaySceneRequest = { project: Uint8Array; underlay: string; ocad: Uint8Array; request: string };

export type UnderlaySceneMesh = {
  vertices: Float32Array;
  layerRanges: Uint32Array;
  layerColors: Float32Array;
  layerChunks: Uint32Array;
  chunkRanges: Uint32Array;
  chunkOpacities: Float32Array;
  origin: [number, number];
};

export type BuiltUnderlayScene = { nativeBounds: RectFields; wholeName: string | null; mesh: UnderlaySceneMesh | null };

export type StageProgressReport = { number: number; warnings: number; complete: boolean | null };

export type FindingTargetJson = { kind: string } & Record<string, string | null>;

export type FindingDestinationJson = { stage: number; course: string | null; target: FindingTargetJson; location: [number, number] | null };

export type FindingRowJson = { warning: boolean; text: string; destination: FindingDestinationJson };

export type EveryCourseReport = {
  rows: FindingRowJson[];
  missingDescription: string[];
  findings: number;
  warnings: number;
  maskNotices: number;
  sheetNotices: number;
  paperNotices: number;
  stages: StageProgressReport[];
};

export type CheckUnderlaySource = { id: string; ocad: Uint8Array | null };
export type EveryCourseRequest = { projectJson: Uint8Array; fonts: { regular: Uint8Array; bold: Uint8Array } | null; underlays: CheckUnderlaySource[]; holdMs: number };

export type TrackMapSource = { kind: "none" } | { kind: "missing" } | { kind: "ocad"; bytes: Uint8Array };

export type TrackWork = { projectJson: Uint8Array; map: TrackMapSource };
export type TrackProposalWork = TrackWork & { request: string; gpx: Uint8Array };
export type TrackCandidatesWork = TrackWork & { request: string };
export type TrackJudgmentWork = TrackWork & { request: string; gpx: Uint8Array; plan: string | null };

export type HeavyTasks = {
  coreVersion: { input: null; output: string };
  openUnderlay: { input: UnderlayRasterRequest; output: OpenedUnderlay };
  readArchive: { input: { bytes: ArrayBuffer }; output: ProjectFileOutcome<ArchiveRead> };
  writeArchive: { input: { projectJson: Uint8Array; maps: MapBytes[] }; output: ProjectFileOutcome<Uint8Array> };
  readSwiftProject: { input: { bytes: ArrayBuffer }; output: ProjectFileOutcome<SwiftProjectRead> };
  alignMapScale: { input: { projectJson: Uint8Array; maps: MapBytes[] }; output: ProjectFileOutcome<AlignedProject> };
  underlayScene: { input: UnderlaySceneRequest; output: BuiltUnderlayScene };
  checkEveryCourse: { input: EveryCourseRequest; output: EveryCourseReport };
  proposeTrackSequence: { input: TrackProposalWork; output: string };
  trackCandidates: { input: TrackCandidatesWork; output: string };
  judgeTrack: { input: TrackJudgmentWork; output: string };
};

export type HeavyTaskName = keyof HeavyTasks;
export type HeavyTaskInput<T extends HeavyTaskName> = HeavyTasks[T]["input"];
export type HeavyTaskOutput<T extends HeavyTaskName> = HeavyTasks[T]["output"];

export type HeavyTaskResult<T extends HeavyTaskName> = {
  output: HeavyTaskOutput<T>;
  transfer?: Transferable[];
};

export type HeavyRequest<T extends HeavyTaskName = HeavyTaskName> = {
  task: T;
  input: HeavyTaskInput<T>;
};

export type HeavyResponse<T extends HeavyTaskName = HeavyTaskName> =
  | { ok: true; output: HeavyTaskOutput<T> }
  | { ok: false; error: string };
