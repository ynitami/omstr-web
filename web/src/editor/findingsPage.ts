import type { EveryCourseReport, FindingDestinationJson } from "../heavy/protocol";
import type { PageView } from "./sidebar";

export function findingsPageView(report: () => EveryCourseReport | null, goTo: (destination: FindingDestinationJson) => void): PageView {
  let shown: EveryCourseReport | null | undefined;
  return (body) => {
    const current = report();
    if (shown === current && body.childElementCount > 0) return;
    shown = current;
    if (!current) {
      const waiting = document.createElement("p");
      waiting.className = "muted";
      waiting.textContent = "検査しています…";
      body.replaceChildren(waiting);
      return;
    }
    if (current.rows.length === 0) {
      const none = document.createElement("p");
      none.textContent = "見つかった所はありません";
      body.replaceChildren(none);
      return;
    }
    const list = document.createElement("ul");
    list.className = "finding-rows";
    list.replaceChildren(
      ...current.rows.map((row) => {
        const item = document.createElement("li");
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.testid = "finding-row";
        button.dataset.target = row.destination.target.kind;
        button.dataset.warning = String(row.warning);
        const kind = document.createElement("span");
        kind.className = row.warning ? "kind warning" : "kind notice";
        kind.textContent = row.warning ? "警告" : "注意";
        const text = document.createElement("span");
        text.textContent = row.text;
        button.append(kind, text);
        button.addEventListener("click", () => goTo(row.destination));
        item.append(button);
        return item;
      }),
    );
    body.replaceChildren(list);
  };
}

export function findingsButtonText(report: EveryCourseReport | null): string {
  if (!report) return "検査";
  const notices = report.maskNotices + report.sheetNotices + report.paperNotices;
  const parts = [report.warnings > 0 ? `警告 ${report.warnings}` : null, notices > 0 ? `注意 ${notices}` : null].filter((part) => part !== null);
  return parts.length === 0 ? "検査" : `検査 ${parts.join("・")}`;
}
