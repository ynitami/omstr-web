import { underlay_image_pixels_per_millimetre, underlay_kind_of, type CanvasSession } from "../pkg/omstr_wasm.js";
import type { EveryCourseReport } from "../heavy/protocol";
import { liveWorkerCount } from "../heavy/runInWorker";
import { backingSize, mapPoint, type CanvasView, type MapPoint, type ScreenPoint } from "../canvas/coordinates";
import { underlaysOf, type MapRenderer } from "../canvas/mapRenderer";
import { MapView, type MapRect, type Obstructions } from "../canvas/mapView";
import { loadUnderlay, openSession, type CheckSources, type JapaneseFontLoader } from "../canvas/openSession";
import { contentHash, openUnderlay } from "../heavy/underlays";
import { paintOverlay, paperSizeOf, type OverlayItem } from "../canvas/overlayPainter";
import type { ProjectSession } from "../storage/projectSession";
import { analysisUrl, projectsUrl } from "../routes";
import { EditorChrome } from "./editorChrome";
import type { EditorDocument } from "./editorDocument";
import { elements } from "./editorElements";
import { askToConfirm } from "./confirmDialog";
import type { PaperMapChoiceJson } from "./wasmTypes";
import { EditorMenu } from "./editorMenu";
import { UNWATCHED_FRAMES, type FrameWatch } from "./frameCosts";
import { checkSourcesOf, EveryCourseCheck, type CheckFonts } from "./everyCourseCheck";
import { coursePdfRequest, exportCoursePdf, NO_COURSE_TO_EXPORT, NO_SHEET_TO_EXPORT, type CoursePdfSources } from "./coursePdfExport";
import { paperPictureLevel } from "./paperPictureLevel";
import { PaperPictures, type PaperPictureKey } from "./paperPictures";
import type { PdfTarget } from "../heavy/protocol";
import { controlsPageView, courseSettingsPageView, type CoursePageActions } from "./coursePages";
import { georeferencePageView } from "./georeferencePage";
import { findingsPageView } from "./findingsPage";
import { forksPageView } from "./forksPage";
import { classesPageView } from "./classesPage";
import { KeyInput } from "./keyInput";
import type { Rect } from "./cardPlacement";
import { MAP_INSET, MapCardView } from "./mapCard";
import { Outline } from "./outline";
import { rememberOutlineShown } from "./outlinePreference";
import { rememberPlace } from "./placeMemory";
import { PointerInput } from "./pointerInput";
import { cardPointsOf, classesPageOf, descriptionGridOf, goToFinding, mapSymbolsPageOf, maskRowMenuOf, ocadUnderlayFacts, paperMapChoiceOf, paperMapQuestionOf, symbolTreeKeyOf, treeChipMenuOf } from "./sessionAnswers";
import { askPaperMap } from "./paperMapDialog";
import { emptyPageView, PAGE_VIEW_NAMES, Sidebar, type PageName, type PageView } from "./sidebar";
import { customPageView } from "./customPage";
import { whitePageView } from "./whitePage";
import { mapSymbolsPageView, type MapSymbolsPageControl } from "./mapSymbolsPage";
import { northLinesPageView } from "./northLinesPage";
import { printAreaPageView } from "./printAreaPage";
import { splitsPageView } from "./splitsPage";
import { sheetsPageView } from "./sheetsPage";
import { underlaysPageView } from "./underlaysPage";
import type { EditorStateJson, GridReferenceJson } from "./wasmTypes";

const LEFT_WITH_WORKERS_KEY = "omstr-editor-left-with-workers";

export class Editor {
  readonly view = new MapView();
  private readonly viewports = new Map<boolean, { centre: MapPoint; pointsPerMm: number }>();
  private shownPaper = false;
  private fittedPaper: string | null = null;
  readonly chrome = new EditorChrome(this);
  readonly menu = new EditorMenu(this);
  private readonly pointer = new PointerInput(this);
  private readonly keys = new KeyInput(this);
  state: EditorStateJson;
  failure: string | null = null;
  hoverAt: MapPoint | null = null;
  spaceHeld = false;
  report: EveryCourseReport | null = null;
  assignmentClass: string | null = null;
  ruleSetNoticeDismissed = false;
  overlayItems: OverlayItem[] = [];
  relayering: Promise<void> = Promise.resolve();
  private frameRequested = false;
  private leaving = false;
  private missingCharacters = 0;
  readonly check = new EveryCourseCheck((report) => {
    this.report = report;
    this.document.look((session) => {
      session.set_missing_descriptions(report?.missingDescription ?? []);
      session.set_every_course_findings(report ? JSON.stringify(report.lists) : undefined);
    });
    this.requestFrame();
    this.state = this.document.state();
    this.chrome.renderOutline(this.state);
    this.sidebar.render(this.state);
  });
  readonly outline = new Outline(elements.outline, {
    enterStage: (stage) => {
      this.enterStage(stage);
      elements.mapCanvas.focus();
    },
    showPage: (name) => {
      this.showPage(name);
      elements.mapCanvas.focus();
    },
    openFindings: () => {
      this.openFindings();
      elements.mapCanvas.focus();
    },
    openAnalysis: () => this.openAnalysis(),
  });
  readonly sidebar: Sidebar;
  readonly card: MapCardView;
  readonly mapSymbols: MapSymbolsPageControl;
  private savedVersion: Uint8Array;
  readonly underlayWork = { loads: 0, relinks: 0 };
  readonly paperPictures = new PaperPictures(() => this.requestFrame());

