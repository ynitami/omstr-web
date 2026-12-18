export type SelectionJson = { "kind": "control", id: string, code: string | null, } | { "kind": "number", id: string, code: string | null, } | { "kind": "poolControl", id: string, code: string | null, } | { "kind": "leg", from: string, to: string, fromCode: string | null, toCode: string | null, } | { "kind": "bend", from: string, to: string, fromCode: string | null, toCode: string | null, index: number, } | { "kind": "handle", from: string, to: string, fromCode: string | null, toCode: string | null, segment: number, end: HandleEndJson, } | { "kind": "special", id: string, };

export type HandleEndJson = "start" | "end";

export type DockSlotJson = { name: string, key: string, label: string, title: string, hasList: boolean, };

export type DockChoiceJson = { value: string, title: string, on: boolean, };

export type DockWhiteJson = { adding: boolean, title: string, shapes: Array<DockChoiceJson>, targets: Array<DockChoiceJson>, };

export type StageRowJson = { number: number, title: string, numberedTitle: string, };

export type PageMessageJson = { "kind": "info", text: string, } | { "kind": "failure", text: string, };

export type ToolJson = { label: string, modeTitle: string, slot: string | null, placesOnClick: boolean, oneShot: boolean, };

export type CourseRowJson = { id: string, name: string, };

export type HistoryStepJson = { count: number, name: string | null, };

export type CanvasCursor = "pointer" | "crosshair" | "default";

export type CanvasStatusJson = { lines: Array<string>, cursor: CanvasCursor, };

export type OutlinePageJson = { name: string, title: string, changed: boolean, allCourses: boolean, };

export type OutlineStageJson = { stage: number, pages: Array<OutlinePageJson>, };

export type PageActionJson = { name: string, title: string, destructive: boolean, };

export type PageJson = { name: string, title: string, reach: string | null, info: string | null, panels: Array<string>, emptyCourse: boolean, hasCourses: boolean, outline: Array<OutlineStageJson>, openInfo: string | null, infoText: string | null, actions: Array<PageActionJson>, };

export type UnderlayKindName = "ocad" | "pdf" | "image";

export type PurpleBlendName = "multiply" | "insert";

export type UnderlayStatusJson = { "kind": "loaded" } | { "kind": "missing", text: string, } | { "kind": "unreadable", text: string, } | { "kind": "changedExtent", text: string, } | { "kind": "loading" };

export type UnderlayRowJson = { id: string, name: string, kind: UnderlayKindName, reference: boolean, status: UnderlayStatusJson, dimPercent: number, grayscale: boolean, purpleBlend: PurpleBlendName, lowerPurplePosition: number, colors: Array<string>, registering: boolean, };

export type DescriptionCellJson = { column: string, symbol: string | null, name: string | null, text: string | null, wide: boolean, help: string, label: string, };

export type CardDescriptionJson = { code: string, codeSharingNote: string | null, warns: boolean, cells: Array<DescriptionCellJson>, instruction: InstructionFieldJson | null, selectedField: string | null, dimensions: string | null, movesBetweenControls: boolean, };

export type InstructionFieldJson = { caption: string, cell: DescriptionCellJson, length: string | null, };

export type DescriptionGridJson = { column: string, title: string, current: string | null, wide: boolean, grouped: boolean, recent: Array<DescriptionSymbolJson>, groups: Array<DescriptionGroupJson>, };

export type DescriptionGroupJson = { id: string, shortName: string, heading: string, symbols: Array<DescriptionSymbolJson>, };

export type DescriptionSymbolJson = { id: string, name: string, help: string, label: string, };

export type DescriptionSymbolPictureJson = { id: string, wide: boolean, marks: Array<DescriptionMarkJson>, };

export type DescriptionMarkJson = { fill: boolean, d: string, width: number, cap: string, join: string, miterLimit: number, color: string, };

export type ControlRowJson = { id: string, control: string, kind: string, kindTitle: string, mark: string, code: string, legMetres: number | null, cells: Array<DescriptionCellJson>, instruction: DescriptionCellJson | null, selected: boolean, warns: boolean, insertionAfter: boolean, splitAfter: SplitRangeMarkJson | null, };

export type ControlsPageJson = { rows: Array<ControlRowJson>, summary: string | null, insertionBeforeFirst: boolean, insertionTitle: string, showsPoolControls: boolean, };

