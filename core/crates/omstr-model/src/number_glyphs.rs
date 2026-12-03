use omstr_path::{Path, Point, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextSize {
    pub width: f64,
    pub height: f64,
}

pub fn number_size(text: &str, digit_height: f64) -> TextSize {
    let glyphs = glyph_indices(text);
    TextSize { width: digit_height * line_width(&glyphs), height: digit_height }
}

pub fn number_path(text: &str, digit_height: f64, center: Point) -> Path {
    let glyphs = glyph_indices(text);
    let origin = Point::new(center.x - digit_height * line_width(&glyphs) / 2.0, center.y - digit_height / 2.0);
    let mut path = Path::new();
    let mut position = 0.0;
    for (k, glyph) in glyphs.iter().enumerate() {
        if let Some(index) = *glyph {
            let [x, y, width, height] = GLYPH_INK_BOXES[index];
            let left = position + x + GLYPH_ADVANCES[index] / 2.0;
            let bottom = y + 0.5;
            path.add_rect(Rect::new(
                origin.x + digit_height * left,
                origin.y + digit_height * bottom,
                digit_height * width,
                digit_height * height,
            ));
        }
        position += advance(*glyph) + glyphs.get(k + 1).map_or(0.0, |next| kern(*glyph, *next));
    }
    path
}

fn glyph_indices(text: &str) -> Vec<Option<usize>> {
    text.chars().map(|character| GLYPH_CHARACTERS.iter().position(|known| *known == character)).collect()
}

fn advance(glyph: Option<usize>) -> f64 {
    glyph.map_or(0.0, |index| GLYPH_ADVANCES[index])
}

fn kern(first: Option<usize>, second: Option<usize>) -> f64 {
    first.zip(second).map_or(0.0, |(a, b)| GLYPH_PAIR_KERNS[a][b])
}

fn line_width(glyphs: &[Option<usize>]) -> f64 {
    let advances: f64 = glyphs.iter().map(|glyph| advance(*glyph)).sum();
    let kerns: f64 = glyphs.windows(2).map(|pair| kern(pair[0], pair[1])).sum();
    advances + kerns
}

pub const GLYPH_CHARACTERS: [char; 11] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '/'];

pub const GLYPH_ADVANCES: [f64; 11] = [0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.760347129506008, 0.37983978638184246];

pub const GLYPH_INK_BOXES: [[f64; 4]; 11] = [
    [-0.3234312416555407, -0.5166889185580774, 0.6381842456608812, 0.9993324432576769],
    [-0.23130841121495327, -0.5, 0.3604806408544726, 0.9826435246995995],
    [-0.33889185580774367, -0.5, 0.6469692923898531, 0.9826435246995995],
    [-0.3227636849132176, -0.5173564753004005, 0.6408544726301735, 1.0],
    [-0.3628170894526035, -0.5, 0.6769025367156208, 0.9786381842456608],
    [-0.3234312416555407, -0.5166889185580774, 0.6488651535380507, 0.9819759679572764],
    [-0.3287716955941255, -0.5166889185580774, 0.6461949265687583, 0.9993324432576769],
    [-0.31542056074766356, -0.5, 0.6335113484646194, 0.965954606141522],
    [-0.3247663551401869, -0.5166889185580774, 0.6448598130841121, 0.9993324432576769],
    [-0.3234312416555407, -0.5166889185580774, 0.6435246995994659, 0.9993324432576769],
    [-0.18991989319092123, -0.5166889185580774, 0.37983978638184246, 1.0120160213618157],
];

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
