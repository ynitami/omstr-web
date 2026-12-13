/* Control number placement adapted from Purple Pen, src/PurplePenCore/CourseFormatter.cs
 * (https://github.com/petergolde/PurplePen, commit bcd20c43c15a1f7746c68fa1ea9c881228ea5aee),
 * by way of the Swift version's Sources/CourseModel/NumberPlacement.swift.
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

use std::f64::consts::PI;
use std::rc::Rc;
use std::ops::RangeInclusive;

use omstr_path::{circle_arcs, NearestFinder, Point, Rect, SegmentedPath};

use crate::number_glyphs::TextSize;

#[derive(Clone, Debug, PartialEq)]
pub enum Obstacle {
    Disc { center: Point, radius: f64 },
    Path(SegmentedPath),
    Box(Rect),
}

impl Obstacle {
    pub fn distance(&self, point: Point) -> f64 {
        match self {
            Obstacle::Disc { center, radius } => (point.distance(*center) - radius).max(0.0),
            Obstacle::Path(path) => path.nearest(point).distance,
            Obstacle::Box(rect) => distance_to_box(rect, point),
        }
    }
}

pub fn distance_to_box(rect: &Rect, point: Point) -> f64 {
    let dx = (rect.min_x() - point.x).max(0.0).max(point.x - rect.max_x());
    let dy = (rect.min_y() - point.y).max(0.0).max(point.y - rect.max_y());
    dx.hypot(dy)
}

pub const DEFAULT_ANGLE: f64 = PI / 6.0;
pub const ANGLE_STEP: f64 = PI / 16.0;
pub const CIRCLE_DISTANCE_AT_BASE_SCALE: f64 = 1.825;

const HULL_ROUNDING_SLACK: f64 = 1e-6;

enum NearbyObstacle<'a> {
    Plain(&'a Obstacle),
    Path(Rc<NearestFinder>),
}

impl NearbyObstacle<'_> {
    fn within<'a>(obstacle: &'a Obstacle, point: Point, reach: f64, finder_of: &dyn Fn(&SegmentedPath) -> Rc<NearestFinder>) -> Option<NearbyObstacle<'a>> {
        let Obstacle::Path(path) = obstacle else { return (obstacle.distance(point) <= reach).then_some(NearbyObstacle::Plain(obstacle)) };
        if !path_hull_within(path, point, reach) {
            return None;
        }
        let finder = finder_of(path);
        (finder.distance(point) <= reach).then_some(NearbyObstacle::Path(finder))
    }

    fn distance(&self, point: Point) -> f64 {
        match self {
            NearbyObstacle::Plain(obstacle) => obstacle.distance(point),
            NearbyObstacle::Path(finder) => finder.distance(point),
        }
    }
}

fn path_hull_within(path: &SegmentedPath, point: Point, reach: f64) -> bool {
    hull_within(path.control_bounds(), point, reach)
}

fn hull_within(hull: Option<Rect>, point: Point, reach: f64) -> bool {
    hull.is_some_and(|hull| distance_to_box(&hull.inset_by(-HULL_ROUNDING_SLACK, -HULL_ROUNDING_SLACK), point) <= reach)
}

fn number_reach(distance_from_center: f64) -> f64 {
    distance_from_center * 4.0
}

pub(crate) struct ObstacleHulls {
    obstacles: Vec<Obstacle>,
    hulls: Vec<Option<Rect>>,
}

impl ObstacleHulls {
    pub(crate) fn new() -> ObstacleHulls {
        ObstacleHulls { obstacles: Vec::new(), hulls: Vec::new() }
    }

    pub(crate) fn push(&mut self, obstacle: Obstacle) {
        self.hulls.push(match &obstacle {
            Obstacle::Path(path) => path.control_bounds(),
            _ => None,
        });
        self.obstacles.push(obstacle);
    }

    pub(crate) fn all(&self) -> &[Obstacle] {
        &self.obstacles
    }

    pub(crate) fn in_reach(&self, control: Point, distance_from_center: f64) -> Vec<Obstacle> {
        let reach = number_reach(distance_from_center);
        self.obstacles
            .iter()
            .zip(&self.hulls)
            .filter(|(obstacle, hull)| match obstacle {
                Obstacle::Path(_) => hull_within(**hull, control, reach),
                _ => obstacle.distance(control) <= reach,
            })
            .map(|(obstacle, _)| obstacle.clone())
            .collect()
    }
}

pub fn best_center(control: Point, distance_from_center: f64, text_size: TextSize, obstacles: &[Obstacle]) -> Point {
    best_center_using(control, distance_from_center, text_size, obstacles, &|path| Rc::new(path.nearest_finder()))
}

pub(crate) fn best_center_using(
    control: Point,
    distance_from_center: f64,
    text_size: TextSize,
    obstacles: &[Obstacle],
    finder_of: &dyn Fn(&SegmentedPath) -> Rc<NearestFinder>,
) -> Point {
    let reach = number_reach(distance_from_center);
    let nearby: Vec<NearbyObstacle> =
        obstacles.iter().filter_map(|obstacle| NearbyObstacle::within(obstacle, control, reach, finder_of)).collect();
    let mut best = Point::ZERO;
    let mut best_distance = -1.0;
    let mut angle = DEFAULT_ANGLE;
    while angle < DEFAULT_ANGLE + 2.0 * PI - 1e-9 {
        let candidate = rectangle_center(control, distance_from_center, angle, text_size);
        let clearance = nearby.iter().map(|obstacle| obstacle.distance(candidate)).fold(None, |least: Option<f64>, d| {
            Some(least.map_or(d, |least| if d < least { d } else { least }))
        });
        let clearance = clearance.unwrap_or(0.0);
        if clearance > best_distance {
            best = candidate;
            best_distance = clearance;
        }
        angle += ANGLE_STEP;
    }
    best
}

pub fn rectangle_center(center: Point, r: f64, angle: f64, size: TextSize) -> Point {
    let (w2, h2) = (size.width / 2.0, size.height / 2.0);
    let tangent = angle.tan();
    let offset = if w2 == 0.0 && h2 == 0.0 {
        Point::new(angle.cos() * r, angle.sin() * r)
    } else if w2 > 0.0 && tangent.abs() >= (h2 + r) / w2 {
        let offset = Point::new((h2 + r) / tangent, h2 + r);
        if angle.sin() < 0.0 {
            Point::new(-offset.x, -offset.y)
        } else {
            offset
        }
    } else if tangent.abs() <= h2 / (w2 + r) {
        let offset = Point::new(r + w2, (r + w2) * tangent);
        if angle.cos() < 0.0 {
            Point::new(-offset.x, -offset.y)
        } else {
            offset
        }
    } else {
        let normal_angle = angle.sin().abs().atan2(angle.cos().abs());
        let rect_angle = h2.atan2(w2);
        let rect_radius = (h2 * h2 + w2 * w2).sqrt();
        let beta = ((normal_angle - rect_angle).sin() / r * rect_radius).asin();
        let touch = normal_angle + beta;
        let mut offset = Point::new(touch.cos() * r + w2, touch.sin() * r + h2);
        if angle.cos() < 0.0 {
            offset.x = -offset.x;
        }
        if angle.sin() < 0.0 {
            offset.y = -offset.y;
        }
        offset
    };
    Point::new(center.x + offset.x, center.y + offset.y)
}

pub fn circle_cut_gap(center: Point, radius: f64, other: Point, other_radius: f64) -> Option<RangeInclusive<f64>> {
    let distance = center.distance(other);
    let sum = radius + other_radius;
    if !(distance < sum * 0.9 && distance > sum * 0.35) {
        return None;
    }
    circle_arcs::overlap_gap(center, radius, other, other_radius)
}
