#[path = "../../omstr-model/tests/support/golden_shapes.rs"]
mod golden_shapes;
#[path = "../../omstr-model/tests/support/layout_compare.rs"]
mod layout_compare;
#[path = "../../omstr-model/tests/support/mask_ideal.rs"]
mod mask_ideal;
#[path = "../../omstr-model/tests/support/mask_oracle.rs"]
mod mask_oracle;
#[path = "../../omstr-model/tests/support/number_expectations.rs"]
mod number_expectations;
#[path = "support/course_paint_tolerances.rs"]
mod tolerances;
#[path = "support/canvas_harness.rs"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod canvas_harness;

#[path = "../../omstr-path/tests/support"]
#[allow(dead_code, reason = "共有のテスト部品のうち、このテストが使わない関数がある")]
mod path_support {
    pub mod hausdorff;
    pub mod measure;
}

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

use golden_shapes::{closed_loops, region_difference, rust_outline_off_swift, swift_path};
use layout_compare::items_differences;
use omstr_edit::north_line_rules::shown_course;
use omstr_edit::picking::{CourseDisplay, CourseView};
use omstr_edit::press_rules::Stage;
use omstr_edit::symbol_hiding_editing::{plan as stage_plan, StagePlanInput};
use omstr_export::class_label::{make_measured, measure, LabelPage, LabelSize};
use omstr_export::canvas_scene::{LayerContent, TileBlend, TileLayer, TileWhitening, UnderlayScene};
use omstr_export::composer::{purple_mode, PurpleMode};
use omstr_export::hidden_scenes::HiddenSceneKind;
use omstr_export::course_painter::{course_marks, purple};
use omstr_export::custom_painting::{CustomObjectPainting, PieceShape, LAYER_TIERS};
use omstr_export::drawn_north_lines::DrawnNorthLinePainting;
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::mark::{Blend, PaintColor};
use omstr_export::mask_painting::MaskPainting;
use omstr_export::north_line_choice::{north_line_codes, north_line_options, north_line_symbols};
use omstr_export::north_line_detector::NorthLineDetector;
use omstr_export::symbol_hiding::HiddenSymbolPlans;
use omstr_model::course_layout::LayoutItem;
use omstr_model::custom_objects::LayerTier;
use omstr_model::event::{Course, CourseID, Event, UnderlayKind};
use omstr_model::course_mask::MaskStyle;
use omstr_model::project_format::ProjectFormat;
use omstr_model::symbol_hiding_rules::{MapSymbolShape, SymbolHidingPlan};
use omstr_ocad::OcadFile;
use omstr_path::{AffineTransform, Fill, Path, PathElement, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};
use serde_json::Value;
use tolerances::*;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-paint")
}

fn read(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(folder().join(name)).unwrap_or_else(|_| panic!("{name}"))).expect("JSON")
}

fn japanese_library() -> FontLibrary {
    let read = |face: BundledFace| std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts").join(face.file_name())).expect("a font");
    FontLibrary::with_japanese(read(BundledFace::JapaneseRegular), read(BundledFace::JapaneseBold)).expect("readable fonts")
}

struct Scene {
    name: String,
    json: Value,
    event: Event,
    underlays: Vec<LoadedUnderlay>,
}

impl Scene {
    fn load(name: &str) -> Scene {
        let json = read(&format!("{name}.json"));
        let mut event = ProjectFormat::decode(&std::fs::read(folder().join(name).join("project.json")).expect("project.json")).expect("a project");
        halve_the_window_sizes_ddcd252_saves(&mut event);
        let underlays = event
            .underlays
            .iter()
            .map(|underlay| {
                let bounds = Rect::new(0.0, 0.0, 0.0, 0.0);
                if underlay.kind == UnderlayKind::Ocad {
                    let file = OcadFile::parse(&std::fs::read(folder().join(name).join(&underlay.relative_path)).expect("the map")).expect("an OCAD map");
                    LoadedUnderlay::ocad(underlay, &file, bounds, 0)
                } else {
                    LoadedUnderlay::raster(underlay, bounds, 0)
                }
            })
            .collect();
        Scene { name: name.to_owned(), json, event, underlays }
    }

    fn course_id(&self) -> Option<CourseID> {
        self.json["course"].as_str().map(CourseID::new)
    }

    fn view(&self) -> CourseView<'_> {
        let display = if self.json["courseDisplay"] == "overview" { CourseDisplay::Overview } else { CourseDisplay::Variation };
        CourseView::with(&self.event, self.course_id().as_ref(), display, None, true)
    }

    fn stage(&self) -> Stage {
        match self.json["stage"].as_i64().expect("a stage") {
            1 => Stage::Map,
            2 => Stage::Course,
            3 => Stage::WhiteAndSpecial,
            _ => Stage::Output,
        }
    }

    fn course(&self) -> Option<&Course> {
        self.course_id().and_then(|id| self.event.course(&id))
    }

    fn print_area(&self) -> Option<Rect> {
        self.course().and_then(|course| self.event.print_page(course)).and_then(|page| page.printed_area)
    }

    fn mask_course(&self) -> Option<Course> {
        let view = self.view();
        if view.shows_overview {
            None
        } else {
            view.shown_course
        }
    }

    fn mask(&self) -> Option<MaskPainting> {
        let course = self.mask_course()?;
        MaskPainting::make(&self.event, &course, self.print_area()?, None)
    }

    fn underlays_have_north_lines(&self) -> bool {
        self.mask().is_some_and(|mask| mask.hides())
            && self.underlays.iter().any(|underlay| underlay.is_ocad() && !north_line_symbols(&self.north_line_choice(underlay), underlay).is_empty())
    }

    fn north_line_choice(&self, underlay: &LoadedUnderlay) -> omstr_model::north_lines::NorthLineSymbols {
        self.event.underlays.iter().find(|candidate| candidate.id == underlay.id).map(|found| found.north_line_symbols.clone()).expect("the underlay")
    }
}