export type GeoreferencePageJson = { manual: boolean, status: string, rows: Array<GeoreferenceRowJson>, placing: boolean, pending: [number, number] | null, };

export type CustomPageJson = { tiers: Array<CustomTierJson>, colors: Array<CustomColorRowJson>, belowUnderlayNotice: string | null, shapes: Array<CustomShapeJson>, symbols: Array<CustomSymbolRowJson>, selected: CustomObjectEditorJson | null, substitutedFonts: Array<string>, };

export type CustomTierJson = { name: string, label: string, shortLabel: string, };

export type CustomColorRowJson = { id: string, name: string, rgb: string, tier: string, canRaise: boolean, canLower: boolean, };

export type CustomShapeJson = { name: string, label: string, };

export type CustomColorChoiceJson = { title: string, part: string, chosen: string | null, optional: boolean, };

export type CustomNumberJson = { title: string, part: string, value: number, unit: string, };

export type CustomToggleJson = { title: string, part: string, on: boolean, };

export type CustomSymbolRowJson = { id: string, name: string, shape: string, shapeLabel: string, placing: boolean, colors: Array<CustomColorChoiceJson>, numbers: Array<CustomNumberJson>, toggles: Array<CustomToggleJson>, fontName: string | null, textDraft: string | null, };

export type CustomObjectEditorJson = { id: string, caption: string, text: string | null, alignment: string | null, alignments: Array<CustomShapeJson>, rotationDegrees: number, allCourses: boolean, courses: Array<CustomCourseChoiceJson>, };

export type CustomCourseChoiceJson = { id: string, name: string, shown: boolean, };

export type GeoreferenceRowJson = { id: string, map: [number, number], coordinate: string, residual: string | null, };

export type CourseSettingsJson = { name: string, printScale: number, printScales: number[], climb: number | null, lengthMetres: number | null, finishInstruction: DescriptionCellJson | null, finishLength: number | null, symbolSizePercent: number, };

export type CardKindJson = "selection" | "group" | "otherStage" | "section" | "trace";

export type CardJson = { kind: CardKindJson, title: string, subject: CardSubjectJson, lines: Array<string>, ownerStage: number | null, finishRefusal: string | null, canAddToCourse: boolean, deleteQuestion: string | null, leg: LegCardJson | null, onlyCurrentCourse: boolean | null, description: CardDescriptionJson | null, trace: TraceCardJson | null, section: SectionCardJson | null, split: SplitCardJson | null, };

export type TraceCardJson = { tolerances: Array<TraceToleranceJson>, summary: string, notice: string | null, noticeDetail: string | null, };

export type SectionCardJson = { bendNote: string, button: string, enabled: boolean, refusal: string | null, };

export type TraceToleranceJson = { name: string, title: string, chosen: boolean, };

export type LegendItemJson = { gesture: string, effect: string, };

export type CardSubjectJson = "control" | "poolControl" | "leg" | "special" | "group" | "custom";

export type LegCardJson = { title: string, metres: number | null, alongPath: boolean, marked: boolean, hasGaps: boolean, showsShape: boolean, };

export type CardPointsJson = { anchor: [number, number] | null, keepsVisible: Array<[number, number]>, keepsVisibleFirst: Array<[number, number]>, };

export type EditorStateJson = { stage: number, stages: Array<StageRowJson>, tool: ToolJson, pinnedSlot: string | null, paper: boolean, canShowPaper: boolean, course: string | null, overview: boolean, courses: Array<CourseRowJson>, undo: HistoryStepJson, redo: HistoryStepJson, selection: SelectionJson | null, group: Array<SelectionJson>, escapeStep: string, pendingPoints: number, lightensWhite: boolean, previewing: boolean, revision: number, registering: boolean, pressNote: string | null, message: PageMessageJson | null, dock: Array<DockSlotJson>, dockWhite: DockWhiteJson | null, georeferenced: boolean, menuOpen: boolean, status: CanvasStatusJson, page: PageJson, underlays: Array<UnderlayRowJson>, mapScale: MapScaleJson, selectedWindow: string | null, paperFit: string | null, card: CardJson | null, controls: ControlsPageJson, courseSettings: CourseSettingsJson | null, georeference: GeoreferencePageJson, custom: CustomPageJson | null, legend: Array<LegendItemJson>, tracing: boolean, findings: FindingsJson, forks: ForksPageJson | null, white: WhitePageJson | null, hiddenSymbolsBadge: HiddenSymbolsBadgeJson | null, northLines: NorthLinesPageJson | null, sheets: SheetsPageJson | null, printArea: PrintAreaPageJson | null, splits: SplitsPageJson | null, };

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

