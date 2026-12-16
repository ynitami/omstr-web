import type { MapMenuJson, MenuEntryJson, MenuItemJson } from "./wasmTypes";

export type MenuChoice = (item: MenuItemJson) => void;

function itemButton(item: MenuItemJson, choose: MenuChoice): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.setAttribute("role", item.checked ? "menuitemcheckbox" : "menuitem");
  if (item.checked) button.setAttribute("aria-checked", "true");
  button.dataset.testid = "map-menu-item";
  button.dataset.index = String(item.index);
  button.dataset.destructive = String(item.destructive);
  button.disabled = !item.enabled;
  if (item.help) button.title = item.help;
  const check = document.createElement("span");
  check.className = "check";
  check.textContent = item.checked ? "✓" : "";
  const title = document.createElement("span");
  title.className = "label";
  title.textContent = item.title;
  button.append(check, title);
  if (item.keys) {
    const keys = document.createElement("span");
    keys.className = "keys";
    keys.textContent = item.keys;
    button.append(keys);
  }
  button.addEventListener("click", () => choose(item));
  return button;
}

function entryElements(entry: MenuEntryJson, choose: MenuChoice): HTMLElement[] {
  if (entry.kind === "separator") return [document.createElement("hr")];
  if (entry.kind === "item") return [itemButton(entry, choose)];
  const title = document.createElement("div");
  title.className = "submenu-title";
  title.dataset.testid = "map-menu-submenu";
  title.textContent = entry.title;
  const group = document.createElement("div");
  group.className = "submenu";
  group.setAttribute("role", "group");
  group.setAttribute("aria-label", entry.title);
  group.append(...entry.items.map((item) => itemButton(item, choose)));
  return [title, group];
}

export class MapMenu {
  constructor(private readonly element: HTMLElement) {}

  get isOpen(): boolean {
    return !this.element.hidden;
  }

  show(menu: MapMenuJson, at: { x: number; y: number }, choose: MenuChoice): void {
    const title = document.createElement("div");
    title.className = "title";
    title.dataset.testid = "map-menu-title";
    title.textContent = menu.title;
    title.hidden = menu.title === "";
    this.element.replaceChildren(title, ...menu.entries.flatMap((entry) => entryElements(entry, choose)));
    this.element.style.left = `${at.x}px`;
    this.element.style.top = `${at.y}px`;
    this.element.hidden = false;
    const box = this.element.getBoundingClientRect();
    if (box.right > window.innerWidth) this.element.style.left = `${Math.max(0, window.innerWidth - box.width)}px`;
    if (box.bottom > window.innerHeight) this.element.style.top = `${Math.max(0, window.innerHeight - box.height)}px`;
  }

  hide(): void {
    this.element.hidden = true;
    this.element.replaceChildren();
  }

  contains(target: EventTarget | null): boolean {
    return target instanceof Node && this.element.contains(target);
  }
}
