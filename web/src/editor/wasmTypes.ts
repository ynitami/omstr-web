export type SelectionJson = { "kind": "control", id: string, code: string | null, } | { "kind": "number", id: string, code: string | null, } | { "kind": "poolControl", id: string, code: string | null, } | { "kind": "leg", from: string, to: string, fromCode: string | null, toCode: string | null, } | { "kind": "bend", from: string, to: string, fromCode: string | null, toCode: string | null, index: number, } | { "kind": "handle", from: string, to: string, fromCode: string | null, toCode: string | null, segment: number, end: HandleEndJson, } | { "kind": "special", id: string, };

export type HandleEndJson = "start" | "end";

export type DockSlotJson = { name: string, key: string, label: string, title: string, hasList: boolean, };

export type StageRowJson = { number: number, title: string, numberedTitle: string, };

export type PageMessageJson = { "kind": "info", text: string, } | { "kind": "failure", text: string, };

export type ToolJson = { label: string, modeTitle: string, slot: string | null, placesOnClick: boolean, oneShot: boolean, };

export type CourseRowJson = { id: string, name: string, };

export type HistoryStepJson = { count: number, name: string | null, };

export type CanvasCursor = "pointer" | "crosshair" | "default";

export type CanvasStatusJson = { lines: Array<string>, cursor: CanvasCursor, };

export type EditorStateJson = { stage: number, stages: Array<StageRowJson>, tool: ToolJson, pinnedSlot: string | null, paper: boolean, canShowPaper: boolean, course: string | null, overview: boolean, courses: Array<CourseRowJson>, undo: HistoryStepJson, redo: HistoryStepJson, selection: SelectionJson | null, group: Array<SelectionJson>, escapeStep: string, pendingPoints: number, lightensWhite: boolean, previewing: boolean, revision: number, registering: boolean, pressNote: string | null, message: PageMessageJson | null, dock: Array<DockSlotJson>, georeferenced: boolean, menuOpen: boolean, status: CanvasStatusJson, };

export type HitKind = "windowTag" | "splitTag" | "control" | "other" | "empty";

export type WindowHitJson = { sheet: string, window: string, };

export type CanvasHitsJson = { windowTag: WindowHitJson | null, windowLine: WindowHitJson | null, windowHandle: WindowHitJson | null, splitTag: string | null, printArea: boolean, descriptionTable: boolean, customObject: string | null, };

export type HitTestJson = { kind: HitKind, canvas: CanvasHitsJson, picked: SelectionJson | null, };

export type LaterWorkJson = "registrationClick";

export type OutcomeJson = { "kind": "done" } | { "kind": "opened" } | { "kind": "later", work: LaterWorkJson, };

export type ClickJson = { kind: HitKind, canvas: CanvasHitsJson, outcome: OutcomeJson, selection: SelectionJson | null, };

export type LetterKeyJson = { taken: boolean, failure: string | null, };

export type MenuItemJson = { index: number, title: string, keys: string | null, enabled: boolean, checked: boolean, destructive: boolean, help: string | null, confirm: string | null, };

export type MenuEntryJson = { "kind": "item" } & MenuItemJson | { "kind": "submenu", title: string, items: Array<MenuItemJson>, } | { "kind": "separator" };

export type MapMenuJson = { title: string, entries: Array<MenuEntryJson>, };