fn halve_the_window_sizes_ddcd252_saves(event: &mut Event) {
    for section in event.courses.iter_mut().filter_map(|course| course.mask.as_mut()).flat_map(|mask| mask.sections.iter_mut()) {
        if section.style == MaskStyle::Window {
            section.radius.value /= 2.0;
        }
    }
}

fn scenes() -> Vec<Scene> {
    let names: Vec<String> = read("scenes.json")["scenes"].as_array().expect("scenes").iter().map(|name| name.as_str().expect("a name").to_owned()).collect();
    assert!(names.len() >= 32, "{} scenes", names.len());
    names.iter().map(|name| Scene::load(name)).collect()
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("numbers").iter().map(|number| number.as_f64().expect("a number")).collect()
}

fn rect(value: &Value) -> Option<Rect> {
    value.as_array().map(|_| {
        let n = numbers(value);
        Rect::new(n[0], n[1], n[2], n[3])
    })
}

fn rect_close(a: Option<Rect>, b: Option<Rect>, tolerance: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => [a.x - b.x, a.y - b.y, a.width - b.width, a.height - b.height].iter().all(|d| d.abs() <= tolerance),
        _ => false,
    }
}

fn color_close(swift: &Value, rust: PaintColor) -> bool {
    let swift = numbers(swift);
    [rust.red, rust.green, rust.blue, rust.alpha].iter().zip(&swift).all(|(r, s)| (r - s).abs() <= COLOR)
}

fn ink_differences(label: &str, swift: &Path, rust: &Path, dashed: bool) -> Vec<String> {
    let (swift, rust) = (&swift.normalized(Fill::WINDING), &rust.normalized(Fill::WINDING));
    let mut found = Vec::new();
    if let Some(difference) = region_difference(swift, rust, INK_WIDTH) {
        found.push(format!("{label}: ink {difference}"));
    }
    let off = rust_outline_off_swift(swift, rust);
    if off > INK_HAUSDORFF {
        found.push(format!("{label}: ink outline {off} off the Swift outline"));
    }
    if dashed && closed_loops(swift) != closed_loops(rust) {
        found.push(format!("{label}: {} closed loops against Swift {}", closed_loops(rust), closed_loops(swift)));
    }
    found
}

fn strings(value: &Value) -> BTreeSet<String> {
    value.as_array().expect("strings").iter().map(|item| item.as_str().expect("a string").to_owned()).collect()
}

fn sorted(set: &HashSet<String>) -> BTreeSet<String> {
    set.iter().cloned().collect()
}

fn plan_differences(label: &str, swift: &Value, rust: &SymbolHidingPlan) -> Vec<String> {
    let mut found = Vec::new();
    for (key, rust) in [("outsideWhite", &rust.outside_white), ("insideWhite", &rust.inside_white), ("redrawnNorthLines", &rust.redrawn_north_lines)] {
        if strings(&swift[key]) != sorted(rust) {
            found.push(format!("{label}: {key} {:?} against Swift {}", sorted(rust), swift[key]));
        }
    }
    if swift["drawsReducedMapInWhite"].as_bool() != Some(rust.draws_reduced_map_in_white()) {
        found.push(format!("{label}: drawsReducedMapInWhite {} against Swift {}", rust.draws_reduced_map_in_white(), swift["drawsReducedMapInWhite"]));
    }
    found
}

fn shape_name(shape: MapSymbolShape) -> &'static str {
    match shape {
        MapSymbolShape::Point => "point",
        MapSymbolShape::Line => "line",
        MapSymbolShape::Area => "area",
        MapSymbolShape::Text => "text",
    }
}

fn tier_name(tier: LayerTier) -> &'static str {
    match tier {
        LayerTier::BelowUnderlay => "belowUnderlay",
        LayerTier::BetweenUnderlayBands => "betweenUnderlayBands",
        LayerTier::AboveUnderlayBelowUpperPurple => "aboveUnderlayBelowUpperPurple",
        LayerTier::Top => "top",
    }
}

struct Exclusion {
    comparison: String,
    scene: String,
    item: String,
}

const COMPARISONS_THAT_ALLOW_NO_EXCLUSION: [&str; 2] = ["course items", "canvas layers"];

fn read_exclusions() -> Vec<Exclusion> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/course_paint_exclusions.json");
    let json: Value = serde_json::from_slice(&std::fs::read(path).expect("the exclusions")).expect("JSON");
    let text = |entry: &Value, key: &str| entry[key].as_str().unwrap_or_else(|| panic!("an exclusion without {key}")).to_owned();
    json["exclusions"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|entry| {
            assert!(entry["measured"].is_string(), "an exclusion without the measured difference: {entry}");
            Exclusion { comparison: text(entry, "comparison"), scene: text(entry, "scene"), item: text(entry, "item") }
        })
        .collect()
}

fn report(kind: &str, failures: Vec<(String, String, String)>, compared: usize) {
    assert!(compared > 0, "no {kind} was compared");
    let exclusions: Vec<Exclusion> = read_exclusions().into_iter().filter(|exclusion| exclusion.comparison == kind).collect();
    assert!(!COMPARISONS_THAT_ALLOW_NO_EXCLUSION.contains(&kind) || exclusions.is_empty(), "{kind} allow no exclusion");
    let covers = |exclusion: &Exclusion, scene: &str, item: &str| exclusion.scene == scene && exclusion.item == item;
    let healed: Vec<String> = exclusions
        .iter()
        .filter(|exclusion| !failures.iter().any(|(scene, item, _)| covers(exclusion, scene, item)))
        .map(|exclusion| format!("{} {}", exclusion.scene, exclusion.item))
        .collect();
    assert!(healed.is_empty(), "{kind}: these exclusions match Swift now and must go:\n{}", healed.join("\n"));
    let still: Vec<String> = failures
        .iter()
        .filter(|(scene, item, _)| !exclusions.iter().any(|exclusion| covers(exclusion, scene, item)))
        .map(|(scene, item, detail)| format!("{scene} {item}: {detail}"))
        .collect();
    assert!(still.is_empty(), "{} {kind} differ from Swift:\n{}", still.len(), still.join("\n"));
    println!("{kind}: {compared} compared, {} excluded", exclusions.len());
}

