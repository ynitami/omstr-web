import { infoButton, rowMenu } from "./pageForm";
import type { EditorStateJson } from "./wasmTypes";

export const PAGE_VIEW_NAMES = [
  "underlays",
  "georeference",
  "controls",
  "courseSettings",
  "forks",
  "splits",
  "white",
  "mapSymbols",
  "northLines",
  "custom",
  "printArea",
  "sheets",
  "classes",
  "findings",
] as const;

export type PageName = (typeof PAGE_VIEW_NAMES)[number];

export type PageView = (body: HTMLElement, state: EditorStateJson) => void;

export type SidebarActions = {
  closeMessage(): void;
  addCourse(): void;
  chooseCourse(id: string): void;
  runPageAction(name: string): void;
  toggleInfo(topic: string): void;
};

export function emptyPageView(): PageView {
  return (body) => body.replaceChildren();
}

function isPageName(name: string): name is PageName {
  return (PAGE_VIEW_NAMES as readonly string[]).includes(name);
}

export class Sidebar {
  private readonly title: HTMLElement;
  private readonly reach: HTMLElement;
  private readonly actionsSlot: HTMLElement;
  private readonly infoSlot: HTMLElement;
  private shownInfo = "";
  private pointerHeld = false;
  private heldState: EditorStateJson | null = null;
  private shownActions = "";
  private readonly message: HTMLElement;
  private readonly messageText: HTMLElement;
  private readonly emptyCourse: HTMLElement;
  private readonly body: HTMLElement;
  private shownPage: string | null = null;

  constructor(
    private readonly root: HTMLElement,
    private readonly views: Record<PageName, PageView>,
    private readonly actions: SidebarActions,
  ) {
    root.dataset.views = PAGE_VIEW_NAMES.join(" ");
    const header = document.createElement("header");
    header.className = "page-header";
    this.title = document.createElement("h2");
    this.title.dataset.testid = "sidebar-title";
    this.reach = document.createElement("span");
    this.reach.className = "reach";
    this.reach.dataset.testid = "sidebar-reach";
    this.actionsSlot = document.createElement("span");
    this.actionsSlot.className = "page-actions";
    this.infoSlot = document.createElement("span");
    header.append(this.title, this.reach, this.infoSlot, this.actionsSlot);
    this.message = document.createElement("div");
    this.message.className = "message";
    this.message.dataset.testid = "page-message";
    this.messageText = document.createElement("p");
    const close = document.createElement("button");
    close.type = "button";
    close.textContent = "×";
    close.setAttribute("aria-label", "知らせを閉じる");
    close.dataset.testid = "message-close";
    close.addEventListener("click", () => actions.closeMessage());
    this.message.append(this.messageText, close);
    this.emptyCourse = document.createElement("div");
    this.emptyCourse.className = "empty-course";
    this.emptyCourse.dataset.testid = "empty-course-page";
    this.body = document.createElement("div");
    this.body.className = "page-body";
    this.body.dataset.testid = "page-body";
    const scroller = document.createElement("div");
    scroller.className = "page-scroll";
    scroller.dataset.testid = "page-scroll";
    scroller.append(this.message, this.emptyCourse, this.body);
    root.replaceChildren(header, scroller);
    root.addEventListener("pointerdown", () => {
      this.pointerHeld = true;
    }, true);
    const release = () => {
      if (!this.pointerHeld) return;
      this.pointerHeld = false;
      setTimeout(() => {
        if (this.heldState) this.render(this.heldState);
      }, 0);
    };
    window.addEventListener("pointerup", release, true);
    window.addEventListener("pointercancel", release, true);
  }

  render(state: EditorStateJson): void {
    const page = state.page;
    if (!isPageName(page.name)) throw new Error(`ページ ${page.name} の見せ方が無い`);
    this.root.dataset.page = page.name;
    this.root.dataset.panels = page.panels.join(" ");
    this.title.textContent = page.title;
    this.reach.hidden = page.reach === null;
    this.reach.textContent = page.reach ?? "";
    this.renderActions(state);
    this.renderInfo(state);
    this.message.hidden = state.message === null;
    this.message.dataset.kind = state.message?.kind ?? "";
    this.messageText.textContent = state.message?.text ?? "";
    this.renderEmptyCourse(state);
    if (this.shownPage !== page.name) {
      this.shownPage = page.name;
      this.body.replaceChildren();
      this.root.querySelector(".page-scroll")!.scrollTop = 0;
    }
    this.body.hidden = page.emptyCourse;
    this.heldState = this.pointerHeld ? state : null;
    const view = this.views[page.name];
    if (!page.emptyCourse && !this.pointerHeld) this.keepingMenusOpen(() => view(this.body, state));
  }

  private keepingMenusOpen(render: () => void): void {
    const openMenus = [...this.body.querySelectorAll<HTMLDetailsElement>("details.row-menu[open] > summary")].map((summary) => summary.dataset.testid);
    render();
    for (const testid of openMenus) {
      const summary = this.body.querySelector<HTMLElement>(`details.row-menu > summary[data-testid="${testid}"]`);
      if (summary) (summary.parentElement as HTMLDetailsElement).open = true;
    }
  }

  private renderInfo(state: EditorStateJson): void {
    const { info, openInfo, infoText } = state.page;
    const key = JSON.stringify([info, openInfo, infoText]);
    if (key === this.shownInfo) return;
    this.shownInfo = key;
    this.infoSlot.replaceChildren(...(info === null ? [] : [infoButton(info, { openInfo, infoText }, (topic) => this.actions.toggleInfo(topic))]));
  }

  private renderActions(state: EditorStateJson): void {
    const key = JSON.stringify(state.page.actions);
    if (key === this.shownActions) return;
    this.shownActions = key;
    const actions = state.page.actions.map((action) => ({ title: action.title, testid: `page-action-${action.name}`, destructive: action.destructive, perform: () => this.actions.runPageAction(action.name) }));
    this.actionsSlot.replaceChildren(...(actions.length === 0 ? [] : [rowMenu("page-actions", "ページの操作", actions)]));
  }

  private renderEmptyCourse(state: EditorStateJson): void {
    this.emptyCourse.hidden = !state.page.emptyCourse;
    if (!state.page.emptyCourse) {
      this.emptyCourse.replaceChildren();
      return;
    }
    const kind = state.page.hasCourses ? "choose" : "add";
    if (this.emptyCourse.dataset.kind === kind) return;
    this.emptyCourse.dataset.kind = kind;
    const heading = document.createElement("h3");
    const note = document.createElement("p");
    if (kind === "add") {
      heading.textContent = "コースがありません";
      note.textContent = "コースを足すと、このページを使えます";
      const add = document.createElement("button");
      add.type = "button";
      add.textContent = "コースを足す";
      add.dataset.testid = "no-course-add";
      add.addEventListener("click", () => this.actions.addCourse());
      this.emptyCourse.replaceChildren(heading, note, add);
    } else {
      heading.textContent = "コースを選んでいません";
      note.textContent = "コースを選ぶと、このページを使えます";
      const choose = document.createElement("select");
      choose.dataset.testid = "no-course-choose";
      const prompt = document.createElement("option");
      prompt.value = "";
      prompt.textContent = "コースを選ぶ";
      choose.append(prompt, ...state.courses.map(({ id, name }) => Object.assign(document.createElement("option"), { value: id, textContent: name })));
      choose.addEventListener("change", () => {
        if (choose.value !== "") this.actions.chooseCourse(choose.value);
      });
      this.emptyCourse.replaceChildren(heading, note, choose);
    }
  }
}
