import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { canvasBox, chooseSlot, clickMap, committedProject, drawn, enterStage, forkedRelayEvent, launchWithProject, mapState, mapView, screenOf, syntheticEvent, type Point } from "./support/mapPage.ts";
import { chooseCourse, pressOnMap, relayTreeEvent, reopenEditor } from "./support/findingsScenes.ts";
import type { ForkTreeBranchJson, ForkTreeNodeJson } from "../src/editor/wasmTypes.ts";

type Box = Extract<ForkTreeNodeJson, { kind: "box" }>;
type StoredFork = { id: string; branches: { id: string; elements: { control?: { controlID: string; id: string } }[] }[] };
type StoredCourse = { id: string; elements: Record<string, unknown>[] };
type Stored = { event: { forks: StoredFork[]; courses: StoredCourse[]; controls: { id: string; code: string; position: Point }[] } };

function boxes(nodes: ForkTreeNodeJson[]): Box[] {
  return nodes.flatMap((node) => (node.kind === "box" ? [node, ...node.branches.flatMap((branch) => boxes(branch.nodes))] : []));
}

async function tree(pane: Page): Promise<Box[]> {
  return boxes((await mapState(pane)).forks?.tree ?? []);
}

async function branch(pane: Page, letter: string): Promise<ForkTreeBranchJson> {
  const found = (await tree(pane)).flatMap((box) => box.branches).find((candidate) => candidate.letter === letter);
  expect(found, `枝 ${letter}`).toBeDefined();
  return found!;
}

async function stored(pane: Page): Promise<Stored> {
  return JSON.parse(await committedProject(pane)) as Stored;
}

async function forkOf(pane: Page, id: string): Promise<StoredFork> {
  return (await stored(pane)).event.forks.find((fork) => fork.branches.some((candidate) => candidate.id === id))!;
}

async function documentPart(pane: Page): Promise<string> {
  const { event } = await stored(pane);
  return JSON.stringify({ courses: event.courses, forks: event.forks });
}

async function undoCount(pane: Page): Promise<number> {
  return (await mapState(pane)).undo.count;
}

async function openMenuItem(pane: Page, menu: string, item: string): Promise<void> {
  await pane.getByTestId(menu).click();
  await pane.getByRole("menuitem", { name: item, exact: true }).click();
  await drawn(pane);
}

async function showForks(pane: Page): Promise<void> {
  await pane.getByTestId("outline-page-forks").click();
  await drawn(pane);
  await expect.poll(async () => (await mapState(pane)).page.name).toBe("forks");
}

async function buildForkedCourseByClicking(pane: Page): Promise<void> {
  await enterStage(pane, 2);
  await pane.getByTestId("add-course").click();
  await drawn(pane);
  await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -30 }, 6));
  await drawn(pane);
  await chooseSlot(pane, "start");
  await clickMap(pane, { x: 10, y: -10 });
  await chooseSlot(pane, "control");
  await clickMap(pane, { x: 30, y: -20 });
  await chooseSlot(pane, "finish");
  await clickMap(pane, { x: 90, y: -20 });
  await showForks(pane);
  await openMenuItem(pane, "structure-add", "最後に分岐を入れる");
  await pane.getByTestId("tree-branch-A").click();
  await drawn(pane);
  await chooseSlot(pane, "control");
  await clickMap(pane, { x: 55, y: -5 });
  await clickMap(pane, { x: 70, y: -5 });
  await pane.getByTestId("tree-branch-B").click();
  await drawn(pane);
  await clickMap(pane, { x: 60, y: -40 });
  await pane.getByTestId("structure-placement-end").click();
  await chooseSlot(pane, "select");
}

function emptyEvent() {
  return syntheticEvent("分岐を組む計画", [], []);
}

async function ringAlphas(pane: Page, centre: Point, radius: number): Promise<number[]> {
  await drawn(pane);
  const view = await mapView(pane);
  const box = await canvasBox(pane);
  const ratio = box.backingWidth / box.width;
  const screen = screenOf(view, centre);
  return pane.evaluate(
    ({ x, y, ratio, radius }) => {
      const canvas = document.querySelector<HTMLCanvasElement>("[data-testid=map-overlay]")!;
      const pixels = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
      const alphas: number[] = [];
      for (let step = 0; step < 180; step += 1) {
        const angle = (step * Math.PI) / 90;
        for (const offset of [-1, 0, 1]) {
          const column = Math.round((x + (radius + offset) * Math.cos(angle)) * ratio);
          const row = Math.round((y + (radius + offset) * Math.sin(angle)) * ratio);
          if (column < 0 || row < 0 || column >= canvas.width || row >= canvas.height) continue;
          alphas.push(pixels[(row * canvas.width + column) * 4 + 3] / 255);
        }
      }
      return alphas;
    },
    { x: screen.x, y: screen.y, ratio, radius },
  );
}

