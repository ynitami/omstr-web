import { button, infoButton, noticeLine, pageBox, rowMenu, sectionCaption, type RowAction } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, ForkAddChoiceJson, ForksPageJson, ForkTreeBranchJson, ForkTreeItemJson, ForkTreeNodeJson, MapMenuItemJson } from "./wasmTypes";

export type ForksActions = {
  runTreeItem(index: number): void;
  openTreeChip(index: number): void;
  treeChipMenu(index: number): MapMenuItemJson[];
  runTreeChipMenu(chip: number, item: number): void;
  placeIntoBranch(id: string): void;
  placeIntoCourse(): void;
  appendFork(): void;
  insertOtherFork(id: string): void;
  showVariation(index: number | null): void;
  setCourseDisplay(overview: boolean): void;
  toggleInfo(topic: string): void;
};

function treeItemAction(item: ForkTreeItemJson, actions: ForksActions): RowAction {
  return { title: item.title, testid: `tree-item-${item.title}`, destructive: item.destructive, enabled: item.enabled, perform: () => actions.runTreeItem(item.index) };
}

function addChoiceAction(choice: ForkAddChoiceJson, actions: ForksActions): RowAction {
  const id = choice.id;
  return {
    title: choice.title,
    testid: id === null ? "fork-add-at-end" : `fork-add-other-${id}`,
    enabled: choice.enabled,
    perform: () => (id === null ? actions.appendFork() : actions.insertOtherFork(id)),
  };
}

function addMenu(page: ForksPageJson, actions: ForksActions): HTMLElement {
  const menu = rowMenu("structure-add", page.addHelp, [...page.addChoices.map((choice) => addChoiceAction(choice, actions)), ...page.otherForks.map((choice) => addChoiceAction(choice, actions))]);
  const summary = menu.querySelector("summary")!;
  summary.textContent = "＋";
  summary.title = page.addHelp;
  if (page.otherForks.length > 0) {
    const caption = Object.assign(document.createElement("span"), { className: "row-menu-caption muted", textContent: "ほかの分岐を入れる" });
    const items = menu.querySelector(".row-menu-items")!;
    items.insertBefore(caption, items.children[page.addChoices.length] ?? null);
  }
  return menu;
}

type ChipMenuState = { chip: number | null };

function chipMenu(wrap: HTMLElement, chip: number, actions: ForksActions, opened: ChipMenuState): HTMLElement {
  const menu = document.createElement("div");
  menu.className = "row-menu-items tree-chip-menu";
  menu.role = "menu";
  menu.dataset.testid = "tree-chip-menu";
  for (const item of actions.treeChipMenu(chip)) {
    const entry = button(item.title, `tree-chip-item-${item.title}`, () => {
      opened.chip = null;
      menu.remove();
      actions.runTreeChipMenu(chip, item.index);
    });
    entry.role = "menuitem";
    entry.disabled = !item.enabled;
    if (item.help) entry.title = item.help;
    if (item.destructive) entry.dataset.destructive = "true";
    menu.append(entry);
  }
  const close = (event: Event) => {
    if (event instanceof KeyboardEvent ? event.key !== "Escape" : menu.contains(event.target as Node)) return;
    opened.chip = null;
    menu.remove();
    document.removeEventListener("pointerdown", close, true);
    document.removeEventListener("keydown", close, true);
  };
  document.addEventListener("pointerdown", close, true);
  document.addEventListener("keydown", close, true);
  wrap.append(menu);
  return menu;
}

function controlsLine(node: Extract<ForkTreeNodeJson, { kind: "controls" }>, actions: ForksActions, opened: ChipMenuState): HTMLElement {
  const line = document.createElement("div");
  line.className = "tree-controls";
  node.chips.forEach((chip, position) => {
    if (position > 0) line.append(Object.assign(document.createElement("span"), { className: "muted", textContent: "→" }));
    const wrap = document.createElement("span");
    wrap.className = "tree-chip-wrap";
    const press = button(chip.code, `tree-chip-${chip.code}`, () => actions.openTreeChip(chip.index));
    press.className = "tree-chip";
    press.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      for (const shown of document.querySelectorAll(".tree-chip-menu")) shown.remove();
      opened.chip = chip.index;
      chipMenu(wrap, chip.index, actions, opened);
    });
    wrap.append(press);
    if (opened.chip === chip.index) chipMenu(wrap, chip.index, actions, opened);
    line.append(wrap);
  });
  return line;
}

function branchRow(branch: ForkTreeBranchJson, actions: ForksActions, opened: ChipMenuState): HTMLElement {
  const row = document.createElement("div");
  row.className = "tree-branch";
  row.dataset.shown = String(branch.shown);
  const head = document.createElement("div");
  head.className = "tree-branch-head";
  const press = button(branch.title, `tree-branch-${branch.letter}`, () => actions.placeIntoBranch(branch.id));
  press.className = "tree-branch-button";
  press.setAttribute("aria-pressed", String(branch.shown));
  head.append(press);
  if (branch.nodes.length === 0) head.append(Object.assign(document.createElement("span"), { className: "muted", textContent: "（空）" }));
  if (branch.length !== null) head.append(Object.assign(document.createElement("span"), { className: "tree-length muted", textContent: branch.length }));
  if (branch.placement) {
    const mark = Object.assign(document.createElement("span"), { className: "tree-placement", textContent: "置き場所" });
    mark.dataset.testid = `tree-placement-${branch.letter}`;
    head.append(mark);
  }
  if (branch.menu.length > 0) head.append(rowMenu(`tree-branch-menu-${branch.letter}`, `枝 ${branch.letter} の操作`, branch.menu.map((item) => treeItemAction(item, actions))));
  row.append(head, ...treeNodes(branch.nodes, actions, opened));
  return row;
}