#[test]
fn the_course_items_and_their_ink_match_the_swift_layout_and_core_graphics() {
    let fonts = FontLibrary::shared_latin();
    let mut failures = Vec::new();
    let (mut compared, mut dashed, mut clipped, mut numbers) = (0, 0, 0, 0);
    for scene in scenes() {
        let Some(swift_items) = scene.json.get("courseItems") else {
            assert!(scene.view().layout.is_none() || scene.course_id().is_none(), "{} has a layout but no Swift items", scene.name);
            continue;
        };
        let view = scene.view();
        let layout = view.layout.as_ref().expect("a layout");
        for difference in items_differences("items", swift_items, &layout.items, &layout.numbers) {
            failures.push((scene.name.clone(), "items".to_owned(), difference));
        }
        let lower = layout.items_in(omstr_model::symbology::PurpleLayer::Lower).len();
        let upper = layout.items_in(omstr_model::symbology::PurpleLayer::Upper).len();
        if scene.json["courseItemsLower"].as_u64() != Some(lower as u64) || scene.json["courseItemsUpper"].as_u64() != Some(upper as u64) {
            failures.push((scene.name.clone(), "layers".to_owned(), format!("{lower} lower and {upper} upper against Swift {} {}", scene.json["courseItemsLower"], scene.json["courseItemsUpper"])));
        }
        if lower + upper != layout.items.len() {
            failures.push((scene.name.clone(), "layers".to_owned(), format!("{} items are in neither layer", layout.items.len() - lower - upper)));
        }
        for (index, (swift, item)) in swift_items.as_array().expect("items").iter().zip(&layout.items).enumerate() {
            let has_dash = swift["shape"]["dash"].as_array().is_some_and(|dash| !dash.is_empty());
            let has_clip = !swift["shape"]["clip"].is_null() && swift["shape"]["kind"] == "stroke";
            dashed += usize::from(has_dash);
            clipped += usize::from(has_clip);
            if matches!(item.owner, omstr_model::course_layout::LayoutOwner::Number(_)) {
                numbers += 1;
                continue;
            }
            let rust = course_marks([item], purple(), Blend::Normal)[0].ink(fonts);
            let label = format!("item {index}");
            for difference in ink_differences(&label, &swift_path(&swift["ink"]), &rust, has_dash) {
                failures.push((scene.name.clone(), label.clone(), difference));
            }
            compared += 1;
        }
    }
    assert!(dashed > 0 && clipped > 0 && numbers > 0, "{dashed} dashed, {clipped} clipped and {numbers} number items");
    report("course items", failures, compared);
}

#[test]
fn the_canvas_white_matches_the_swift_mask() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for scene in scenes() {
        let rust = scene.mask();
        let swift_course = scene.json["canvasMaskCourse"].as_str();
        let rust_course = scene.mask_course().map(|course| course.id.raw_value().to_owned());
        if swift_course != rust_course.as_deref() {
            failures.push((scene.name.clone(), "maskCourse".to_owned(), format!("{rust_course:?} against Swift {swift_course:?}")));
        }
        if !rect_close(scene.print_area(), rect(&scene.json["canvasPrintArea"]), EXTENT) {
            failures.push((scene.name.clone(), "printArea".to_owned(), format!("{:?} against Swift {}", scene.print_area(), scene.json["canvasPrintArea"])));
        }
        match (scene.json.get("canvasMask"), rust) {
            (None, None) => {}
            (Some(swift), Some(rust)) => {
                compared += 1;
                if (swift["opacity"].as_f64().expect("an opacity") - rust.opacity).abs() > COLOR || swift["hides"].as_bool() != Some(rust.hides()) {
                    failures.push((scene.name.clone(), "opacity".to_owned(), format!("{} {} against Swift {swift}", rust.opacity, rust.hides())));
                }
                for difference in ink_differences("white", &swift_path(&swift["white"]), &rust.white, false) {
                    failures.push((scene.name.clone(), "white".to_owned(), difference));
                }
            }
            (swift, rust) => failures.push((scene.name.clone(), "mask".to_owned(), format!("Rust {} against Swift {}", rust.is_some(), swift.is_some()))),
        }
    }
    report("white areas", failures, compared);
}

fn segments(path: &Path) -> Vec<(Point, Point)> {
    let mut found = Vec::new();
    let mut start = None;
    for element in path.elements() {
        match element {
            PathElement::MoveTo(point) => start = Some(*point),
            PathElement::LineTo(point) => found.push((start.take().expect("a move"), *point)),
            _ => {}
        }
    }
    found
}

