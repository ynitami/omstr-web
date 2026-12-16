import { expect, test, type Page } from "@playwright/test";
import { launchProjects } from "./support/projects.ts";
import { chooseSlot, clickMap, committedProject, COURSE_CONTROLS, drawn, enterStage, importProject, launchWithProject, mapState, openInEditor, pageOf, syntheticEvent, TWO_COURSES, type Point } from "./support/mapPage.ts";

const CONTROL_31 = COURSE_CONTROLS[1].at;
const CONTROL_32 = COURSE_CONTROLS[2].at;
const LEG_31_32 = { x: (CONTROL_31.x + CONTROL_32.x) / 2, y: (CONTROL_31.y + CONTROL_32.y) / 2 };
const CONTROL_33 = { x: 60, y: -40 };
const EMPTY = { x: 5, y: -45 };

function openCourseProject() {
  const controls = [...COURSE_CONTROLS, { id: "control-33", code: "33", at: CONTROL_33 }];
  return syntheticEvent("カードの計画", controls, [...TWO_COURSES, { id: "course-c", name: "C", controls: ["control-s", "control-31", "control-33"] }]);
}

async function openStage(pane: Page, stage: number, course = "course-a"): Promise<void> {
  await enterStage(pane, stage);
  await pane.getByTestId("course-picker").selectOption(course);
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -15 }, 6));
  await drawn(pane);
}

async function courseCodes(pane: Page, course: string): Promise<string[]> {
  const event = (JSON.parse(await committedProject(pane)) as { event: { controls: { id: string; code: string; kind: string }[]; courses: { id: string; elements: { control?: { controlID: string } }[] }[] } }).event;
  const found = event.courses.find((each) => each.id === course)!;
  return found.elements.flatMap((element) => (element.control ? [event.controls.find((control) => control.id === element.control!.controlID)!.code] : []));
}

async function shiftDrag(pane: Page, from: Point, to: Point): Promise<void> {
  const start = await pageOf(pane, from);
  const end = await pageOf(pane, to);
  await pane.mouse.move(start.x, start.y);
  await pane.keyboard.down("Shift");
  await pane.mouse.down();
  await pane.mouse.move(end.x, end.y, { steps: 8 });
  await pane.mouse.up();
  await pane.keyboard.up("Shift");
  await drawn(pane);
}

