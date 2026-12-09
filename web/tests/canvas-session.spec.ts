import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { coursePaint, openCanvasCheck, sceneInput } from "./support/canvasScenes.ts";

type SavedEvent = { event: { controls: { id: string }[]; courses: { elements: { control?: { id: string } }[] }[] } };

async function openAndAddAControl(page: Page, project: string, files: Record<string, string>, at: { x: number; y: number }) {
  await page.evaluate((request) => window.omstrCanvasCheck.open(request), { project, files, course: "A", overview: false, stage: 2, randomIds: true });
  await page.evaluate(() => window.omstrCanvasCheck.useAddTool("control"));
  await page.evaluate((at) => window.omstrCanvasCheck.pressAtMap(at, 4 / 3, "click"), at);
  return page.evaluate(() => window.omstrCanvasCheck.project());
}

function ids(project: string) {
  const saved = JSON.parse(Buffer.from(project, "base64").toString("utf8")) as SavedEvent;
  const controls = saved.event.controls.map((control) => control.id);
  const placed = saved.event.courses.flatMap((course) => course.elements.flatMap((element) => (element.control ? [element.control.id] : [])));
  return { controls, placed };
}

test("ReopeningASavedDocumentNeverReusesTheIdsOfWhatWasAddedBefore", async ({ page }) => {
  await openCanvasCheck(page);
  const input = sceneInput(resolve(coursePaint, "image-course-A"));
  const before = ids(input.project);
  const first = await openAndAddAControl(page, input.project, input.files, { x: 20, y: -100 });
  const second = await openAndAddAControl(page, first, input.files, { x: 100, y: -100 });
  const once = ids(first);
  const twice = ids(second);
  expect(once.controls.length).toBe(before.controls.length + 1);
  expect(twice.controls.length).toBe(before.controls.length + 2);
  expect(twice.placed.length).toBe(before.placed.length + 2);
  expect(new Set(twice.controls).size).toBe(twice.controls.length);
  expect(new Set(twice.placed).size).toBe(twice.placed.length);
});
