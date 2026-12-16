import { button, checkbox, formRow, infoButton, muted, noticeLine, pageBox, rowMenu, sectionCaption, type RowAction } from "./pageForm";
import type { PageView } from "./sidebar";
import type { EditorStateJson, HidingCheckJson, MapSymbolsPageJson, SymbolGroupJson, SymbolHidingTreeJson, SymbolRowJson, SymbolTreeOutcomeJson } from "./wasmTypes";

export type TreeQuery = { search: string; showsUnused: boolean; opened: string[] };
export type TreeCursor = { item: string | null; column: string };

export type MapSymbolsActions = {
  page(query: TreeQuery): MapSymbolsPageJson | null;
  chooseUnderlay(id: string): void;
  setHidden(code: string, column: string, query: TreeQuery): void;
  toggleGroup(key: string, column: string, query: TreeQuery): void;
  keepOnly(key: string, column: string): void;
  key(key: string, cursor: TreeCursor, query: TreeQuery): SymbolTreeOutcomeJson | undefined;
  copy(targets: string[]): void;
  clear(): void;
  setCircles(on: boolean): void;
  stopDrawingHidden(): void;
  openWhite(): void;
  toggleInfo(topic: string): void;
};

export type MapSymbolsPageControl = { view: PageView; focusSearch(): boolean };

