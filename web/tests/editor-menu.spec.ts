import { expect, test, type Page } from "@playwright/test";
import { chooseSlot, clickMap, committedProject, drawn, mapState, enterStage, launchWithProject, pageOf, syntheticEvent, type Point } from "./support/mapPage.ts";

type ShownItem = { title: string; enabled: boolean; checked: boolean; keys: string | null; destructive: boolean };
type CourseJson = { elements: ({ control?: { controlID: string; id: string } } | { fork?: string })[]; legs: { from: string; to: string; markedRoute?: unknown; lengthMeasure: string }[] };
type EventJson = { event: { controls: { id: string; code: string; position: Point }[]; courses: CourseJson[] } };

function eventOf(json: string): EventJson["event"] {
  return (JSON.parse(json) as EventJson).event;
}

function codesOf(json: string): string[] {
  const event = eventOf(json);
  return event.courses[0].elements.flatMap((element) => ("control" in element && element.control ? [event.controls.find((control) => control.id === element.control!.controlID)!.code] : []));
}

function controlIdOf(json: string, code: string): string {
  return eventOf(json).controls.find((control) => control.code === code)!.id;
}

async function emptyEditor(playwright: Parameters<typeof launchWithProject>[0], browserName: string, label: string) {
  return launchWithProject(playwright, browserName, label, syntheticEvent("空の計画", [], []));
}

async function buildCourse(page: Page) {
  await enterStage(page, 2);
  await page.getByTestId("add-course").click();
  await drawn(page);
  await chooseSlot(page, "start");
  await clickMap(page, { x: 10, y: -10 });
  for (const at of [{ x: 40, y: -20 }, { x: 70, y: -15 }, { x: 60, y: -45 }]) {
    await chooseSlot(page, "control");
    await clickMap(page, at);
  }
  await chooseSlot(page, "finish");
  await clickMap(page, { x: 90, y: -60 });
  await chooseSlot(page, "select");
}

async function openMenu(page: Page, point: Point, how: "right" | "control" = "right"): Promise<boolean> {
  await page.evaluate(() => {
    const log: string[] = [];
    (window as unknown as { diagLog: string[] }).diagLog = log;
    const menu = document.querySelector("[data-testid=map-menu]") as HTMLElement;
    for (const type of ["pointerdown", "mousedown", "contextmenu", "pointerup", "mouseup", "click", "auxclick", "pointermove", "pointercancel", "lostpointercapture", "gotpointercapture"]) {
      window.addEventListener(type, (event) => {
        const e = event as MouseEvent;
        log.push(`${type} b=${e.button} bs=${e.buttons} d=${e.detail} ctrl=${e.ctrlKey} t=${(e.target as HTMLElement).dataset?.testid ?? (e.target as HTMLElement).tagName} prevented=${e.defaultPrevented} menuHidden=${menu.hidden}`);
      }, true);
    }
  });
  await clickMap(page, point, how === "right" ? { button: "right" } : { modifiers: ["Control"] });
  const visible = await page.getByTestId("map-menu").isVisible();
  await page.waitForTimeout(300);
  const later = await page.getByTestId("map-menu").isVisible();
  const log = await page.evaluate(() => (window as unknown as { diagLog: string[] }).diagLog);
  console.log(`DIAG openMenu ${JSON.stringify(point)} ${how} visible=${visible} later=${later} state=${JSON.stringify(await mapState(page))}\n${log.join("\n")}`);
  return visible;
}

async function shownItems(page: Page): Promise<ShownItem[]> {
  return page.getByTestId("map-menu-item").evaluateAll((buttons) =>
    buttons.map((button) => ({
      title: button.querySelector(".label")!.textContent,
      enabled: !(button as HTMLButtonElement).disabled,
      checked: button.getAttribute("aria-checked") === "true",
      keys: button.querySelector(".keys")?.textContent ?? null,
      destructive: (button as HTMLElement).dataset.destructive === "true",
    })),
  );
}

