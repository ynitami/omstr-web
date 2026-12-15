use std::collections::{BTreeSet, HashMap, HashSet};

use omstr_edit::swift_text::canonical;
use omstr_model::event::UnderlayID;
use omstr_model::north_lines::NorthLineSymbols;
use omstr_ocad::OcadFile;
use omstr_symbolize::map_scene::MapScene;
use omstr_symbolize::symbolizer::Symbolizer;

use crate::loaded_underlay::LoadedUnderlay;
use crate::north_line_choice::north_line_symbols;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HiddenSceneKind {
    Outside,
    Reduced,
    NorthLines,
    InsideCircles,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HiddenSceneKey {
    pub underlay: UnderlayID,
    pub generation: u64,
    pub kind: HiddenSceneKind,
    pub codes: Vec<String>,
}

impl HiddenSceneKey {
    pub fn new(underlay: UnderlayID, generation: u64, kind: HiddenSceneKind, codes: &HashSet<String>) -> HiddenSceneKey {
        let codes: BTreeSet<String> = codes.iter().map(|code| canonical(code)).collect();
        HiddenSceneKey { underlay, generation, kind, codes: codes.into_iter().collect() }
    }

    pub fn slot(&self) -> HiddenSceneSlot {
        HiddenSceneSlot { underlay: self.underlay.clone(), kind: self.kind }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HiddenSceneSlot {
    pub underlay: UnderlayID,
    pub kind: HiddenSceneKind,
}

#[derive(Clone, Debug)]
pub struct HiddenSceneStore<S> {
    scenes: HashMap<HiddenSceneKey, S>,
    shown: HashMap<HiddenSceneSlot, HiddenSceneKey>,
    previous: HashMap<HiddenSceneSlot, HiddenSceneKey>,
    building: HashSet<HiddenSceneKey>,
}

impl<S> Default for HiddenSceneStore<S> {
    fn default() -> Self {
        HiddenSceneStore { scenes: HashMap::new(), shown: HashMap::new(), previous: HashMap::new(), building: HashSet::new() }
    }
}

impl<S> HiddenSceneStore<S> {
    pub fn show(&mut self, key: &HiddenSceneKey) {
        let slot = key.slot();
        if self.shown.get(&slot) != Some(key) {
            match self.shown.insert(slot.clone(), key.clone()) {
                Some(last) => self.previous.insert(slot.clone(), last),
                None => self.previous.remove(&slot),
            };
        }
        let kept = [self.shown.get(&slot).cloned(), self.previous.get(&slot).cloned()];
        self.scenes.retain(|known, _| known.slot() != slot || kept.contains(&Some(known.clone())));
    }

    pub fn shown_key(&self, slot: &HiddenSceneSlot) -> Option<&HiddenSceneKey> {
        self.shown.get(slot)
    }

    pub fn shown_keys(&self) -> Vec<&HiddenSceneKey> {
        self.shown.values().collect()
    }

    pub fn scene(&self, key: &HiddenSceneKey) -> Option<&S> {
        self.scenes.get(key)
    }

    pub fn fallback(&self, key: &HiddenSceneKey) -> Option<&HiddenSceneKey> {
        let last = self.shown.get(&key.slot())?;
        (last.generation == key.generation && self.scenes.contains_key(last)).then_some(last)
    }

    pub fn is_building(&self) -> bool {
        !self.building.is_empty()
    }

    pub fn building(&self) -> &HashSet<HiddenSceneKey> {
        &self.building
    }

    pub fn request(&mut self, key: &HiddenSceneKey) -> bool {
        self.building.insert(key.clone())
    }

    pub fn finish(&mut self, key: &HiddenSceneKey, scene: Option<S>, current_generation: u64) {
        self.building.remove(key);
        let Some(scene) = scene else { return };
        if current_generation != key.generation {
            return;
        }
        self.scenes.insert(key.clone(), scene);
        if !self.shown.contains_key(&key.slot()) {
            self.show(key);
        }
    }
}

pub fn build_hidden_scene(file: &OcadFile, underlay: &LoadedUnderlay, key: &HiddenSceneKey) -> Option<MapScene> {
    let codes: HashSet<String> = key.codes.iter().cloned().collect();
    let numbers: HashSet<i64> = underlay.symbol_numbers(&codes).into_iter().collect();
    match key.kind {
        HiddenSceneKind::NorthLines => (!codes.is_empty()).then(|| Symbolizer::scene_only_symbols(file, &numbers)),
        HiddenSceneKind::Outside | HiddenSceneKind::Reduced | HiddenSceneKind::InsideCircles if codes.is_empty() => Some(Symbolizer::scene(file)),
        HiddenSceneKind::Outside | HiddenSceneKind::Reduced | HiddenSceneKind::InsideCircles => Some(Symbolizer::new(file).build_including(|object| !numbers.contains(&object.symbol))),
    }
}

pub fn build_north_line_scene(file: &OcadFile, underlay: &LoadedUnderlay, choice: &NorthLineSymbols) -> Option<MapScene> {
    let numbers: HashSet<i64> = north_line_symbols(choice, underlay).into_iter().collect();
    (!numbers.is_empty()).then(|| Symbolizer::scene_only_symbols(file, &numbers))
}