#[test]
fn the_drawn_north_lines_match_the_swift_painting() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for scene in scenes() {
        let rust = scene.mask_course().and_then(|masked| {
            let course = shown_course(&masked, scene.stage(), false);
            let have = scene.underlays_have_north_lines();
            DrawnNorthLinePainting::make(&scene.event, &course, scene.print_area()?, scene.mask().as_ref(), have)
        });
        match (scene.json.get("drawnNorthLines"), rust) {
            (None, None) => {}
            (Some(swift), Some(rust)) => {
                compared += 1;
                if swift["underlaysHaveNorthLines"].as_bool() != Some(scene.underlays_have_north_lines()) {
                    failures.push((scene.name.clone(), "underlaysHaveNorthLines".to_owned(), format!("{} against Swift {}", scene.underlays_have_north_lines(), swift["underlaysHaveNorthLines"])));
                }
                let swift_lines = segments(&swift_path(&swift["lines"]));
                let rust_lines = segments(&rust.lines);
                let close = |a: Point, b: Point| (a.x - b.x).abs() <= LENGTH && (a.y - b.y).abs() <= LENGTH;
                if swift_lines.len() != rust_lines.len() || swift_lines.iter().zip(&rust_lines).any(|(s, r)| !close(s.0, r.0) || !close(s.1, r.1)) {
                    failures.push((scene.name.clone(), "lines".to_owned(), format!("{} lines against Swift {}", rust_lines.len(), swift_lines.len())));
                }
                let side = serde_json::to_value(rust.purple_side).expect("a side");
                if swift["clipped"].as_bool() != Some(rust.clip.is_some()) || (swift["width"].as_f64().expect("a width") - rust.width).abs() > LENGTH || !color_close(&swift["color"], rust.color) || swift["purpleSide"] != side {
                    failures.push((scene.name.clone(), "settings".to_owned(), format!("{:?} {} {:?} {side} against Swift {swift}", rust.clip.is_some(), rust.width, rust.color)));
                }
            }
            (swift, rust) => failures.push((scene.name.clone(), "presence".to_owned(), format!("Rust {} against Swift {}", rust.is_some(), swift.is_some()))),
        }
    }
    report("drawn north lines", failures, compared);
}

#[test]
fn the_custom_pieces_match_the_swift_painting() {
    let fonts = japanese_library();
    let mut failures = Vec::new();
    let (mut compared, mut texts) = (0, 0);
    let mut centres = Vec::new();
    for scene in scenes() {
        let swift = &scene.json["custom"];
        let course = scene.course();
        let print_scale = course.map_or(scene.event.map_scale, |course| course.print_scale);
        let rust = CustomObjectPainting::make(&scene.event.custom, course.map(|course| &course.id), scene.event.map_scale, print_scale, &fonts);
        let swift_pieces = swift["pieces"].as_array().expect("pieces");
        let swift_order: Vec<&str> = swift_pieces.iter().map(|piece| piece["object"].as_str().expect("an object")).collect();
        let rust_order: Vec<&str> = rust.pieces.iter().map(|piece| piece.object.raw_value()).collect();
        if swift_order != rust_order {
            failures.push((scene.name.clone(), "order".to_owned(), format!("{rust_order:?} against Swift {swift_order:?}")));
            continue;
        }
        let has_text: Vec<LayerTier> = rust.pieces.iter().filter(|piece| matches!(piece.shape, PieceShape::Text(_))).map(|piece| piece.layer.tier).collect();
        for (index, (swift, piece)) in swift_pieces.iter().zip(&rust.pieces).enumerate() {
            compared += 1;
            let label = format!("piece {index} {}", piece.object.raw_value());
            if swift["tier"] != tier_name(piece.layer.tier) || swift["position"].as_i64() != Some(piece.layer.position) || !color_close(&swift["color"], piece.color) {
                failures.push((scene.name.clone(), label.clone(), format!("layer or colour {:?} {:?} against Swift {swift}", piece.layer, piece.color)));
            }
            match (&piece.shape, swift["kind"].as_str()) {
                (PieceShape::Fill(_), Some("fill")) => {
                    let ink = piece.mark().ink(&fonts);
                    failures.extend(ink_differences("fill", &swift_path(&swift["ink"]), &ink, false).into_iter().map(|d| (scene.name.clone(), label.clone(), d)));
                    if !rect_close(piece.bounds(), rect(&swift["bounds"]), EXTENT) {
                        failures.push((scene.name.clone(), label.clone(), format!("bounds {:?} against Swift {}", piece.bounds(), swift["bounds"])));
                    }
                }
                (PieceShape::Stroke { width, dash, .. }, Some("stroke")) => {
                    let swift_dash = numbers(&swift["dash"]);
                    if (swift["width"].as_f64().expect("a width") - width).abs() > LENGTH || swift_dash.len() != dash.len() || swift_dash.iter().zip(dash).any(|(s, r)| (s - r).abs() > LENGTH) {
                        failures.push((scene.name.clone(), label.clone(), format!("width {width} dash {dash:?} against Swift {swift}")));
                    }
                    let ink = piece.mark().ink(&fonts);
                    failures.extend(ink_differences("stroke", &swift_path(&swift["ink"]), &ink, !dash.is_empty()).into_iter().map(|d| (scene.name.clone(), label.clone(), d)));
                    if !rect_close(piece.bounds(), rect(&swift["bounds"]), EXTENT) {
                        failures.push((scene.name.clone(), label.clone(), format!("bounds {:?} against Swift {}", piece.bounds(), swift["bounds"])));
                    }
                }
                (PieceShape::Text(text), Some("text")) => {
                    texts += 1;
                    let swift_lines = swift["lines"].as_array().expect("lines");
                    let anchor = numbers(&swift["anchor"]);
                    let same = swift_lines.len() == text.lines.len()
                        && (swift["alignmentFactor"].as_f64().expect("a factor") - text.alignment_factor).abs() <= PLACEMENT
                        && (swift["lineSpacing"].as_f64().expect("a spacing") - text.line_spacing).abs() <= PLACEMENT
                        && (swift["rotationDegrees"].as_f64().expect("a rotation") - text.rotation_degrees).abs() <= PLACEMENT
                        && (anchor[0] - text.anchor.x).abs() <= PLACEMENT
                        && (anchor[1] - text.anchor.y).abs() <= PLACEMENT;
                    if !same {
                        failures.push((scene.name.clone(), label.clone(), format!("{} lines, factor {}, spacing {}, rotation {} against Swift {swift}", text.lines.len(), text.alignment_factor, text.line_spacing, text.rotation_degrees)));
                        continue;
                    }
                    let swift_widths: Vec<f64> = swift_lines.iter().map(|line| line["width"].as_f64().expect("a width")).collect();
                    let with_swift_widths = swift_widths.iter().copied().fold(0.0, f64::max) + text.line_spacing * (swift_widths.len() + 1) as f64;
                    let swift_bounds = rect(&swift["bounds"]).expect("bounds");
                    let placed = Rect::new(text.anchor.x - with_swift_widths, text.anchor.y - with_swift_widths, with_swift_widths * 2.0, with_swift_widths * 2.0);
                    if !rect_close(Some(placed), Some(swift_bounds), PLACEMENT) {
                        failures.push((scene.name.clone(), label.clone(), format!("with the Swift widths the box is {placed:?} against Swift {swift_bounds:?}")));
                    }
                    let rust_bounds = piece.bounds().expect("bounds");
                    let centre = |r: Rect| Point::new(r.mid_x(), r.mid_y());
                    let gap = centre(rust_bounds).distance(centre(swift_bounds));
                    for (index, (swift_width, line)) in swift_widths.iter().zip(&text.lines).enumerate() {
                        let shift = -(swift_width - line.width()) * text.alignment_factor;
                        centres.push(format!("{} {} line {index}: width {} against Swift {swift_width}, start moves {shift}", scene.name, piece.object.raw_value(), line.width()));
                        if shift.abs() > TEXT_CENTRE {
                            failures.push((scene.name.clone(), label.clone(), format!("line {index} starts {shift} from Swift")));
                        }
                    }
                    let _ = gap;
                }
                (shape, kind) => failures.push((scene.name.clone(), label.clone(), format!("{shape:?} against Swift {kind:?}"))),
            }
        }
        for tier in LAYER_TIERS {
            let swift_extent = rect(&swift["extents"][tier_name(tier)]);
            if !has_text.contains(&tier) && !rect_close(rust.extent(tier), swift_extent, EXTENT) {
                failures.push((scene.name.clone(), format!("extent {}", tier_name(tier)), format!("{:?} against Swift {swift_extent:?}", rust.extent(tier))));
            }
        }
        let swift_keys: BTreeSet<String> = swift["substitutedFonts"].as_object().expect("an object").keys().cloned().collect();
        let rust_keys: BTreeSet<String> = rust.substituted_fonts.keys().cloned().collect();
        if swift_keys != rust_keys || rust.substituted_fonts.iter().any(|(requested, names)| names.is_empty() || names.contains(requested)) {
            failures.push((scene.name.clone(), "substitutedFonts".to_owned(), format!("{:?} against Swift {}", rust.substituted_fonts, swift["substitutedFonts"])));
        }
        if (swift["missingGlyphs"].as_u64() == Some(0)) != (rust.missing_glyphs == 0) {
            failures.push((scene.name.clone(), "missingGlyphs".to_owned(), format!("{} against Swift {}", rust.missing_glyphs, swift["missingGlyphs"])));
        }
    }
    assert!(texts > 0, "no text piece was compared");
    println!("{}", centres.join("\n"));
    report("custom pieces", failures, compared);
}

