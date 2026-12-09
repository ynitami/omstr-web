import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { coursePaint, openCanvasCheck, openScene } from "./support/canvasScenes.ts";

type Shape = { rect: [number, number, number, number]; color: [number, number, number, number] };
type Layer = { opacity: number; blend: "normal" | "multiply"; whitening: "none"; shapes: Shape[] };

const size = 40;
const grey = 128 / 255;
const purple: [number, number, number, number] = [153 / 255, 51 / 255, 204 / 255, 0.5];

async function handMade(page: Page, layers: Layer[]) {
  const drawn = await page.evaluate((request) => window.omstrCanvasCheck.renderHandMade(request), { width: size, height: size, layers });
  const pixels = Buffer.from(drawn.pixels, "base64");
  return { frame: drawn.frame, at: (x: number, y: number) => [...pixels.subarray((y * size + x) * 4, (y * size + x) * 4 + 3)] };
}

function near(actual: number[], expected: number[]) {
  return actual.every((value, index) => Math.abs(value - expected[index]) <= 1);
}

test("NormalAndMultiplyMixPremultipliedSrgbColoursAsComputedByHand", async ({ page }) => {
  await openCanvasCheck(page);
  const picture = await handMade(page, [
    { opacity: 1, blend: "normal", whitening: "none", shapes: [{ rect: [0, 0, size, size], color: [grey, grey, grey, 1] }] },
    { opacity: 1, blend: "normal", whitening: "none", shapes: [{ rect: [0, 0, size / 2, size], color: purple }] },
    { opacity: 1, blend: "multiply", whitening: "none", shapes: [{ rect: [size / 2, 0, size, size], color: purple }] },
    { opacity: 0, blend: "normal", whitening: "none", shapes: [{ rect: [0, 0, size, size], color: [0, 0, 0, 1] }] },
  ]);
  const normal = [153 * 0.5 + 128 * 0.5, 51 * 0.5 + 128 * 0.5, 204 * 0.5 + 128 * 0.5];
  const multiply = [((153 * 0.5) * 128) / 255 + 128 * 0.5, ((51 * 0.5) * 128) / 255 + 128 * 0.5, ((204 * 0.5) * 128) / 255 + 128 * 0.5];
  expect(near(picture.at(10, 20), normal), `normal ${picture.at(10, 20)} ${normal}`).toBe(true);
  expect(near(picture.at(30, 20), multiply), `multiply ${picture.at(30, 20)} ${multiply}`).toBe(true);
  expect(picture.frame).toMatchObject({ layersDrawn: 3, layersSkipped: 1 });
});

test("ALayersOpacityAppliesOnceToTheWholeLayer", async ({ page }) => {
  await openCanvasCheck(page);
  const blue: [number, number, number, number] = [0, 0, 1, 1];
  const picture = await handMade(page, [
    { opacity: 0.4, blend: "normal", whitening: "none", shapes: [{ rect: [0, 0, 25, size], color: blue }, { rect: [15, 0, size, size], color: blue }] },
  ]);
  const alone = picture.at(5, 20);
  const overlapping = picture.at(20, 20);
  expect(near(alone, [255 * 0.6, 255 * 0.6, 255]), `${alone}`).toBe(true);
  expect(overlapping).toEqual(alone);
});

for (const name of ["stage-4", "ocad-insert-course-A"]) {
  test(`DrawingTheSameSceneTwiceGivesTheSamePixels ${name}`, async ({ page }) => {
    await openCanvasCheck(page);
    await openScene(page, resolve(coursePaint, name), { course: "A", overview: false, stage: name === "stage-4" ? 4 : null });
    const request = { centre: { x: 60, y: -60 }, pixelsPerMm: 3, width: 390, height: 390 };
    const first = await page.evaluate((request) => window.omstrCanvasCheck.render(request).then((rendered) => rendered.pixels), request);
    const second = await page.evaluate((request) => window.omstrCanvasCheck.render(request).then((rendered) => rendered.pixels), request);
    expect(first.length).toBeGreaterThan(0);
    expect(second === first).toBe(true);
  });
}

test("TheInsertedPurpleSitsBetweenTheTwoBandsOfTheUnderlay", async ({ page }) => {
  await openCanvasCheck(page);
  const opened = await openScene(page, resolve(coursePaint, "ocad-insert-course-A"), { course: "A", overview: false, stage: null });
  const order = opened.layers.map((layer) => (layer.content.kind === "underlay" ? "underlay" : layer.id));
  expect(order.slice(0, 3)).toEqual(["underlay", "course-lower", "underlay"]);
  expect(order.slice(3).every((entry) => entry.startsWith("course-upper"))).toBe(true);
  const [below, above] = [opened.layers[0].content.positions!, opened.layers[2].content.positions!];
  expect(above[0]).toBe(0);
  expect(below[0]).toBe(above[1]);
  expect(below[1]).toBeGreaterThan(below[0]);
});
