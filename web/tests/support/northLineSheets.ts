import { type Page } from "@playwright/test";
import { drawn, enterStage } from "./mapPage.ts";
import { ocadProject } from "./mapSymbolsPage.ts";
import { openSheetsPage, sheetJson, type SheetSpec } from "./sheetPage.ts";

export type NorthLineScene = { rotations: number[]; otherCourseWindows?: number; otherSheet?: boolean; moreOnFirst?: number[]; omits?: boolean };

function sheets(scene: NorthLineScene): SheetSpec[] {
  const first = [
    ...scene.rotations.map((rotation) => ({ course: "A", rotation })),
    ...Array.from({ length: scene.otherCourseWindows ?? 0 }, () => ({ course: "RA", rotation: 0 })),
    ...(scene.moreOnFirst ?? []).map((rotation) => ({ course: "A", rotation })),
  ];
  const made: SheetSpec[] = [{ id: "sheet-1", name: "シート 1", drawsTitle: false, windows: first.map((window, index) => ({ id: `window-${index + 1}`, course: window.course, at: { x: 50 + index * 60, y: 105 }, rotation: window.rotation })) }];
  if (scene.otherSheet) made.push({ id: "sheet-2", name: "シート 2", drawsTitle: false, windows: [{ id: "window-other", course: "A", at: { x: 100, y: 105 } }] });
  return made;
}

export function northLineSheetProject(scene: NorthLineScene) {
  return ocadProject((event) => {
    (event as unknown as { sheets: unknown[] }).sheets = sheets(scene).map(sheetJson);
    if (scene.omits) for (const course of event.courses) if (course.name === "A") (course as { omitsNorthLines?: boolean }).omitsNorthLines = true;
  });
}

export async function showNorthLineWindow(pane: Page, number: number): Promise<void> {
  await enterStage(pane, 4);
  await openSheetsPage(pane);
  await pane.getByTestId("sheet-row-シート 1").click();
  await drawn(pane);
  await pane.getByTestId(`window-row-${number}`).click();
  await drawn(pane);
}