  constructor(
    readonly project: ProjectSession,
    readonly document: EditorDocument,
    readonly renderer: MapRenderer,
    private readonly fonts: JapaneseFontLoader,
    private sources: CheckSources,
    pageViews: Partial<Record<PageName, PageView>>,
    readonly costs: FrameWatch = UNWATCHED_FRAMES,
  ) {
    this.state = document.state();
    this.savedVersion = document.session.committed_project();
    const unreadable = (error: unknown) => this.failUnderlay(`下絵を読めませんでした: ${error instanceof Error ? error.message : String(error)}`);
    const coursePages: CoursePageActions = {
      selectControlRow: (id) => this.selectControlRow(id),
      setShowsPoolControls: (shows) => this.look((session) => session.set_shows_pool_controls(shows)),
      renameCourse: (name) => this.change((session) => session.rename_course(name)),
      setPrintScale: (scale) => this.change((session) => session.set_print_scale(scale)),
      setClimb: (text) => this.change((session) => session.set_climb(text)),
      setSymbolSize: (text) => this.change((session) => session.set_symbol_size_percent(text)),
      setFinishInstructionLength: (text) => this.change((session) => session.set_finish_instruction_length(text)),
      toggleInfo: (topic) => this.toggleInfo(topic),
      finishGrid: (query) => descriptionGridOf(this.session, "finish", query),
      typedFinishInstruction: (query) => this.document.look((session) => session.typed_description_symbol("finish", query)) ?? null,
      chooseFinishInstruction: (id) => this.change((session) => session.choose_description_symbol("finish", id)),
      clearFinishInstruction: () => this.change((session) => session.clear_description_field("finish")),
    };
    this.mapSymbols = mapSymbolsPageView({
      page: (query) => mapSymbolsPageOf(this.session, query),
      chooseUnderlay: (id) => this.look((session) => session.choose_hiding_underlay(id)),
      setHidden: (code, column, query) => this.change((session) => session.set_symbol_hidden(code, column, query.search, query.showsUnused, JSON.stringify(query.opened))),
      toggleGroup: (key, column, query) => this.change((session) => session.toggle_symbol_group(key, column, query.search, query.showsUnused)),
      keepOnly: (key, column) => this.change((session) => session.keep_only_symbol_group(key, column)),
      key: (key, cursor, query) => {
        const outcome = this.document.edit((session) => symbolTreeKeyOf(session, key, cursor, query));
        this.refresh();
        return outcome;
      },
      copy: (targets) => this.change((session) => session.copy_symbol_hiding(JSON.stringify(targets))),
      clear: () => this.change((session) => session.clear_symbol_hiding()),
      setCircles: (on) => this.change((session) => session.set_draws_whole_map_in_circles(on)),
      stopDrawingHidden: () => this.look((session) => session.toggle_draws_hidden_symbols()),
      openWhite: () => this.showPage("white"),
      toggleInfo: (topic) => this.toggleInfo(topic),
    });
    const ownViews: Partial<Record<PageName, PageView>> = {
      mapSymbols: this.mapSymbols.view,
      northLines: northLinesPageView({
        setOmits: (omits) => this.change((session) => session.set_omits_north_lines(omits)),
        openMapSymbols: () => this.showPage("mapSymbols"),
        setMode: (underlay, mode) => this.change((session) => session.set_north_line_mode(underlay, mode)),
        setCode: (underlay, code, on) => this.change((session) => session.set_north_line_code(underlay, code, on)),
        setExtent: (extent) => this.change((session) => session.set_drawn_extent(extent)),
        setLength: (which, value) => this.change((session) => session.set_drawn_length(which, value)),
        setUnit: (which, unit) => this.change((session) => session.set_drawn_unit(which, unit)),
        setAngle: (degrees) => this.change((session) => session.set_drawn_angle(degrees)),
        setReference: (reference) => this.change((session) => session.set_drawn_reference(reference)),
        setPurpleSide: (side) => this.change((session) => session.set_drawn_purple_side(side)),
        setColor: (color) => this.change((session) => session.set_drawn_color(color)),
        stopDrawingHidden: () => this.look((session) => session.toggle_draws_hidden_symbols()),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      sheets: sheetsPageView({
        addSheet: () => this.change((session) => session.add_sheet()),
        openSheet: (id) => this.look((session) => session.open_sheet_row(id)),
        runSheetAction: (id, index) => this.change((session) => session.run_sheet_action(id, index)),
        renameSheet: (name) => this.change((session) => session.rename_open_sheet(name)),
        setPaper: (size, orientation) => this.change((session) => session.set_sheet_paper(size, orientation)),
        setDrawsTitle: (draws) => this.change((session) => session.set_sheet_draws_title(draws)),
        setDrawsCutLines: (draws) => this.change((session) => session.set_sheet_draws_cut_lines(draws)),
        addWindow: () => this.change((session) => session.add_window_to_open_sheet()),
        selectWindow: (id) => this.look((session) => session.select_window_row(id ?? undefined)),
        runWindowAction: (id, index) => this.change((session) => session.run_window_action(id, index)),
        setCourse: (course) => this.change((session) => session.set_window_course(course)),
        setRange: (range) => this.change((session) => session.set_window_range(range)),
        setShape: (shape) => this.change((session) => session.set_window_shape(shape)),
        setSizing: (sizing) => this.change((session) => session.set_window_sizing(sizing)),
        resize: (which, text) => this.change((session) => session.resize_window_from_text(which, text)),
        rotate: (text) => this.change((session) => session.rotate_window_from_text(text)),
        northUp: () => this.change((session) => session.turn_window_north_up()),
        move: (axis, text) => this.change((session) => session.move_window_from_text(axis, text)),
        setOmitsNorthLines: (omits) => this.change((session) => session.set_window_course_omits_north_lines(omits)),
        openNorthLines: () => this.look((session) => session.open_north_line_page_of_window()),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      printArea: printAreaPageView({
        choosePaper: (size, orientation) => this.change((session) => session.choose_print_paper(size, orientation)),
        moveFrame: () => this.look((session) => session.use_print_area_tool(true)),
        reset: () => this.change((session) => session.reset_print_area()),
        stepCell: (larger) => this.change((session) => session.step_description_cell(larger)),
        removeDescriptions: () => this.change((session) => session.remove_descriptions()),
        placeDescriptions: (corner) => this.change((session) => session.place_descriptions(corner)),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      splits: splitsPageView({
        openForks: () => this.showPage("forks"),
        setMark: (range, index) => this.change((session) => session.set_split_point_mark(range, index)),
        setNumbering: (range, index) => this.change((session) => session.set_split_point_numbering(range, index)),
        move: (range, direction) => this.change((session) => session.move_split_point(range, direction)),
        stop: (range) => this.change((session) => session.stop_split_point(range)),
        openTarget: (range, index) => this.change((session) => session.open_split_print_target(range, index)),
        arrange: () => this.change((session) => session.arrange_unplaced_split_ranges()),
        showSheets: () => this.change((session) => session.show_sheets_of_stage_four()),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      controls: controlsPageView(coursePages),
      courseSettings: courseSettingsPageView(coursePages),
      georeference: georeferencePageView({
        setManual: (manual) => this.change((session) => session.set_georeference_manual(manual)),
        startPoint: () => this.look((session) => session.start_georeference_point()),
        addPoint: (text) => {
          const refusal = this.document.edit((session) => session.add_pending_georeference_point(text));
          this.refresh();
          return refusal ?? null;
        },
        removePoint: (id) => this.change((session) => session.remove_georeference_point(id)),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      custom: customPageView({
        addColor: () => this.change((session) => session.add_custom_color()),
        renameColor: (id, name) => this.change((session) => session.rename_custom_color(id, name)),
        setColorRgb: (id, rgb) => this.change((session) => session.set_custom_color_rgb(id, rgb)),
        setColorTier: (id, tier) => this.change((session) => session.set_custom_color_tier(id, tier)),
        shiftColor: (id, upward) => this.change((session) => session.shift_custom_color(id, upward)),
        removeColor: (id) => this.change((session) => session.remove_custom_color(id)),
        addSymbol: (shape) => this.change((session) => session.add_custom_symbol(shape)),
        removeSymbol: (id) => this.change((session) => session.remove_custom_symbol(id)),
        renameSymbol: (id, name) => this.change((session) => session.rename_custom_symbol(id, name)),
        placeSymbol: (id) => this.look((session) => session.place_custom_symbol(id)),
        setSymbolColor: (id, part, color) => this.change((session) => session.set_custom_symbol_color(id, part, color)),
        setSymbolNumber: (id, part, value) => this.change((session) => session.set_custom_symbol_number(id, part, value)),
        setSymbolToggle: (id, part, on) => this.change((session) => session.set_custom_symbol_toggle(id, part, on)),
        setSymbolFont: (id, fontName) => this.change((session) => session.set_custom_symbol_font(id, fontName)),
        setTextDraft: (text) => this.document.look((session) => session.set_custom_text_draft(text)),
        setObjectText: (text) => this.change((session) => session.set_custom_object_text(text)),
        setObjectAlignment: (alignment) => this.change((session) => session.set_custom_object_alignment(alignment)),
        setObjectRotation: (degrees) => this.change((session) => session.set_custom_object_rotation(degrees)),
        setObjectOnEveryCourse: (every) => this.change((session) => session.set_custom_object_on_every_course(every)),
        setObjectOnCourse: (course, shown) => this.change((session) => session.set_custom_object_on_course(course, shown)),
        removeObject: () => this.change((session) => session.remove_selected_custom_object()),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      white: whitePageView({
        clickRow: (element, upper, shift) => this.change((session) => session.click_mask_row(element, upper, shift)),
        selectSection: (id) => this.look((session) => session.select_mask_section_of_row(id)),
        moveRows: (up, extending) => this.look((session) => session.move_mask_rows(up, extending)),
        returnInList: () => this.look((session) => session.return_in_mask_list()),
        deleteSection: () => this.change((session) => session.delete_selected_mask_section()),
        escape: () => this.look((session) => session.escape("card")),
        rowMenu: (element) => maskRowMenuOf(this.session, element),
        runRowAction: (element, index) => this.change((session) => session.run_mask_row_action(element, index)),
        showRows: (style) => this.change((session) => session.show_mask_rows(style)),
        reselectRows: () => this.change((session) => session.reselect_mask_rows()),
        dismissNote: () => this.look((session) => session.dismiss_mask_note()),
        removeSection: (id) => this.change((session) => session.remove_selected_section(id)),
        moveSectionEnd: (id, end, row) => this.change((session) => session.move_mask_section_end(id, end, row)),
        setSectionStyle: (id, style) => this.change((session) => session.set_mask_section_style(id, style)),
        setSectionSize: (id, value) => this.change((session) => session.set_mask_section_size(id, value)),
        setSectionUnit: (id, unit) => this.change((session) => session.set_mask_section_unit(id, unit)),
        setOpacity: (percent) => this.change((session) => session.change_white_opacity(percent)),
        setWhiteContent: (content) => this.change((session) => session.change_white_content(content)),
        openMapSymbols: () => this.showPage("mapSymbols"),
        setKeepClearValue: (value) => this.change((session) => session.set_keep_clear_value(value)),
        setKeepClearUnit: (unit) => this.change((session) => session.set_keep_clear_unit(unit)),
        chooseEditTool: (operation, shape) => this.look((session) => session.choose_mask_edit_tool(operation, shape)),
        selectEdit: (id) => this.look((session) => session.select_mask_edit(id)),
        setEditEnabled: (id, enabled) => this.change((session) => session.set_mask_edit_enabled(id, enabled)),
        moveEdit: (id, upward) => this.change((session) => session.move_mask_edit(id, upward)),
        removeEdit: (id) => this.change((session) => session.remove_mask_edit(id)),
        stopDrawingHidden: () => this.look((session) => session.toggle_draws_hidden_symbols()),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      findings: findingsPageView({
        goTo: (id) => this.goToFinding(id),
        switchRuleSet: () => this.change((session) => session.switch_rule_set()),
        dismissRuleSet: () => {
          this.ruleSetNoticeDismissed = true;
          this.refresh();
        },
        ruleSetDismissed: () => this.ruleSetNoticeDismissed,
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      forks: forksPageView({
        runTreeItem: (index) => this.change((session) => session.run_tree_item(index)),
        openTreeChip: (index) => this.look((session) => session.open_tree_chip(index)),
        treeChipMenu: (index) => treeChipMenuOf(this.session, index),
        runTreeChipMenu: (chip, item) => this.change((session) => session.run_tree_chip_menu(chip, item)),
        placeIntoBranch: (id) => this.look((session) => session.place_into_branch(id)),
        placeIntoCourse: () => this.look((session) => session.place_into_course()),
        appendFork: () => this.change((session) => session.append_fork()),
        insertOtherFork: (id) => this.change((session) => session.insert_other_fork(id)),
        showVariation: (index) => this.look((session) => session.show_variation_row(index ?? undefined)),
        setCourseDisplay: (overview) => this.look((session) => session.set_course_display(overview)),
        toggleInfo: (topic) => this.toggleInfo(topic),
      }),
      classes: classesPageView({
        page: () => classesPageOf(this.session, this.assignmentClass),
        openClass: (id) => {
          this.assignmentClass = id;
          this.refresh();
        },
        addClass: (name) => this.change((session) => session.add_class(name)),
        renameClass: (id, name) => this.change((session) => session.rename_class(id, name)),
        deleteClass: (id) => this.change((session) => session.delete_class(id)),
        assignCourse: (id, course) => this.change((session) => session.assign_class_course(id, course ?? undefined)),
        setRelay: (id, relay) => this.change((session) => session.set_class_relay(id, relay)),
        setLegCount: (id, count) => this.change((session) => session.set_relay_leg_count(id, count)),
        setLeg: (id, leg, course) => this.change((session) => session.set_relay_leg(id, leg, course ?? undefined)),
        buildAssignments: (id, entrants) => this.change((session) => session.build_assignments(id, entrants)),
        moveEntrant: (entrant, toClass) => this.change((session) => session.move_entrant(entrant, toClass)),
        exportAssignmentPdf: (id) => void this.exportPdf({ kind: "assignment", competitionClass: id }),
      }),
      underlays: underlaysPageView({
        addFile: (file) => void this.addUnderlayFile(file).catch(unreadable),
        relinkFile: (id, file) => void this.relinkUnderlayFile(id, file).catch(unreadable),
        remove: (id) => this.changeUnderlays((session) => session.remove_underlay(id)),
        acceptExtent: (id) => this.changeUnderlays((session) => session.accept_changed_extent(id)),
        reducedTo: (id) => this.renderer.reducedRasters.get(id),
        startRegistration: (id) => this.changeUnderlays((session) => session.start_registration(id)),
        setDisplay: (id, dimPercent, grayscale) => this.changeUnderlays((session) => session.set_display(id, dimPercent, grayscale)),
        setPurpleBlend: (id, multiply) => this.changeUnderlays((session) => session.set_purple_blend(id, multiply)),
        setLowerPurplePosition: (id, position) => this.changeUnderlays((session) => session.set_lower_purple_position(id, position === 0 ? undefined : position)),
        setMapScale: (text) => this.change((session) => session.set_map_scale(text)),
        adoptMapScale: () => this.change((session) => session.adopt_reference_map_scale()),
      }),
      ...pageViews,
    };
    const views = Object.fromEntries(PAGE_VIEW_NAMES.map((name) => [name, ownViews[name] ?? emptyPageView()])) as Record<PageName, PageView>;
    this.card = new MapCardView(
      elements.mapCard,
      {
        close: () => this.look((session) => session.close_card()),
        makeFinish: () => this.change((session) => session.card_make_finish()),
        removeFromCourse: () => this.change((session) => session.card_remove_from_course()),
        addToCourse: () => this.change((session) => session.card_add_to_course()),
        deleteControl: (question) => void this.deleteCardControl(question),
        deleteGroup: () => this.change((session) => session.card_delete_group()),
        deleteSubject: () => this.change((session) => session.card_delete()),
        goToStage: () => this.look((session) => session.card_go_to_stage()),
        applySection: () => this.change((session) => session.card_apply_section()),
        toggleSplit: () => this.change((session) => session.card_toggle_split()),
        openSplits: () => this.showPage("splits"),
        setAlongPath: (which, along) => this.change((session) => session.set_card_leg_along_path(which, along)),
        setMarked: (which, marked) => this.change((session) => session.set_card_leg_marked(which, marked)),
        straighten: () => this.change((session) => session.card_straighten_leg()),
        clearGaps: () => this.change((session) => session.card_clear_leg_gaps()),
        setOnlyCurrentCourse: (only) => this.change((session) => session.set_card_special_only_current(only)),
        chooseTraceTolerance: (name) => this.change((session) => session.choose_trace_tolerance(name)),
        setCode: (text) => {
          const refusal = this.document.edit((session) => session.set_card_code(text)) ?? null;
          this.refresh();
          return refusal;
        },
        selectField: (column) => this.look((session) => session.select_description_field(column)),
        chooseSymbol: (column, id) => this.change((session) => session.choose_description_symbol(column, id)),
        typedSymbol: (column, query) => this.document.look((session) => session.typed_description_symbol(column, query)) ?? null,
        clearField: (column) => this.change((session) => session.clear_description_field(column)),
        setDimensions: (text) => this.change((session) => session.set_dimensions(text)),
        setInstructionLength: (text) => this.change((session) => session.set_instruction_length(text)),
        moveControl: (step) => this.look((session) => session.show_adjacent_control(step)),
        grid: (column, query) => descriptionGridOf(this.session, column, query),
        escape: () => this.look((session) => session.escape("card")),
      },
      () => cardPointsOf(this.session),
      () => this.requestFrame(),
    );
    this.sidebar = new Sidebar(elements.sidebar, views, {
      closeMessage: () => {
        this.document.look((session) => session.clear_message());
        this.refresh();
      },
      addCourse: () => {
        this.document.edit((session) => session.add_course());
        this.refresh();
      },
      chooseCourse: (id) => {
        this.document.look((session) => session.choose_course(id));
        this.refresh();
      },
      runPageAction: (name) => this.change((session) => session.run_page_action(name)),
      toggleInfo: (topic) => this.toggleInfo(topic),
    });
  }

  look(call: (session: CanvasSession) => unknown): void {
    this.document.look(call);
    this.refresh();
  }

  change(call: (session: CanvasSession) => unknown): void {
    this.document.edit(call);
    this.refresh();
  }

  async saveNow(): Promise<void> {
    this.savedVersion = this.session.committed_project();
    await this.project.saveNow();
  }

  async revert(): Promise<void> {
    if (!(await askToConfirm(elements.confirmDialog, "最後に保存した版に戻しますか。取り消しの履歴は消えます。", "戻す"))) return;
    const saved = this.savedVersion;
    this.change((session) => session.revert_to(saved));
  }

  private async deleteCardControl(question: string): Promise<void> {
    if (!(await askToConfirm(elements.confirmDialog, question))) return;
    this.change((session) => session.card_delete_control());
  }

  toggleInfo(topic: string): void {
    this.look((session) => session.toggle_info(topic));
  }

  selectControlRow(id: string): void {
    const focus = this.document.look((session) => session.select_control_row(id));
    if (focus.length === 2) this.view.setViewport({ x: focus[0], y: focus[1] }, this.view.pointsPerMm);
    this.refresh();
  }

  get session(): CanvasSession {
    return this.document.session;
  }

  showMissingCharacters(count: number): void {
    this.missingCharacters = count;
    elements.editorStatus.hidden = count === 0;
    elements.editorStatus.textContent = count === 0 ? "" : `日本語の書体を読めなかったので、欧文の書体だけで描いています。描けない字が ${count} 字あります。`;
  }

  documentChanged(): void {
    this.project.documentChanged();
    this.requestCheck();
  }

  requestCheck(): void {
    const projectJson = this.session.committed_project();
    const needsJapanese = this.session.characters_needing_japanese() > 0 && this.missingCharacters === 0;
    void this.checkFonts(needsJapanese).then((fonts) => this.check.request(projectJson, fonts, checkSourcesOf(this.sources)));
  }

  async exportCoursePdf(every: boolean): Promise<void> {
    const course = this.state.course;
    if (!every && course === null) {
      this.document.look((session) => session.show_failure(NO_COURSE_TO_EXPORT));
      this.refresh();
      return;
    }
    await this.exportPdf(course === null || every ? { kind: "everyCourse", name: this.project.meta.name } : { kind: "course", course });
  }

  async exportSheetPdf(every: boolean): Promise<void> {
    const sheets = this.state.sheets;
    const open = sheets?.open?.id ?? null;
    if (!every && open === null) {
      this.document.look((session) => session.show_failure(NO_SHEET_TO_EXPORT));
      this.refresh();
      return;
    }
    const ids = (sheets?.rows ?? []).map((row) => row.id);
    if (every && ids.length === 0) {
      this.document.look((session) => session.show_failure(NO_SHEET_TO_EXPORT));
      this.refresh();
      return;
    }
    await this.exportPdf(every ? { kind: "sheets", sheets: ids, name: `${this.project.meta.name} 紙` } : { kind: "sheet", sheet: open! });
  }

  async exportDescriptionsPdf(): Promise<void> {
    await this.exportPdf({ kind: "descriptions" });
  }

  private pdfSources(): CoursePdfSources {
    const loaded = new Set(this.loadedUnderlays());
    return { session: this.session, readMap: (id: string) => this.project.readMap(id), isLoaded: (id: string) => loaded.has(id), fonts: () => this.checkFonts(true) };
  }

  private loadedUnderlays(): string[] {
    return this.state.underlays.filter((underlay) => underlay.status.kind === "loaded").map((underlay) => underlay.id);
  }

  private paperPicture(view: CanvasView, ratio: number, items: OverlayItem[]): ImageBitmap | null {
    const sheet = this.state.paper ? (this.state.sheets?.open?.id ?? null) : null;
    const paper = paperSizeOf(items);
    if (sheet === null || paper === null) return null;
    const key: PaperPictureKey = {
      document: this.session.revision(),
      sheet,
      pixelsPerMillimetre: paperPictureLevel(view.pointsPerMm * ratio, paper),
      underlays: this.loadedUnderlays().map((id) => [id, Number(this.session.underlay_generation(id))]),
    };
    const sources = this.pdfSources();
    this.paperPictures.request(key, () => coursePdfRequest(sources, { kind: "sheet", sheet }));
    return this.paperPictures.image(sheet)?.picture.bitmap ?? null;
  }

  private async exportPdf(target: PdfTarget): Promise<void> {
    const outcome = await exportCoursePdf(this.pdfSources(), target);
    if (outcome.kind === "failed") this.document.look((session) => session.show_failure(outcome.text));
    else if (outcome.notice !== null) this.document.look((session) => session.show_info(outcome.notice!));
    this.refresh();
  }

  private async checkFonts(needsJapanese: boolean): Promise<CheckFonts> {
    if (!needsJapanese) return null;
    try {
      const fonts = await this.fonts();
      return { regular: fonts.regular.bytes, bold: fonts.bold.bytes };
    } catch {
      return null;
    }
  }

  async takeOver(): Promise<void> {
    const place = { stage: this.state.stage, course: this.state.course };
    const opened = await openSession(this.project, this.renderer);
    opened.session.restore_place(place.stage, true, place.course ?? undefined);
    this.document.replace(opened.session);
    this.savedVersion = opened.session.committed_project();
    this.sources = opened.sources;
    this.showMissingCharacters(opened.missingCharacters);
    this.refresh();
    this.requestCheck();
  }

  start(): void {
    const box = elements.mapArea.getBoundingClientRect();
    this.view.resize(box.width, box.height);
    this.chrome.render();
    this.fitAll();
    this.pointer.bind();
    this.keys.bind();
    this.chrome.bind();
    new ResizeObserver(() => this.resized()).observe(elements.mapArea);
    this.refresh();
  }

  private resized(): void {
    const box = elements.mapArea.getBoundingClientRect();
    if (box.width === this.view.cssWidth && box.height === this.view.cssHeight) return;
    this.view.resize(box.width, box.height);
    this.chrome.placeHiddenSymbolsBadge();
    this.requestFrame();
  }

  private obstructions(): Obstructions {
    const { mapArea, dockArea, hint } = elements;
    const area = mapArea.getBoundingClientRect();
    const dockBox = dockArea.getBoundingClientRect();
    const hintBox = hint.getBoundingClientRect();
    return { left: 0, right: 0, top: hint.hidden ? 0 : Math.max(0, hintBox.bottom - area.top), bottom: Math.max(0, area.bottom - dockBox.top) };
  }

  fitAll(): void {
    this.view.fit(Array.from(this.session.fit_rect()) as MapRect, this.obstructions());
    this.requestFrame();
  }

  refresh(): void {
    this.state = this.costs.measure("state", () => this.document.state());
    this.followCanvasMode();
    rememberPlace(this.project.id, { stage: this.state.stage, course: this.state.course });
    this.costs.measure("chrome.render", () => this.chrome.render());
    this.costs.measure("card", () => this.card.render(this.state.card, this.state.revision));
    this.relayering = this.relayering.then(() =>
      this.costs.relayering(async () => {
        await this.renderer.relayer(this.session);
        this.showUnderlayText();
        this.requestFrame();
      }),
    );
  }

  private followCanvasMode(): void {
    const { paper, paperFit } = this.state;
    if (paper !== this.shownPaper) {
      this.viewports.set(this.shownPaper, { centre: { ...this.view.centre }, pointsPerMm: this.view.pointsPerMm });
      this.shownPaper = paper;
      const saved = this.viewports.get(paper);
      if (!(paper && paperFit !== this.fittedPaper) && saved) {
        this.view.setViewport(saved.centre, saved.pointsPerMm);
        return;
      }
    }
    if (paper && paperFit !== this.fittedPaper) {
      this.fittedPaper = paperFit;
      this.fitAll();
    }
  }

  showUnderlayText(): void {
    elements.mapCanvas.dataset.underlayText = this.session.underlay_text();
  }

  requestFrame(): void {
    if (this.frameRequested) return;
    this.frameRequested = true;
    requestAnimationFrame(() => {
      this.frameRequested = false;
      void this.costs.drawing(() => this.drawFrame());
    });
  }

  unobstructed(view: CanvasView = this.view.canvasView): Rect {
    const obstructions = this.obstructions();
    return { x: MAP_INSET, y: obstructions.top, width: view.cssWidth - 2 * MAP_INSET, height: view.cssHeight - obstructions.top - obstructions.bottom };
  }

  private placeCard(): CanvasView {
    const before = this.view.canvasView;
    const visible = this.unobstructed(before);
    const shift = this.card.revealShift(before, visible);
    if (shift) this.view.setViewport(mapPoint(before, { x: before.cssWidth / 2 - shift.x, y: before.cssHeight / 2 - shift.y }), before.pointsPerMm);
    const view = this.view.canvasView;
    this.card.place(view, visible);
    return view;
  }

  private async drawFrame(): Promise<void> {
    const { mapCanvas, overlayCanvas } = elements;
    if (this.view.cssWidth <= 0 || this.view.cssHeight <= 0) return;
    const view = this.costs.measure("card", () => this.placeCard());
    const ratio = window.devicePixelRatio;
    const backing = backingSize(view, ratio);
    if (mapCanvas.width !== backing.width || mapCanvas.height !== backing.height) {
      mapCanvas.width = backing.width;
      mapCanvas.height = backing.height;
    }
    this.costs.measure("webgl", () => this.renderer.draw(this.session, { centre: view.centre, pixelsPerMm: backing.pixelsPerMm, width: backing.width, height: backing.height }, null));
    this.costs.rendered(this.renderer.compositor.lastFrame);
    const hoverAt = this.hoverAt;
    const items = await this.costs.measureAsync("overlay", () => this.renderer.overlayItems(this.session, view, hoverAt)).catch(() => []);
    if (overlayCanvas.width !== backing.width || overlayCanvas.height !== backing.height) {
      overlayCanvas.width = backing.width;
      overlayCanvas.height = backing.height;
    }
    const paperPicture = this.paperPicture(view, ratio, items);
    this.costs.measure("paint", () => paintOverlay(overlayCanvas.getContext("2d")!, view, ratio, items, paperPicture));
    this.overlayItems = items;
    this.costs.drawn({ view, hoverAt, items });
    document.body.dataset.frames = String(Number(document.body.dataset.frames ?? "0") + 1);
  }

  mapAt(event: { clientX: number; clientY: number }): { screen: ScreenPoint; map: MapPoint } {
    const box = elements.mapCanvas.getBoundingClientRect();
    const screen = { x: event.clientX - box.left, y: event.clientY - box.top };
    return { screen, map: mapPoint(this.view.canvasView, screen) };
  }

  enterStage(stage: number): void {
    this.document.look((session) => session.enter_stage(stage));
    this.failure = null;
    this.refresh();
  }

  showPage(name: string): void {
    this.document.look((session) => session.show_page(name));
    this.refresh();
  }

  changeUnderlays(change: (session: CanvasSession) => unknown): void {
    this.document.edit(change);
    this.renderer.syncUnderlays(this.session);
    this.refresh();
  }

  private failUnderlay(text: string): void {
    this.document.look((session) => session.show_failure(text));
    this.refresh();
  }

  async addUnderlayFile(file: File): Promise<void> {
    if (!this.document.writable) return;
    const kind = underlay_kind_of(file.name);
    if (!kind) return this.failUnderlay(`下絵を読めませんでした: ${file.name}`);
    const bytes = new Uint8Array(await file.arrayBuffer());
    const id = crypto.randomUUID().toUpperCase();
    let paperMap: PaperMapChoiceJson | null = null;
    if (this.session.needs_paper_map_scale(kind)) {
      const question = paperMapQuestionOf(this.session, kind, file.name, kind === "image" ? (underlay_image_pixels_per_millimetre(bytes) ?? null) : null);
      paperMap = await askPaperMap(elements.paperMapDialog, question, (scale, dpi) => paperMapChoiceOf(this.session, kind, scale, dpi));
      if (!paperMap) return;
    }
    let facts: { nativeBounds: number[]; pixelsPerMillimetre: number | null; mapScale: number | null; lowerPurplePosition: number | null; gridReference: GridReferenceJson | null };
    try {
      if (kind === "ocad") facts = { ...ocadUnderlayFacts(bytes), pixelsPerMillimetre: null };
      else {
        const opened = await openUnderlay({ bytes: bytes.slice().buffer, fileName: file.name, pdfPage: 0, pixelsPerMillimetre: paperMap?.pixelsPerMillimetre ?? null, toReference: [1, 0, 0, 1, 0, 0], placing: { near: null }, tileLimit: this.renderer.tileLimit });
        facts = { nativeBounds: [...opened.nativeBounds], pixelsPerMillimetre: kind === "image" ? opened.pixelsPerMillimetre : null, mapScale: paperMap?.mapScale ?? null, lowerPurplePosition: null, gridReference: null };
      }
    } catch (error) {
      return this.failUnderlay(`下絵を読めませんでした: ${error instanceof Error ? error.message : String(error)}`);
    }
    const hash = await contentHash(bytes.slice().buffer);
    await this.project.putMap(id, bytes);
    const first = this.state.underlays.length === 0;
    const centre = this.view.centre;
    this.document.edit((session) =>
      session.add_underlay(JSON.stringify({ id, kind, relativePath: file.name, ...facts, contentHash: hash, centre: [centre.x, centre.y] })),
    );
    const underlay = underlaysOf(this.session).find((candidate) => candidate.id === id);
    if (underlay) await loadUnderlay(this.session, this.renderer, underlay, bytes, this.sources);
    this.refresh();
    this.requestCheck();
    if (first) this.fitAll();
  }

  async relinkUnderlayFile(id: string, file: File): Promise<void> {
    if (!this.document.writable) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    await this.project.putMap(id, bytes);
    this.document.edit((session) => session.relink_underlay(id, file.name));
    const underlay = underlaysOf(this.session).find((candidate) => candidate.id === id);
    const hash = await contentHash(bytes.slice().buffer);
    if (underlay && this.session.underlay_needs_reload(id, hash)) {
      await loadUnderlay(this.session, this.renderer, underlay, bytes, this.sources);
      this.underlayWork.loads += 1;
    }
    this.refresh();
    this.requestCheck();
    this.underlayWork.relinks += 1;
  }

  goToFinding(id: number): void {
    const arrival = this.document.look((session) => goToFinding(session, id));
    if (arrival.assignmentClass !== null) this.assignmentClass = arrival.assignmentClass;
    if (arrival.focus) this.view.setViewport({ x: arrival.focus[0], y: arrival.focus[1] }, this.view.pointsPerMm);
    this.refresh();
    elements.mapCanvas.focus();
  }

  openFindings(): void {
    this.document.look((session) => session.open_findings());
    this.refresh();
  }

  toggleOutline(): void {
    const shown = elements.editorRoot.dataset.outline !== "shown";
    rememberOutlineShown(shown);
    this.showOutline(shown);
  }

  showOutline(shown: boolean): void {
    const { editorRoot, outline, outlineToggle } = elements;
    editorRoot.dataset.outline = shown ? "shown" : "hidden";
    outline.hidden = !shown;
    outlineToggle.textContent = shown ? "目次を隠す" : "目次を出す";
    outlineToggle.setAttribute("aria-pressed", String(!shown));
  }

  openAnalysis(): void {
    void this.leave(analysisUrl(this.project.id));
  }

  async leave(destination = projectsUrl()): Promise<void> {
    if (this.leaving) return;
    this.leaving = true;
    this.check.stop();
    await this.project.close();
    sessionStorage.setItem(LEFT_WITH_WORKERS_KEY, String(liveWorkerCount()));
    window.location.assign(destination);
  }
}