function forkBox(node: Extract<ForkTreeNodeJson, { kind: "box" }>, actions: ForksActions, opened: ChipMenuState): HTMLElement {
  const box = document.createElement("div");
  box.className = "tree-box";
  box.dataset.testid = node.focused ? `tree-focused-${node.title}` : `tree-box-${node.title}`;
  box.dataset.focused = String(node.focused);
  box.dataset.repeated = String(node.repeated);
  const head = document.createElement("div");
  head.className = "tree-box-head";
  head.append(Object.assign(document.createElement("span"), { className: "tree-box-title", textContent: node.title }));
  if (node.addBranch !== null) {
    const add = node.addBranch;
    const press = button("＋枝", `tree-add-branch-${node.title}`, () => actions.runTreeItem(add.index));
    press.disabled = !add.enabled;
    press.title = add.title;
    head.append(press);
  }
  if (node.menu.length > 0) head.append(rowMenu(`tree-menu-${node.title}`, `${node.title} の操作`, node.menu.map((item) => treeItemAction(item, actions))));
  box.append(head, ...node.branches.map((branch) => branchRow(branch, actions, opened)));
  return box;
}

function treeNodes(nodes: ForkTreeNodeJson[], actions: ForksActions, opened: ChipMenuState): HTMLElement[] {
  return nodes.map((node) => (node.kind === "controls" ? controlsLine(node, actions, opened) : forkBox(node, actions, opened)));
}

function structurePanel(state: EditorStateJson, page: ForksPageJson, actions: ForksActions, opened: ChipMenuState): HTMLElement {
  const caption = sectionCaption("分岐と周回", infoButton("fork-tree", state.page, (topic) => actions.toggleInfo(topic)), addMenu(page, actions));
  const notices = page.branchLengthNotices.map((text) => noticeLine(`注意 ${text}`, "notice", "structure-branch-length"));
  const placement = document.createElement("div");
  placement.className = "tree-placement-row";
  placement.dataset.testid = "structure-placement";
  const back = button("最後に戻す", "structure-placement-end", () => actions.placeIntoCourse());
  back.title = "置き場所をコースの最後に戻します";
  back.disabled = page.insertingAtEnd;
  placement.append(Object.assign(document.createElement("span"), { textContent: page.insertionTitle }), back);
  const tree = document.createElement("div");
  tree.className = "fork-tree";
  tree.dataset.testid = "fork-tree";
  tree.append(...treeNodes(page.tree, actions, opened));
  return pageBox({ testid: "structure-panel" }, caption, ...notices, placement, tree);
}

function courseDisplayPanel(state: EditorStateJson, page: ForksPageJson, actions: ForksActions): HTMLElement {
  const caption = sectionCaption("画面に描くもの", infoButton("course-display", state.page, (topic) => actions.toggleInfo(topic)));
  const choices = document.createElement("div");
  choices.className = "segmented";
  choices.dataset.testid = "course-display";
  const representative = button(page.representativeTitle, "course-display-variation", () => actions.setCourseDisplay(false));
  representative.setAttribute("aria-pressed", String(!page.overview));
  const overview = button("全体図", "course-display-overview", () => actions.setCourseDisplay(true));
  overview.setAttribute("aria-pressed", String(page.overview));
  choices.append(representative, overview);
  return pageBox({ testid: "course-display-panel" }, caption, choices);
}

function variationsPanel(page: ForksPageJson, actions: ForksActions): HTMLElement {
  const caption = sectionCaption(`バリエーション ${page.variations.length} 通り`);
  const list = document.createElement("div");
  list.className = "variation-rows";
  const overview = button("全体図（すべての枝）", "variation-overview", () => actions.showVariation(null));
  overview.className = "variation-row";
  overview.setAttribute("aria-pressed", String(page.overview));
  list.append(overview);
  for (const variation of page.variations) {
    const row = button("", `variation-row-${variation.index}`, () => actions.showVariation(variation.index));
    row.className = "variation-row";
    row.setAttribute("aria-pressed", String(variation.shown));
    row.append(Object.assign(document.createElement("span"), { textContent: variation.name }), Object.assign(document.createElement("span"), { className: "muted", textContent: variation.length }));
    list.append(row);
  }
  return pageBox({ testid: "variations-panel" }, caption, list);
}

export function forksPageView(actions: ForksActions): PageView {
  let shown = "";
  const opened: ChipMenuState = { chip: null };
  let shownTree = "";
  return (body, state) => {
    const page = state.forks;
    const key = JSON.stringify([page, state.page.panels, state.page.openInfo, state.page.infoText]);
    if (key === shown && body.childElementCount > 0) return;
    const tree = JSON.stringify(page?.tree ?? null);
    if (tree !== shownTree) opened.chip = null;
    shownTree = tree;
    shown = key;
    if (page === null) {
      body.replaceChildren();
      return;
    }
    const panels = state.page.panels;
    const openMenus = new Set([...body.querySelectorAll<HTMLDetailsElement>("details.row-menu[open] > summary")].map((summary) => summary.dataset.testid));
    body.replaceChildren(
      ...(panels.includes("structure") ? [structurePanel(state, page, actions, opened)] : []),
      ...(panels.includes("courseDisplay") ? [courseDisplayPanel(state, page, actions)] : []),
      ...(panels.includes("variations") ? [variationsPanel(page, actions)] : []),
    );
    for (const summary of body.querySelectorAll<HTMLElement>("details.row-menu > summary")) {
      if (openMenus.has(summary.dataset.testid)) (summary.parentElement as HTMLDetailsElement).open = true;
    }
  };
}
