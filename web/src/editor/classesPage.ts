import { button, checkbox, formRow, numberField, pageBox, rowMenu, sectionCaption } from "./pageForm";
import type { PageView } from "./sidebar";
import type { AssignmentJson, ClassesPageJson, ClassRowJson, CourseChoiceJson } from "./wasmTypes";

export const MAX_RELAY_LEGS = 12;

export type ClassesActions = {
  page(): ClassesPageJson;
  openClass(id: string | null): void;
  addClass(name: string): void;
  renameClass(id: string, name: string): void;
  deleteClass(id: string): void;
  assignCourse(id: string, course: string | null): void;
  setRelay(id: string, relay: boolean): void;
  setLegCount(id: string, count: number): void;
  setLeg(id: string, leg: number, course: string | null): void;
  buildAssignments(id: string, entrants: number): void;
  moveEntrant(entrant: string, toClass: string): void;
  exportAssignmentPdf(id: string): void;
};

function picker(testid: string, empty: string, choices: { value: string; title: string }[], value: string | null, change: (value: string | null) => void): HTMLSelectElement {
  const select = document.createElement("select");
  select.dataset.testid = testid;
  select.append(Object.assign(document.createElement("option"), { value: "", textContent: empty }), ...choices.map((choice) => Object.assign(document.createElement("option"), { value: choice.value, textContent: choice.title })));
  select.value = value ?? "";
  select.addEventListener("change", () => change(select.value === "" ? null : select.value));
  return select;
}

function courseChoices(courses: CourseChoiceJson[]): { value: string; title: string }[] {
  return courses.map((course) => ({ value: course.id, title: course.name }));
}

function nameField(row: ClassRowJson, actions: ClassesActions): HTMLInputElement {
  const field = document.createElement("input");
  field.type = "text";
  field.value = row.name;
  field.dataset.testid = `class-name-${row.id}`;
  field.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.isComposing) {
      event.preventDefault();
      actions.renameClass(row.id, field.value);
    }
    event.stopPropagation();
  });
  field.addEventListener("blur", () => {
    field.value = row.name;
  });
  return field;
}

function relayEditor(row: ClassRowJson, courses: CourseChoiceJson[], actions: ClassesActions): HTMLElement {
  const legs = row.relayLegs;
  const parts: HTMLElement[] = [checkbox("リレー", legs !== null, `class-relay-${row.name}`, (relay) => actions.setRelay(row.id, relay))];
  if (legs !== null) {
    const counts = Array.from({ length: MAX_RELAY_LEGS }, (_, index) => ({ value: String(index + 1), title: `${index + 1} 走` }));
    const count = picker("relay-leg-count", "0 走", counts, String(legs.length), (value) => actions.setLegCount(row.id, Number(value ?? "0")));
    parts.push(formRow("走数", count));
    for (const leg of legs) parts.push(formRow(`${leg.leg} 走`, picker(`relay-leg-${leg.leg}`, "（なし）", courseChoices(courses), leg.course, (course) => actions.setLeg(row.id, leg.leg, course))));
  }
  return pageBox({ nested: true, testid: "class-relay-editor" }, ...parts);
}

function classRow(row: ClassRowJson, page: ClassesPageJson, actions: ClassesActions): HTMLElement {
  const item = document.createElement("div");
  item.className = "class-row";
  item.dataset.testid = `class-row-${row.id}`;
  item.dataset.open = String(row.open);
  const line = document.createElement("div");
  line.className = "class-row-line";
  const opener = button(row.open ? "▾" : "▸", `class-open-${row.id}`, () => actions.openClass(row.open ? null : row.id));
  opener.className = "class-opener";
  opener.setAttribute("aria-expanded", String(row.open));
  opener.setAttribute("aria-label", `${row.name} を開く`);
  line.append(opener, nameField(row, actions));
  if (row.relayTitle !== null) line.append(Object.assign(document.createElement("span"), { className: "muted", textContent: row.relayTitle }));
  else line.append(picker(`class-course-${row.id}`, "コースなし", courseChoices(page.courses), row.course, (course) => actions.assignCourse(row.id, course)));
  line.append(rowMenu(`class-menu-${row.name}`, `${row.name} の操作`, [{ title: "クラスを消す", testid: "class-delete", destructive: true, perform: () => actions.deleteClass(row.id) }]));
  line.addEventListener("click", (event) => {
    if (event.target === line && !row.open) actions.openClass(row.id);
  });
  item.append(line);
  if (row.open) item.append(relayEditor(row, page.courses, actions));
  return item;
}

