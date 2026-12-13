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

export type OutlinePageJson = { name: string, title: string, changed: boolean, allCourses: boolean, };

export type OutlineStageJson = { stage: number, pages: Array<OutlinePageJson>, };

export type PageJson = { name: string, title: string, reach: string | null, panels: Array<string>, emptyCourse: boolean, hasCourses: boolean, outline: Array<OutlineStageJson>, openInfo: string | null, };

export type UnderlayKindName = "ocad" | "pdf" | "image";

export type PurpleBlendName = "multiply" | "insert";

export type UnderlayStatusJson = { "kind": "loaded" } | { "kind": "missing", text: string, } | { "kind": "unreadable", text: string, } | { "kind": "changedExtent", text: string, } | { "kind": "loading" };

export type UnderlayRowJson = { id: string, name: string, kind: UnderlayKindName, reference: boolean, status: UnderlayStatusJson, dimPercent: number, grayscale: boolean, purpleBlend: PurpleBlendName, lowerPurplePosition: number, colors: Array<string>, registering: boolean, };

export type EditorStateJson = { stage: number, stages: Array<StageRowJson>, tool: ToolJson, pinnedSlot: string | null, paper: boolean, canShowPaper: boolean, course: string | null, overview: boolean, courses: Array<CourseRowJson>, undo: HistoryStepJson, redo: HistoryStepJson, selection: SelectionJson | null, group: Array<SelectionJson>, escapeStep: string, pendingPoints: number, lightensWhite: boolean, previewing: boolean, revision: number, registering: boolean, pressNote: string | null, message: PageMessageJson | null, dock: Array<DockSlotJson>, georeferenced: boolean, menuOpen: boolean, status: CanvasStatusJson, page: PageJson, underlays: Array<UnderlayRowJson>, };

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

export type PageMenuEntryJson = { name: string, title: string, };

export type PageMenuGroupJson = { title: string | null, pages: Array<PageMenuEntryJson>, };

export type FindingArrivalJson = { focus: [number, number] | null, };

export type RegistrationPairJson = { underlay: [number, number], reference: [number, number], };

export type RegistrationBandJson = { text: string, canApply: boolean, pairs: Array<RegistrationPairJson>, pending: [number, number] | null, };

export type GridReferenceJson = { originEasting: number, originNorthing: number, rotationDegrees: number, mapScale: number, epsg: number | null, ocadGrid: number | null, localOffsetEasting: number, localOffsetNorthing: number, };

export type UnderlayFactsJson = { nativeBounds: [number, number, number, number], mapScale: number | null, lowerPurplePosition: number, gridReference: GridReferenceJson | null, };
