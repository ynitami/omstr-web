import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { committedProject, drawn, enterStage, forkedRelayEvent, launchWithProject, mapState } from "./support/mapPage.ts";
import { chooseCourse, pressOnMap, reopenEditor } from "./support/findingsScenes.ts";

type StoredClass = { id: string; name: string; courseID?: string; relayLegs?: { courseID?: string }[] };
type Stored = { event: { classes: StoredClass[]; teams?: { id: string; classID: string }[]; competitors?: { id: string; classID: string }[] } };

function relayAndSecondRelay() {
  const project = forkedRelayEvent();
  const event = project.event as { classes: StoredClass[] };
  event.classes.push({ id: "relay-2", name: "R2", relayLegs: [{ courseID: "R" }, { courseID: "R" }] });
  return project;
}

async function stored(pane: Page): Promise<Stored> {
  return JSON.parse(await committedProject(pane)) as Stored;
}

async function undoCount(pane: Page): Promise<number> {
  return (await mapState(pane)).undo.count;
}

async function showClasses(pane: Page): Promise<void> {
  await enterStage(pane, 4);
  await pane.getByTestId("outline-page-classes").click();
  await drawn(pane);
  await expect.poll(async () => (await mapState(pane)).page.name).toBe("classes");
}

async function openRows(pane: Page): Promise<string[]> {
  return pane.locator("[data-testid^=class-row-][data-open=true]").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.testid!.replace("class-row-", "")));
}

async function build(pane: Page, count: number): Promise<void> {
  await pane.getByTestId("assignment-count").fill(String(count));
  await pane.getByTestId("assignment-count").dispatchEvent("change");
  await pane.getByTestId("assignment-build").click();
  await drawn(pane);
}