export type FindingArrivalJson = { focus: [number, number] | null, assignmentClass: string | null, };

export type RegistrationPairJson = { underlay: [number, number], reference: [number, number], };

export type RegistrationBandJson = { text: string, canApply: boolean, pairs: Array<RegistrationPairJson>, pending: [number, number] | null, };

export type GridReferenceJson = { originEasting: number, originNorthing: number, rotationDegrees: number, mapScale: number, epsg: number | null, ocadGrid: number | null, localOffsetEasting: number, localOffsetNorthing: number, };

export type UnderlayFactsJson = { nativeBounds: [number, number, number, number], mapScale: number | null, lowerPurplePosition: number, gridReference: GridReferenceJson | null, };

export type FindingRowJson = { id: number, warning: boolean, notice: boolean, heading: string, courses: string, message: string, label: string, target: string, };

export type RuleSetNoticeJson = { kind: string, text: string, dotLabel: string, newerVersion: number | null, canBeDismissed: boolean, };

export type FindingsJson = { checking: boolean, hasCourses: boolean, rows: Array<FindingRowJson>, buttonTitle: string, notices: number, warnings: number, ruleSetVersion: number, ruleSetNotice: RuleSetNoticeJson | null, };

export type ForkTreeItemJson = { index: number, title: string, enabled: boolean, destructive: boolean, };

export type ForkTreeChipJson = { index: number, id: string, code: string, };

export type ForkTreeBranchJson = { id: string, letter: string, title: string, shown: boolean, placement: boolean, nodes: Array<ForkTreeNodeJson>, length: string | null, menu: Array<ForkTreeItemJson>, };

export type ForkTreeNodeJson = { "kind": "controls", chips: Array<ForkTreeChipJson>, } | { "kind": "box", title: string, repeated: boolean, focused: boolean, addBranch: ForkTreeItemJson | null, menu: Array<ForkTreeItemJson>, branches: Array<ForkTreeBranchJson>, };

export type ForkAddChoiceJson = { id: string | null, title: string, enabled: boolean, };

export type VariationRowJson = { index: number, name: string, length: string, shown: boolean, };

export type ForksPageJson = { tree: Array<ForkTreeNodeJson>, branchLengthNotices: Array<string>, insertionTitle: string, insertingAtEnd: boolean, addHelp: string, addChoices: Array<ForkAddChoiceJson>, otherForks: Array<ForkAddChoiceJson>, representativeTitle: string, overview: boolean, variations: Array<VariationRowJson>, };

export type MapMenuItemJson = { index: number, title: string, enabled: boolean, destructive: boolean, help: string | null, };

export type CourseChoiceJson = { id: string, name: string, };

export type RelayLegJson = { leg: number, course: string | null, };

export type ClassRowJson = { id: string, name: string, course: string | null, relayTitle: string | null, relayLegs: Array<RelayLegJson> | null, open: boolean, };

export type AssignmentChoiceJson = { class: string, title: string, };

export type AssignmentEntryJson = { entrant: string, number: number, variations: string, moves: Array<AssignmentChoiceJson>, };

export type AssignmentJson = { class: string, countLabel: string, countUnit: string, entrants: number, refusal: string | null, refusalHelp: string | null, entries: Array<AssignmentEntryJson>, };

export type ClassesPageJson = { courses: Array<CourseChoiceJson>, classes: Array<ClassRowJson>, addHelp: string, assignment: AssignmentJson | null, };

export type ChoiceJson = { value: string, title: string, };

export type LengthJson = { title: string, value: number, text: string, unit: string, };

export type WhiteNoticeJson = { text: string, edit: string, };

export type MaskRowSectionJson = { id: string, selected: boolean, starts: boolean, style: string, help: string, };

export type MaskRowJson = { element: number, order: string, code: string, visitsAgain: boolean, control: string | null, chosen: boolean, sections: Array<MaskRowSectionJson>, value: string, };

