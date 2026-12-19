import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { openPdfCheck } from "./support/coursePdf.ts";
import { testOutDir } from "./support/environment.ts";
import { sheetPdf, sheetSceneList, sheetSceneRecord, swiftSheetPdf, type WindowRecord } from "./support/sheetPdf.ts";

const tracingWouldKeepEveryRasterOnDisk = "off";
test.use({ trace: tracingWouldKeepEveryRasterOnDisk });

const PIXELS_PER_MM_LIKE_SWIFT = 4;
const PIXELS_PER_MM_WHERE_THE_FRAME_LINE_SPANS_TWO_PIXELS = 8;
const flowsDir = resolve(testOutDir, "sheet-pdf-flows");

type Point = [number, number];
type Outline = { kind: "circle"; centre: Point; radius: number } | { kind: "rectangle"; rect: [number, number, number, number] };
type FlowWindow = { outline: Outline; cutLine: Outline; badge: Point; paperCentre: Point; symbolsFit: boolean; range: number | null; frameLineWidth: number };
type Spot = { what: string; at: Point; within: number; shown: boolean };
type TurnedWindowRecord = WindowRecord & { rotationDegrees: number; mapCenter: Point; paperCenter: Point };
type Flow<Facts> = { name: string; paper: Point; windows: FlowWindow[]; facts: Facts };

function flowFile(name: string) {
  const path = resolve(flowsDir, name);
  if (!existsSync(path)) throw new Error(`${path} がありません。先に OMSTR_TEST_OUT を同じにして cargo test -p omstr-pdf --test sheet_pdf_flows を流してください`);
  return readFileSync(path);
}

function flow<Facts>(name: string): Flow<Facts> {
  return JSON.parse(flowFile(`${name}.json`).toString("utf8")) as Flow<Facts>;
}

function circleOf(outline: Outline) {
  if (outline.kind !== "circle") throw new Error(`円の窓ではない: ${JSON.stringify(outline)}`);
  return outline;
}

function rectangleOf(outline: Outline) {
  if (outline.kind !== "rectangle") throw new Error(`四角の窓ではない: ${JSON.stringify(outline)}`);
  return outline.rect;
}

type Colour = { r: number; g: number; b: number };

class PrintedSheet {
  constructor(
    readonly pixelsPerMm: number,
    readonly width: number,
    readonly height: number,
    private readonly data: Uint8Array,
  ) {}

  color([x, y]: Point): Colour {
    const px = Math.min(Math.max(Math.floor(x * this.pixelsPerMm), 0), this.width - 1);
    const py = Math.min(Math.max(Math.floor(y * this.pixelsPerMm), 0), this.height - 1);
    const at = (py * this.width + px) * 4;
    return { r: this.data[at], g: this.data[at + 1], b: this.data[at + 2] };
  }

  points(where: (point: Point) => boolean): Point[] {
    const found: Point[] = [];
    for (let y = 0; y < this.height; y++) {
      for (let x = 0; x < this.width; x++) {
        const point: Point = [(x + 0.5) / this.pixelsPerMm, (y + 0.5) / this.pixelsPerMm];
        if (where(point)) found.push(point);
      }
    }
    return found;
  }

  near(centre: Point, within: number): Point[] {
    return this.points(([x, y]) => Math.abs(x - centre[0]) <= within && Math.abs(y - centre[1]) <= within && Math.hypot(x - centre[0], y - centre[1]) <= within);
  }

  isWhite = (point: Point) => {
    const c = this.color(point);
    return c.r > 245 && c.g > 245 && c.b > 245;
  };

  isPurple = (point: Point) => {
    const c = this.color(point);
    return c.r > 120 && c.b > 120 && c.g < 110;
  };

  isGreen = (point: Point) => {
    const c = this.color(point);
    return c.g > c.r + 60 && c.g > c.b + 60;
  };

  hasPurpleInk = (point: Point) => {
    const c = this.color(point);
    return c.g + 50 < c.r && c.g < 110;
  };

  isDark = (point: Point) => {
    const c = this.color(point);
    return c.r < 90 && c.g < 90 && c.b < 90;
  };

  purpleNear(centre: Point, within: number) {
    return this.near(centre, within).some(this.hasPurpleInk);
  }
}

async function printed(page: Page, name: string, pixelsPerMm = PIXELS_PER_MM_LIKE_SWIFT): Promise<PrintedSheet> {
  const pdf = flowFile(`${name}.pdf`);
  const pages = await page.evaluate((data) => window.omstrPdfCheck.pages(data), pdf.toString("base64"));
  expect(pages.length, name).toBe(1);
  const result = await page.evaluate((request) => window.omstrPdfCheck.raster(request), { pdf: pdf.toString("base64"), page: 1, pixelsPerMm });
  const [width, height] = flow(name).paper;
  expect([result.width, result.height], name).toEqual([Math.round(width * pixelsPerMm), Math.round(height * pixelsPerMm)]);
  return new PrintedSheet(pixelsPerMm, result.width, result.height, new Uint8Array(Buffer.from(result.pixels, "base64")));
}

