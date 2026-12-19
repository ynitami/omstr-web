use omstr_path::{AffineTransform, LineCap, LineJoin, Path, Point, Rect};

use crate::pdf_import::ImportedPage;
use crate::surface::Surface;
use crate::writer::{FillRule, Rgb, Stroke};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Operator(String),
    Operand,
}

#[derive(Clone)]
struct GraphicsState {
    fill: Rgb,
    stroke: Rgb,
    line: Stroke,
}

impl GraphicsState {
    fn initial() -> GraphicsState {
        GraphicsState {
            fill: Rgb::new(0.0, 0.0, 0.0),
            stroke: Rgb::new(0.0, 0.0, 0.0),
            line: Stroke { width: 1.0, cap: LineCap::Butt, join: LineJoin::Miter, miter_limit: 10.0, dash: Vec::new() },
        }
    }
}

pub fn replay<S: Surface + ?Sized>(page: &ImportedPage, surface: &mut S) {
    let [x0, y0, x1, y1] = page.media_box;
    surface.save();
    surface.clip_rect(Rect::new(x0, y0, x1 - x0, y1 - y0));
    let mut replayer = Replayer { surface, state: GraphicsState::initial(), saved: Vec::new(), path: Path::new(), pending_clip: None, operands: Vec::new() };
    for token in tokens(&page.content) {
        match token {
            Token::Number(value) => replayer.operands.push(value),
            Token::Operand => replayer.operands.clear(),
            Token::Operator(operator) => {
                replayer.apply(&operator);
                replayer.operands.clear();
            }
        }
    }
    for _ in 0..replayer.saved.len() {
        replayer.surface.restore();
    }
    surface.restore();
}

struct Replayer<'s, S: Surface + ?Sized> {
    surface: &'s mut S,
    state: GraphicsState,
    saved: Vec<GraphicsState>,
    path: Path,
    pending_clip: Option<FillRule>,
    operands: Vec<f64>,
}

impl<S: Surface + ?Sized> Replayer<'_, S> {
    fn point(&self, at: usize) -> Option<Point> {
        Some(Point::new(*self.operands.get(at)?, *self.operands.get(at + 1)?))
    }

    fn colour(&self) -> Option<Rgb> {
        match self.operands.as_slice() {
            [gray] => Some(Rgb::new(*gray, *gray, *gray)),
            [red, green, blue] => Some(Rgb::new(*red, *green, *blue)),
            [cyan, magenta, yellow, black] => Some(Rgb::new((1.0 - cyan) * (1.0 - black), (1.0 - magenta) * (1.0 - black), (1.0 - yellow) * (1.0 - black))),
            _ => None,
        }
    }

    fn apply(&mut self, operator: &str) {
        match operator {
            "q" => {
                self.saved.push(self.state.clone());
                self.surface.save();
            }
            "Q" => {
                if let Some(state) = self.saved.pop() {
                    self.state = state;
                    self.surface.restore();
                }
            }
            "cm" => {
                if let [a, b, c, d, tx, ty] = self.operands.as_slice() {
                    self.surface.concat(&AffineTransform::new(*a, *b, *c, *d, *tx, *ty));
                }
            }
            "w" => {
                if let Some(width) = self.operands.first() {
                    self.state.line.width = *width;
                }
            }
            "J" => {
                self.state.line.cap = match self.operands.first().map(|value| *value as i64) {
                    Some(1) => LineCap::Round,
                    Some(2) => LineCap::Square,
                    _ => LineCap::Butt,
                };
            }
            "j" => {
                self.state.line.join = match self.operands.first().map(|value| *value as i64) {
                    Some(1) => LineJoin::Round,
                    Some(2) => LineJoin::Bevel,
                    _ => LineJoin::Miter,
                };
            }
            "M" => {
                if let Some(limit) = self.operands.first() {
                    self.state.line.miter_limit = *limit;
                }
            }
            "g" | "rg" | "k" | "sc" | "scn" => {
                if let Some(colour) = self.colour() {
                    self.state.fill = colour;
                }
            }
            "G" | "RG" | "K" | "SC" | "SCN" => {
                if let Some(colour) = self.colour() {
                    self.state.stroke = colour;
                }
            }
            "m" => {
                if let Some(to) = self.point(0) {
                    self.path.move_to(to);
                }
            }
            "l" => {
                if let Some(to) = self.point(0) {
                    self.path.line_to(to);
                }
            }
            "c" => {
                if let (Some(first), Some(second), Some(to)) = (self.point(0), self.point(2), self.point(4)) {
                    self.path.cubic_to(first, second, to);
                }
            }
            "v" => {
                if let (Some(current), Some(second), Some(to)) = (self.path.current_point(), self.point(0), self.point(2)) {
                    self.path.cubic_to(current, second, to);
                }
            }
            "y" => {
                if let (Some(first), Some(to)) = (self.point(0), self.point(2)) {
                    self.path.cubic_to(first, to, to);
                }
            }
            "h" => {
                self.path.close();
            }
            "re" => {
                if let [x, y, width, height] = self.operands.as_slice() {
                    self.path.add_rect(Rect::new(*x, *y, *width, *height));
                }
            }
            "W" => self.pending_clip = Some(FillRule::Winding),
            "W*" => self.pending_clip = Some(FillRule::EvenOdd),
            "f" | "F" => self.paint(Some(FillRule::Winding), false, false),
            "f*" => self.paint(Some(FillRule::EvenOdd), false, false),
            "S" => self.paint(None, true, false),
            "s" => self.paint(None, true, true),
            "B" => self.paint(Some(FillRule::Winding), true, false),
            "B*" => self.paint(Some(FillRule::EvenOdd), true, false),
            "b" => self.paint(Some(FillRule::Winding), true, true),
            "b*" => self.paint(Some(FillRule::EvenOdd), true, true),
            "n" => self.paint(None, false, false),
            _ => {}
        }
    }

    fn paint(&mut self, fill: Option<FillRule>, stroke: bool, close: bool) {
        if close {
            self.path.close();
        }
        let path = std::mem::take(&mut self.path);
        if let Some(rule) = fill {
            self.surface.fill(&path, self.state.fill, rule);
        }
        if stroke {
            self.surface.stroke(&path, self.state.stroke, &self.state.line);
        }
        if let Some(rule) = self.pending_clip.take() {
            self.surface.clip(&path, rule);
        }
    }
}

