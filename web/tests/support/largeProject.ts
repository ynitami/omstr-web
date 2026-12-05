import { readFileSync } from "node:fs";
import { sampleProjectPath } from "./projects.ts";

type Json = Record<string, unknown>;

export function largeProjectJson(courseCount: number, controlCount: number): Uint8Array {
  const document = JSON.parse(readFileSync(sampleProjectPath("format-v9"), "utf8")) as { event: Json };
  const event = document.event;
  const controls = event.controls as Json[];
  const start = controls.find((control) => control.kind === "start")!;
  const finish = controls.find((control) => control.kind === "finish")!;
  const template = controls.find((control) => control.kind === "control")!;
  for (let index = 0; index < controlCount; index += 1) {
    controls.push({
      ...template,
      id: `large-control-${index}`,
      code: String(100 + index),
      position: { x: (index % 40) * 7.5, y: -Math.floor(index / 40) * 7.5 },
    });
  }
  const courses = event.courses as Json[];
  const courseTemplate = courses[0];
  const perCourse = 12;
  for (let course = 0; course < courseCount; course += 1) {
    const visited = Array.from({ length: perCourse }, (_, step) => `large-control-${(course * 7 + step * 13) % controlCount}`);
    const ids = [start.id, ...new Set(visited), finish.id] as string[];
    courses.push({
      ...courseTemplate,
      id: `large-course-${course}`,
      name: `L${course}`,
      legs: [],
      symbolHiding: [],
      elements: ids.map((controlID, step) => ({ control: { circleGaps: [], controlID, id: `large-cc-${course}-${step}` } })),
    });
  }
  return new TextEncoder().encode(JSON.stringify(document));
}
