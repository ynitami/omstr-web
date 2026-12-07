use std::collections::BTreeMap;

use omstr_ocad::{OcadFile, OcadObject, OcadSymbol, OcadSymbolKind};
use omstr_path::Point;

#[derive(Clone, Debug, PartialEq)]
pub struct NorthLineCandidate {
    pub symbol_number: i64,
    pub code: String,
    pub straight_pieces: usize,
    pub tracks: usize,
    pub direction_degrees: f64,
    pub spacing_millimetres: Option<f64>,
    pub is_north_line: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NorthLineDetector {
    pub minimum_piece_length: f64,
    pub straightness: f64,
    pub direction_tolerance: f64,
    pub track_tolerance: f64,
    pub minimum_tracks: usize,
    pub minimum_spacing: f64,
    pub spacing_tolerance: f64,
    pub aligned_share: f64,
    pub maximum_tilt_from_map_up: f64,
}

impl Default for NorthLineDetector {
    fn default() -> Self {
        NorthLineDetector {
            minimum_piece_length: 5.0,
            straightness: 0.98,
            direction_tolerance: 2.0,
            track_tolerance: 0.5,
            minimum_tracks: 3,
            minimum_spacing: 5.0,
            spacing_tolerance: 0.15,
            aligned_share: 0.8,
            maximum_tilt_from_map_up: 20.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StraightPiece {
    pub length: f64,
    pub direction: f64,
    pub midpoint: Point,
}

impl NorthLineDetector {
    pub fn north_line_symbols(&self, file: &OcadFile) -> Vec<i64> {
        self.candidates(file).into_iter().filter(|candidate| candidate.is_north_line).map(|candidate| candidate.symbol_number).collect()
    }

    pub fn candidates(&self, file: &OcadFile) -> Vec<NorthLineCandidate> {
        let mut line_symbols: BTreeMap<i64, &OcadSymbol> = BTreeMap::new();
        for symbol in file.symbols.iter().filter(|symbol| matches!(symbol.kind, OcadSymbolKind::Line(_)) && !symbol.is_hidden()) {
            line_symbols.insert(symbol.number, symbol);
        }
        let mut objects_by_symbol: BTreeMap<i64, Vec<&OcadObject>> = BTreeMap::new();
        for object in file.visible_objects().into_iter().filter(|object| line_symbols.contains_key(&object.symbol)) {
            objects_by_symbol.entry(object.symbol).or_default().push(object);
        }
        objects_by_symbol.iter().map(|(number, objects)| self.candidate(line_symbols[number], objects)).collect()
    }

    fn candidate(&self, symbol: &OcadSymbol, objects: &[&OcadObject]) -> NorthLineCandidate {
        let pieces: Vec<StraightPiece> = objects.iter().filter_map(|object| self.piece(object)).collect();
        let inked: f64 = objects.iter().map(|object| polyline_length(object)).sum();
        let mut result = NorthLineCandidate {
            symbol_number: symbol.number,
            code: symbol.code(),
            straight_pieces: pieces.len(),
            tracks: 0,
            direction_degrees: 0.0,
            spacing_millimetres: None,
            is_north_line: false,
        };
        let Some(direction) = self.dominant_direction(&pieces) else { return result };
        result.direction_degrees = direction;
        if angular_distance(direction, 90.0) > self.maximum_tilt_from_map_up {
            return result;
        }
        let aligned: Vec<StraightPiece> = pieces.iter().copied().filter(|piece| angular_distance(piece.direction, direction) <= self.direction_tolerance).collect();
        if !(inked > 0.0 && aligned.iter().map(|piece| piece.length).sum::<f64>() >= self.aligned_share * inked) {
            return result;
        }
        let offsets = self.track_offsets(&aligned, direction);
        result.tracks = offsets.len();
        if offsets.len() < self.minimum_tracks {
            return result;
        }
        let gaps: Vec<f64> = offsets.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let Some(base) = gaps.iter().copied().reduce(f64::min) else { return result };
        if base < self.minimum_spacing {
            return result;
        }
        result.spacing_millimetres = Some(base);
        result.is_north_line = gaps.iter().all(|gap| {
            let multiple = (gap / base).round();
            (gap / base - multiple).abs() <= self.spacing_tolerance
        });
        result
    }

    pub fn piece(&self, object: &OcadObject) -> Option<StraightPiece> {
        let anchors = anchors(object);
        let (first, last) = (*anchors.first()?, *anchors.last()?);
        if anchors.len() < 2 {
            return None;
        }
        let length = polyline_length(object);
        let chord = (last.x - first.x).hypot(last.y - first.y);
        if !(chord >= self.minimum_piece_length && chord >= self.straightness * length) {
            return None;
        }
        let mut degrees = (last.y - first.y).atan2(last.x - first.x) * 180.0 / std::f64::consts::PI;
        degrees %= 180.0;
        if degrees < 0.0 {
            degrees += 180.0;
        }
        Some(StraightPiece { length: chord, direction: degrees, midpoint: Point::new((first.x + last.x) / 2.0, (first.y + last.y) / 2.0) })
    }

    pub fn dominant_direction(&self, pieces: &[StraightPiece]) -> Option<f64> {
        let mut best: Option<(f64, f64)> = None;
        for piece in pieces {
            let weight = self.weight_around(piece.direction, pieces);
            if best.is_none_or(|(_, heaviest)| heaviest < weight) {
                best = Some((piece.direction, weight));
            }
        }
        best.map(|(direction, _)| direction)
    }

    fn weight_around(&self, direction: f64, pieces: &[StraightPiece]) -> f64 {
        pieces.iter().filter(|piece| angular_distance(piece.direction, direction) <= self.direction_tolerance).map(|piece| piece.length).sum()
    }

    fn track_offsets(&self, pieces: &[StraightPiece], direction: f64) -> Vec<f64> {
        let radians = direction * std::f64::consts::PI / 180.0;
        let mut offsets: Vec<f64> = pieces.iter().map(|piece| -radians.sin() * piece.midpoint.x + radians.cos() * piece.midpoint.y).collect();
        offsets.sort_by(f64::total_cmp);
        let mut tracks: Vec<Vec<f64>> = Vec::new();
        for offset in offsets {
            match tracks.last_mut() {
                Some(track) if offset - track[track.len() - 1] <= self.track_tolerance => track.push(offset),
                _ => tracks.push(vec![offset]),
            }
        }
        tracks.iter().map(|track| track.iter().sum::<f64>() / track.len() as f64).collect()
    }
}

fn anchors(object: &OcadObject) -> Vec<Point> {
    object.coordinates.iter().filter(|coordinate| !coordinate.is_bezier_control()).map(|coordinate| Point::new(coordinate.x_mm(), coordinate.y_mm())).collect()
}

fn polyline_length(object: &OcadObject) -> f64 {
    anchors(object).windows(2).map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y)).sum()
}

pub fn angular_distance(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 180.0;
    d.min(180.0 - d)
}
