import { resolve } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import { screensDir } from "./support/environment.ts";
import { committedProject, courseProject, launchWithProject, mapState } from "./support/mapPage.ts";
import { checkedState, openFindingsPage, pressOnMap, relayWithTeams, reopenEditor, UNBUNDLED, VERSION_ONE } from "./support/findingsScenes.ts";

async function relayRuleIds(pane: Page): Promise<string[]> {
  await checkedState(pane);
  const report = await pane.evaluate(() => window.omstrEditorTesting!.report());
  return (report?.lists.every_course ?? []).flatMap((merged) => merged.findings.map((finding) => finding.rule_id)).filter((id) => id.startsWith("relay-") || id === "fork-branch-length");
}

function ruleSetOf(projectJson: string): { id: string; version: number } {
  return (JSON.parse(projectJson) as { event: { ruleSet: { id: string; version: number } } }).event.ruleSet;
}

test.describe("規則セット", () => {
  test("AVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "rule-set-v1", relayWithTeams());
    try {
      expect(await relayRuleIds(pane)).toEqual([]);
      await expect(pane.getByTestId("top-findings-dot")).toHaveAttribute("aria-label", "新しい規則セットがあります");
      await expect(pane.getByTestId("outline-findings-dot")).toHaveAttribute("aria-label", "新しい規則セットがあります");
      await openFindingsPage(pane);
      await expect(pane.getByTestId("rule-set-version")).toHaveText("v1 で検査中");
      await expect(pane.getByTestId("rule-set-notice")).toHaveText("新しい v2 があります");
      await expect(pane.getByTestId("rule-set-switch")).toHaveText("v2 にする");
      await pane.getByTestId("info-rule-set").click();
      await expect(pane.getByTestId("info-note")).toContainText("新しい規則セット omstr.course-checks v2 があります");
      expect(ruleSetOf(await committedProject(pane))).toEqual(VERSION_ONE);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-rule-set-v1.png`) });
    } finally {
      await projects.close();
    }
  });

  test("SwitchingToVersionTwoIsUndoableAndKeptOnReopen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "rule-set-switch", relayWithTeams());
    try {
      expect(await relayRuleIds(pane)).toEqual([]);
      await openFindingsPage(pane);
      const before = (await mapState(pane)).undo.count;
      await pane.getByTestId("rule-set-switch").click();
      const switched = await mapState(pane);
      expect(switched.undo).toMatchObject({ count: before + 1, name: "規則セットを v2 に切り替える" });
      await expect.poll(() => relayRuleIds(pane)).toContain("relay-fairness");
      await expect(pane.getByTestId("rule-set-version")).toHaveText("v2 で検査中");
      await expect(pane.getByTestId("top-findings-dot")).toHaveCount(0);
      await pressOnMap(pane, "ControlOrMeta+z");
      expect(ruleSetOf(await committedProject(pane))).toEqual(VERSION_ONE);
      await expect.poll(() => relayRuleIds(pane)).toEqual([]);
      await pressOnMap(pane, "ControlOrMeta+Shift+z");
      await expect.poll(() => relayRuleIds(pane)).toContain("relay-fairness");
      await reopenEditor(pane, "rule-set-switch");
      expect(ruleSetOf(await committedProject(pane)).version).toBe(2);
      expect(await relayRuleIds(pane)).toContain("relay-fairness");
      await expect(pane.getByTestId("top-findings-dot")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("AProjectNamingAnUnbundledRuleSetSaysSoOnOpen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "rule-set-missing", relayWithTeams(UNBUNDLED));
    try {
      const state = await checkedState(pane);
      expect(state.findings.rows).toEqual([]);
      expect(state.findings.ruleSetNotice).toMatchObject({ kind: "missing", canBeDismissed: false, dotLabel: "規則セットがアプリにありません" });
      await expect(pane.getByTestId("top-findings-dot")).toHaveAttribute("aria-label", "規則セットがアプリにありません");
      await openFindingsPage(pane);
      await expect(pane.getByTestId("rule-set-notice")).toHaveText(state.findings.ruleSetNotice!.text);
      await expect(pane.getByTestId("rule-set-dismiss")).toHaveCount(0);
      await expect(pane.getByTestId("rule-set-switch")).toHaveCount(0);
      await pane.screenshot({ path: resolve(screensDir, `${browserName}-rule-set-missing.png`) });
    } finally {
      await projects.close();
    }
  });

  test("ANewProjectUsesVersionTwoAndHasNoNotice", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "rule-set-new", courseProject("新しい計画"));
    try {
      const state = await checkedState(pane);
      expect(state.findings.ruleSetVersion).toBe(2);
      expect(state.findings.ruleSetNotice).toBeNull();
      await expect(pane.getByTestId("top-findings-dot")).toHaveCount(0);
      await expect(pane.getByTestId("outline-findings-dot")).toHaveCount(0);
      await openFindingsPage(pane);
      await expect(pane.getByTestId("rule-set-version")).toHaveText("v2 で検査中");
      await expect(pane.getByTestId("rule-set-notice")).toHaveCount(0);
    } finally {
      await projects.close();
    }
  });

  test("ClosingTheRuleSetNoticeLeavesTheDocumentAndComesBackOnReopen", async ({ playwright, browserName }) => {
    const { window: projects, pane } = await launchWithProject(playwright, browserName, "rule-set-close", relayWithTeams());
    try {
      await checkedState(pane);
      await openFindingsPage(pane);
      const project = await committedProject(pane);
      const { undo, revision } = await mapState(pane);
      await pane.getByTestId("rule-set-dismiss").click();
      await expect(pane.getByTestId("rule-set-notice")).toHaveCount(0);
      await expect(pane.getByTestId("top-findings-dot")).toHaveCount(0);
      await expect(pane.getByTestId("outline-findings-dot")).toHaveCount(0);
      await expect(pane.getByTestId("rule-set-version")).toHaveText("v1 で検査中");
      expect(await committedProject(pane)).toBe(project);
      expect(await mapState(pane)).toMatchObject({ undo, revision });
      await reopenEditor(pane, "rule-set-close");
      await checkedState(pane);
      await expect(pane.getByTestId("top-findings-dot")).toHaveCount(1);
    } finally {
      await projects.close();
    }
  });
});