function distance(a: Point, b: Point) {
  return Math.hypot(a[0] - b[0], a[1] - b[1]);
}

function spotMismatches(sheet: PrintedSheet, spots: Spot[]) {
  return spots.filter((spot) => sheet.purpleNear(spot.at, spot.within) !== spot.shown).map((spot) => `${spot.what} は ${spot.shown ? "紫が無い" : "紫がある"}`);
}

test.describe("シートの PDF", () => {
  test.describe.configure({ timeout: 300_000 });

  test("AnUnturnedCircleCutsTheMapButNotTheCourseInBothPurpleModes", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of ["circle-insert", "circle-multiply"]) {
      const facts = flow<{ tops: Point[] }>(name);
      const [window] = facts.windows;
      const { centre, radius } = circleOf(window.outline);
      const sheet = await printed(page, name);
      const outside = sheet.points((point) => distance(point, centre) > radius + 0.3);
      expect(
        outside.filter((point) => !sheet.isWhite(point)).slice(0, 3),
        name,
      ).toEqual([]);
      const inside = sheet.points((point) => distance(point, centre) < radius - 1);
      expect(inside.filter((point) => !sheet.isWhite(point) && !sheet.isPurple(point)).length, name).toBeGreaterThan(inside.length / 2);
      const finer = await printed(page, name, PIXELS_PER_MM_WHERE_THE_FRAME_LINE_SPANS_TWO_PIXELS);
      const ring = finer.points((point) => Math.abs(distance(point, centre) - (radius - window.frameLineWidth / 2)) < 0.1);
      expect(ring.filter(finer.isDark).length, name).toBeGreaterThan((ring.length * 8) / 10);
      expect(facts.facts.tops.length, name).toBeGreaterThan(0);
      for (const top of facts.facts.tops) expect(sheet.points((point) => distance(point, top) < 0.4).some(sheet.hasPurpleInk), `${name} ${top}`).toBe(true);
    }
  });

  test("AFarSpecialSymbolNeitherGrowsTheWindowNorPrintsOutsideIt", async ({ page }) => {
    await openPdfCheck(page);
    const facts = flow("far-special");
    const plain = flow("circle-insert");
    expect(facts.windows[0].outline).toEqual(plain.windows[0].outline);
    const { centre, radius } = circleOf(facts.windows[0].outline);
    const sheet = await printed(page, "far-special");
    expect(sheet.points((point) => distance(point, centre) > radius + 0.3).filter(sheet.isPurple).slice(0, 3)).toEqual([]);
  });

  test("TheCourseSitsOnTheMapInTurnedFittedAndHandSetWindows", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of ["registration-90-fitted", "registration-90-hand", "registration-135-fitted", "registration-135-hand"]) {
      const { mark } = flow<{ mark: Point }>(name).facts;
      const sheet = await printed(page, name);
      expect(sheet.points((point) => distance(point, mark) < 0.3).some(sheet.isDark), name).toBe(true);
    }
  });

  test("AQuarterTurnPutsTheNorthEastOfTheMapAtTheBottomRight", async ({ page }) => {
    await openPdfCheck(page);
    const quarter = flow<{ mapNorthEast: Point }>("quarter");
    const plain = flow<{ mapNorthEast: Point }>("quarter-plain");
    const [cx, cy] = quarter.windows[0].paperCentre;
    const turned = await printed(page, "quarter");
    expect(turned.isGreen([cx + 22, cy + 33])).toBe(true);
    expect(turned.isGreen([cx + 22, cy - 33])).toBe(false);
    expect(turned.isGreen([cx - 22, cy + 33])).toBe(false);
    const unturned = await printed(page, "quarter-plain");
    expect(unturned.isGreen([cx + 33, cy - 22])).toBe(true);
    expect(quarter.facts.mapNorthEast[0]).toBeCloseTo(cx + 22, 6);
    expect(quarter.facts.mapNorthEast[1]).toBeCloseTo(cy + 33, 6);
    expect(plain.facts.mapNorthEast[0]).toBeCloseTo(cx + 33, 6);
    expect(plain.facts.mapNorthEast[1]).toBeCloseTo(cy - 22, 6);
  });

  test("CourseSymbolsThatNoLongerFitAHandSetWindowPrintOutsideItWithoutTheMap", async ({ page }) => {
    await openPdfCheck(page);
    const facts = flow("overflow");
    expect(facts.windows[0].symbolsFit).toBe(false);
    const { centre, radius } = circleOf(facts.windows[0].outline);
    const sheet = await printed(page, "overflow");
    const outside = sheet.points((point) => distance(point, centre) > radius + 0.5);
    expect(outside.some(sheet.isPurple)).toBe(true);
    expect(outside.filter(sheet.isGreen).slice(0, 3)).toEqual([]);
  });

  test("HidingAndWhiteWorkInsideTheWindow", async ({ page }) => {
    await openPdfCheck(page);
    const [x, y, width, height] = rectangleOf(flow("shown").windows[0].outline);
    const within = (grow: number) => (point: Point) => point[0] > x - grow && point[0] < x + width + grow && point[1] > y - grow && point[1] < y + height + grow;
    const shown = await printed(page, "shown");
    const hidden = await printed(page, "hidden");
    expect(shown.points(within(1)).filter(shown.isGreen).length).toBeGreaterThan(20_000);
    expect(hidden.points(within(1)).filter(hidden.isGreen).length).toBeLessThan(100);
    const whitened = await printed(page, "white");
    const whiter = whitened.points(within(-1)).filter(whitened.isWhite).length;
    const before = shown.points(within(-1)).filter(shown.isWhite).length;
    expect(whiter).toBeGreaterThan(before + 1000);
  });

  test("TitleAndCutLinesPrintOnlyWhenAsked", async ({ page }) => {
    await openPdfCheck(page);
    const bare = await printed(page, "bare");
    const dressed = await printed(page, "dressed");
    const facts = flow("dressed");
    expect(flow("bare").windows[0].outline).toEqual(facts.windows[0].outline);
    const titleArea = ([px, py]: Point) => px > 200 && py < 60;
    expect(bare.points(titleArea).some(bare.isDark)).toBe(false);
    expect(dressed.points(titleArea).some(dressed.isDark)).toBe(true);
    const { centre, radius } = circleOf(facts.windows[0].cutLine);
    const ring = (point: Point) => Math.abs(distance(point, centre) - radius) < 0.15;
    expect(bare.points(ring).some(bare.isDark)).toBe(false);
    expect(dressed.points(ring).filter(dressed.isDark).length).toBeGreaterThan(50);
    const [bx, by] = facts.windows[0].badge;
    expect(dressed.isDark([bx + 2.5, by])).toBe(true);
    expect(bare.isWhite([bx + 2.5, by])).toBe(true);
  });

  test("AWindowOfAForkedCoursePrintsOnlyTheMap", async ({ page }) => {
    await openPdfCheck(page);
    const sheet = await printed(page, "forked");
    expect(sheet.points(() => true).filter(sheet.isPurple).slice(0, 3)).toEqual([]);
    expect(sheet.points(([x, y]) => x > 100 && x < 200 && y > 60 && y < 150).some(sheet.isGreen)).toBe(true);
  });

  test("EachRangeWindowPrintsItsOwnRangeAndNoneOfTheOther", async ({ page }) => {
    await openPdfCheck(page);
    const facts = flow<{ spots: Spot[] }>("ranges");
    expect(facts.windows.map((window) => window.range)).toEqual([1, 2]);
    expect(facts.facts.spots.length).toBe(18);
    const sheet = await printed(page, "ranges");
    expect(spotMismatches(sheet, facts.facts.spots)).toEqual([]);
  });

  test("TheSecondRangeStartsWithTheChosenMarkAtTheSplit", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of ["mark-start", "mark-map-exchange"]) {
      const facts = flow<{ spots: Spot[] }>(name);
      expect(facts.facts.spots.length, name).toBe(1);
      expect(spotMismatches(await printed(page, name), facts.facts.spots), name).toEqual([]);
    }
  });

  test("AQuarterTurnedRangeWindowPutsTheStartMarkOnTheMapMark", async ({ page }) => {
    await openPdfCheck(page);
    for (const name of ["turned-range-fitted", "turned-range-hand"]) {
      const { mark } = flow<{ mark: Point }>(name).facts;
      const sheet = await printed(page, name);
      expect(sheet.points((point) => distance(point, mark) < 0.3).some(sheet.isDark), name).toBe(true);
    }
  });

  test("TheSecondRangeWhitensTheFirstRangesOpeningWhenItsOwnSectionCoversIt", async ({ page }) => {
    await openPdfCheck(page);
    const facts = flow<{ white: Omit<Spot, "shown">[] }>("split-white");
    expect(facts.facts.white.length).toBe(4);
    const sheet = await printed(page, "split-white");
    for (const spot of facts.facts.white) {
      const disc = sheet.points((point) => distance(point, spot.at) < spot.within);
      expect(
        disc.filter((point) => !sheet.isWhite(point)).slice(0, 3),
        spot.what,
      ).toEqual([]);
    }
    const whole = flow<{ spots: Spot[] }>("split-white-whole");
    expect(spotMismatches(await printed(page, "split-white-whole"), whole.facts.spots)).toEqual([]);
  });

  test("ALegOverAnotherRangesControlStaysWholeAndThatControlsCircleStaysRound", async ({ page }) => {
    await openPdfCheck(page);
    const facts = flow<{ leg: Spot[]; ring: Spot[] }>("crossing");
    expect(facts.facts.leg.length).toBeGreaterThan(10);
    expect(facts.facts.ring.length).toBe(36);
    const sheet = await printed(page, "crossing");
    expect(spotMismatches(sheet, facts.facts.leg)).toEqual([]);
    expect(spotMismatches(sheet, facts.facts.ring)).toEqual([]);
  });

  test("TurnedWindowCirclesSitWhereThePaperTheCentreTheAngleAndTheScaleSay", async ({ page }) => {
    await openPdfCheck(page);
    type Project = { event: { mapScale: number; controls: { id: string; position: { x: number; y: number } }[]; courses: { id: string; printScale: number }[] } };
    type DrawnPath = { paint: "fill" | "stroke" | "fillStroke"; points: number; bbox: [number, number, number, number]; lineWidth: number };
    type PathsApi = { omstrPdfCheck: { paths(pdf: string): Promise<DrawnPath[][]> } };
    const circlesOf = async (pdf: Uint8Array) => (await page.evaluate((data) => (window as unknown as PathsApi).omstrPdfCheck.paths(data), Buffer.from(pdf).toString("base64")))[0];
    const scenes = sheetSceneList.scenes.map(sheetSceneRecord).filter((record) => record.output.kind === "sheet" && record.groups.includes("turned-window"));
    const failures: string[] = [];
    let checked = 0;
    for (const record of scenes) {
      const project = JSON.parse(readFileSync(resolve(sheetPdf, record.scene, "project.json"), "utf8")) as Project;
      const paperHeight = record.pages[0].mediaBox[3] / (72 / 25.4);
      const web = await circlesOf(new Uint8Array(flowFile(`turned-${record.scene}.pdf`)));
      const swift = await circlesOf(swiftSheetPdf(record.scene));
      for (const window of (record.windows ?? []) as TurnedWindowRecord[]) {
        const degrees = window.rotationDegrees;
        if (((degrees % 360) + 360) % 360 === 0) continue;
        const [mapX, mapY] = window.mapCenter;
        const [paperX, paperY] = window.paperCenter;
        const course = project.event.courses.find((found) => found.id === window.course);
        if (!course) throw new Error(`${record.scene}: コース ${window.course} が無い`);
        const paperPerMap = project.event.mapScale / course.printScale;
        const radians = (degrees * Math.PI) / 180;
        for (const disc of window.discs) {
          const id = /^control ([^@]+)@/u.exec(disc.owner)?.[1];
          if (!id) continue;
          const control = project.event.controls.find((found) => found.id === id);
          if (!control) throw new Error(`${record.scene}: ${disc.owner}`);
          const dx = control.position.x - mapX;
          const dy = control.position.y - mapY;
          const byHand: Point = [paperX + paperPerMap * (Math.cos(radians) * dx + Math.sin(radians) * dy), paperHeight - paperY + paperPerMap * (-Math.sin(radians) * dx + Math.cos(radians) * dy)];
          const where = `${record.scene} 窓 ${window.number} ${disc.owner}`;
          const nearestCircle = (paths: DrawnPath[]) =>
            paths
              .filter((path) => path.paint !== "fill" && Math.abs(path.bbox[2] - path.bbox[0] - 2 * disc.radius) < 0.1 && Math.abs(path.bbox[3] - path.bbox[1] - 2 * disc.radius) < 0.1)
              .map((path): Point => [(path.bbox[0] + path.bbox[2]) / 2, (path.bbox[1] + path.bbox[3]) / 2])
              .reduce<Point | undefined>((best, centre) => (best === undefined || distance(centre, byHand) < distance(best, byHand) ? centre : best), undefined);
          const swiftRecorded = distance(byHand, disc.centre);
          if (!(swiftRecorded <= 0.05)) failures.push(`${where}: 手で求めた点と Swift の記録 ${swiftRecorded}`);
          const webCircle = nearestCircle(web);
          const inWeb = webCircle ? distance(byHand, webCircle) : Infinity;
          if (!(inWeb <= 0.05)) failures.push(`${where}: 手で求めた点と Web の PDF の円 ${inWeb}`);
          const swiftCircle = nearestCircle(swift);
          const inSwift = swiftCircle ? distance(byHand, swiftCircle) : Infinity;
          if (!(inSwift <= 0.05)) failures.push(`${where}: 手で求めた点と Swift の PDF の円 ${inSwift}`);
          checked++;
        }
      }
    }
    expect(failures).toEqual([]);
    expect(checked).toBeGreaterThanOrEqual(10);
  });
});