#[test]
fn the_symbol_lists_and_hiding_plans_match_swift() {
    let mut failures = Vec::new();
    let mut compared = 0;
    let (mut hidden_in_ocad, mut unused) = (0, 0);
    for scene in scenes() {
        let swift_lists = scene.json["symbolHiding"].as_array().expect("a list");
        let ocad: Vec<&LoadedUnderlay> = scene.underlays.iter().filter(|underlay| underlay.is_ocad()).collect();
        if swift_lists.len() != ocad.len() {
            failures.push((scene.name.clone(), "underlays".to_owned(), format!("{} OCAD maps against Swift {}", ocad.len(), swift_lists.len())));
            continue;
        }
        for (swift, underlay) in swift_lists.iter().zip(&ocad) {
            compared += 1;
            let entries = swift["symbolEntries"].as_array().expect("entries");
            if entries.len() != underlay.symbols.len() {
                failures.push((scene.name.clone(), "symbolEntries".to_owned(), format!("{} entries against Swift {}", underlay.symbols.len(), entries.len())));
            }
            for (swift, entry) in entries.iter().zip(&underlay.symbols) {
                let shape = shape_name(entry.shape);
                let color_same = match (swift["color"].as_array(), entry.color) {
                    (None, None) => true,
                    (Some(_), Some(color)) => numbers(&swift["color"]).iter().zip([color.red, color.green, color.blue]).all(|(s, r)| (s - r).abs() <= SWATCH * 1e-6),
                    _ => false,
                };
                let same = swift["number"].as_i64() == Some(entry.number)
                    && swift["code"] == entry.code.as_str()
                    && swift["name"] == entry.name.as_str()
                    && swift["isHiddenInOcad"].as_bool() == Some(entry.is_hidden_in_ocad)
                    && swift["isUsed"].as_bool() == Some(entry.is_used)
                    && swift["shape"] == shape
                    && color_same;
                hidden_in_ocad += usize::from(same && entry.is_hidden_in_ocad);
                unused += usize::from(same && !entry.is_used);
                if !same {
                    failures.push((scene.name.clone(), format!("symbol {}", entry.code), format!("{entry:?} against Swift {swift}")));
                }
            }
            let choice = scene.north_line_choice(underlay);
            let codes = north_line_codes(&choice, underlay);
            if strings(&swift["northLineCodes"]) != sorted(&codes) {
                failures.push((scene.name.clone(), "northLineCodes".to_owned(), format!("{:?} against Swift {}", sorted(&codes), swift["northLineCodes"])));
            }
            let Some(course) = scene.view().shown_course.or_else(|| scene.course().cloned()) else { continue };
            for stage in [Stage::Map, Stage::Course, Stage::WhiteAndSpecial, Stage::Output] {
                let plan = stage_plan(StagePlanInput {
                    stage,
                    draws_hidden_symbols: false,
                    course: &course,
                    underlay: &underlay.id,
                    symbols: &underlay.symbols,
                    north_line_codes: &codes,
                    is_overview: scene.mask_course().is_none(),
                });
                let label = format!("plan stage {}", stage as i64);
                failures.extend(plan_differences(&label, &swift["plans"][format!("{}", stage as i64)], &plan).into_iter().map(|d| (scene.name.clone(), label.clone(), d)));
            }
        }
        let choices = |id: &omstr_model::event::UnderlayID| scene.event.underlays.iter().find(|underlay| &underlay.id == id).map(|underlay| underlay.north_line_symbols.clone()).expect("an underlay");
        let plans = HiddenSymbolPlans { underlays: &scene.underlays, choices: &choices };
        let pdf = &scene.json["pdfHiding"];
        let mut courses: Vec<(String, Course)> = Vec::new();
        for id in ["A", "RA"] {
            if let Some(course) = scene.event.course(&CourseID::new(id)) {
                courses.push((id.to_owned(), course.clone()));
            }
        }
        if let Some(ra) = scene.event.course(&CourseID::new("RA")) {
            if let Some(flat) = scene.event.variations(ra).ok().and_then(|found| found.variations.first().cloned()).and_then(|variation| scene.event.flattened(ra, &variation)) {
                courses.push(("RA-flattened".to_owned(), flat));
            }
        }
        for (name, course) in courses {
            let swift = &pdf[&name];
            let label = format!("pdf {name}");
            if swift["isOverview"].as_bool() != Some(course.has_forking_elements()) {
                failures.push((scene.name.clone(), label.clone(), format!("overview {} against Swift {}", course.has_forking_elements(), swift["isOverview"])));
            }
            for underlay in scene.underlays.iter().filter(|underlay| underlay.is_ocad()) {
                compared += 1;
                let plan = plans.plan(&course, underlay);
                failures.extend(plan_differences(&label, &swift["plans"][underlay.id.raw_value()], &plan).into_iter().map(|d| (scene.name.clone(), label.clone(), d)));
            }
            let everywhere: BTreeMap<String, BTreeSet<String>> = plans.hidden_everywhere(&course).into_iter().map(|(id, codes)| (id.raw_value().to_owned(), codes)).collect();
            let swift_everywhere: BTreeMap<String, BTreeSet<String>> = swift["hiddenEverywhere"].as_object().expect("an object").iter().map(|(id, codes)| (id.clone(), strings(codes))).collect();
            if everywhere != swift_everywhere {
                failures.push((scene.name.clone(), label.clone(), format!("hidden everywhere {everywhere:?} against Swift {swift_everywhere:?}")));
            }
            let painting = plans.painting(&course, true);
            let keys = |map: &BTreeMap<omstr_model::event::UnderlayID, BTreeSet<String>>| map.keys().map(|id| id.raw_value().to_owned()).collect::<BTreeSet<String>>();
            for (key, rust) in [("outside", keys(&painting.outside)), ("reduced", keys(&painting.reduced)), ("northLines", keys(&painting.north_lines))] {
                if strings(&swift["painting"][key]) != rust {
                    failures.push((scene.name.clone(), label.clone(), format!("painting {key} {rust:?} against Swift {}", swift["painting"][key])));
                }
            }
        }
        let swift_mode = &scene.json["purpleMode"];
        let rust_mode = match purple_mode(&scene.underlays) {
            PurpleMode::Insert { split } => serde_json::json!({ "insert": split }),
            PurpleMode::MultiplyOnTop => serde_json::json!("multiplyOnTop"),
        };
        if swift_mode != &rust_mode {
            failures.push((scene.name.clone(), "purpleMode".to_owned(), format!("{rust_mode} against Swift {swift_mode}")));
        }
    }
    assert!(hidden_in_ocad > 0 && unused > 0, "{hidden_in_ocad} symbols hidden in OCAD and {unused} unused symbols matched");
    report("symbol lists and plans", failures, compared);
}

