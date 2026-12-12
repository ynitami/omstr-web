use serde::{Deserialize, Serialize};

use crate::analysis::{Analysis, RunAnalysis};
use crate::geo::{angle_difference, distance_to_segment, Xy};
use crate::report::{location, round, Location};

/// 1 秒ごとの行。leg は走りの区間の番号で、前後の通過が分からない所では null
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesRow {
    pub elapsed_s: f64,
    pub leg: Option<usize>,
    pub leg_s: Option<f64>,
    pub at: Location,
    pub distance_m: f64,
    pub speed_mps: f64,
    pub heading_degrees: Option<f64>,
    pub bearing_to_next_degrees: Option<f64>,
    pub off_degrees: Option<f64>,
    pub lateral_m: Option<f64>,
    pub to_next_m: Option<f64>,
    pub stopped: bool,
    pub elevation_m: Option<f64>,
    pub heart_rate: Option<f64>,
    pub cadence: Option<f64>,
}

impl Analysis {
    /// スタートからフィニッシュまで（分からなければ軌跡の端まで）を 1 秒ごとに並べる
    pub fn series(&self, run: &RunAnalysis) -> Vec<SeriesRow> {
        let track = &run.track;
        let sequence = &self.course.variations[run.variation].sequence;
        let positions: Vec<Xy> = sequence.iter().map(|i| self.frame.from_paper(self.course.controls[*i].map.point())).collect();
        let passages = &run.detection.passages;
        let origin = run.start_time().unwrap_or(track.samples[0].time);
        let first = track.index_at_or_after(origin);
        let last = run.finish_time().map(|t| track.index_at_or_after(t)).unwrap_or(track.samples.len() - 1).max(first);
        let window = self.settings.legs.window_s;
        let stop_speed = self.settings.legs.stop_speed_mps;

        let mut distance = 0.0;
        (first..=last)
            .map(|index| {
                let sample = track.samples[index];
                let position = track.smoothed[index];
                if index > first {
                    distance += position.distance(track.smoothed[index - 1]);
                }
                let leg = passages.windows(2).position(|pair| match (pair[0], pair[1]) {
                    (Some(a), Some(b)) => a.time <= sample.time && sample.time < b.time,
                    _ => false,
                });
                let leg = leg.or_else(|| run.finish_time().filter(|finish| sample.time >= *finish).and(passages.len().checked_sub(2)));
                let before = track.position_at(sample.time - window);
                let after = track.position_at(sample.time + window);
                let moved = before.distance(after);
                let heading = (moved > 3.0).then(|| before.bearing_to(after));
                let near = index.saturating_sub(2);
                let far = (index + 2).min(track.smoothed.len() - 1);
                let still_speed =
                    track.smoothed[near].distance(track.smoothed[far]) / (track.samples[far].time - track.samples[near].time).max(1.0);
                let next = leg.map(|leg| positions[leg + 1]);
                let bearing = next.map(|next| position.bearing_to(next));
                SeriesRow {
                    elapsed_s: round(sample.time - origin, 1),
                    leg,
                    leg_s: leg.and_then(|leg| passages[leg]).map(|p| round(sample.time - p.time, 1)),
                    at: location(&self.frame, position),
                    distance_m: round(distance, 1),
                    speed_mps: round(moved / (2.0 * window), 2),
                    heading_degrees: heading.map(|h| round(h, 1)),
                    bearing_to_next_degrees: bearing.map(|b| round(b, 1)),
                    off_degrees: heading.zip(bearing).map(|(h, b)| round(angle_difference(h, b), 1)),
                    lateral_m: leg.map(|leg| round(distance_to_segment(position, positions[leg], positions[leg + 1]), 1)),
                    to_next_m: next.map(|next| round(position.distance(next), 1)),
                    stopped: still_speed < stop_speed,
                    elevation_m: sample.elevation.map(|e| round(e, 1)),
                    heart_rate: sample.heart_rate,
                    cadence: sample.cadence,
                }
            })
            .collect()
    }
}