async function outline(page: Page): Promise<string[]> {
  return page.getByTestId("map-menu").evaluate((menu) =>
    [...menu.children].flatMap((child) => {
      const line = (button: Element, indent: string) => {
        const item = button as HTMLButtonElement;
        const keys = item.querySelector(".keys")?.textContent;
        return `${indent}${item.getAttribute("aria-checked") === "true" ? "✓" : "・"}${item.querySelector(".label")!.textContent}${keys ? ` ${keys}` : ""}${item.disabled ? "（使えない）" : ""}${item.dataset.destructive === "true" ? "（赤）" : ""}`;
      };
      if (child.classList.contains("title")) return [`見出し ${child.textContent}`];
      if (child.tagName === "HR") return ["区切り"];
      if (child.classList.contains("submenu-title")) return [`入れ子 ${child.textContent}`];
      if (child.classList.contains("submenu")) return [...child.children].map((button) => line(button, "　"));
      return [line(child, "")];
    }),
  );
}

async function choose(page: Page, title: string) {
  const item = page.getByTestId("map-menu-item").filter({ has: page.locator(".label", { hasText: new RegExp(`^${title}$`) }) });
  await expect(item).toBeEnabled();
  await item.click();
  await drawn(page);
}

async function undo(page: Page) {
  await page.keyboard.press("ControlOrMeta+z");
  await drawn(page);
}