#[test]
fn the_class_labels_take_the_swift_place_with_the_swift_measures_and_explain_the_rest() {
    let fonts = FontLibrary::shared_latin();
    let mut failures = Vec::new();
    let mut notes = Vec::new();
    let mut compared = 0;
    for scene in scenes() {
        for swift in scene.json["classLabels"].as_array().expect("labels") {
            compared += 1;
            let id = CourseID::new(swift["course"].as_str().expect("a course"));
            let course = scene.event.course(&id).expect("the course");
            let text = omstr_export::class_label::label_text(&scene.event, course).expect("a label");
            if swift["text"] != text.as_str() {
                failures.push((scene.name.clone(), format!("label {}", id.raw_value()), format!("{text:?} against Swift {}", swift["text"])));
                continue;
            }
            let layout = scene.event.layout(course).expect("a layout");
            let paper = numbers(&swift["page"]["paperSize"]);
            let t = numbers(&swift["page"]["canonicalToPaper"]);
            let page = LabelPage {
                paper_size: LabelSize { width: paper[0], height: paper[1] },
                print_area: rect(&swift["page"]["printArea"]).expect("a print area"),
                canonical_to_paper: AffineTransform::new(t[0], t[1], t[2], t[3], t[4], t[5]),
            };
            let swift_measure = LabelSize { width: swift["measure"]["width"].as_f64().expect("a width"), height: swift["measure"]["height"].as_f64().expect("a height") };
            let with_swift = make_measured(&text, swift_measure, &layout.items, &page, None, None);
            let origin = numbers(&swift["origin"]);
            if (with_swift.origin.x - origin[0]).abs() > PLACEMENT || (with_swift.origin.y - origin[1]).abs() > PLACEMENT {
                failures.push((scene.name.clone(), format!("label {}", id.raw_value()), format!("with the Swift measure the origin is {:?} against Swift {origin:?}", with_swift.origin)));
            }
            let rust_measure = measure(&text, fonts);
            if (rust_measure.width - swift_measure.width).abs() > LABEL_WIDTH {
                failures.push((scene.name.clone(), format!("label {}", id.raw_value()), format!("width {} against Swift {}", rust_measure.width, swift_measure.width)));
            }
            let own = make_measured(&text, rust_measure, &layout.items, &page, None, None);
            notes.push(format!("{} {}: origin moves {:?}, size {}x{} against Swift {}x{}", scene.name, id.raw_value(), (own.origin.x - origin[0], own.origin.y - origin[1]), rust_measure.width, rust_measure.height, swift_measure.width, swift_measure.height));
        }
    }
    let measures = read("class-label-measures.json");
    let list = measures["classLabelMeasures"].as_array().expect("measures");
    assert!(list.len() >= 8);
    for swift in list {
        compared += 1;
        let text = swift["text"].as_str().expect("a text");
        let rust = measure(text, fonts);
        let width = swift["width"].as_f64().expect("a width");
        notes.push(format!("measure {text:?}: {}x{} against Swift {width}x{}", rust.width, rust.height, swift["height"]));
        if text.is_ascii() && (rust.width - width).abs() > LABEL_WIDTH {
            failures.push(("class-label-measures".to_owned(), text.to_owned(), format!("width {} against Swift {width}", rust.width)));
        }
    }
    println!("{}", notes.join("\n"));
    report("class labels", failures, compared);
}

