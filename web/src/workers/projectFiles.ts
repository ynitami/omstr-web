import { ArchiveBuilder, ArchiveContents, ProjectFile } from "../pkg/omstr_wasm.js";
import type { AlignedProject, ArchiveRead, HeavyTaskResult, MapBytes, MapScaleChange, SwiftProjectRead } from "../heavy/protocol";
import { projectFileProblemOf, type ProjectFileOutcome } from "../storage/projectFileProblem";
import { parseProjectSummary } from "../storage/projectSummary";

function outcomeOf<T>(work: () => T): ProjectFileOutcome<T> {
  try {
    return { ok: true, value: work() };
  } catch (error) {
    const problem = projectFileProblemOf(error);
    if (problem) return { ok: false, problem };
    throw error;
  }
}

function mapScaleChangeOf(fields: Float64Array | undefined): MapScaleChange | null {
  return fields ? { from: fields[0], to: fields[1] } : null;
}

export function readArchive({ bytes }: { bytes: ArrayBuffer }): HeavyTaskResult<"readArchive"> {
  const output = outcomeOf((): ArchiveRead => {
    const contents = ArchiveContents.read(new Uint8Array(bytes));
    try {
      const maps: MapBytes[] = contents.map_ids().map((id) => ({ id, bytes: contents.take_map(id) ?? new Uint8Array() }));
      return { projectJson: contents.project_json(), summary: parseProjectSummary(contents.summary()), maps, mapScaleChange: mapScaleChangeOf(contents.map_scale_change()) };
    } finally {
      contents.free();
    }
  });
  const transfer = output.ok ? [output.value.projectJson.buffer, ...output.value.maps.map((map) => map.bytes.buffer)] : [];
  return { output, transfer };
}

export function writeArchive({ projectJson, maps }: { projectJson: Uint8Array; maps: MapBytes[] }): HeavyTaskResult<"writeArchive"> {
  const output = outcomeOf(() => {
    const builder = new ArchiveBuilder(projectJson);
    try {
      for (const map of maps) builder.add_map(map.id, map.bytes);
      return builder.finish();
    } finally {
      builder.free();
    }
  });
  return { output, transfer: output.ok ? [output.value.buffer] : [] };
}

export function readSwiftProject({ bytes }: { bytes: ArrayBuffer }): HeavyTaskResult<"readSwiftProject"> {
  const output = outcomeOf((): SwiftProjectRead => {
    const file = ProjectFile.from_project_json(new Uint8Array(bytes));
    try {
      return { projectJson: file.project_json(), summary: parseProjectSummary(file.summary()) };
    } finally {
      file.free();
    }
  });
  return { output, transfer: output.ok ? [output.value.projectJson.buffer] : [] };
}

export function alignMapScale({ projectJson, maps }: { projectJson: Uint8Array; maps: MapBytes[] }): HeavyTaskResult<"alignMapScale"> {
  const output = outcomeOf((): AlignedProject => {
    const file = ProjectFile.from_project_json(projectJson);
    try {
      let mapScaleChange: MapScaleChange | null = null;
      for (const map of maps) mapScaleChange = mapScaleChangeOf(file.align_map_scale(map.id, map.bytes)) ?? mapScaleChange;
      return { projectJson: file.project_json(), mapScaleChange };
    } finally {
      file.free();
    }
  });
  return { output, transfer: output.ok ? [output.value.projectJson.buffer] : [] };
}