export type MaskSectionFormJson = { id: string, name: string, first: string, last: string, ends: Array<ChoiceJson>, style: string, size: LengthJson, sizeInfo: string, };

export type MaskPanelJson = { "kind": "rows", name: string, clash: string | null, } | { "kind": "section", form: MaskSectionFormJson, } | { "kind": "guide", text: string, };

export type MaskNoteJson = { text: string, reselect: string | null, };

export type MaskListJson = { troubles: Array<string>, rows: Array<MaskRowJson>, panel: MaskPanelJson, note: MaskNoteJson | null, reveal: number | null, };

export type WhiteSettingsJson = { opacity: number, opacityInfo: string, content: string, contents: Array<ChoiceJson>, listEmptyNotice: string | null, keepClear: LengthJson, };

export type MaskEditRowJson = { id: string, operation: string, shape: string, enabled: boolean, selected: boolean, first: boolean, last: boolean, };

export type MaskEditToolJson = { title: string, operation: string, shape: string, };

export type WhitePageJson = { drawingHiddenNotice: string | null, overviewNotice: string | null, notices: Array<WhiteNoticeJson>, ocadNotice: string | null, list: MaskListJson | null, white: WhiteSettingsJson | null, edits: Array<MaskEditRowJson>, noEdits: string | null, editTools: Array<MaskEditToolJson>, units: Array<ChoiceJson>, styles: Array<ChoiceJson>, };

export type HidingCheckJson = { column: string, look: string, enabled: boolean, faded: boolean, label: string, };

export type SymbolRowJson = { code: string, name: string, safety: boolean, muted: boolean, shape: string, color: string | null, checks: Array<HidingCheckJson>, omittedNorthLine: boolean, };

export type SymbolGroupJson = { key: string, title: string, count: number, open: boolean, checks: Array<HidingCheckJson>, rows: Array<SymbolRowJson>, keepsOnly: Array<ChoiceJson>, };

export type SymbolTreeCursorJson = { item: string | null, column: string, };

export type SymbolTreeOutcomeJson = { cursor: SymbolTreeCursorJson, opened: Array<string>, handled: boolean, };

export type SymbolHidingTreeJson = { columns: Array<ChoiceJson>, whiteHasEffect: boolean, whiteColumnNote: boolean, groups: Array<SymbolGroupJson>, copyTarget: string, footer: string, menu: Array<HidingActionJson>, copyExplanation: string, };

export type HidingActionJson = { action: string, title: string, destructive: boolean, enabled: boolean, };

export type PageNoticeJson = { text: string, warning: boolean, };

export type CopyTargetJson = { id: string, name: string, now: string, };

export type WholeMapCirclesJson = { on: boolean, explanation: string, };

export type MapSymbolsPageJson = { drawingHiddenNotice: string | null, notices: Array<PageNoticeJson>, notInOcad: boolean, underlays: Array<ChoiceJson>, underlay: string | null, ocadOnly: string | null, white: string | null, tree: SymbolHidingTreeJson | null, circles: WholeMapCirclesJson | null, underlayMissing: boolean, copyTargets: Array<CopyTargetJson>, };

export type HiddenSymbolsBadgeJson = { text: string, help: string, redrawing: boolean, };

export type CourseNorthLinesJson = { omits: boolean, omittedRows: Array<string>, hidden: string | null, };

export type NorthLineOptionJson = { code: string, title: string, on: boolean, };

export type NorthLineUnderlayJson = { id: string, name: string, mode: string, modes: Array<ChoiceJson>, note: string | null, options: Array<NorthLineOptionJson>, };

export type DrawnNorthLinesJson = { extent: string, extents: Array<ChoiceJson>, omitted: string | null, drawn: boolean, spacing: LengthJson, lineWidth: LengthJson, units: Array<ChoiceJson>, angle: string, reference: string, references: Array<ChoiceJson>, purpleSide: string, purpleSides: Array<ChoiceJson>, color: string, };

export type NorthLinesPageJson = { drawingHiddenNotice: string | null, notOcad: string | null, undetermined: string | null, course: CourseNorthLinesJson | null, underlays: Array<NorthLineUnderlayJson>, drawn: DrawnNorthLinesJson, };