const TREE_KEYS: Record<string, string> = { ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right", " ": "space" };

function swatch(row: SymbolRowJson): HTMLElement {
  const mark = document.createElement("span");
  mark.className = `symbol-swatch ${row.shape}`;
  mark.setAttribute("aria-hidden", "true");
  const color = row.color ?? "currentColor";
  if (row.shape === "text") {
    mark.textContent = "A";
    mark.style.color = color;
  } else mark.style.background = color;
  return mark;
}

function checkBox(check: HidingCheckJson, testid: string, cursor: boolean, press: () => void): HTMLButtonElement {
  const box = document.createElement("button");
  box.type = "button";
  box.className = `hiding-check ${check.look}${check.faded ? " faded" : ""}${cursor ? " cursor" : ""}`;
  box.dataset.testid = testid;
  box.dataset.look = check.look;
  box.disabled = !check.enabled;
  box.setAttribute("aria-label", check.label);
  box.addEventListener("click", press);
  return box;
}

export function mapSymbolsPageView(actions: MapSymbolsActions): MapSymbolsPageControl {
  const query: TreeQuery = { search: "", showsUnused: false, opened: [] };
  let cursor: TreeCursor = { item: null, column: "everywhere" };
  let treeFocused = false;
  let copying: string[] | null = null;
  let shown = "";
  let searchField: HTMLInputElement | null = null;
  let lastBody: HTMLElement | null = null;
  let lastState: EditorStateJson | null = null;
  let rendered: Element | null = null;

  const snapshot = (): TreeQuery => ({ search: query.search, showsUnused: query.showsUnused, opened: [...query.opened] });
  const rerender = () => {
    if (lastBody && lastState) render(lastBody, lastState, true);
  };
  const focusTree = (item: string, column?: string) => {
    cursor = { item, column: column ?? cursor.column };
    treeFocused = true;
  };
  const toggleOpen = (group: SymbolGroupJson) => {
    query.opened = query.opened.includes(group.key) ? query.opened.filter((key) => key !== group.key) : [...query.opened, group.key];
  };

  const groupRow = (group: SymbolGroupJson): HTMLElement => {
    const item = `group:${group.key}`;
    const line = document.createElement("div");
    line.className = cursor.item === item && treeFocused ? "symbol-group cursor" : "symbol-group";
    line.dataset.testid = `symbol-group-${group.title}`;
    const opener = button(group.open ? "▾" : "▸", `open-group-${group.title}`, () => {
      toggleOpen(group);
      focusTree(item);
      rerender();
    });
    opener.className = "tree-opener";
    opener.setAttribute("aria-label", group.open ? "閉じる" : "開く");
    const checks = group.checks.map((check) =>
      checkBox(check, `hide-${check.column}-group-${group.title}`, treeFocused && cursor.item === item && cursor.column === check.column, () => {
        focusTree(item, check.column);
        actions.toggleGroup(group.key, check.column, snapshot());
      }),
    );
    const title = button("", `symbol-group-title-${group.title}`, () => {
      toggleOpen(group);
      focusTree(item);
      rerender();
    });
    title.className = "symbol-group-title";
    title.append(Object.assign(document.createElement("strong"), { textContent: group.title }), Object.assign(document.createElement("span"), { className: "muted", textContent: String(group.count) }));
    const titleCell = document.createElement("span");
    titleCell.className = "symbol-group-cell";
    titleCell.append(title);
    line.append(opener, ...checks, titleCell);
    if (group.keepsOnly.length > 0) {
      const menu = rowMenu(
        `keep-only-${group.title}`,
        "このまとめだけ残す",
        group.keepsOnly.map((choice): RowAction => ({ title: choice.title, testid: `keep-only-${choice.value}-${group.title}`, perform: () => actions.keepOnly(group.key, choice.value) })),
      ) as HTMLDetailsElement;
      titleCell.append(menu);
      line.addEventListener("contextmenu", (event) => {
        event.preventDefault();
        menu.open = true;
      });
    }
    return line;
  };

  const symbolRow = (row: SymbolRowJson): HTMLElement => {
    const item = `symbol:${row.code}`;
    const line = document.createElement("div");
    line.className = cursor.item === item && treeFocused ? "symbol-row cursor" : "symbol-row";
    line.dataset.testid = `symbol-row-${row.code}`;
    const spacer = Object.assign(document.createElement("span"), { className: "tree-opener" });
    const checks = row.checks.map((check) =>
      checkBox(check, `hide-${check.column}-${row.code}`, treeFocused && cursor.item === item && cursor.column === check.column, () => {
        focusTree(item, check.column);
        actions.setHidden(row.code, check.column, snapshot());
      }),
    );
    const label = document.createElement("span");
    label.className = row.muted ? "symbol-label muted" : "symbol-label";
    if (row.safety) label.append(Object.assign(document.createElement("span"), { className: "safety", textContent: "⚠" }));
    label.append(Object.assign(document.createElement("span"), { className: "symbol-code", textContent: row.code }), swatch(row), Object.assign(document.createElement("span"), { className: "symbol-name", textContent: row.name, title: row.name }));
    line.append(spacer, ...checks, label);
    if (!row.omittedNorthLine) return line;
    const holder = document.createElement("div");
    const omitted = Object.assign(document.createElement("p"), { className: "page-note", textContent: "磁北線を描かないので隠れています" });
    omitted.dataset.testid = `omitted-north-line-${row.code}`;
    holder.append(line, omitted);
    return holder;
  };

  const treeBox = (tree: SymbolHidingTreeJson): HTMLElement => {
    const box = document.createElement("div");
    box.className = "symbol-tree";
    box.dataset.testid = "symbol-tree";
    box.style.setProperty("--hiding-columns", String(tree.columns.length));
    const head = document.createElement("div");
    head.className = "symbol-tree-head";
    head.append(Object.assign(document.createElement("span"), { className: "tree-opener" }), ...tree.columns.map((column) => Object.assign(document.createElement("span"), { className: column.value === "inWhite" && !tree.whiteHasEffect ? "column-title muted" : "column-title", textContent: column.title })), Object.assign(document.createElement("span"), { textContent: "記号" }));
    box.append(head);
    if (tree.whiteColumnNote) {
      const note = Object.assign(document.createElement("p"), { className: "page-note", textContent: "「白で隠す」は白で塗るので効きません" });
      note.dataset.testid = "white-column-has-no-effect";
      box.append(note);
    }
    const rows = document.createElement("div");
    rows.className = "symbol-tree-rows";
    rows.tabIndex = 0;
    rows.dataset.testid = "symbol-tree-keys";
    rows.setAttribute("role", "tree");
    for (const group of tree.groups) {
      rows.append(groupRow(group));
      rows.append(...group.rows.map(symbolRow));
    }
    rows.addEventListener("focus", () => {
      treeFocused = true;
    });
    rows.addEventListener("blur", () => {
      treeFocused = false;
    });
    rows.addEventListener("keydown", (event) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      const name = event.key === "Tab" ? (event.shiftKey ? "backTab" : "tab") : TREE_KEYS[event.key];
      if (!name) return;
      const outcome = actions.key(name, cursor, snapshot());
      if (!outcome?.handled) return;
      event.preventDefault();
      event.stopPropagation();
      cursor = { item: outcome.cursor.item, column: outcome.cursor.column };
      query.opened = outcome.opened;
      treeFocused = true;
      rerender();
    });
    box.append(rows);
    return box;
  };

  let copySheetShown = false;
  const copySheet = (page: MapSymbolsPageJson, explanation: string): HTMLElement => {
    const sheet = document.createElement("div");
    sheet.className = "copy-sheet";
    sheet.dataset.testid = "copy-hiding";
    sheet.append(
      Object.assign(document.createElement("h4"), { textContent: "ほかのコースへ写す" }),
      Object.assign(document.createElement("p"), { className: "page-note", textContent: explanation }),
    );
    const chosen = copying ?? [];
    for (const target of page.copyTargets) {
      const row = checkbox(`${target.name}　今: ${target.now}`, chosen.includes(target.id), `copy-target-${target.name}`, (on) => {
        copying = on ? [...chosen, target.id] : chosen.filter((id) => id !== target.id);
        rerender();
      });
      sheet.append(row);
    }
    const confirm = button("写す", "copy-hiding-confirm", () => {
      const targets = page.copyTargets.map((target) => target.id).filter((id) => chosen.includes(id));
      copying = null;
      actions.copy(targets);
    });
    confirm.disabled = chosen.length === 0;
    sheet.append(
      formRowless(
        button("すべて選ぶ", "copy-hiding-all", () => {
          copying = page.copyTargets.map((target) => target.id);
          rerender();
        }),
        button("やめる", "copy-hiding-cancel", () => {
          copying = null;
          rerender();
        }),
        confirm,
      ),
    );
    return sheet;
  };

  const render = (body: HTMLElement, state: EditorStateJson, force: boolean) => {
    lastBody = body;
    lastState = state;
    const fresh = rendered === null || !body.contains(rendered);
    const page = actions.page(fresh ? { search: "", showsUnused: false, opened: [] } : snapshot());
    if (!page || fresh) {
      shown = "";
      query.search = "";
      query.showsUnused = false;
      query.opened = [];
      cursor = { item: null, column: "everywhere" };
      treeFocused = false;
      copying = null;
    }
    if (!page) {
      searchField = null;
      rendered = null;
      return body.replaceChildren();
    }
    const key = JSON.stringify([page, state.page.openInfo, cursor, treeFocused, copying, query]);
    if (!force && key === shown && body.childElementCount > 0) return;
    shown = key;
    const hadSearchFocus = document.activeElement === searchField;
    const hadTreeFocus = treeFocused;
    const info = { openInfo: state.page.openInfo, infoText: state.page.infoText };
    const parts: HTMLElement[] = [];
    if (page.drawingHiddenNotice !== null) {
      const notice = noticeLine(page.drawingHiddenNotice, "notice", "drawing-hidden-notice");
      notice.append(" ", button("隠して見る", "hide-again", () => actions.stopDrawingHidden()));
      parts.push(notice);
    }
    if (page.notices.length > 0) {
      const notices = document.createElement("div");
      notices.dataset.testid = "symbol-hiding-notices";
      notices.append(...page.notices.map((notice) => noticeLine(notice.text, notice.warning ? "warning" : "notice", "symbol-hiding-notice")));
      parts.push(notices);
    }
    if (page.notInOcad) parts.push(noticeLine("この下絵で隠しても、OCAD の書き出しには効きません", "warning", "hiding-not-in-ocad"));
    const underlayParts: HTMLElement[] = [];
    if (page.underlays.length > 0) {
      const picker = document.createElement("select");
      picker.dataset.testid = "hiding-underlay";
      picker.setAttribute("aria-label", "下絵");
      picker.append(...page.underlays.map((choice) => Object.assign(document.createElement("option"), { value: choice.value, textContent: choice.title })));
      picker.value = page.underlay ?? "";
      picker.addEventListener("change", () => actions.chooseUnderlay(picker.value));
      const value: HTMLElement[] = [picker];
      if (page.ocadOnly !== null) value.push(muted(page.ocadOnly, "ocad-only"));
      underlayParts.push(formRow("下絵", ...value));
    } else if (page.ocadOnly !== null) underlayParts.push(muted(page.ocadOnly, "ocad-only"));
    if (page.white !== null) {
      const link = button("白を開く →", "white-content-link", () => actions.openWhite());
      link.className = "link";
      underlayParts.push(formRow("白の部分", Object.assign(document.createElement("span"), { textContent: page.white }), link));
    }
    parts.push(sectionCaption("下絵"), pageBox({ testid: "hiding-underlay-box" }, ...underlayParts));
    if (page.tree !== null) {
      const tree = page.tree;
      const menu = rowMenu(
        "symbol-hiding-menu",
        "隠す記号の操作",
        tree.menu.map(
          (item): RowAction => ({
            title: item.title,
            testid: `symbol-hiding-${item.action}`,
            destructive: item.destructive,
            enabled: item.enabled,
            perform: () => {
              if (item.action === "clear") return actions.clear();
              copying = [];
              rerender();
            },
          }),
        ),
      );
      const summary = Object.assign(document.createElement("span"), { className: "muted", textContent: tree.copyTarget });
      summary.dataset.testid = "symbol-hiding-summary";
      parts.push(sectionCaption("隠す記号", infoButton("hiding-columns", info, (topic) => actions.toggleInfo(topic)), summary, menu));
      const search = document.createElement("input");
      search.type = "search";
      search.dataset.testid = "symbol-search";
      search.placeholder = "番号か名前で探す（505 で 505.0 と 505.1）";
      search.value = query.search;
      search.addEventListener("input", () => {
        query.search = search.value;
        rerender();
      });
      searchField = search;
      const unused = checkLabel("使っていない記号も出す", query.showsUnused, "show-unused", (on) => {
        query.showsUnused = on;
        rerender();
      });
      const content: HTMLElement[] = [search, treeBox(tree), formRow("表示", unused)];
      if (page.circles !== null) {
        const circles = checkLabel("隠す前の地図を描く", page.circles.on, "whole-map-in-circles", (on) => actions.setCircles(on));
        content.push(formRow("円の中", circles, muted(page.circles.explanation, "whole-map-in-circles-note")));
      }
      content.push(muted(tree.footer, "symbol-hiding-footer"));
      parts.push(pageBox({ testid: "symbol-hiding" }, ...content));
      if (copying !== null) parts.push(copySheet(page, tree.copyExplanation));
    } else if (page.underlayMissing) parts.push(noticeLine("下絵が見つかりません。「下絵」のページで場所を指定してください", "warning", "hiding-underlay-missing"));
    body.replaceChildren(...parts);
    rendered = body.firstElementChild;
    if (hadSearchFocus && searchField) {
      searchField.focus();
      searchField.setSelectionRange(searchField.value.length, searchField.value.length);
    }
    if (hadTreeFocus) body.querySelector<HTMLElement>('[data-testid="symbol-tree-keys"]')?.focus();
    const sheet = body.querySelector<HTMLElement>(".copy-sheet");
    if (sheet && !copySheetShown) sheet.scrollIntoView({ block: "nearest" });
    copySheetShown = sheet !== null;
  };

  return {
    view: (body, state) => render(body, state, false),
    focusSearch: () => {
      if (!searchField) return false;
      searchField.focus();
      searchField.select();
      return true;
    },
  };
}


function checkLabel(title: string, checked: boolean, testid: string, change: (checked: boolean) => void): HTMLElement {
  const input = document.createElement("input");
  input.type = "checkbox";
  input.checked = checked;
  input.dataset.testid = testid;
  input.addEventListener("change", () => change(input.checked));
  const label = document.createElement("label");
  label.className = "form-checkbox";
  label.append(input, ` ${title}`);
  return label;
}

function formRowless(...content: HTMLElement[]): HTMLElement {
  const row = document.createElement("div");
  row.className = "button-row";
  row.append(...content);
  return row;
}
