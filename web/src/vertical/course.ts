export type MapPoint = { x: number; y: number };

export type PrototypeCourse = {
  format: "omstr-v-prototype";
  mapName: string;
  mapByteLength: number;
  controls: { order: number; x: number; y: number }[];
};

export const EXPORT_SUFFIX = ".v-prototype.json";

export function legCount(controls: readonly MapPoint[]): number {
  return Math.max(0, controls.length - 1);
}

export function courseFor(mapName: string, mapByteLength: number, controls: readonly MapPoint[]): PrototypeCourse {
  return {
    format: "omstr-v-prototype",
    mapName,
    mapByteLength,
    controls: controls.map(({ x, y }, index) => ({ order: index + 1, x, y })),
  };
}

export function controlsOf(course: PrototypeCourse): MapPoint[] {
  return [...course.controls].sort((a, b) => a.order - b.order).map(({ x, y }) => ({ x, y }));
}

export function parseCourse(text: string): PrototypeCourse {
  const value = JSON.parse(text) as Partial<PrototypeCourse>;
  if (value.format !== "omstr-v-prototype" || typeof value.mapName !== "string" || !Array.isArray(value.controls)) {
    throw new Error("試作のコースの形ではありません");
  }
  return value as PrototypeCourse;
}

export function exportFileName(mapName: string): string {
  return `${mapName.replace(/\.ocd$/i, "")}${EXPORT_SUFFIX}`;
}