fn is_delimiter(byte: u8) -> bool {
    matches!(byte, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

fn tokens(content: &[u8]) -> Vec<Token> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < content.len() {
        let byte = content[at];
        if byte.is_ascii_whitespace() {
            at += 1;
        } else if byte == b'%' {
            while at < content.len() && content[at] != b'\n' && content[at] != b'\r' {
                at += 1;
            }
        } else if byte == b'(' {
            at = after_string(content, at);
            found.push(Token::Operand);
        } else if byte == b'<' && content.get(at + 1) == Some(&b'<') {
            at = after_nested(content, at, b"<<", b">>");
            found.push(Token::Operand);
        } else if byte == b'<' {
            at = content[at..].iter().position(|candidate| *candidate == b'>').map_or(content.len(), |end| at + end + 1);
            found.push(Token::Operand);
        } else if byte == b'[' {
            at = after_nested(content, at, b"[", b"]");
            found.push(Token::Operand);
        } else if byte == b'/' {
            at += 1;
            while at < content.len() && !content[at].is_ascii_whitespace() && !is_delimiter(content[at]) {
                at += 1;
            }
            found.push(Token::Operand);
        } else {
            let start = at;
            while at < content.len() && !content[at].is_ascii_whitespace() && !is_delimiter(content[at]) {
                at += 1;
            }
            if at == start {
                at += 1;
                continue;
            }
            let word = String::from_utf8_lossy(&content[start..at]).into_owned();
            if word == "BI" {
                at = content[at..].windows(2).position(|pair| pair == b"EI").map_or(content.len(), |end| at + end + 2);
                found.push(Token::Operand);
            } else {
                match word.parse::<f64>() {
                    Ok(value) => found.push(Token::Number(value)),
                    Err(_) => found.push(Token::Operator(word)),
                }
            }
        }
    }
    found
}

fn after_string(content: &[u8], start: usize) -> usize {
    let mut depth = 0usize;
    let mut at = start;
    while at < content.len() {
        match content[at] {
            b'\\' => at += 1,
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    content.len()
}

fn after_nested(content: &[u8], start: usize, open: &[u8], close: &[u8]) -> usize {
    let mut depth = 0usize;
    let mut at = start;
    while at < content.len() {
        if content[at..].starts_with(open) {
            depth += 1;
            at += open.len();
        } else if content[at..].starts_with(close) {
            depth = depth.saturating_sub(1);
            at += close.len();
            if depth == 0 {
                return at;
            }
        } else if content[at] == b'(' {
            at = after_string(content, at);
        } else {
            at += 1;
        }
    }
    content.len()
}
