use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::OnceLock;

use omstr_path::{Path, Point};
use omstr_text::{BundledFace, FontLibrary, LineLayout, TableMeasures};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextSize {
    pub width: f64,
    pub height: f64,
}

pub const DIGIT_HEIGHT_PER_EM: f64 = 0.7314453125;

const NUMBER_FACE: BundledFace = BundledFace::LatinRegular;

pub fn number_size(text: &str, digit_height: f64) -> TextSize {
    TextSize { width: line(text, digit_height).width, height: digit_height }
}

pub trait NumberInk {
    fn number_path(&self, text: &str, digit_height: f64, center: Point) -> Path;
}

pub struct BundledNumberInk;

impl NumberInk for BundledNumberInk {
    fn number_path(&self, text: &str, digit_height: f64, center: Point) -> Path {
        let line = line(text, digit_height);
        let origin = Point::new(center.x - line.width / 2.0, center.y - digit_height / 2.0);
        FontLibrary::shared_latin().line_outline(&line, origin)
    }
}

thread_local! {
    static NUMBER_INK: RefCell<Rc<dyn NumberInk>> = RefCell::new(Rc::new(BundledNumberInk));
}

#[must_use = "the ink goes back to the previous one when the scope is dropped"]
pub struct NumberInkScope(Option<Rc<dyn NumberInk>>);

impl Drop for NumberInkScope {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            NUMBER_INK.with(|ink| *ink.borrow_mut() = previous);
        }
    }
}

pub fn use_number_ink(ink: Rc<dyn NumberInk>) -> NumberInkScope {
    NumberInkScope(Some(NUMBER_INK.with(|current| current.replace(ink))))
}

pub fn number_path(text: &str, digit_height: f64, center: Point) -> Path {
    let ink = NUMBER_INK.with(|ink| Rc::clone(&ink.borrow()));
    ink.number_path(text, digit_height, center)
}

fn line(text: &str, digit_height: f64) -> LineLayout {
    FontLibrary::shared_latin().layout_line_with(text, NUMBER_FACE, digit_height / DIGIT_HEIGHT_PER_EM, swift_measures())
}

fn swift_measures() -> &'static TableMeasures {
    static MEASURES: OnceLock<TableMeasures> = OnceLock::new();
    MEASURES.get_or_init(|| {
        let em = |per_digit_height: f64| per_digit_height * DIGIT_HEIGHT_PER_EM;
        let advances = GLYPH_CHARACTERS.iter().zip(GLYPH_ADVANCES).map(|(character, advance)| (*character, em(advance))).collect();
        let mut kerning = BTreeMap::new();
        for (first, row) in GLYPH_CHARACTERS.iter().zip(GLYPH_PAIR_KERNS) {
            for (second, kern) in GLYPH_CHARACTERS.iter().zip(row) {
                kerning.insert((*first, *second), em(kern));
            }
        }
        TableMeasures { advances, kerning, metrics: None }
    })
}

pub const GLYPH_CHARACTERS: [char; 11] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '/'];

pub const GLYPH_ADVANCES: [f64; 11] = [0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.37983978638184246];

pub const GLYPH_PAIR_KERNS: [[f64; 11]; 11] = [
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, -0.1014686248331107, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.1102230246251565e-16],
    [-1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, -1.1102230246251565e-16, 0.0],
];
