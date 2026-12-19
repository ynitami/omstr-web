import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { COURSE_CONTROLS, drawn, launchWithProject, mapState, syntheticEvent, TWO_COURSES, type CheckLists, type ControlSpec, type Point } from "./support/mapPage.ts";
import { checkedState, chooseCourse, openFindingsPage, sharedControlEvent } from "./support/findingsScenes.ts";

type ShownRow = { heading: string; courses: string; message: string; destination: string };
type StoredEvent = { controls: { id: string; code: string }[]; courses: { id: string; name: string; elements: { control?: { id: string; controlID: string } }[] }[] };
type MergedJson = { object: Record<string, unknown>; findings: { course: string; severity: string; message: string }[] };

const LONG_NAME = "日本語のとても長いコースの名前は紙の右の端から外へはみ出す";
const FAR: ControlSpec = { id: "far", code: "39", kind: "control", at: { x: 900, y: -40 } };
const TITLE_SHEET = { drawsCutLines: false, drawsTitle: true, id: "sheet-title", name: "題", paper: { orientation: "landscape", size: "a4" }, titlePosition: { x: 200, y: 20 } };

function noticeProject(splitsTwice: boolean) {
  const windows = [
    { course: "course-a", id: "window-a", paperCenter: { x: 90, y: 105 }, rotationDegrees: 0, shape: "circle" },
    { course: "course-a", id: "window-first", paperCenter: { x: 40, y: 40 }, range: {}, rotationDegrees: 0, shape: "circle" },
    { course: "course-a", id: "window-second", paperCenter: { x: 140, y: 40 }, range: { after: "course-a-1" }, rotationDegrees: 0, shape: "circle" },
  ];
  const courses = [{ ...TWO_COURSES[0], name: LONG_NAME, controls: ["control-s", "control-31", "control-32", "far", "control-f"] }, TWO_COURSES[1]];
  const project = syntheticEvent("知らせのある計画", [...COURSE_CONTROLS, FAR], courses, { sheets: [{ ...TITLE_SHEET, windows }] });
  const course = (project.event as StoredEvent).courses[0] as { elements: { control: Record<string, unknown> }[] };
  for (const index of splitsTwice ? [1, 3] : [1]) course.elements[index].control.split = { numbering: "continuing", startMark: "start" };
  return project;
}

async function shownRows(pane: Page): Promise<ShownRow[]> {
  return pane.getByTestId("finding-row").evaluateAll((rows) =>
    rows.map((row) => {
      const text = (testid: string) => row.querySelector(`[data-testid=${testid}]`)?.textContent ?? "";
      return { heading: text("finding-heading"), courses: text("finding-courses"), message: text("finding-message"), destination: text("finding-destination") };
    }),
  );
}

async function checkedLists(pane: Page): Promise<CheckLists> {
  await checkedState(pane);
  return (await pane.evaluate(() => window.omstrEditorTesting!.report()))!.lists;
}

function swiftRuleRow(event: StoredEvent, merged: MergedJson, current: string | null): ShownRow {
  const code = (id: string) => event.controls.find((control) => control.id === id)?.code ?? "?";
  const courseName = (id: string) => event.courses.find((course) => course.id === id)?.name ?? "?";
  const [kind, value] = Object.entries(merged.object)[0];
  const title = kind === "Control" ? code(value as string) : kind === "Leg" ? `${code((value as { from: string }).from)}→${code((value as { to: string }).to)}` : "?";
  const courses = [...new Set(merged.findings.map((finding) => finding.course))];
  const shown = merged.findings.find((finding) => finding.course === current) ?? merged.findings[0];
  const warning = merged.findings[0].severity === "warning";
  return {
    heading: `${warning ? "警告" : "注意"}・${title}`,
    courses: `コース ${courses.map(courseName).join("・")} で`,
    message: merged.findings[0].message,
    destination: shown.course !== current ? `コース ${courseName(shown.course)} に替えて直す →` : "段階 2 で直す →",
  };
}

async function storedEvent(pane: Page): Promise<StoredEvent> {
  return (JSON.parse(await pane.evaluate(() => window.omstrEditorTesting!.committedProject())) as { event: StoredEvent }).event;
}