#[test]
fn the_detector_and_the_north_line_options_match_swift() {
    let swift = read("north-line-detector.json");
    let mut path = folder();
    path.push("ocad-insert-course-A");
    path.push("synthetic.ocd");
    let file = OcadFile::parse(&std::fs::read(path).expect("the map")).expect("an OCAD map");
    let found: Vec<i64> = NorthLineDetector::default().north_line_symbols(&file);
    let swift_found: Vec<i64> = swift["northLineSymbols"].as_array().expect("symbols").iter().map(|n| n.as_i64().expect("a number")).collect();
    assert!(!swift_found.is_empty());
    assert_eq!(found, swift_found);
    let scene = Scene::load("ocad-insert-course-A");
    let underlay = scene.underlays.iter().find(|underlay| underlay.is_ocad()).expect("an OCAD map");
    let options: Vec<Value> = north_line_options(underlay).into_iter().map(|option| serde_json::json!({ "code": option.code, "description": option.description, "detected": option.detected })).collect();
    assert!(!options.is_empty());
    assert_eq!(Value::Array(options), swift["options"]);
}

fn swift_codes(content: &str) -> Vec<String> {
    let start = content.rfind('[').expect("a list of codes");
    serde_json::from_str(&content[start..]).expect("codes")
}

fn swift_choice(choice: &omstr_model::north_lines::NorthLineSymbols) -> String {
    match choice {
        omstr_model::north_lines::NorthLineSymbols::Automatic => "automatic".to_owned(),
        omstr_model::north_lines::NorthLineSymbols::None => "none".to_owned(),
        omstr_model::north_lines::NorthLineSymbols::Chosen(codes) => format!("chosen({codes:?})"),
    }
}

fn kind_name(kind: HiddenSceneKind) -> &'static str {
    match kind {
        HiddenSceneKind::Outside => "outside",
        HiddenSceneKind::Reduced => "reduced",
        HiddenSceneKind::NorthLines => "northLines",
        HiddenSceneKind::InsideCircles => "insideCircles",
    }
}

fn swift_course_extent(scene: &Value, rust_items: Option<&[LayoutItem]>) -> Option<Rect> {
    scene["courseItems"]
        .as_array()
        .expect("course items")
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match rust_items {
            Some(rust) if item["symbol"] == "controlNumber" => rust[index].bounding_box(),
            _ => rect(&item["boundingBox"]),
        })
        .reduce(|a, b| a.union(&b))
        .map(|union| union.inset_by(-2.0, -2.0))
}

fn course_extent_with_rust_numbers(scene: &Value, canvas: &canvas_harness::Canvas) -> Option<Rect> {
    let view = canvas.state.view();
    let layout = view.layout.as_ref()?;
    assert_eq!(layout.items.len(), scene["courseItems"].as_array().expect("course items").len());
    swift_course_extent(scene, Some(&layout.items))
}

