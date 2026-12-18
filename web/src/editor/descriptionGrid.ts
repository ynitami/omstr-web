import { descriptionSymbolPicture } from "./descriptionSymbolPicture";
import type { DescriptionGridJson, DescriptionSymbolJson } from "./wasmTypes";

export const GRID_COLUMN_COUNT = 5;
const TILE_HEIGHT = 64;
const TILE_SPACING = 4;
const VISIBLE_ROWS = 4;

export type DescriptionGridActions = {
  grid(query: string): DescriptionGridJson;
  typed(query: string): string | null;
  choose(id: string): void;
  clear(): void;
  escape(): void;
  moveControl: ((step: number) => void) | null;
};

function isTyping(event: KeyboardEvent): boolean {
  return event.key.length === 1 && !event.metaKey && !event.ctrlKey && !event.altKey && event.key.trim() !== "";
}

const TILE_PICTURE = 30;
const WIDE_TILE_PICTURE = 16;
const RECENT_PICTURE = 22;
const WIDE_RECENT_PICTURE = 12;

function symbolButton(symbol: DescriptionSymbolJson, testid: string, current: string | null, className: string, picture: number): HTMLButtonElement {
  const press = document.createElement("button");
  press.type = "button";
  press.className = className;
  press.dataset.testid = testid;
  press.dataset.symbol = symbol.id;
  press.title = symbol.help;
  press.setAttribute("aria-label", symbol.label);
  press.setAttribute("aria-pressed", String(symbol.id === current));
  const name = Object.assign(document.createElement("span"), { className: "symbol-name", textContent: symbol.name });
  press.append(descriptionSymbolPicture(symbol.id, picture) ?? Object.assign(document.createElement("span"), { className: "symbol-number", textContent: symbol.id }), name);
  return press;
}

export function descriptionGrid(actions: DescriptionGridActions): HTMLElement {
  const root = document.createElement("div");
  root.className = "description-grid";
  root.dataset.testid = "description-grid";
  const search = document.createElement("input");
  search.type = "search";
  search.placeholder = "名前か記号番号（2.4 など）";
  search.dataset.testid = "description-search";
  const title = Object.assign(document.createElement("span"), { className: "grid-title" });
  const head = Object.assign(document.createElement("div"), { className: "grid-head" });
  head.append(title, search);
  const recent = Object.assign(document.createElement("div"), { className: "grid-recent" });
  const groupBar = Object.assign(document.createElement("div"), { className: "grid-groups" });
  const scroller = Object.assign(document.createElement("div"), { className: "grid-scroll", tabIndex: 0 });
  scroller.dataset.testid = "description-grid-scroll";
  scroller.style.height = `${VISIBLE_ROWS * (TILE_HEIGHT + TILE_SPACING) + 16}px`;
  const hint = Object.assign(document.createElement("p"), { className: "grid-hint", textContent: "記号を押すと決まる。欄を空にするのは ⌫ か右クリックの「欄を消す」" });
  root.append(head, recent, groupBar, scroller, hint);

  let shown: DescriptionSymbolJson[] = [];
  let highlighted: string | null = null;
  let current: string | null = null;

  const markHighlight = () => {
    for (const tile of scroller.querySelectorAll<HTMLElement>("[data-symbol]")) tile.dataset.highlighted = String(tile.dataset.symbol === highlighted);
  };

  const render = () => {
    const grid = actions.grid(search.value);
    current = grid.current;
    title.textContent = grid.title;
    root.dataset.column = grid.column;
    shown = grid.groups.flatMap((group) => group.symbols);
    recent.replaceChildren();
    if (grid.recent.length > 0) {
      recent.append(Object.assign(document.createElement("span"), { className: "grid-caption", textContent: "最近使った" }));
      recent.append(...grid.recent.map((symbol) => {
        const press = symbolButton(symbol, `description-recent-${symbol.id}`, current, "recent-symbol", grid.wide ? WIDE_RECENT_PICTURE : RECENT_PICTURE);
        press.addEventListener("click", () => actions.choose(symbol.id));
        return press;
      }));
    }
    groupBar.replaceChildren();
    const sections = grid.groups.map((group) => {
      const section = document.createElement("section");
      section.className = "grid-group";
      if (grid.grouped) {
        const heading = Object.assign(document.createElement("h4"), { className: "grid-heading", textContent: group.heading });
        heading.dataset.testid = `description-heading-${group.id}`;
        section.append(heading);
        const jump = document.createElement("button");
        jump.type = "button";
        jump.textContent = group.shortName;
        jump.title = group.heading;
        jump.dataset.testid = `description-group-${group.id}`;
        jump.addEventListener("click", () => {
          scroller.scrollTop = section.offsetTop;
        });
        groupBar.append(jump);
      }
      const tiles = document.createElement("div");
      tiles.className = grid.wide ? "grid-tiles wide" : "grid-tiles";
      tiles.append(...group.symbols.map((symbol) => {
        const press = symbolButton(symbol, `description-symbol-${symbol.id}`, current, grid.wide ? "symbol-tile wide" : "symbol-tile", grid.wide ? WIDE_TILE_PICTURE : TILE_PICTURE);
        press.tabIndex = -1;
        press.addEventListener("click", () => actions.choose(symbol.id));
        return press;
      }));
      section.append(tiles);
      return section;
    });
    if (shown.length === 0) sections.push(Object.assign(document.createElement("p"), { className: "grid-empty", textContent: "当てはまる記号がありません" }));
    scroller.replaceChildren(...sections);
    scroller.scrollTop = 0;
    markHighlight();
  };

  const step = (offset: number) => {
    if (shown.length === 0) return;
    const found = shown.findIndex((symbol) => symbol.id === (highlighted ?? current));
    const index = found >= 0 ? found : offset > 0 ? -1 : shown.length;
    highlighted = shown[Math.min(Math.max(index + offset, 0), shown.length - 1)].id;
    markHighlight();
    scroller.querySelector<HTMLElement>(`[data-symbol="${CSS.escape(highlighted)}"]`)?.scrollIntoView({ block: "nearest" });
  };

  search.addEventListener("input", () => {
    highlighted = null;
    render();
  });
  search.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    const id = actions.typed(search.value);
    if (id !== null) actions.choose(id);
    else scroller.focus();
  });
  scroller.addEventListener("keydown", (event) => {
    const handled = (() => {
      switch (event.key) {
        case "ArrowUp":
        case "ArrowDown":
          if (!actions.moveControl) return false;
          actions.moveControl(event.key === "ArrowUp" ? -1 : 1);
          return true;
        case "ArrowLeft":
          step(-1);
          return true;
        case "ArrowRight":
          step(1);
          return true;
        case "Tab":
          step(event.shiftKey ? -1 : 1);
          return true;
        case "Enter":
          if (highlighted === null) return false;
          actions.choose(highlighted);
          return true;
        case "Backspace":
        case "Delete":
          actions.clear();
          return true;
        case "Escape":
          actions.escape();
          return true;
        default:
          if (!isTyping(event)) return false;
          search.value += event.key;
          search.focus();
          render();
          return true;
      }
    })();
    if (handled) {
      event.preventDefault();
      event.stopPropagation();
    }
  });
  render();
  return root;
}
