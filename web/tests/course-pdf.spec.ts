import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { testOutDir } from "./support/environment.ts";
import { frameOnPaper, framePixels, isA5, judgeWithin, openPdfCheck, paperRectToPixels, rasterize, sceneList, sceneRecord, swiftPdf, swiftPng, cropped } from "./support/coursePdf.ts";
import { summary } from "./support/pixelJudge.ts";

const outDir = resolve(testOutDir, "course-pdf");

test.describe("コース地図の PDF", () => {
  test.describe.configure({ timeout: 600_000 });

  test("SwiftPdfRasterizedByPdfJsIsMeasuredAgainstCoreGraphics", async ({ page }) => {
    await openPdfCheck(page);
    const rows: unknown[] = [];
    for (const name of sceneList.scenes) {
      const record = sceneRecord(name);
      const pdf = swiftPdf(name);
      for (const [index, pageRecord] of record.pages.entries()) {
        const core = swiftPng(name, pageRecord);
        const pdfjs = await rasterize(page, pdf, index + 1);
        expect([pdfjs.width, pdfjs.height], `${name} ${index + 1}`).toEqual([core.width, core.height]);
        const area = paperRectToPixels(pageRecord.printAreaOnPaper, pageRecord.paperSize[1]);
        const judgement = judgeWithin(core, pdfjs, area, []);
        const a5 = isA5(record) ? frameOnPaper(record, pageRecord) : null;
        rows.push({ scene: name, page: index + 1, ...summary(judgement), counted: judgement.counted, a5: a5 !== null });
        if (a5) {
          const shifted = await rasterize(page, pdf, index + 1, a5);
          const inFrame = cropped(pdfjs, framePixels(a5, pageRecord.paperSize[1]));
          expect([shifted.width, shifted.height]).toEqual([inFrame.width, inFrame.height]);
        }
      }
    }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(resolve(outDir, "core-graphics-against-pdfjs.json"), `${JSON.stringify(rows, null, 2)}\n`);
  });
});
