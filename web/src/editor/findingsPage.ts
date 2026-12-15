import { button, infoButton, noticeLine, pageBox } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, FindingRowJson, FindingsJson } from "./wasmTypes";

export const RULE_SET_TOPIC = "rule-set";

export type FindingsActions = {
  goTo(id: number): void;
  switchRuleSet(): void;
  dismissRuleSet(): void;
  ruleSetDismissed(): boolean;
  toggleInfo(topic: string): void;
};

export function shownRuleSetNotice(findings: FindingsJson, dismissed: boolean): FindingsJson["ruleSetNotice"] {
  const notice = findings.ruleSetNotice;
  if (notice === null) return null;
  return notice.canBeDismissed && dismissed ? null : notice;
}

function ruleSetRows(state: EditorStateJson, actions: FindingsActions): HTMLElement {
  const findings = state.findings;
  const notice = shownRuleSetNotice(findings, actions.ruleSetDismissed());
  const version = Object.assign(document.createElement("p"), { textContent: `v${findings.ruleSetVersion} で検査中` });
  version.dataset.testid = "rule-set-version";
  if (notice === null) return pageBox({ testid: "rule-set" }, version);
  if (notice.kind === "missing") return pageBox({ testid: "rule-set" }, noticeLine(notice.text, "warning", "rule-set-notice"));
  const newer = document.createElement("div");
  newer.className = "rule-set-newer";
  newer.append(noticeLine(`新しい v${notice.newerVersion} があります`, "notice", "rule-set-notice"), infoButton(RULE_SET_TOPIC, state.page, (topic) => actions.toggleInfo(topic)));
  const choices = document.createElement("div");
  choices.className = "rule-set-choices";
  choices.append(button(`v${notice.newerVersion} にする`, "rule-set-switch", () => actions.switchRuleSet()), button("閉じる", "rule-set-dismiss", () => actions.dismissRuleSet()));
  return pageBox({ testid: "rule-set" }, version, newer, choices);
}

function groupHeading(text: string, testid: string): HTMLElement {
  const heading = Object.assign(document.createElement("h4"), { className: "finding-group", textContent: text });
  heading.dataset.testid = testid;
  return heading;
}

function findingRow(row: FindingRowJson, actions: FindingsActions): HTMLElement {
  const press = document.createElement("button");
  press.type = "button";
  press.className = "finding-row";
  press.dataset.testid = "finding-row";
  press.dataset.target = row.target;
  press.dataset.warning = String(row.warning);
  const heading = Object.assign(document.createElement("span"), { className: row.warning ? "kind warning" : "kind notice", textContent: row.heading });
  heading.dataset.testid = "finding-heading";
  const courses = Object.assign(document.createElement("span"), { className: "courses muted", textContent: row.courses });
  courses.dataset.testid = "finding-courses";
  press.append(heading, courses);
  if (row.message !== "") {
    const message = Object.assign(document.createElement("span"), { className: "message", textContent: row.message });
    message.dataset.testid = "finding-message";
    press.append(message);
  }
  const label = Object.assign(document.createElement("span"), { className: "destination", textContent: row.label });
  label.dataset.testid = "finding-destination";
  press.append(label);
  press.addEventListener("click", () => actions.goTo(row.id));
  const item = document.createElement("li");
  item.append(press);
  return item;
}

function findingsList(findings: FindingsJson, actions: FindingsActions): HTMLElement {
  if (findings.checking) {
    const waiting = Object.assign(document.createElement("p"), { className: "muted", textContent: "検査しています…" });
    waiting.dataset.testid = "findings-empty";
    return waiting;
  }
  if (findings.rows.length === 0) {
    const none = Object.assign(document.createElement("p"), { className: "muted", textContent: findings.hasCourses ? "指摘はありません" : "コースを足すと検査します" });
    none.dataset.testid = "findings-empty";
    return none;
  }
  const notices = findings.rows.filter((row) => row.notice);
  const rest = findings.rows.filter((row) => !row.notice);
  const grouped = notices.length > 0 && rest.length > 0;
  const list = document.createElement("ul");
  list.className = "finding-rows";
  if (grouped) list.append(groupHeading(`注意 ${notices.length}`, "findings-notice-group"));
  list.append(...notices.map((row) => findingRow(row, actions)));
  if (grouped) list.append(groupHeading(`警告 ${rest.filter((row) => row.warning).length}`, "findings-warning-group"));
  list.append(...rest.map((row) => findingRow(row, actions)));
  return list;
}

export function findingsPageView(actions: FindingsActions): PageView {
  let shown = "";
  return (body, state) => {
    const key = JSON.stringify([state.findings, actions.ruleSetDismissed(), state.page.openInfo, state.page.infoText]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    body.replaceChildren(ruleSetRows(state, actions), pageBox({ testid: "findings-list" }, findingsList(state.findings, actions)));
  };
}

export function ruleSetDot(findings: FindingsJson, dismissed: boolean, testid: string): HTMLElement | null {
  const notice = shownRuleSetNotice(findings, dismissed);
  if (notice === null) return null;
  const dot = document.createElement("span");
  dot.className = notice.kind === "missing" ? "rule-set-dot warning" : "rule-set-dot";
  dot.dataset.testid = testid;
  dot.title = notice.dotLabel;
  dot.setAttribute("aria-label", notice.dotLabel);
  return dot;
}
