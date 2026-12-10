export type SelectionJson =
  | { kind: "control" | "number"; id: string; code: string | null }
  | { kind: "poolControl"; id: string; code: string | null }
  | { kind: "leg"; from: string; to: string; fromCode: string | null; toCode: string | null }
  | { kind: "bend"; from: string; to: string; fromCode: string | null; toCode: string | null; index: number }
  | { kind: "handle"; from: string; to: string; fromCode: string | null; toCode: string | null; segment: number; end: "start" | "end" }
  | { kind: "special"; id: string };

export type DockSlotJson = { name: string; key: string; label: string; title: string; hasList: boolean };

export type StageRowJson = { number: number; title: string; numberedTitle: string };

export type OutlinePageJson = { name: string; title: string; changed: boolean; allCourses: boolean };

export type PageJson = {
  name: string;
  title: string;
  reach: string | null;
  panels: string[];
  emptyCourse: boolean;
  hasCourses: boolean;
  outline: { stage: number; pages: OutlinePageJson[] }[];
  openInfo: string | null;
};

export type PageTableJson = { stages: { number: number; pages: string[] }[]; outside: string[] };

export type PageMenuJson = { title: string | null; pages: { name: string; title: string }[] }[];

export type PageMessageJson = { kind: "info" | "failure"; text: string } | null;

export type EditorStateJson = {
  stage: number;
  stages: StageRowJson[];
  tool: { label: string; modeTitle: string; slot: string | null; placesOnClick: boolean; oneShot: boolean };
  pinnedSlot: string | null;
  paper: boolean;
  canShowPaper: boolean;
  course: string | null;
  overview: boolean;
  courses: { id: string; name: string }[];
  undo: { count: number; name: string | null };
  redo: { count: number; name: string | null };
  selection: SelectionJson | null;
  group: SelectionJson[];
  escapeStep: string;
  pendingPoints: number;
  lightensWhite: boolean;
  previewing: boolean;
  revision: number;
  registering: boolean;
  pressNote: string | null;
  message: PageMessageJson;
  dock: DockSlotJson[];
  georeferenced: boolean;
  menuOpen: boolean;
  status: CanvasStatusJson;
  page: PageJson;
  underlays: UnderlayRowJson[];
};

export type CanvasCursor = "pointer" | "crosshair" | "default";

export type CanvasStatusJson = { lines: string[]; cursor: CanvasCursor };

export type HitKind = "windowTag" | "splitTag" | "control" | "other" | "empty";

export type WindowHitJson = { sheet: string; window: string };

export type CanvasHitsJson = {
  windowTag: WindowHitJson | null;
  windowLine: WindowHitJson | null;
  windowHandle: WindowHitJson | null;
  splitTag: string | null;
  printArea: boolean;
  descriptionTable: boolean;
  customObject: string | null;
};

export type HitTestJson = { kind: HitKind; canvas: CanvasHitsJson; picked: SelectionJson | null };

export type OutcomeJson = { kind: "done" } | { kind: "opened" } | { kind: "later"; work: "registrationClick" };

export type ClickJson = { kind: HitKind; canvas: CanvasHitsJson; outcome: OutcomeJson; selection: SelectionJson | null };

export type LetterKeyJson = { taken: false } | { taken: true; failure: string | null };

export type MenuItemJson = {
  kind: "item";
  index: number;
  title: string;
  keys: string | null;
  enabled: boolean;
  checked: boolean;
  destructive: boolean;
  help: string | null;
  confirm: string | null;
};

export type MenuEntryJson = MenuItemJson | { kind: "submenu"; title: string; items: MenuItemJson[] } | { kind: "separator" };

export type MapMenuJson = { title: string; entries: MenuEntryJson[] };

export type UnderlayRowJson = {
  id: string;
  name: string;
  kind: "ocad" | "pdf" | "image";
  reference: boolean;
  status: { kind: "loaded" | "missing" | "unreadable" | "changedExtent" | "loading"; text: string | null };
  dimPercent: number;
  grayscale: boolean;
  purpleBlend: "multiply" | "insert";
  lowerPurplePosition: number;
  colors: string[];
  registering: boolean;
};

export type RegistrationBandJson = {
  text: string;
  canApply: boolean;
  pairs: { underlay: [number, number]; reference: [number, number] }[];
  pending: [number, number] | null;
};