test.describe("地図のカード", () => {
  test("AControlClickOpensItsCardAndAnEmptyClickClosesIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-open", openCourseProject());
    try {
      await openStage(pane, 2);
      const card = pane.getByTestId("map-card");
      await expect(card).toBeHidden();
      await clickMap(pane, CONTROL_31);
      await expect(card).toBeVisible();
      await expect(card.getByTestId("card-title")).toHaveText("コントロール 31");
      expect((await mapState(pane)).card).toMatchObject({ kind: "selection", subject: "control" });
      await clickMap(pane, EMPTY);
      await expect(card).toBeHidden();
      expect((await mapState(pane)).card).toBeNull();
      await clickMap(pane, CONTROL_32);
      await expect(card.getByTestId("card-title")).toHaveText("コントロール 32");
      await card.getByTestId("card-close").click();
      await drawn(pane);
      await expect(card).toBeHidden();
      expect((await mapState(pane)).card).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("TheCardStaysWhereItIsWhileItsCloseButtonIsHeldSoTheClickLands", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-held-close", openCourseProject());
    try {
      await openStage(pane, 2);
      const card = pane.getByTestId("map-card");
      await clickMap(pane, CONTROL_32);
      await expect(card.getByTestId("card-title")).toHaveText("コントロール 32");
      const close = await card.getByTestId("card-close").boundingBox();
      expect(close).not.toBeNull();
      await pane.mouse.move(close!.x + close!.width / 2, close!.y + close!.height / 2);
      await pane.mouse.down();
      await pane.evaluate(() => {
        const testing = window.omstrEditorTesting!;
        const view = testing.view();
        testing.setViewport({ x: view.centre.x + 30, y: view.centre.y - 20 }, view.pointsPerMm);
      });
      await drawn(pane);
      await drawn(pane);
      expect(await card.getByTestId("card-close").boundingBox()).toEqual(close);
      await pane.mouse.up();
      await expect(card).toBeHidden();
      expect((await mapState(pane)).card).toBeNull();
    } finally {
      await projects.close();
    }
  });

  test("TheCardMakesTheLastControlTheFinishAndPutsAPoolControlIntoTheCourse", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-finish-pool", openCourseProject());
    try {
      await openStage(pane, 2, "course-c");
      const card = pane.getByTestId("map-card");
      await clickMap(pane, CONTROL_31);
      await expect(card.getByTestId("card-make-finish")).toBeDisabled();
      await expect(card.getByTestId("card-make-finish")).toHaveAttribute("title", "コースの最後のコントロールだけをゴールにできます");
      await clickMap(pane, CONTROL_33);
      await expect(card.getByTestId("card-make-finish")).toBeEnabled();
      await card.getByTestId("card-make-finish").click();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("ゴールにする");
      await expect(card.getByTestId("card-title")).toHaveText("ゴール F2");

      await pane.getByTestId("course-picker").selectOption("course-b");
      await drawn(pane);
      await clickMap(pane, CONTROL_31);
      await expect(card.getByTestId("card-title")).toHaveText("コントロール 31（このコースに無い）");
      expect((await mapState(pane)).card).toMatchObject({ subject: "poolControl", canAddToCourse: true, deleteQuestion: "ほかに 2 コースで使っています。消しますか" });
      await card.getByTestId("card-add-to-course").click();
      await drawn(pane);
      expect(await courseCodes(pane, "course-b")).toContain("31");
      await pane.getByTestId("undo").click();
      await drawn(pane);
      expect(await courseCodes(pane, "course-b")).not.toContain("31");
    } finally {
      await projects.close();
    }
  });

  test("AnotherStagesSymbolOpensASmallCardThatMovesToItsStage", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-other-stage", openCourseProject());
    try {
      await openStage(pane, 3);
      const card = pane.getByTestId("map-card");
      await clickMap(pane, CONTROL_31);
      const opened = (await mapState(pane)).card!;
      expect(opened).toMatchObject({ kind: "otherStage", ownerStage: 2 });
      expect(opened.lines.length).toBeGreaterThan(0);
      expect(opened.lines[0]).toContain("段階 2");
      await expect(card.getByTestId("card-line")).toHaveText(opened.lines);
      await expect(card.getByTestId("card-make-finish")).toHaveCount(0);
      await card.getByTestId("card-go-to-stage").click();
      await drawn(pane);
      const moved = await mapState(pane);
      expect(moved.stage).toBe(2);
      expect(moved.page.name).toBe("controls");
      expect(moved.card).toMatchObject({ kind: "selection", subject: "control", title: "コントロール 31" });
      expect(moved.selection).toMatchObject({ kind: "control", code: "31" });
      await expect(card.getByTestId("card-make-finish")).toHaveCount(1);
    } finally {
      await projects.close();
    }
  });

  test("TheLegCardShowsItsLengthAndRoute", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-leg", openCourseProject());
    try {
      await openStage(pane, 2);
      const card = pane.getByTestId("map-card");
      await clickMap(pane, LEG_31_32);
      const opened = (await mapState(pane)).card!;
      expect(opened).toMatchObject({ subject: "leg", title: "レッグ 31→32" });
      const metres = (await mapState(pane)).controls.rows.find((row) => row.code === "32")!.legMetres!;
      await expect(card.getByTestId("card-leg-length-subject")).toHaveText(`長さ ${Math.round(metres)} m`);
      await expect(card.getByTestId("card-leg-clear-gaps")).toBeDisabled();
      await card.getByTestId("card-leg-measure-subject").selectOption("alongPath");
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("測り方を変える");
      await card.getByTestId("card-leg-marked-subject").check();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("マークトルート");
      const legs = (JSON.parse(await committedProject(pane)) as { event: { courses: { id: string; legs: { from: string; to: string; lengthMeasure: string; markedRoute?: unknown }[] }[] } }).event.courses[0].legs;
      expect(legs.find((leg) => leg.from === "control-31" && leg.to === "control-32")).toMatchObject({ lengthMeasure: "alongPath", markedRoute: {} });
      await expect(card.getByTestId("card-leg-marked-subject")).toBeChecked();

      await clickMap(pane, CONTROL_32);
      const previous = card.getByTestId("card-previous-leg");
      await expect(previous).toContainText("前のレッグ 31 → 32");
      await expect(previous.getByTestId("card-leg-measure-previous")).toHaveValue("alongPath");
      await expect(previous.getByTestId("card-leg-straighten")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("ShiftDraggingEnclosesControlsAndTheCardShowsTheCountAndDelete", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "card-group", openCourseProject());
    try {
      await openStage(pane, 2);
      const card = pane.getByTestId("map-card");
      await shiftDrag(pane, { x: 30, y: 10 }, { x: 90, y: -20 });
      expect((await mapState(pane)).group.map((member) => member.kind)).toEqual(["control", "control"]);
      await expect(card.getByTestId("card-title")).toHaveText("2 個を選択");
      await expect(card.locator("button")).toHaveText(["×", "削除"]);
      await card.getByTestId("card-delete-group").click();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("2 個を削除");
      expect(await courseCodes(pane, "course-a")).toEqual(["S1", "F1"]);
      await expect(card).toBeHidden();
    } finally {
      await projects.close();
    }
  });

  test("TheSelfTestOpensAndClosesTheCard", async ({ playwright, browserName }) => {
    const projects = await launchProjects(playwright, browserName, "card-self-test");
    try {
      await importProject(projects.page, "card-self-test", syntheticEvent("自己診断", [], []));
      const pane = await openInEditor(projects.page, 0);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -40 }, 6));
      await drawn(pane);
      await enterStage(pane, 2);
      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 40, y: -20 });
      await clickMap(pane, { x: 70, y: -15 });
      const card = pane.getByTestId("map-card");
      await expect(card).toBeHidden();
      await clickMap(pane, { x: 40, y: -20 });
      await expect(card).toBeVisible();
      await expect(card.getByTestId("card-title")).toHaveText("コントロール 31");
      await clickMap(pane, { x: 95, y: -65 });
      await expect(card).toBeHidden();
      await enterStage(pane, 3);
      await clickMap(pane, { x: 40, y: -20 });
      await expect(card).toBeVisible();
      expect((await mapState(pane)).card?.kind).toBe("otherStage");
      await enterStage(pane, 2);
      await expect(card).toBeHidden();
    } finally {
      await projects.close();
    }
  });
});