function newClassRow(page: ClassesPageJson, actions: ClassesActions): HTMLElement {
  const field = document.createElement("input");
  field.type = "text";
  field.placeholder = "新しいクラス";
  field.dataset.testid = "class-new-name";
  const add = button("足す", "class-add", () => {
    if (field.value.trim() === "") return;
    actions.addClass(field.value);
  });
  add.title = page.addHelp;
  field.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.isComposing) add.click();
    event.stopPropagation();
  });
  const line = document.createElement("div");
  line.className = "class-row-line";
  line.append(field, add);
  return line;
}

function classesPanel(page: ClassesPageJson, actions: ClassesActions): HTMLElement {
  const count = Object.assign(document.createElement("span"), { className: "caption-note", textContent: String(page.classes.length) });
  count.dataset.testid = "class-count";
  const list = document.createElement("div");
  list.className = "class-rows";
  list.append(...page.classes.map((row) => classRow(row, page, actions)), newClassRow(page, actions));
  return pageBox({ testid: "classes-panel" }, sectionCaption("クラスとコース", count), list);
}

function assignmentTable(assignment: AssignmentJson, actions: ClassesActions): HTMLElement {
  if (assignment.entries.length === 0) {
    const none = Object.assign(document.createElement("p"), { className: "muted", textContent: "割り当てはまだありません" });
    none.dataset.testid = "assignment-empty";
    return none;
  }
  const table = document.createElement("div");
  table.className = "assignment-table";
  table.dataset.testid = "assignment-table";
  for (const entry of assignment.entries) {
    const row = document.createElement("div");
    row.className = "assignment-row";
    row.dataset.testid = "assignment-row";
    row.dataset.entrant = entry.entrant;
    const text = Object.assign(document.createElement("span"), { className: "assignment-text", textContent: `${entry.number}・${entry.variations}` });
    text.dataset.testid = "assignment-text";
    row.append(text);
    if (entry.moves.length > 0) {
      row.append(rowMenu(`assignment-menu-${entry.number}`, `${entry.number} の操作`, entry.moves.map((move) => ({ title: move.title, testid: `assignment-move-${move.class}`, perform: () => actions.moveEntrant(entry.entrant, move.class) }))));
    }
    table.append(row);
  }
  return table;
}

function assignmentsPanel(page: ClassesPageJson, drafts: Map<string, string>, actions: ClassesActions): HTMLElement {
  const assignment = page.assignment;
  const choose = picker(
    "assignment-class",
    "（選ぶ）",
    page.classes.map((row) => ({ value: row.id, title: row.name })),
    assignment?.class ?? null,
    (id) => actions.openClass(id),
  );
  const parts: HTMLElement[] = [sectionCaption("割り当て"), formRow("クラス", choose)];
  if (assignment !== null) {
    const draft = drafts.get(assignment.class) ?? String(assignment.entrants);
    const build = button("割り当てを作る", "assignment-build", () => actions.buildAssignments(assignment.class, Number(drafts.get(assignment.class) ?? assignment.entrants)));
    const count = numberField("assignment-count", draft, assignment.countUnit, (text) => {
      drafts.set(assignment.class, text);
      build.disabled = !(Number(text) > 0);
    });
    build.disabled = !(Number(draft) > 0);
    const exportPdf = button("割り当ての PDF を書き出す…", "assignment-export-pdf", () => actions.exportAssignmentPdf(assignment.class));
    parts.push(formRow(assignment.countLabel, count), formRow("", build), formRow("", exportPdf));
    if (assignment.refusal !== null) {
      const refusal = Object.assign(document.createElement("p"), { className: "assignment-refusal notice-line warning", textContent: assignment.refusal });
      refusal.dataset.testid = "assignment-reasons";
      refusal.title = assignment.refusalHelp ?? assignment.refusal;
      parts.push(refusal);
    }
    parts.push(assignmentTable(assignment, actions));
  }
  return pageBox({ testid: "assignments-panel" }, ...parts);
}

export function classesPageView(actions: ClassesActions): PageView {
  let shown = "";
  const drafts = new Map<string, string>();
  return (body, state) => {
    const page = actions.page();
    const key = JSON.stringify([page, state.page.panels, state.revision]);
    if (key === shown && body.childElementCount > 0) return;
    shown = key;
    const panels = state.page.panels;
    body.replaceChildren(...(panels.includes("classes") ? [classesPanel(page, actions)] : []), ...(panels.includes("assignments") ? [assignmentsPanel(page, drafts, actions)] : []));
  };
}