fn layer_differences(scene: &Value, swift: &Value, rust: &TileLayer, canvas: &canvas_harness::Canvas) -> Vec<String> {
    let mut differences = Vec::new();
    let blend = match rust.blend {
        TileBlend::Normal => "normal",
        TileBlend::Multiply => "multiply",
    };
    let whitening = match rust.whitening {
        TileWhitening::None => "none",
        TileWhitening::DimmedInWhite => "dimmedInWhite",
        TileWhitening::OnlyInWhite => "onlyInWhite",
        TileWhitening::OutsideWhite => "outsideWhite",
    };
    if swift["opacity"].as_f64().expect("an opacity") as f32 != rust.opacity {
        differences.push(format!("opacity {} / {}", swift["opacity"], rust.opacity));
    }
    if swift["blend"] != blend || swift["whitening"] != whitening {
        differences.push(format!("blend {} {} / {blend} {whitening}", swift["blend"], swift["whitening"]));
    }
    let expected_extent = if rust.id.starts_with("course") { course_extent_with_rust_numbers(scene, canvas) } else { rect(&swift["extent"]) };
    if !rect_close(expected_extent, rust.extent, EXTENT) {
        differences.push(format!("extent {} ({expected_extent:?}) / {:?}", swift["extent"], rust.extent));
    }
    if rust.id.starts_with("course") && !rect_close(rect(&swift["extent"]), swift_course_extent(scene, None), EXTENT) {
        differences.push(format!("Swift extent {} is not its items' union widened by 2", swift["extent"]));
    }
    let generation = swift["generation"].as_u64().expect("a generation");
    if rust.id.starts_with("course") {
        if rust.generation == 0 || rust.generation > canvas.cache.course_generation() {
            differences.push(format!("course generation {} outside 1..={}", rust.generation, canvas.cache.course_generation()));
        }
    } else if generation != rust.generation {
        differences.push(format!("generation {generation} / {}", rust.generation));
    }
    let content = swift["content"].as_str();
    match &rust.content {
        LayerContent::Underlay { scene, underlay, .. } => {
            let content = content.expect("an underlay content");
            let (rust_codes, choice) = match scene {
                UnderlayScene::Whole => (Vec::new(), None),
                UnderlayScene::Hidden(key) => (key.codes.clone(), None),
                UnderlayScene::NorthLines { choice, .. } => (Vec::new(), Some(choice.clone())),
            };
            if swift_codes(content) != rust_codes {
                differences.push(format!("codes {content} / {rust_codes:?}"));
            }
            if rust.id.ends_with("-north") {
                let chosen = canvas.state.event().underlays.iter().find(|candidate| &candidate.id == underlay).expect("the underlay").north_line_symbols.clone();
                if !content.contains(&format!(" {} ", swift_choice(&chosen))) {
                    differences.push(format!("north line choice {content} / {}", swift_choice(&chosen)));
                }
                if choice.is_some() != swift_codes(content).is_empty() {
                    differences.push(format!("north line scene {content} / {scene:?}"));
                }
            }
        }
        LayerContent::Marks(marks) => {
            if marks.is_empty() {
                differences.push("no marks".to_owned());
            }
            if rust.id.starts_with("custom-") {
                let ours = canvas.cache.layer_content(&rust.id).expect("a custom content");
                let scales: Vec<&str> = ours.split(' ').take(3).collect();
                let theirs: Vec<&str> = content.expect("a custom content").split(' ').take(3).collect();
                if scales != theirs {
                    differences.push(format!("custom scales {theirs:?} / {scales:?}"));
                }
            }
        }
    }
    differences
}

#[test]
fn the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built() {
    let names: Vec<String> = read("scenes.json")["scenes"].as_array().expect("scenes").iter().map(|name| name.as_str().expect("a name").to_owned()).collect();
    let mut failures = Vec::new();
    let mut compared = 0;
    let mut hidden_layers = 0;
    let fonts: &'static FontLibrary = Box::leak(Box::new(japanese_library()));
    for name in &names {
        let json = read(&format!("{name}.json"));
        let mut canvas = canvas_harness::Canvas::open_scene(name);
        canvas.fonts = fonts;
        let display = if json["courseDisplay"] == "overview" { CourseDisplay::Overview } else { CourseDisplay::Variation };
        let shown = match json["view"].as_str().expect("a view") {
            "course-A" => "A",
            _ => "RA",
        };
        canvas.show(Some(shown), display);
        canvas.layers_now();
        canvas.show(json["course"].as_str(), display);
        canvas.state.set_stage(match json["stage"].as_i64().expect("a stage") {
            1 => Stage::Map,
            2 => Stage::Course,
            3 => Stage::WhiteAndSpecial,
            _ => Stage::Output,
        });
        canvas.refresh();
        let layers = canvas.layers();
        let swift = json["layers"].as_array().expect("layers");
        let swift_ids: Vec<&str> = swift.iter().map(|layer| layer["id"].as_str().expect("an id")).collect();
        let rust_ids: Vec<&str> = layers.iter().map(|layer| layer.id.as_str()).collect();
        if swift_ids != rust_ids {
            failures.push((name.clone(), "order".to_owned(), format!("{swift_ids:?} / {rust_ids:?}")));
            continue;
        }
        for (swift, rust) in swift.iter().zip(&layers) {
            compared += 1;
            let differences = layer_differences(&json, swift, rust, &canvas);
            if !differences.is_empty() {
                failures.push((name.clone(), rust.id.clone(), differences.join("; ")));
            }
        }
        if name.starts_with("hide-") {
            let extra = layers.iter().filter(|layer| layer.id.ends_with("-reduced") || layer.id.ends_with("-north")).count();
            assert!(extra > 0, "{name} has no layer inside the white");
            hidden_layers += extra;
        }
        let shown: BTreeSet<(String, String, Vec<String>)> = canvas
            .cache
            .hidden_scenes()
            .shown_keys()
            .into_iter()
            .map(|key| (key.underlay.raw_value().to_owned(), kind_name(key.kind).to_owned(), key.codes.clone()))
            .collect();
        let expected: BTreeSet<(String, String, Vec<String>)> = json["hiddenScenesShown"]
            .as_array()
            .expect("shown scenes")
            .iter()
            .map(|key| {
                let codes = key["codes"].as_array().expect("codes").iter().map(|code| code.as_str().expect("a code").to_owned()).collect();
                (key["underlay"].as_str().expect("an underlay").to_owned(), key["kind"].as_str().expect("a kind").to_owned(), codes)
            })
            .collect();
        if shown != expected {
            failures.push((name.clone(), "hidden scenes shown".to_owned(), format!("{expected:?} / {shown:?}")));
        }
    }
    assert!(hidden_layers > 0);
    report("canvas layers", failures, compared);
}
