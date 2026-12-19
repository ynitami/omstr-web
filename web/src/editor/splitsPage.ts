import { button, formRow, infoButton, muted, pageBox, rowMenu, sectionCaption, type InfoState } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, SplitChoiceJson, SplitPointJson, SplitRangeMarkJson, SplitRangeRowJson, SplitsPageJson } from "./wasmTypes";

export type SplitsActions = {
  openForks(): void;
  setMark(range: number, index: number): void;
  setNumbering(range: number, index: number): void;
  move(range: number, direction: string): void;
  stop(range: number): void;
  openTarget(range: number, index: number): void;
  arrange(): void;
  showSheets(): void;
  toggleInfo(topic: string): void;
};

type RangesPage = Extract<SplitsPageJson, { kind: "ranges" }>;

export function rangeTag(mark: SplitRangeMarkJson): HTMLElement {
  const tag = Object.assign(document.createElement("span"), { className: "split-range-tag", textContent: `分割範囲 ${mark.number}` });
  tag.style.backgroundColor = mark.color;
  return tag;
}

function linkButton(text: string, testid: string, action: () => void): HTMLButtonElement {
  const link = button(text, testid, action);
  link.className = "link";
  return link;
}

function choiceGroup(testid: string, choices: SplitChoiceJson[], choose: (index: number) => void): HTMLElement {
  const group = document.createElement("div");
  group.className = "split-choice";
  group.setAttribute("role", "group");
  choices.forEach((choice, index) => {
    const option = button(choice.title, `${testid}-${index}`, () => {
      if (!choice.selected) choose(index);
    });
    option.setAttribute("aria-pressed", String(choice.selected));
    group.append(option);
  });
  return group;
}

function rangeRow(row: SplitRangeRowJson, unplacedColor: string, actions: SplitsActions): HTMLElement {
  const head = document.createElement("div");
  head.className = "split-range-head";
  head.dataset.testid = `splits-range-${row.mark.number}`;
  head.append(rangeTag(row.mark), Object.assign(document.createElement("span"), { className: "ends", textContent: row.ends }), Object.assign(document.createElement("span"), { className: "length", textContent: row.length }));
  const targets = document.createElement("div");
  targets.className = "split-targets";
  targets.append(Object.assign(document.createElement("span"), { className: "label", textContent: "印刷先" }));
  if (row.targets.length === 0) {
    const unplaced = Object.assign(document.createElement("span"), { className: "unplaced", textContent: "どのシートにも無い" });
    unplaced.style.color = unplacedColor;
    unplaced.dataset.testid = `splits-unplaced-${row.mark.number}`;
    targets.append(unplaced);
  } else {
    targets.append(...row.targets.map((target) => linkButton(`${target.title} ›`, `splits-target-${row.mark.number}-${target.title}`, () => actions.openTarget(row.mark.number, target.index))));
  }
  const divider = document.createElement("hr");
  divider.style.borderColor = row.mark.color;
  const box = document.createElement("div");
  box.className = "split-range";
  box.append(head, targets, divider);
  return box;
}

function rangeSection(page: RangesPage, info: InfoState, actions: SplitsActions): HTMLElement {
  const count = Object.assign(document.createElement("span"), { className: "caption-note", textContent: String(page.ranges.length) });
  const arrange = button(page.arrangeTitle, "splits-arrange", () => actions.arrange());
  arrange.disabled = !page.arrangeEnabled;
  arrange.title = page.arrangeHelp;
  const buttons = document.createElement("div");
  buttons.className = "button-row";
  buttons.append(arrange);
  if (page.toStageFour) buttons.append(linkButton("シートを開く →", "splits-stage-four", () => actions.showSheets()));
  return pageBox(
    { testid: "splits-ranges" },
    sectionCaption("分割範囲", infoButton("splits", info, (topic) => actions.toggleInfo(topic)), count),
    muted(page.summary, "splits-summary"),
    ...page.ranges.map((row) => rangeRow(row, page.unplacedColor, actions)),
    buttons,
  );
}

function pointEditor(point: SplitPointJson, actions: SplitsActions): HTMLElement {
  const menu = rowMenu(
    `splits-point-menu-${point.range}`,
    `${point.title}の操作`,
    point.menu.map((item) => ({ title: item.title, testid: `splits-point-stop-${point.range}`, destructive: item.destructive, enabled: item.enabled, perform: () => actions.stop(point.range) })),
  );
  const marks = document.createElement("div");
  marks.append(choiceGroup(`splits-mark-${point.range}`, point.marks, (index) => actions.setMark(point.range, index)), muted(point.endNote, `splits-end-note-${point.range}`));
  const numberings = document.createElement("div");
  numberings.append(choiceGroup(`splits-numbering-${point.range}`, point.numberings, (index) => actions.setNumbering(point.range, index)), muted(point.numberingNote, `splits-numbering-note-${point.range}`));
  const moves = document.createElement("div");
  moves.className = "button-row";
  moves.append(
    ...point.moves.map((move) => {
      const press = button(move.title, `splits-move-${point.range}-${move.direction}`, () => actions.move(point.range, move.direction));
      press.disabled = !move.enabled;
      press.title = move.help;
      return press;
    }),
  );
  return pageBox({ testid: `splits-point-${point.range}` }, sectionCaption(point.title, menu), formRow("印", marks), formRow("番号", numberings), formRow("場所", moves));
}

export function splitsPageView(actions: SplitsActions): PageView {
  let shown = "";
  return (body: HTMLElement, state: EditorStateJson) => {
    const page = state.splits;
    if (!page) {
      shown = "";
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.openInfo]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    switch (page.kind) {
      case "forked": {
        const reason = Object.assign(document.createElement("p"), { textContent: page.reason });
        reason.dataset.testid = "splits-forked";
        return body.replaceChildren(pageBox({}, reason, linkButton("分岐と周回を開く →", "splits-open-forks", () => actions.openForks())));
      }
      case "empty":
        return body.replaceChildren(
          pageBox({}, muted("コントロールのカードの「ここでコースを分ける」で、コースをいくつかの分割範囲に分けます。分割範囲は段階 4 のシートの窓に入れて刷ります。", "splits-empty")),
        );
      case "ranges":
        return body.replaceChildren(rangeSection(page, info, actions), ...page.points.map((point) => pointEditor(point, actions)));
    }
  };
}