export type MapScaleDisagreementJson = { text: string, adopt: string, };

export type MapScaleJson = { scale: number, disagreement: MapScaleDisagreementJson | null, };

export type PaperMapQuestionJson = { title: string, explanation: string, refusal: string, scale: string, dotsPerInch: string | null, };

export type PaperMapChoiceJson = { mapScale: number, pixelsPerMillimetre: number | null, };

export type OptionChoiceJson = { value: string, title: string, enabled: boolean, };

export type RowActionJson = { title: string, destructive: boolean, enabled: boolean, };

export type SheetSettingsJson = { size: string, sizes: Array<ChoiceJson>, orientation: string, orientations: Array<ChoiceJson>, drawsTitle: boolean, drawsCutLines: boolean, };

export type SheetRowJson = { id: string, name: string, summary: string, notices: number, actions: Array<RowActionJson>, settings: SheetSettingsJson | null, };

export type WindowRowJson = { id: string, number: number, name: string, detail: string | null, size: string | null, degrees: string, noticed: boolean, selected: boolean, actions: Array<RowActionJson>, };

export type WindowSizeJson = { "kind": "fitted", text: string, } | { "kind": "diameter", value: string, } | { "kind": "widthHeight", width: string, height: string, };

export type WindowNorthLineJson = { "kind": "notice", title: string, changed: string, } | { "kind": "omitting", text: string, };

export type SelectedWindowJson = { id: string, number: number, actions: Array<RowActionJson>, course: string, courses: Array<OptionChoiceJson>, range: string, ranges: Array<ChoiceJson>, rangeHelp: string | null, shape: string, shapes: Array<ChoiceJson>, sizing: string, sizings: Array<OptionChoiceJson>, sizingHelp: string | null, size: WindowSizeJson, rotation: string, northUpEnabled: boolean, x: string, y: string, scale: string, northLine: WindowNorthLineJson | null, };

export type SheetNoticeRowJson = { tag: string, message: string, window: string | null, };

export type OpenSheetJson = { id: string, title: string, addTitle: string, addHelp: string, canAdd: boolean, windows: Array<WindowRowJson>, selected: SelectedWindowJson | null, notices: Array<SheetNoticeRowJson>, };

export type SheetsPageJson = { rows: Array<SheetRowJson>, courseWindowsLine: string | null, open: OpenSheetJson | null, };

export type PrintFrameJson = { size: string, sizes: Array<ChoiceJson>, orientation: string, orientations: Array<ChoiceJson>, title: string, note: string | null, warning: string | null, moving: boolean, canReset: boolean, };

export type DescriptionTableJson = { placed: boolean, summary: string, cell: string | null, canShrink: boolean, canGrow: boolean, note: string | null, corner: string, corners: Array<ChoiceJson>, placeTitle: string, freeNote: string | null, picture: DescriptionTablePictureJson | null, };

export type DescriptionTablePictureJson = { columns: number, rows: number, marks: Array<DescriptionMarkJson>, };

export type PrintAreaPageJson = { frame: PrintFrameJson | null, description: DescriptionTableJson, };

export type SplitRangeMarkJson = { number: number, color: string, };

export type SplitCardJson = { checked: boolean, refusal: string | null, note: string | null, explanation: string | null, range: SplitRangeMarkJson | null, };

export type SplitPrintTargetJson = { index: number, title: string, };

export type SplitRangeRowJson = { mark: SplitRangeMarkJson, ends: string, length: string, targets: Array<SplitPrintTargetJson>, };

export type SplitChoiceJson = { title: string, selected: boolean, };

export type SplitMoveJson = { direction: string, title: string, enabled: boolean, help: string, };

export type SplitPointJson = { range: number, title: string, marks: Array<SplitChoiceJson>, endNote: string, numberings: Array<SplitChoiceJson>, numberingNote: string, moves: Array<SplitMoveJson>, menu: Array<RowActionJson>, };

export type SplitRangesJson = { summary: string, ranges: Array<SplitRangeRowJson>, unplacedColor: string, arrangeTitle: string, arrangeEnabled: boolean, arrangeHelp: string, toStageFour: boolean, points: Array<SplitPointJson>, };

export type SplitsPageJson = { "kind": "forked", reason: string, } | { "kind": "empty" } | { "kind": "ranges" } & SplitRangesJson;
