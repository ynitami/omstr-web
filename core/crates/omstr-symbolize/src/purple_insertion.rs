/* Lower purple detection adapted from Purple Pen, src/PurplePenCore/CoreMapUtil.cs
 * (https://github.com/petergolde/PurplePen, commit bcd20c43c15a1f7746c68fa1ea9c881228ea5aee).
 *
 * Copyright (c) 2006-2008, Peter Golde
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are
 * met:
 *
 * 1. Redistributions of source code must retain the above copyright
 * notice, this list of conditions and the following disclaimer.
 *
 * 2. Redistributions in binary form must reproduce the above copyright
 * notice, this list of conditions and the following disclaimer in the
 * documentation and/or other materials provided with the distribution.
 *
 * 3. Neither the name of Peter Golde, nor "Purple Pen", nor the names
 * of its contributors may be used to endorse or promote products
 * derived from this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND
 * CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
 * DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
 * CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
 * SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
 * BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
 * SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
 * INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
 * WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
 * NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
 * USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 */

use std::collections::{HashMap, HashSet};

use omstr_ocad::{Cmyk, OcadColor, OcadFile, OcadSymbolKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    LowerPurpleInTable,
    BelowSolidLineColors,
    Top,
}

impl Rule {
    pub fn description(self) -> &'static str {
        match self {
            Rule::LowerPurpleInTable => "R1 lower purple found in the color table",
            Rule::BelowSolidLineColors => "R2 directly below the lowest 100% black/brown/blue line or point color",
            Rule::Top => "R3 no reference colors, drawn on top",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurpleInsertion {
    pub split_position: i64,
    pub rule: Rule,
    pub protected_positions: Vec<i64>,
    pub fill_positions: Vec<i64>,
    pub candidates: Vec<i64>,
}

pub const PURPLE: Cmyk = Cmyk { c: 35.0, m: 85.0, y: 0.0, k: 0.0 };
const BLACK: Cmyk = Cmyk { c: 0.0, m: 0.0, y: 0.0, k: 100.0 };
const BROWN: Cmyk = Cmyk { c: 0.0, m: 56.0, y: 100.0, k: 18.0 };
const BLUE: Cmyk = Cmyk { c: 100.0, m: 0.0, y: 0.0, k: 0.0 };

impl PurpleInsertion {
    pub fn protected_below_split(&self) -> Vec<i64> {
        self.protected_positions.iter().copied().filter(|&p| p >= self.split_position).collect()
    }

    pub fn fills_above_split(&self) -> Vec<i64> {
        self.fill_positions.iter().copied().filter(|&p| p < self.split_position).collect()
    }

    pub fn satisfies_rev4_order(&self) -> bool {
        self.protected_below_split().is_empty() && self.rule != Rule::Top
    }

    pub fn cost(&self, split: i64) -> usize {
        Self::cost_of(&self.protected_positions, &self.fill_positions, split)
    }

    fn cost_of(protected: &[i64], fills: &[i64], split: i64) -> usize {
        protected.iter().filter(|&&p| p >= split).count() + fills.iter().filter(|&&p| p < split).count()
    }

    pub fn is_purple(color: &OcadColor) -> bool {
        color.cmyk.is_close(&PURPLE, 1.0)
    }

    pub fn is_protected_solid(color: &OcadColor) -> bool {
        [BLACK, BROWN, BLUE].iter().any(|c| color.cmyk.is_close(c, 1.0))
    }

    pub fn estimate(file: &OcadFile) -> PurpleInsertion {
        let usage = ColorUsage::new(file);
        let protected: Vec<i64> = file
            .colors
            .iter()
            .filter(|c| {
                Self::is_protected_solid(c)
                    && usage.line_or_point.contains_key(&c.number)
                    && !usage.area_fill.contains_key(&c.number)
            })
            .map(|c| c.table_position)
            .collect();
        let fills: Vec<i64> = file
            .colors
            .iter()
            .filter(|c| usage.area_fill.contains_key(&c.number) && !Self::is_purple(c))
            .map(|c| c.table_position)
            .collect();
        Self::estimate_from(&file.colors, protected, fills)
    }

    pub fn estimate_from(colors: &[OcadColor], protected_positions: Vec<i64>, fill_positions: Vec<i64>) -> PurpleInsertion {
        let candidates = Self::lower_purple_candidates(colors);
        let cost = |split: i64| Self::cost_of(&protected_positions, &fill_positions, split);
        let best = candidates.iter().copied().min_by_key(|&c| (cost(c), -c));
        let (split_position, rule) = if let Some(best) = best {
            (best, Rule::LowerPurpleInTable)
        } else if let Some(lowest) = protected_positions.iter().copied().max() {
            (lowest + 1, Rule::BelowSolidLineColors)
        } else {
            (0, Rule::Top)
        };
        let mut protected_positions = protected_positions;
        let mut fill_positions = fill_positions;
        protected_positions.sort_unstable();
        fill_positions.sort_unstable();
        PurpleInsertion { split_position, rule, protected_positions, fill_positions, candidates }
    }

    pub fn lower_purple_candidates(colors: &[OcadColor]) -> Vec<i64> {
        let purples: Vec<i64> = colors.iter().filter(|c| Self::is_purple(c)).map(|c| c.table_position).collect();
        let blacks: Vec<i64> =
            colors.iter().filter(|c| c.cmyk.is_close(&BLACK, 1.0)).map(|c| c.table_position).collect();
        purples
            .iter()
            .copied()
            .filter(|&lower| blacks.iter().any(|&b| b < lower && purples.iter().any(|&p| p < b)))
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorUsage {
    pub line_or_point: HashMap<i64, i64>,
    pub area_fill: HashMap<i64, i64>,
}

impl ColorUsage {
    pub fn new(file: &OcadFile) -> ColorUsage {
        let mut objects_per_symbol: HashMap<i64, i64> = HashMap::new();
        for object in file.visible_objects() {
            *objects_per_symbol.entry(object.symbol).or_default() += 1;
        }
        let mut usage = ColorUsage::default();
        for symbol in &file.symbols {
            let Some(&objects) = objects_per_symbol.get(&symbol.number) else {
                continue;
            };
            let mut strokes = |colors: Vec<i64>| {
                for c in colors.into_iter().collect::<HashSet<_>>() {
                    *usage.line_or_point.entry(c).or_default() += objects;
                }
            };
            match &symbol.kind {
                OcadSymbolKind::Point(elements) => strokes(elements.iter().map(|e| e.color).collect()),
                OcadSymbolKind::Line(line) => {
                    let mut colors = Vec::new();
                    if line.line_width > 0 {
                        colors.push(line.line_color);
                    }
                    if line.dbl_mode > 0 {
                        if line.dbl_left_width > 0 {
                            colors.push(line.dbl_left_color);
                        }
                        if line.dbl_right_width > 0 {
                            colors.push(line.dbl_right_color);
                        }
                    }
                    let decorations = line
                        .primary_elements
                        .iter()
                        .chain(&line.secondary_elements)
                        .chain(&line.corner_elements)
                        .chain(&line.start_elements)
                        .chain(&line.end_elements);
                    colors.extend(decorations.map(|e| e.color));
                    strokes(colors);
                }
                OcadSymbolKind::Area(area) => {
                    if area.fill_on {
                        *usage.area_fill.entry(area.fill_color).or_default() += objects;
                    }
                }
                _ => {}
            }
        }
        usage
    }
}
