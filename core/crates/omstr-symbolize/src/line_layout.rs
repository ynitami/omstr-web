/* Dash and line-symbol spacing adapted from Purple Pen, src/MapModel/MapModel/OcadImport.cs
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashSpec {
    pub main_length: f64,
    pub end_length: f64,
    pub gap: f64,
    pub secondary_gap: f64,
    pub end_gap: f64,
    pub minimum_gaps: i64,
}

impl DashSpec {
    pub fn new(main_length: f64, end_length: f64, gap: f64) -> Self {
        DashSpec { main_length, end_length, gap, secondary_gap: 0.0, end_gap: 0.0, minimum_gaps: 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub start: f64,
    pub end: f64,
}

impl Interval {
    pub fn new(start: f64, end: f64) -> Self {
        Interval { start, end }
    }

    pub fn length(&self) -> f64 {
        self.end - self.start
    }

    pub fn middle(&self) -> f64 {
        (self.start + self.end) / 2.0
    }
}

pub struct LineLayout;

impl LineLayout {
    pub fn dashes(length: f64, spec: &DashSpec) -> Vec<Interval> {
        if !(length > 0.0) {
            return Vec::new();
        }
        let main = if spec.main_length > 0.0 { spec.main_length } else { length };
        let end = if spec.end_length > 0.0 { spec.end_length } else { main };
        if !(spec.gap > 0.0) {
            return Self::split(Interval::new(0.0, length), spec.secondary_gap);
        }
        let ideal = (length - 2.0 * end + main) / (main + spec.gap);
        let gaps = ideal.round() as i64;
        if gaps < spec.minimum_gaps.max(1) {
            return vec![Interval::new(0.0, length)];
        }
        let nominal = 2.0 * end + (gaps - 1) as f64 * main + gaps as f64 * spec.gap;
        let scale = length / nominal;
        let mut result = Vec::new();
        let mut cursor = 0.0;
        for index in 0..=gaps {
            let is_end = index == 0 || index == gaps;
            let dash = if is_end { end } else { main } * scale;
            let interval = Interval::new(cursor, length.min(cursor + dash));
            result.extend(Self::split(interval, if is_end { spec.end_gap } else { spec.secondary_gap }));
            cursor += dash + spec.gap * scale;
        }
        result
    }

    pub fn gap_centers(length: f64, spec: &DashSpec) -> Vec<f64> {
        let dashes = Self::dashes(length, spec);
        dashes.windows(2).map(|pair| (pair[0].end + pair[1].start) / 2.0).collect()
    }

    pub fn spaced(length: f64, first: f64, distance: f64, minimum: i64) -> Vec<f64> {
        if !(length > 0.0) {
            return Vec::new();
        }
        let inner = length - 2.0 * first;
        if !(distance > 0.0) || !(inner >= 0.0) {
            let count = minimum.max(1);
            return (0..count).map(|i| length * (i + 1) as f64 / (count + 1) as f64).collect();
        }
        let count = minimum.max(1).max((inner / distance).round() as i64 + 1);
        if count <= 1 {
            return vec![length / 2.0];
        }
        let step = inner / (count - 1) as f64;
        (0..count).map(|i| first + i as f64 * step).collect()
    }

    pub fn grouped(centers: &[f64], count: i64, spacing: f64) -> Vec<f64> {
        if count <= 1 {
            return centers.to_vec();
        }
        let half = (count - 1) as f64 * spacing / 2.0;
        centers.iter().flat_map(|&c| (0..count).map(move |i| c - half + i as f64 * spacing)).collect()
    }

    pub(crate) fn split(interval: Interval, secondary_gap: f64) -> Vec<Interval> {
        if !(secondary_gap > 0.0) || !(interval.length() > secondary_gap) {
            return vec![interval];
        }
        let half = secondary_gap / 2.0;
        vec![Interval::new(interval.start, interval.middle() - half), Interval::new(interval.middle() + half, interval.end)]
    }
}