test.describe("クラスと割り当て", () => {
  test("OneClassRowOpensAtATimeWithItsRelayLegsAndItIsTheAssignmentClass", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-open", relayAndSecondRelay());
    try {
      await showClasses(pane);
      expect(await openRows(pane)).toEqual([]);
      await expect(pane.getByTestId("assignment-class")).toHaveValue("");
      await pane.getByTestId("class-open-relay").click();
      await drawn(pane);
      expect(await openRows(pane)).toEqual(["relay"]);
      await expect(pane.getByTestId("assignment-class")).toHaveValue("relay");
      await expect(pane.getByTestId("class-relay-editor")).toHaveCount(1);
      await expect(pane.getByTestId("class-relay-Relay")).toBeChecked();
      await expect(pane.getByTestId("relay-leg-count")).toHaveValue("2");
      await expect(pane.getByTestId("relay-leg-1")).toHaveValue("R");
      await expect(pane.getByTestId("relay-leg-2")).toHaveValue("R");
      await pane.getByTestId("class-open-relay-2").click();
      await drawn(pane);
      expect(await openRows(pane)).toEqual(["relay-2"]);
      await expect(pane.getByTestId("assignment-class")).toHaveValue("relay-2");
      await pane.getByTestId("assignment-class").selectOption("relay");
      await drawn(pane);
      expect(await openRows(pane)).toEqual(["relay"]);
      await pressOnMap(pane, "Escape");
      expect(await openRows(pane)).toEqual(["relay"]);
      await pane.getByTestId("class-open-relay").click();
      await drawn(pane);
      expect(await openRows(pane)).toEqual([]);
      await expect(pane.getByTestId("assignment-class")).toHaveValue("");
    } finally {
      await projects.close();
    }
  });

  test("ATeamIsOneAssignmentRowWithItsLegsJoinedAndItsMenuChangesTheClass", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-team-row", relayAndSecondRelay());
    try {
      await showClasses(pane);
      await pane.getByTestId("class-open-relay").click();
      await drawn(pane);
      await expect(pane.getByTestId("assignment-empty")).toHaveText("割り当てはまだありません");
      await build(pane, 2);
      const texts = await pane.getByTestId("assignment-text").allTextContents();
      expect(texts).toHaveLength(2);
      for (const text of texts) expect(text).toMatch(/^\d+・[^・]+・[^・]+$/);
      await pane.getByTestId("assignment-menu-1").click();
      const items = await pane.getByTestId("assignments-panel").getByRole("menuitem").allTextContents();
      expect(items).toEqual(["クラスを R2 に変える"]);
      const before = await undoCount(pane);
      await pane.getByTestId("assignment-row").first().getByTestId("assignment-move-relay-2").click();
      await drawn(pane);
      expect(await undoCount(pane)).toBe(before + 1);
      expect((await mapState(pane)).undo.name).toBe("チームのクラスを変える");
      await expect(pane.getByTestId("assignment-row")).toHaveCount(1);
      const teams = (await stored(pane)).event.teams ?? [];
      expect(teams.filter((team) => team.classID === "relay-2")).toHaveLength(1);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-classes-team-rows.png`) });
    } finally {
      await projects.close();
    }
  });

  test("TheAssignmentRefusalIsOneLineUnderTheBuildButton", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-refusal", relayAndSecondRelay());
    try {
      await showClasses(pane);
      await pane.getByTestId("class-open-relay").click();
      await drawn(pane);
      await expect(pane.getByTestId("assignment-reasons")).toHaveCount(0);
      await pane.getByTestId("relay-leg-count").selectOption("3");
      await drawn(pane);
      const reasons = pane.getByTestId("assignment-reasons");
      const reason = "分岐 A/B は 1 チームで 3 人が通り、枝が 2 本なので割り切れません";
      await expect(reasons).toHaveText(`作れません: ${reason}`);
      await expect(reasons).toHaveAttribute("title", reason);
      const box = (await reasons.boundingBox())!;
      const button = (await pane.getByTestId("assignment-build").boundingBox())!;
      expect(box.height).toBeLessThan(20);
      expect(box.y).toBeGreaterThanOrEqual(button.y + button.height);
      expect(await reasons.evaluate((element) => element.scrollWidth > element.clientWidth)).toBe(true);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-classes-refusal.png`) });
      await pane.getByTestId("relay-leg-3").selectOption("");
      await drawn(pane);
      await expect(reasons).toHaveText("作れません: 第 3 走のコースが決まっていません");
      await pane.getByTestId("relay-leg-count").selectOption("4");
      await pane.getByTestId("relay-leg-3").selectOption("R");
      await pane.getByTestId("relay-leg-4").selectOption("R");
      await drawn(pane);
      await expect(pane.getByTestId("assignment-reasons")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("ARelayClassGetsLegsAndTeamAssignmentsWithReasonsWhenImpossible", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-relay", forkedRelayEvent());
    try {
      await showClasses(pane);
      await pane.getByTestId("class-new-name").fill("M21");
      await pane.getByTestId("class-new-name").press("Enter");
      await drawn(pane);
      const added = (await stored(pane)).event.classes.find((found) => found.name === "M21")!;
      await pane.getByTestId(`class-open-${added.id}`).click();
      await drawn(pane);
      const before = await undoCount(pane);
      await pane.getByTestId("class-relay-M21").check();
      await drawn(pane);
      expect(await undoCount(pane)).toBe(before + 1);
      expect((await stored(pane)).event.classes.find((found) => found.id === added.id)!.relayLegs).toHaveLength(3);
      const reason = "分岐 A/B は 1 チームで 3 人が通り、枝が 2 本なので割り切れません";
      await expect(pane.getByTestId("assignment-reasons")).toHaveText(`作れません: ${reason}`);
      await build(pane, 3);
      expect(await undoCount(pane)).toBe(before + 1);
      expect((await mapState(pane)).message?.text ?? "").toContain(reason);
      await expect(pane.getByTestId("assignment-empty")).toBeVisible();
      await pane.getByTestId("relay-leg-count").selectOption("2");
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("走数を変える");
      await pane.getByTestId("relay-leg-2").selectOption("");
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("2 走のコースを変える");
      await expect(pane.getByTestId("assignment-reasons")).toHaveText("作れません: 第 2 走のコースが決まっていません");
      await pane.getByTestId("relay-leg-2").selectOption("R");
      await drawn(pane);
      await expect(pane.getByTestId("assignment-reasons")).toHaveCount(0);
      await build(pane, 3);
      expect((await mapState(pane)).undo.name).toBe("チームの割り当てを作る");
      expect(await pane.getByTestId("assignment-text").allTextContents()).toHaveLength(3);
      for (const text of await pane.getByTestId("assignment-text").allTextContents()) expect(text.split("・")).toHaveLength(3);
      await pressOnMap(pane, "ControlOrMeta+z");
      await expect(pane.getByTestId("assignment-empty")).toBeVisible();
    } finally {
      await projects.close();
    }
  });

  test("AMassStartClassAssignsCompetitorsOverTheVariations", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-mass", forkedRelayEvent());
    try {
      await showClasses(pane);
      for (const name of ["H21", "D21"]) {
        await pane.getByTestId("class-new-name").fill(name);
        await pane.getByTestId("class-add").click();
        await drawn(pane);
      }
      const classes = (await stored(pane)).event.classes;
      const h21 = classes.find((found) => found.name === "H21")!;
      const d21 = classes.find((found) => found.name === "D21")!;
      for (const found of [h21, d21]) {
        expect(found.courseID).toBe("R");
        await expect(pane.getByTestId(`class-course-${found.id}`)).toHaveValue("R");
      }
      await pane.getByTestId(`class-open-${h21.id}`).click();
      await drawn(pane);
      await expect(pane.getByTestId("unit-assignment-count")).toHaveText("人");
      await build(pane, 4);
      expect((await mapState(pane)).undo.name).toBe("競技者の割り当てを作る");
      const texts = await pane.getByTestId("assignment-text").allTextContents();
      expect(texts).toHaveLength(4);
      const variations = new Set(texts.map((text) => text.split("・").slice(1).join("・")));
      expect(variations.size).toBe(2);
      await pane.getByTestId("assignment-menu-1").click();
      expect(await pane.getByTestId("assignments-panel").getByRole("menuitem").allTextContents()).toEqual(["クラスを D21 に変える"]);
      await pane.getByTestId("assignment-row").first().getByTestId(`assignment-move-${d21.id}`).click();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("競技者のクラスを変える");
      await expect(pane.getByTestId("assignment-row")).toHaveCount(3);
      expect(((await stored(pane)).event.competitors ?? []).filter((competitor) => competitor.classID === d21.id)).toHaveLength(1);
    } finally {
      await projects.close();
    }
  });

  test("AClassIsAddedRenamedOnCommitGivenACourseAndDeletedWithUndo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "classes-rename", forkedRelayEvent());
    try {
      await showClasses(pane);
      await expect(pane.getByTestId("class-count")).toHaveText("1");
      await expect(pane.getByTestId("class-add")).toHaveAttribute("title", "足したクラスは選んでいるコースに割り当てます");
      await chooseCourse(pane, null);
      await showClasses(pane);
      await expect(pane.getByTestId("class-add")).toHaveAttribute("title", "足したクラスはコースなしになります");
      await pane.getByTestId("class-new-name").fill("W21");
      await pane.getByTestId("class-add").click();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("クラスを足す");
      await expect(pane.getByTestId("class-count")).toHaveText("2");
      const added = (await stored(pane)).event.classes.find((found) => found.name === "W21")!;
      const name = pane.getByTestId(`class-name-${added.id}`);
      const before = await undoCount(pane);
      await name.fill("W21E");
      await name.press("Backspace");
      await name.type("L");
      expect(await undoCount(pane)).toBe(before);
      await name.press("Enter");
      await drawn(pane);
      expect(await undoCount(pane)).toBe(before + 1);
      expect((await mapState(pane)).undo.name).toBe("クラス名を変える");
      await pane.getByTestId(`class-name-${added.id}`).fill("書きかけ");
      await pane.getByTestId("class-new-name").click();
      await drawn(pane);
      await expect(pane.getByTestId(`class-name-${added.id}`)).toHaveValue("W21L");
      expect(await undoCount(pane)).toBe(before + 1);
      await pane.getByTestId(`class-course-${added.id}`).selectOption("R");
      await drawn(pane);
      await reopenEditor(pane, "classes-rename");
      await showClasses(pane);
      await expect(pane.getByTestId(`class-name-${added.id}`)).toHaveValue("W21L");
      await expect(pane.getByTestId(`class-course-${added.id}`)).toHaveValue("R");
      await pane.getByTestId("class-menu-W21L").click();
      await pane.getByTestId(`class-row-${added.id}`).getByTestId("class-delete").click();
      await drawn(pane);
      expect((await mapState(pane)).undo.name).toBe("クラスを消す");
      await expect(pane.getByTestId(`class-row-${added.id}`)).toHaveCount(0);
      await pressOnMap(pane, "ControlOrMeta+z");
      await expect(pane.getByTestId(`class-name-${added.id}`)).toHaveValue("W21L");
    } finally {
      await projects.close();
    }
  });
});
