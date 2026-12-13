import { syntheticEvent, type ControlSpec, type Point } from "../support/mapPage.ts";

export const BEND_LEVELS = { few: 2, mid: 20, many: 200 } as const;
export type BendLevel = keyof typeof BEND_LEVELS;

export const LEG_COUNT = 10;
export const LEG_SPAN = 40;
export const WAVE_HEIGHT = 8;
const WAVES_PER_LEG = 3;
export const COURSE_ID = "course-bends";

type LegSegment = { control1: Point; control2: Point; bend?: Point };

export function controlsOfBentCourse(): ControlSpec[] {
  return Array.from({ length: LEG_COUNT + 1 }, (_, index) => ({
    id: `control-${index}`,
    code: index === 0 ? "S1" : index === LEG_COUNT ? "F1" : String(30 + index),
    kind: index === 0 ? "start" : index === LEG_COUNT ? "finish" : "control",
    at: { x: index * LEG_SPAN, y: 0 },
  }));
}

function wavePoint(leg: number, along: number): Point {
  return { x: (leg + along) * LEG_SPAN, y: WAVE_HEIGHT * Math.sin(2 * Math.PI * WAVES_PER_LEG * along) };
}

export function legPoints(leg: number, bends: number): Point[] {
  return Array.from({ length: bends + 2 }, (_, index) => wavePoint(leg, index / (bends + 1)));
}

function smoothSegments(points: Point[]): LegSegment[] {
  const at = (index: number) => points[Math.max(0, Math.min(points.length - 1, index))];
  return points.slice(1).map((end, offset) => {
    const start = at(offset);
    const before = at(offset - 1);
    const after = at(offset + 2);
    const segment: LegSegment = {
      control1: { x: start.x + (end.x - before.x) / 6, y: start.y + (end.y - before.y) / 6 },
      control2: { x: end.x - (after.x - start.x) / 6, y: end.y - (after.y - start.y) / 6 },
    };
    if (offset < points.length - 2) segment.bend = end;
    return segment;
  });
}

export function segmentMiddle(leg: number, bends: number, segment: number): Point {
  const points = legPoints(leg, bends);
  const shape = smoothSegments(points)[segment];
  const start = points[segment];
  const end = points[segment + 1];
  return {
    x: (start.x + 3 * shape.control1.x + 3 * shape.control2.x + end.x) / 8,
    y: (start.y + 3 * shape.control1.y + 3 * shape.control2.y + end.y) / 8,
  };
}

export function bentLegsEvent(level: BendLevel) {
  const bends = BEND_LEVELS[level];
  const controls = controlsOfBentCourse();
  const project = syntheticEvent(`曲げ点の計画 ${level}`, controls, [{ id: COURSE_ID, name: "曲線", controls: controls.map((control) => control.id) }]);
  const course = (project.event as { courses: Record<string, unknown>[] }).courses[0];
  course.legs = Array.from({ length: LEG_COUNT }, (_, leg) => ({
    from: `control-${leg}`,
    to: `control-${leg + 1}`,
    gaps: [],
    id: `leg-${leg}`,
    lengthMeasure: "straight",
    shape: smoothSegments(legPoints(leg, bends)),
  }));
  return project;
}