test.describe("メニュー", () => {
  test("TheMenuShowsWhatSwiftListedForEachMapMenuCase", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await emptyEditor(playwright, browserName, "map-menu-cases");
    try {
      await buildCourse(pane);
      expect(await openMenu(pane, { x: 70, y: -15 })).toBe(true);
      await expect(pane.getByTestId("map-menu-title")).toHaveText("コントロール 32");
      expect(await outline(pane)).toEqual(["見出し コントロール 32", "・後に新しい分岐", "・周回をつくる…", "区切り", "・複製", "・選択に足す", "・このコースから外す ⌫", "・ここでコースを分ける", "・ゴールにする（使えない）", "・コントロールを消す…（赤）"]);
      expect(await pane.getByTestId("map-menu-item").filter({ hasText: "ゴールにする" }).getAttribute("title")).toBeTruthy();
      const items = await shownItems(pane);
      expect(items.find((item) => item.title === "このコースから外す")?.keys).toBe("⌫");
      expect(items.filter((item) => !item.enabled).map((item) => item.title)).toEqual(["ゴールにする"]);
      await choose(pane, "このコースから外す");
      expect(codesOf(await committedProject(pane))).toEqual(["S1", "31", "33", "F1"]);
      await undo(pane);
      expect(codesOf(await committedProject(pane))).toEqual(["S1", "31", "32", "33", "F1"]);

      expect(await openMenu(pane, { x: 40, y: -20 }, "control")).toBe(true);
      await choose(pane, "後に新しい分岐");
      const forked = eventOf(await committedProject(pane)).courses[0];
      expect("fork" in forked.elements[2]).toBe(true);
      const selected = (await mapState(pane)).selection;
      expect(selected && "code" in selected ? selected.code : null).toBe("31");
      await undo(pane);

      const legMiddle = { x: 55, y: -17.5 };
      expect(await openMenu(pane, legMiddle)).toBe(true);
      expect(await outline(pane)).toEqual(["見出し レッグ 31→32", "・ここに曲げ点を足す", "区切り", "入れ子 測り方", "　✓直線", "　・線に沿う", "・マークトルート", "区切り", "・直線に戻す（使えない）", "・切れ目を消す（使えない）"]);
      await choose(pane, "マークトルート");
      const from = controlIdOf(await committedProject(pane), "31");
      const to = controlIdOf(await committedProject(pane), "32");
      const legOf = async () => eventOf(await committedProject(pane)).courses[0].legs.find((leg) => leg.from === from && leg.to === to);
      expect((await legOf())?.markedRoute).toBeDefined();
      expect(await openMenu(pane, legMiddle)).toBe(true);
      expect((await shownItems(pane)).find((item) => item.title === "マークトルート")?.checked).toBe(true);
      await choose(pane, "線に沿う");
      expect((await legOf())?.lengthMeasure).toBe("alongPath");
    } finally {
      await projects.close();
    }
  });

  test("AddingToTheSelectionFromTheMenuKeepsThePreviousSelection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await emptyEditor(playwright, browserName, "map-menu-group");
    try {
      await buildCourse(pane);
      await clickMap(pane, { x: 40, y: -20 });
      await openMenu(pane, { x: 70, y: -15 });
      await choose(pane, "選択に足す");
      expect((await mapState(pane)).group.map((member) => ("code" in member ? member.code : null))).toEqual(["31", "32"]);
      await openMenu(pane, { x: 70, y: -15 });
      await choose(pane, "選択から外す");
      const state = await mapState(pane);
      expect(state.selection && "code" in state.selection ? state.selection.code : null).toBe("31");
      expect(state.group.length).toBeLessThan(2);

      const before = codesOf(await committedProject(pane));
      await openMenu(pane, { x: 60, y: -45 });
      await choose(pane, "複製");
      const after = await committedProject(pane);
      expect(codesOf(after)).toHaveLength(before.length + 1);
      const copied = (await mapState(pane)).selection;
      expect(copied && "code" in copied ? copied.code : null).toBe("34");
      const copy = eventOf(after).controls.find((control) => control.code === "34")!;
      const pressed = eventOf(after).controls.find((control) => control.code === "33")!;
      expect(copy.position.y).toBeCloseTo(pressed.position.y, 3);
      expect(copy.position.x).toBeGreaterThan(pressed.position.x);
      expect((await mapState(pane)).undo.name).toBe("複製");
      await undo(pane);
      expect(codesOf(await committedProject(pane))).toEqual(before);
    } finally {
      await projects.close();
    }
  });

  test("DeletingAControlFromTheMenuAsksFirst", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await emptyEditor(playwright, browserName, "map-menu-delete");
    try {
      await buildCourse(pane);
      const before = await committedProject(pane);
      await openMenu(pane, { x: 70, y: -15 });
      const deleting = (await shownItems(pane)).find((item) => item.title === "コントロールを消す…");
      expect(deleting?.destructive).toBe(true);
      await choose(pane, "コントロールを消す…");
      await expect(pane.getByTestId("confirm-message")).toHaveText("このコントロールを消しますか");
      await pane.getByTestId("confirm-no").click();
      await drawn(pane);
      expect(await committedProject(pane)).toBe(before);
      await openMenu(pane, { x: 70, y: -15 });
      await choose(pane, "コントロールを消す…");
      await pane.getByTestId("confirm-yes").click();
      await drawn(pane);
      expect(eventOf(await committedProject(pane)).controls.map((control) => control.code)).not.toContain("32");
      await undo(pane);

      await pane.getByTestId("add-course").click();
      await drawn(pane);
      await chooseSlot(pane, "control");
      await clickMap(pane, { x: 70, y: -15 });
      await openMenu(pane, { x: 70, y: -15 });
      await choose(pane, "コントロールを消す…");
      await expect(pane.getByTestId("confirm-message")).toHaveText("ほかに 1 コースで使っています。消しますか");
      await pane.getByTestId("confirm-no").click();
    } finally {
      await projects.close();
    }
  });

  test("NoMenuOpensOnEmptyMapOrOtherStageObjects", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await emptyEditor(playwright, browserName, "map-menu-none");
    try {
      await buildCourse(pane);
      await pane.evaluate(() => {
        document.querySelector("[data-testid=map-canvas]")!.addEventListener("contextmenu", (event) => {
          document.body.dataset.contextPrevented = String(event.defaultPrevented);
        });
      });
      expect(await openMenu(pane, { x: 25, y: -50 })).toBe(false);
      await expect(pane.locator("body")).toHaveAttribute("data-context-prevented", "true");
      await enterStage(pane, 3);
      expect(await openMenu(pane, { x: 40, y: -20 })).toBe(false);
      expect(await openMenu(pane, { x: 40, y: -20 }, "control")).toBe(false);
      const at = await pageOf(pane, { x: 40, y: -20 });
      expect(at.x).toBeGreaterThan(0);
    } finally {
      await projects.close();
    }
  });

  test("EscapeClosesTheMenuAndKeepsTheSelection", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await emptyEditor(playwright, browserName, "map-menu-escape");
    try {
      await buildCourse(pane);
      await clickMap(pane, { x: 40, y: -20 });
      expect(await openMenu(pane, { x: 40, y: -20 })).toBe(true);
      const opened = await mapState(pane);
      await pane.keyboard.press("Escape");
      await drawn(pane);
      await expect(pane.getByTestId("map-menu")).toBeHidden();
      const closed = await mapState(pane);
      expect(closed.escapeStep).toBe(opened.escapeStep);
      expect(closed.selection).toEqual(opened.selection);
      expect(closed.selection).not.toBeNull();
    } finally {
      await projects.close();
    }
  });
});