async function measuredRadius(pane: Page, centre: Point): Promise<number> {
  await drawn(pane);
  const view = await mapView(pane);
  const box = await canvasBox(pane);
  const screen = screenOf(view, centre);
  const hits = await pane.evaluate(
    ({ x, y, ratio }) => {
      const canvas = document.querySelector<HTMLCanvasElement>("[data-testid=map-overlay]")!;
      const pixels = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
      const found: number[] = [];
      for (let step = 0; step < 180; step += 1) {
        const angle = (step * Math.PI) / 90;
        for (let radius = 2; radius < 60; radius += 0.25) {
          const column = Math.round((x + radius * Math.cos(angle)) * ratio);
          const row = Math.round((y + radius * Math.sin(angle)) * ratio);
          if (column < 0 || row < 0 || column >= canvas.width || row >= canvas.height) break;
          if (pixels[(row * canvas.width + column) * 4 + 3] > 0) {
            found.push(radius);
            break;
          }
        }
      }
      return found.sort((p, q) => p - q);
    },
    { x: screen.x, y: screen.y, ratio: box.backingWidth / box.width },
  );
  expect(hits.length).toBeGreaterThan(10);
  return hits[Math.floor(hits.length / 2)] + 1;
}

test.describe("分岐と周回", () => {
  test("ClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolid", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-clicking", emptyEvent());
    try {
      await buildForkedCourseByClicking(pane);
      const state = await mapState(pane);
      expect(state.forks!.variations).toHaveLength(2);
      const [a, b] = state.forks!.variations;
      await pane.getByTestId(`variation-row-${a.index}`).click();
      await drawn(pane);
      expect((await mapState(pane)).controls.rows).toHaveLength(5);
      await pane.getByTestId(`variation-row-${b.index}`).click();
      await drawn(pane);
      const showingB = await mapState(pane);
      expect(showingB.controls.rows).toHaveLength(4);
      expect(showingB.status.lines.join("\n")).toContain(`選んだバリエーション「${b.name}」`);
      await pane.getByTestId("variation-overview").click();
      await drawn(pane);
      expect((await mapState(pane)).overview).toBe(true);

      await pane.getByTestId(`variation-row-${a.index}`).click();
      await drawn(pane);
      const { event } = await stored(pane);
      const [fork] = event.forks;
      const position = (controlId: string) => event.controls.find((control) => control.id === controlId)!.position;
      const inA = position(fork.branches[0].elements[0].control!.controlID);
      const everyInA = fork.branches[0].elements.map((element) => position(element.control!.controlID));
      const inB = position(fork.branches[1].elements[0].control!.controlID);
      expect(await pane.evaluate(() => window.omstrEditorTesting!.overlayKinds())).toContain("other-branch-circle");
      const radius = await measuredRadius(pane, inB);
      const other = await ringAlphas(pane, inB, radius);
      expect(other.filter((alpha) => alpha > 0).length).toBeGreaterThan(10);
      expect(Math.max(...other)).toBeLessThan(0.75);
      expect(Math.max(...(await ringAlphas(pane, inA, radius)))).toBe(0);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-forks-variation-a.png`) });

      await clickMap(pane, inB);
      await drawn(pane);
      const switched = await mapState(pane);
      expect(switched.forks!.variations.find((row) => row.shown)?.name).toBe(b.name);
      await expect(pane.locator("[data-testid^=tree-placement-]")).toHaveAttribute("data-testid", "tree-placement-B");
      const others = await pane.evaluate(() => window.omstrEditorTesting!.overlayAnchors("other-branch-circle"));
      expect(others.map((point) => [Math.round(point.x), Math.round(point.y)])).toEqual(everyInA.map((point) => [Math.round(point.x), Math.round(point.y)]));
    } finally {
      await projects.close();
    }
  });

  test("EveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-undo", emptyEvent());
    try {
      await buildForkedCourseByClicking(pane);
      const built = await documentPart(pane);
      const box = (await tree(pane))[0];
      const steps: { name: string; run: () => Promise<void> }[] = [
        { name: "枝を足す", run: async () => { await pane.getByTestId(`tree-add-branch-${box.title}`).click(); await drawn(pane); } },
        { name: "C を上へ", run: () => openMenuItem(pane, "tree-branch-menu-C", "↑ 上へ") },
        { name: "C を上へ", run: () => openMenuItem(pane, "tree-branch-menu-C", "↑ 上へ") },
        { name: "先頭の枝を消す", run: () => openMenuItem(pane, "tree-branch-menu-A", "枝を消す") },
      ];
      const versions = [built];
      for (const step of steps) {
        const before = await undoCount(pane);
        await step.run();
        expect(await undoCount(pane), step.name).toBe(before + 1);
        versions.push(await documentPart(pane));
        expect(versions.at(-1), step.name).not.toBe(versions.at(-2));
      }
      const fork = JSON.parse(versions[2]).forks[0] as StoredFork;
      expect(fork.branches).toHaveLength(3);
      for (let index = steps.length; index > 0; index -= 1) {
        await pressOnMap(pane, "ControlOrMeta+z");
        expect(await documentPart(pane), `取り消し ${index}`).toBe(versions[index - 1]);
      }
      for (let index = 1; index <= steps.length; index += 1) {
        await pressOnMap(pane, "ControlOrMeta+Shift+z");
        expect(await documentPart(pane), `やり直し ${index}`).toBe(versions[index]);
      }
      await reopenEditor(pane, "forks-undo");
      expect(await documentPart(pane)).toBe(versions.at(-1));
    } finally {
      await projects.close();
    }
  });

  test("ACyclicEditIsRefusedWithAReasonAndAnEmptyLoopBranchIsNotedAtOnce", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-cyclic", emptyEvent());
    try {
      await buildForkedCourseByClicking(pane);
      await pane.getByTestId("tree-branch-A").click();
      await drawn(pane);
      const before = { document: await documentPart(pane), undo: await undoCount(pane) };
      await pane.getByTestId("structure-add").click();
      const items = pane.locator("[data-testid=structure-add] ~ .row-menu-items [data-testid^=fork-add-other-]");
      await expect(items).toHaveCount(1);
      await items.first().click();
      await drawn(pane);
      expect(await documentPart(pane)).toBe(before.document);
      expect(await undoCount(pane)).toBe(before.undo);
      expect((await mapState(pane)).message?.text ?? "").toContain("自分自身");
      await expect(pane.getByTestId("page-message")).toContainText("自分自身");

      const chip = pane.locator("[data-testid^=tree-chip-]").nth(1);
      await chip.click({ button: "right" });
      await pane.getByRole("menuitem", { name: "周回をつくる…" }).click();
      await drawn(pane);
      expect((await mapState(pane)).message?.text ?? "").toContain("空の枝");
    } finally {
      await projects.close();
    }
  });

  test("DeletingAControlInsideABranchTakesItOutOfThatBranch", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-delete", emptyEvent());
    try {
      await buildForkedCourseByClicking(pane);
      await pane.getByTestId(`variation-row-0`).click();
      await drawn(pane);
      const a = await branch(pane, "A");
      const chips = a.nodes.flatMap((node) => (node.kind === "controls" ? node.chips : []));
      expect(chips).toHaveLength(2);
      await pane.getByTestId(`tree-chip-${chips[0].code}`).click();
      await drawn(pane);
      expect((await mapState(pane)).selection).toMatchObject({ kind: "control" });
      await pressOnMap(pane, "Delete");
      expect((await forkOf(pane, a.id)).branches.find((candidate) => candidate.id === a.id)!.elements).toHaveLength(1);
      await pressOnMap(pane, "ControlOrMeta+z");
      expect((await forkOf(pane, a.id)).branches.find((candidate) => candidate.id === a.id)!.elements).toHaveLength(2);
    } finally {
      await projects.close();
    }
  });

  test("TheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-panels", forkedRelayEvent());
    try {
      await chooseCourse(pane, "R");
      await enterStage(pane, 2);
      await showForks(pane);
      expect((await mapState(pane)).page.panels).toEqual(["structure", "courseDisplay", "variations"]);
      const height = (testid: string) => pane.getByTestId(testid).evaluate((element) => element.getBoundingClientRect().height);
      const structure = await height("structure-panel");
      expect(await height("variations-panel")).toBeGreaterThan(40);
      await pane.getByTestId(`tree-add-branch-${(await tree(pane))[0].title}`).click();
      await drawn(pane);
      expect(await height("structure-panel")).toBeGreaterThan(structure);
      await enterStage(pane, 4);
      await pane.getByTestId("outline-page-classes").click();
      await drawn(pane);
      expect((await mapState(pane)).page.panels).toEqual(["classes", "assignments"]);
      await pane.getByTestId("class-open-relay").click();
      await drawn(pane);
      const legs = await height("class-relay-editor");
      await pane.getByTestId("relay-leg-count").selectOption("4");
      await drawn(pane);
      expect(await height("class-relay-editor")).toBeGreaterThan(legs);
      expect(await height("assignments-panel")).toBeGreaterThan(10);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-forks-panels.png`) });
    } finally {
      await projects.close();
    }
  });

  test("PressingABranchMakesItThePlacementAndTheRepresentative", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-press-branch", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -40 }, 5));
      await expect(pane.getByTestId("course-display-variation")).toHaveText("代表（A）");
      await expect(pane.getByTestId("tree-placement-B")).toHaveCount(0);
      await pane.getByTestId("tree-branch-B").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.forks!.insertionTitle).toBe("枝 B の47 の後");
      await expect(pane.getByTestId("course-display-variation")).toHaveText("代表（B）");
      await expect(pane.locator("[data-testid^=tree-placement-]")).toHaveCount(1);
      await expect(pane.getByTestId("tree-placement-B")).toBeVisible();
      const b = await branch(pane, "B");
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 45, y: -55 });
      expect((await forkOf(pane, b.id)).branches.find((candidate) => candidate.id === b.id)!.elements).toHaveLength(2);
    } finally {
      await projects.close();
    }
  });

  test("PressingAnEmptyBranchMakesItThePlacementSoTheNextControlStartsIt", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-empty-branch", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      await pane.evaluate(() => window.omstrEditorTesting!.setViewport({ x: 50, y: -40 }, 5));
      await pane.getByTestId(`tree-add-branch-${(await tree(pane))[0].title}`).click();
      await drawn(pane);
      const c = await branch(pane, "C");
      expect(c.nodes).toEqual([]);
      await pane.getByTestId("tree-branch-C").click();
      await drawn(pane);
      await expect(pane.locator("[data-testid^=tree-placement-]")).toHaveCount(1);
      await expect(pane.getByTestId("tree-placement-C")).toBeVisible();
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 45, y: -55 });
      expect((await forkOf(pane, c.id)).branches.find((candidate) => candidate.id === c.id)!.elements).toHaveLength(1);
    } finally {
      await projects.close();
    }
  });

  test("EveryButtonAndMenuOfTheOldForkPanelsCanStillBeReached", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-reach", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      const box = (await tree(pane))[0];
      await pane.getByTestId("tree-chip-31").click({ button: "right" });
      const chipMenu = await pane.getByTestId("tree-chip-menu").getByRole("menuitem").allTextContents();
      await pane.keyboard.press("Escape");
      const course = (await stored(pane)).event.controls.find((control) => control.code === "31")!.position;
      await clickMap(pane, course, { button: "right" });
      const mapMenu = await pane.getByTestId("map-menu").getByRole("menuitem").allTextContents();
      await pane.keyboard.press("Escape");
      for (const title of ["後に新しい分岐", "周回をつくる…", "このコースから外す"]) {
        expect(chipMenu, title).toContain(title);
        expect(mapMenu.some((shown) => shown.startsWith(title)), title).toBe(true);
      }
      expect(box.menu.map((item) => item.title)).toEqual(["この分岐を外す"]);
      expect(box.branches[0].menu.map((item) => item.title)).toEqual(expect.arrayContaining(["↑ 上へ", "↓ 下へ", "枝を消す"]));
      for (const testid of [`tree-add-branch-${box.title}`, `tree-menu-${box.title}`, "tree-branch-A", "tree-branch-B", "tree-branch-menu-A", "structure-add", "structure-placement-end", "course-display"]) {
        await expect(pane.getByTestId(testid), testid).toBeVisible();
      }
      const page = (await mapState(pane)).forks!;
      expect(page.addChoices.map((choice) => choice.title)).toEqual(["最後に分岐を入れる"]);
      expect(page.otherForks).toHaveLength(2);

      await pane.getByTestId(`tree-add-branch-${box.title}`).click();
      await drawn(pane);
      expect((await tree(pane))[0].branches).toHaveLength(3);
      const [first, second, third] = (await tree(pane))[0].branches.map((candidate) => candidate.id);
      await openMenuItem(pane, "tree-branch-menu-C", "↑ 上へ");
      expect((await tree(pane))[0].branches.map((candidate) => candidate.id)).toEqual([first, third, second]);
      const moved = (await tree(pane))[0].branches[1];
      await openMenuItem(pane, `tree-branch-menu-${moved.letter}`, "枝を消す");
      expect((await tree(pane))[0].branches).toHaveLength(2);

      await pane.getByTestId("tree-chip-31").click({ button: "right" });
      await pane.getByTestId("tree-chip-menu").getByRole("menuitem", { name: "周回をつくる…" }).click();
      await drawn(pane);
      const loop = (await tree(pane)).find((candidate) => candidate.title.startsWith("周回"));
      expect(loop).toBeDefined();
      await pane.getByTestId(`tree-add-branch-${loop!.title}`).click();
      await drawn(pane);
      const grown = (await tree(pane)).find((candidate) => candidate.title.startsWith("周回"))!;
      expect(grown.branches).toHaveLength(3);
      await openMenuItem(pane, `tree-menu-${grown.title}`, grown.menu[0].title);
      expect((await tree(pane)).some((candidate) => candidate.title.startsWith("周回"))).toBe(false);

      await openMenuItem(pane, `tree-menu-${box.title}`, "この分岐を外す");
      expect(await tree(pane)).toEqual([]);
      await pressOnMap(pane, "ControlOrMeta+z");
      expect(await tree(pane)).toHaveLength(1);

      await pane.getByTestId("tree-branch-A").click();
      await drawn(pane);
      await pane.getByTestId("structure-placement-end").click();
      await drawn(pane);
      expect((await mapState(pane)).forks!.insertingAtEnd).toBe(true);
      await openMenuItem(pane, "structure-add", "最後に分岐を入れる");
      const elements = (await stored(pane)).event.courses.find((candidate) => candidate.id === "relay-1")!.elements;
      expect(elements).toHaveLength(6);
      expect(Object.keys(elements[4])).toEqual(["fork"]);
    } finally {
      await projects.close();
    }
  });

  test("TheBranchMenuMovesAndRemovesBranchesAndThePlusMenuInsertsForks", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-branch-menu", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      const ids = (await tree(pane))[0].branches.map((candidate) => candidate.id);
      await pane.getByTestId("tree-branch-menu-A").click();
      await expect(pane.getByRole("menuitem", { name: "↑ 上へ" })).toBeDisabled();
      await pane.getByRole("menuitem", { name: "↓ 下へ" }).click();
      await drawn(pane);
      expect((await tree(pane))[0].branches.map((candidate) => candidate.id)).toEqual([ids[1], ids[0]]);
      await openMenuItem(pane, "tree-branch-menu-B", "枝を消す");
      expect((await tree(pane))[0].branches.map((candidate) => candidate.id)).toEqual([ids[1]]);
      await pane.getByTestId("structure-add").click();
      await expect(pane.getByTestId("structure-add")).toHaveAttribute("title", "分岐を入れる");
      await expect(pane.locator(".row-menu-caption")).toHaveText("ほかの分岐を入れる");
      await pane.getByRole("menuitem", { name: "最後に分岐を入れる" }).click();
      await drawn(pane);
      expect(await tree(pane)).toHaveLength(2);
    } finally {
      await projects.close();
    }
  });

  test("AForkThatOnlyAnotherCourseHasGoesAfterThePlacement", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-other-course", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      const label = (await tree(pane))[0].title;
      await chooseCourse(pane, "relay-2");
      const otherLabel = (await tree(pane))[0].title;
      await chooseCourse(pane, "relay-1");
      await showForks(pane);
      expect((await mapState(pane)).forks!.otherForks.map((choice) => choice.title)).toEqual([`${label}（リレー 1 走）`, `${otherLabel}（リレー 2 走）`]);
      await pane.getByTestId("tree-chip-31").click();
      await drawn(pane);
      await pane.getByTestId("card-close").click();
      await drawn(pane);
      expect((await mapState(pane)).forks!.insertionTitle).toBe("31 の後");
      await openMenuItem(pane, "structure-add", `${otherLabel}（リレー 2 走）`);
      const elements = () => stored(pane).then(({ event }) => event.courses.find((candidate) => candidate.id === "relay-1")!.elements);
      expect((await elements())[2]).toEqual({ fork: "fork-relay-2" });
      expect((await elements())[3]).toEqual({ fork: "fork-relay-1" });
      await pressOnMap(pane, "ControlOrMeta+z");
      await pane.getByTestId("structure-placement-end").click();
      await drawn(pane);
      await openMenuItem(pane, "structure-add", `${otherLabel}（リレー 2 走）`);
      const after = await elements();
      expect(after.at(-2)).toEqual({ fork: "fork-relay-2" });
      expect((after.at(-1) as { control: { controlID: string } }).control.controlID).toBe("control-F1");
    } finally {
      await projects.close();
    }
  });

  test("TheBranchLengthNoticeIsShownUnderTheTree", async ({ playwright, browserName }) => {
    const project = relayTreeEvent();
    const controls = (project.event as { controls: { id: string; position: Point }[] }).controls;
    controls.find((control) => control.id === "control-62")!.position = { x: 70, y: -400 };
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-length", project);
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await expect.poll(async () => (await mapState(pane)).findings.checking).toBe(false);
      await showForks(pane);
      const label = (await tree(pane))[0].title;
      const notices = pane.getByTestId("structure-branch-length");
      await expect(notices).toHaveCount(1);
      await expect(notices).toHaveText(new RegExp(`^注意 ${label} の枝の長さが違います`));
      await chooseCourse(pane, "relay-2");
      const otherLabel = (await tree(pane))[0].title;
      await expect(pane.getByTestId("structure-branch-length")).toHaveCount(1);
      await expect(pane.getByTestId("structure-branch-length")).toHaveText(new RegExp(`^注意 ${otherLabel} の枝の長さが違います`));
      await chooseCourse(pane, "relay-1");
      await expect(pane.getByTestId("structure-branch-length")).toHaveCount(1);
      await expect(pane.getByTestId("structure-branch-length")).not.toContainText(otherLabel);
    } finally {
      await projects.close();
    }
  });

  test("TheCourseDisplaySwitchesBetweenTheOverviewAndAVariation", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-display", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      await expect(pane.getByTestId("course-display-variation")).toHaveAttribute("aria-pressed", "true");
      await pane.getByTestId("course-display-overview").click();
      await drawn(pane);
      expect((await mapState(pane)).overview).toBe(true);
      await expect(pane.getByTestId("course-display-overview")).toHaveAttribute("aria-pressed", "true");
      await expect(pane.getByTestId("variation-overview")).toHaveAttribute("aria-pressed", "true");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-forks-overview.png`) });
      await pane.getByTestId("info-course-display").click();
      await expect(pane.getByTestId("info-note")).toContainText("全体図は PDF と同じ見え方です");
      await pane.getByTestId("course-display-variation").click();
      await drawn(pane);
      expect((await mapState(pane)).overview).toBe(false);
      await pane.getByTestId("variation-row-1").click();
      await drawn(pane);
      expect((await mapState(pane)).forks!.variations[1].shown).toBe(true);
    } finally {
      await projects.close();
    }
  });

  test("ATreeControlOpensItsCardAndItsMenuOffersTheMapCommands", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "forks-tree-card", relayTreeEvent());
    try {
      await chooseCourse(pane, "relay-1");
      await enterStage(pane, 2);
      await showForks(pane);
      await pane.getByTestId("tree-chip-47").click();
      await drawn(pane);
      const state = await mapState(pane);
      expect(state.selection).toMatchObject({ kind: "control", code: "47" });
      expect(state.card).not.toBeNull();
      expect(state.forks!.variations.find((row) => row.shown)).toBeDefined();
      expect((await branch(pane, "B")).shown).toBe(true);
      await pane.getByTestId("tree-chip-47").click({ button: "right" });
      const items = await pane.getByTestId("tree-chip-menu").getByRole("menuitem").allTextContents();
      expect(items.length).toBeGreaterThan(0);
      expect(items).toContain("このコースから外す");
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-forks-tree-menu.png`) });
      await pane.getByTestId("tree-chip-menu").getByRole("menuitem", { name: "このコースから外す" }).click();
      await drawn(pane);
      const b = await branch(pane, "B");
      expect(b.nodes).toEqual([]);
    } finally {
      await projects.close();
    }
  });
});