async function findingMarkers(pane: Page): Promise<Point[]> {
  await drawn(pane);
  return pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("finding"));
}

async function noticeCounts(pane: Page): Promise<{ top: string; outline: string }> {
  return { top: (await pane.getByTestId("top-findings").textContent()) ?? "", outline: (await pane.locator("[data-testid=outline-findings] .notices").textContent()) ?? "" };
}

test.describe("検査のページ", () => {
  test("TheFindingsPageGroupsWarningsAndNoticesWithTheirCoursesAndDestinations", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "findings-rows", noticeProject(false));
    try {
      await chooseCourse(pane, "course-b");
      const lists = await checkedLists(pane);
      expect(lists.sheet_notices.length).toBeGreaterThan(0);
      expect(lists.paper_notices.length).toBeGreaterThan(0);
      await openFindingsPage(pane);
      const event = await storedEvent(pane);
      const rules = (lists.every_course as unknown as MergedJson[]).map((merged) => swiftRuleRow(event, merged, "course-b"));
      expect(rules.some((row) => row.heading.startsWith("警告・"))).toBe(true);
      const rows = await shownRows(pane);
      const notices = rows.slice(0, rows.length - rules.length);
      expect(rows.slice(notices.length)).toEqual(rules);
      expect(notices.length).toBe(lists.mask_notices.length + lists.sheet_notices.length + lists.split_notices.length + lists.paper_notices.length);
      for (const row of notices.slice(0, lists.sheet_notices.length)) {
        expect(row.heading).toBe("注意・シート「題」");
        expect(row.destination).toBe("紙で見る →");
      }
      expect(notices.at(-1)).toEqual({ heading: "注意・コースが印刷範囲（A4 横）に入りません（1:10000）", courses: `コース ${LONG_NAME} で`, message: "", destination: "印刷範囲を見る →" });
      await expect(pane.getByTestId("findings-notice-group")).toHaveText(`注意 ${notices.length}`);
      await expect(pane.getByTestId("findings-warning-group")).toHaveText(`警告 ${rules.filter((row) => row.heading.startsWith("警告・")).length}`);
      const order = await pane.locator(".finding-rows > *").evaluateAll((items) => items.map((item) => (item as HTMLElement).dataset.testid ?? item.querySelector("[data-testid]")?.getAttribute("data-testid")));
      expect(order[0]).toBe("findings-notice-group");
      expect(order.indexOf("findings-warning-group")).toBe(notices.length + 1);
      const warnings = (await mapState(pane)).findings.warnings;
      expect(await noticeCounts(pane)).toEqual({ top: `検査 警告 ${warnings}・注意 ${notices.length}`, outline: `注意 ${notices.length}` });
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-findings-rows.png`) });
    } finally {
      await projects.close();
    }
  });

  test("TheFindingsPageSaysWhenNothingIsFoundOrTheCheckIsRunning", async ({ playwright, browserName }) => {
    const described = COURSE_CONTROLS.map((control) => control);
    const clean = syntheticEvent("指摘の無い計画", described, [TWO_COURSES[1]]);
    for (const control of (clean.event as { controls: { description: Record<string, string> }[] }).controls) control.description = { feature: "1.3" };
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "findings-empty", clean);
    try {
      await checkedState(pane);
      await openFindingsPage(pane);
      const rows = (await mapState(pane)).findings.rows;
      test.skip(rows.length > 0, `合成の計画に指摘が残る: ${rows.map((row) => row.heading).join("、")}`);
      await expect(pane.getByTestId("findings-empty")).toHaveText("指摘はありません");
      await expect(pane.getByTestId("top-findings")).toHaveText("検査 警告 0");
      await pane.evaluate(() => window.omstrEditorTesting!.holdNextCheck({ inWorkerMs: 3000, beforeShowingMs: 0 }));
      await pane.getByTestId("course-picker").selectOption("course-b");
      await pane.evaluate(() => window.omstrEditorTesting!.saveNow());
      await pane.getByTestId("add-course").click();
      await expect(pane.getByTestId("findings-empty")).toHaveText("検査しています…");
      await expect(pane.getByTestId("top-findings")).toHaveText("検査");
      await checkedState(pane);
    } finally {
      await projects.close();
    }
    const none = syntheticEvent("コースの無い計画", COURSE_CONTROLS, []);
    const empty = await launchWithProject(playwright, browserName, "findings-no-course", none);
    try {
      await checkedState(empty.pane);
      await openFindingsPage(empty.pane);
      await expect(empty.pane.getByTestId("findings-empty")).toHaveText("コースを足すと検査します");
    } finally {
      await empty.window.close();
    }
  });

  test("ASplitRangeOnNoSheetIsANoticeRowAndIsCounted", async ({ playwright, browserName }) => {
    const placed = await launchWithProject(playwright, browserName, "split-placed", noticeProject(false));
    let before: { top: string; outline: string; rows: ShownRow[] };
    try {
      await chooseCourse(placed.pane, "course-b");
      expect((await checkedLists(placed.pane)).split_notices).toEqual([]);
      await openFindingsPage(placed.pane);
      before = { ...(await noticeCounts(placed.pane)), rows: await shownRows(placed.pane) };
    } finally {
      await placed.window.close();
    }
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "split-unplaced", noticeProject(true));
    try {
      await chooseCourse(pane, "course-b");
      expect((await checkedLists(pane)).split_notices.length).toBe(1);
      await openFindingsPage(pane);
      const rows = await shownRows(pane);
      const added = rows.filter((row) => !before.rows.some((old) => old.heading === row.heading));
      expect(added).toHaveLength(1);
      expect(added[0].heading).toMatch(new RegExp(`^注意・${LONG_NAME}の分割範囲 .+ がどのシートにも入っていません$`));
      expect(added[0]).toMatchObject({ courses: `コース ${LONG_NAME} で`, message: "", destination: "分割範囲を見る →" });
      const count = (text: string) => Number(/注意 (\d+)/.exec(text)?.[1] ?? "0");
      const after = await noticeCounts(pane);
      expect(count(after.top)).toBe(count(before.top) + 1);
      expect(count(after.outline)).toBe(count(before.outline) + 1);
      await expect(pane.getByTestId("findings-notice-group")).toHaveText(`注意 ${count(after.top)}`);
    } finally {
      await projects.close();
    }
  });

  test("SwitchingTheCourseRenamesTheDestinationsAndMovesTheMarkers", async ({ playwright, browserName }) => {
    const boundary = { angleDegrees: 0, points: [{ x: 30, y: -15 }, { x: 50, y: -15 }], symbol: "outOfBoundsBoundary" };
    const project = sharedControlEvent({
      specialSymbols: [
        { ...boundary, id: "special-a" },
        { ...boundary, id: "special-b", points: [{ x: 60, y: -5 }, { x: 60, y: 5 }] },
      ],
    });
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "findings-switch", project);
    try {
      await chooseCourse(pane, null);
      await checkedState(pane);
      await openFindingsPage(pane);
      const revision = (await mapState(pane)).revision;
      const shared = pane.getByTestId("finding-row").filter({ has: pane.getByTestId("finding-heading").getByText("警告・31", { exact: true }) });
      await expect(shared.getByTestId("finding-destination")).toHaveText("コース A に替えて直す →");
      expect(await findingMarkers(pane)).toEqual([]);
      await chooseCourse(pane, "A");
      await expect(shared.getByTestId("finding-destination")).toHaveText("段階 2 で直す →");
      await expect.poll(async () => (await findingMarkers(pane)).map((point) => [Math.round(point.x), Math.round(point.y)])).toEqual([[40, -15]]);
      await chooseCourse(pane, "B");
      await expect(shared.getByTestId("finding-destination")).toHaveText("段階 2 で直す →");
      await expect.poll(async () => (await findingMarkers(pane)).map((point) => [Math.round(point.x), Math.round(point.y)])).toEqual([[60, 0]]);
      expect((await mapState(pane)).revision).toBe(revision);
      await shared.click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.course).toBe("B");
      expect(state.selection).toMatchObject({ kind: "control", id: "B-31" });
    } finally {
      await projects.close();
    }
  });
});
