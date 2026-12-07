use std::collections::{HashMap, HashSet};
use std::path::{Path as FilePath, PathBuf};

use omstr_edit::document_state::DocumentState;
use omstr_edit::document_state::symbol_hiding::UnderlaySymbols;
use omstr_edit::picking::CourseDisplay;
use omstr_edit::press_rules::Stage;
use omstr_edit::symbol_hiding_list::HidingColumn;
use omstr_export::canvas_scene::{CanvasCache, CanvasWhite, TileLayer};
use omstr_export::hidden_scenes::build_hidden_scene;
use omstr_export::loaded_underlay::LoadedUnderlay;
use omstr_export::north_line_choice::north_line_codes;
use omstr_model::course_mask::MaskStyle;
use omstr_model::event::{CourseID, Event, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapPoint;
use omstr_model::project_format::ProjectFormat;
use omstr_ocad::OcadFile;
use omstr_path::Rect;
use omstr_symbolize::map_scene::MapScene;
use omstr_symbolize::symbolizer::Symbolizer;
use omstr_text::FontLibrary;
use omstr_underlay::{native_bounds, reference_bounds, NativeSize};

pub const UNDERLAY_GENERATION: u64 = 1;

pub fn course_paint_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/course-paint")
}

pub fn counting_ids() -> omstr_edit::document_state::RandomBytes {
    let mut next = 0u128;
    Box::new(move || {
        next += 1;
        next.to_be_bytes()
    })
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    let read = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
    (read(16), read(20))
}

fn transformed(native: Rect, underlay: &Underlay) -> Rect {
    let corners = [(native.x, native.y), (native.x + native.width, native.y), (native.x, native.y + native.height), (native.x + native.width, native.y + native.height)]
        .map(|(x, y)| underlay.to_reference.apply(MapPoint { x, y }));
    let min_x = corners.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let min_y = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_x = corners.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let max_y = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

pub fn halve_the_window_sizes_ddcd252_saves(event: &mut Event) {
    for section in event.courses.iter_mut().filter_map(|course| course.mask.as_mut()).flat_map(|mask| mask.sections.iter_mut()) {
        if section.style == MaskStyle::Window {
            section.radius.value /= 2.0;
        }
    }
}

pub struct LoadedMaps {
    pub underlays: Vec<LoadedUnderlay>,
    pub files: HashMap<UnderlayID, OcadFile>,
}

pub fn load_underlays(event: &Event, folder: &FilePath) -> LoadedMaps {
    let mut files = HashMap::new();
    let underlays = event
        .underlays
        .iter()
        .map(|underlay| {
            let bytes = std::fs::read(folder.join(&underlay.relative_path)).expect("the underlay file");
            if underlay.kind == UnderlayKind::Ocad {
                let file = OcadFile::parse(&bytes).expect("an OCAD map");
                let bounds = transformed(Symbolizer::scene(&file).extent, underlay);
                let loaded = LoadedUnderlay::ocad(underlay, &file, bounds, UNDERLAY_GENERATION);
                files.insert(underlay.id.clone(), file);
                loaded
            } else {
                let (width, height) = png_size(&bytes);
                let native = reference_bounds(native_bounds(NativeSize::Image { width, height }, underlay.pixels_per_millimetre), &underlay.to_reference);
                LoadedUnderlay::raster(underlay, Rect::new(native.min_x, native.min_y, native.max_x - native.min_x, native.max_y - native.min_y), UNDERLAY_GENERATION)
            }
        })
        .collect();
    LoadedMaps { underlays, files }
}

pub struct Canvas {
    pub state: DocumentState,
    pub cache: CanvasCache<MapScene>,
    pub maps: LoadedMaps,
    pub fonts: &'static FontLibrary,
}

impl Canvas {
    pub fn open(event: Event, folder: &FilePath) -> Canvas {
        let maps = load_underlays(&event, folder);
        Canvas { state: DocumentState::new(event, counting_ids()), cache: CanvasCache::default(), maps, fonts: FontLibrary::shared_latin() }
    }

    pub fn open_scene(name: &str) -> Canvas {
        let folder = course_paint_folder().join(name);
        let mut event = ProjectFormat::decode(&std::fs::read(folder.join("project.json")).expect("project.json")).expect("a project");
        halve_the_window_sizes_ddcd252_saves(&mut event);
        Canvas::open(event, &folder)
    }

    pub fn show(&mut self, course: Option<&str>, display: CourseDisplay) {
        self.state.set_course_id(course.map(CourseID::new));
        self.state.set_course_display(display);
        self.refresh();
    }

    pub fn enter(&mut self, stage: Stage) {
        self.state.enter(stage);
        self.refresh();
    }

    pub fn edit(&mut self, change: impl FnOnce(&mut Event)) {
        let mut edited = self.state.event().clone();
        change(&mut edited);
        self.state.replace_without_undo(edited);
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.cache.refresh(&self.state);
    }

    pub fn underlay_id(&self) -> UnderlayID {
        self.state.event().underlays[0].id.clone()
    }

    pub fn loaded(&self, id: &UnderlayID) -> &LoadedUnderlay {
        self.maps.underlays.iter().find(|underlay| &underlay.id == id).expect("a loaded underlay")
    }

    pub fn layers_now(&mut self) -> (Vec<TileLayer>, usize) {
        let made = self.cache.layers(&self.state, &self.maps.underlays, self.fonts);
        (made.layers, made.requests.len())
    }

    pub fn finish_building(&mut self) {
        let keys: Vec<_> = self.cache.hidden_scenes().building().iter().cloned().collect();
        for key in keys {
            let underlay = self.loaded(&key.underlay).clone();
            let scene = self.maps.files.get(&key.underlay).and_then(|file| build_hidden_scene(file, &underlay, &key));
            self.cache.finish_hidden_scene(&key, scene, &self.maps.underlays);
        }
    }

    pub fn layers(&mut self) -> Vec<TileLayer> {
        self.layers_now();
        self.finish_building();
        let layers = self.layers_now().0;
        assert!(!self.cache.is_building_hidden_symbols());
        layers
    }

    pub fn ids(&mut self) -> Vec<String> {
        self.layers().into_iter().map(|layer| layer.id).collect()
    }

    pub fn generation(&mut self, id: &str) -> Option<u64> {
        self.layers().into_iter().find(|layer| layer.id == id).map(|layer| layer.generation)
    }

    pub fn white(&self) -> Option<CanvasWhite> {
        self.cache.white(&self.state)
    }

    pub fn set_symbols_hidden(&mut self, codes: &[&str], hidden: bool, column: HidingColumn) {
        let id = self.underlay_id();
        let loaded = self.loaded(&id).clone();
        let choice = self.state.event().underlays[0].north_line_symbols.clone();
        let north: HashSet<String> = north_line_codes(&choice, &loaded);
        let codes: Vec<String> = codes.iter().map(|code| (*code).to_owned()).collect();
        self.state.set_symbols_hidden(&codes, hidden, column, &UnderlaySymbols { underlay: &id, symbols: &loaded.symbols, north_line_codes: &north });
        self.refresh();
    }
}
