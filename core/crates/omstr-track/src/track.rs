use crate::frame::MapFrame;
use crate::geo::Xy;
use crate::gpx::{GpxError, GpxTrack};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub time: f64,
    pub position: Xy,
    pub elevation: Option<f64>,
    pub heart_rate: Option<f64>,
    pub cadence: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackSettings {
    pub max_jump_speed_mps: f64,
    pub smoothing_s: f64,
}

impl Default for TrackSettings {
    fn default() -> Self {
        TrackSettings { max_jump_speed_mps: 12.0, smoothing_s: 3.0 }
    }
}

/// 標高が気圧計から来たように見える決まり。GPS の標高は点ごとに数 m 揺れ、1 m 刻みのことが多い
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarometricSettings {
    pub min_points: usize,
    pub max_step_m: f64,
    pub step_percentile: f64,
    pub max_bend_m: f64,
}

impl Default for BarometricSettings {
    fn default() -> Self {
        BarometricSettings { min_points: 30, max_step_m: 0.5, step_percentile: 0.1, max_bend_m: 0.5 }
    }
}

/// 時刻順の標高から、気圧計の標高らしいかを決める。隣どうしの差の細かさ（0 でない差の小さいほうの分位）と、2 階差の中央値の小ささの両方を見る
pub fn looks_barometric(elevations: &[f64], settings: &BarometricSettings) -> bool {
    if elevations.len() < settings.min_points.max(3) {
        return false;
    }
    let mut steps: Vec<f64> = elevations.windows(2).map(|pair| (pair[1] - pair[0]).abs()).filter(|step| *step > 1e-6).collect();
    if steps.is_empty() {
        return false;
    }
    steps.sort_by(f64::total_cmp);
    let fine_step = steps[((steps.len() - 1) as f64 * settings.step_percentile).round() as usize];
    let mut bends: Vec<f64> = elevations.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).collect();
    bends.sort_by(f64::total_cmp);
    let bend = bends[bends.len() / 2];
    fine_step <= settings.max_step_m && bend <= settings.max_bend_m
}

/// 1 秒ごとに並べ直した軌跡。smoothed は前後 smoothing_s 秒の平均で、距離と通過の判定に使う
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub samples: Vec<Sample>,
    pub smoothed: Vec<Xy>,
    pub dropped_points: usize,
}

impl Track {
    pub fn prepare(gpx: &GpxTrack, frame: &MapFrame, settings: &TrackSettings) -> Result<Track, GpxError> {
        let mut timed: Vec<Sample> = gpx
            .points
            .iter()
            .filter_map(|point| {
                Some(Sample {
                    time: point.time?,
                    position: frame.from_geographic(point.position),
                    elevation: point.elevation,
                    heart_rate: point.heart_rate,
                    cadence: point.cadence,
                })
            })
            .collect();
        timed.sort_by(|a, b| a.time.total_cmp(&b.time));
        timed.dedup_by(|later, earlier| later.time <= earlier.time);

        let before = timed.len();
        let mut kept: Vec<Sample> = Vec::with_capacity(timed.len());
        for sample in timed {
            let jumps = kept.last().is_some_and(|previous| {
                sample.position.distance(previous.position) / (sample.time - previous.time) > settings.max_jump_speed_mps
            });
            if !jumps {
                kept.push(sample);
            }
        }
        if kept.len() < 2 {
            return Err(GpxError::NoTimes);
        }
        let dropped_points = before - kept.len();
        let samples = every_second(&kept);
        let smoothed = (0..samples.len()).map(|index| smoothed_position(&samples, index, settings.smoothing_s)).collect();
        Ok(Track { samples, smoothed, dropped_points })
    }

    pub fn shifted(&self, offset: Xy) -> Track {
        Track {
            samples: self.samples.iter().map(|s| Sample { position: s.position + offset, ..*s }).collect(),
            smoothed: self.smoothed.iter().map(|p| *p + offset).collect(),
            dropped_points: self.dropped_points,
        }
    }

    pub fn index_at_or_after(&self, time: f64) -> usize {
        self.samples.partition_point(|s| s.time < time).min(self.samples.len().saturating_sub(1))
    }

    pub fn position_at(&self, time: f64) -> Xy {
        let samples = &self.samples;
        let after = samples.partition_point(|s| s.time < time);
        if after == 0 {
            return samples[0].position;
        }
        if after >= samples.len() {
            return samples[samples.len() - 1].position;
        }
        let (a, b) = (samples[after - 1], samples[after]);
        let t = (time - a.time) / (b.time - a.time);
        a.position + (b.position - a.position).scale(t)
    }
}

/// 最初の点の時刻から 1 秒刻み。間は前後の点を線形に補う。心拍などは近い方の点の値
fn every_second(points: &[Sample]) -> Vec<Sample> {
    let start = points[0].time;
    let end = points[points.len() - 1].time;
    let count = (end - start).floor() as usize + 1;
    let mut result = Vec::with_capacity(count);
    let mut after = 1;
    for step in 0..count {
        let time = start + step as f64;
        while after < points.len() - 1 && points[after].time < time {
            after += 1;
        }
        let (a, b) = (points[after - 1], points[after]);
        let t = ((time - a.time) / (b.time - a.time)).clamp(0.0, 1.0);
        let nearer = if t < 0.5 { a } else { b };
        let blend = |x: Option<f64>, y: Option<f64>| match (x, y) {
            (Some(x), Some(y)) => Some(x + (y - x) * t),
            _ => nearer_value(x, y, t),
        };
        result.push(Sample {
            time,
            position: a.position + (b.position - a.position).scale(t),
            elevation: blend(a.elevation, b.elevation),
            heart_rate: nearer.heart_rate.or(a.heart_rate).or(b.heart_rate),
            cadence: nearer.cadence.or(a.cadence).or(b.cadence),
        });
    }
    result
}

fn nearer_value(x: Option<f64>, y: Option<f64>, t: f64) -> Option<f64> {
    if t < 0.5 {
        x.or(y)
    } else {
        y.or(x)
    }
}

/// 1 秒ごとの GPS の揺れをそのまま足すと、走った距離が 1〜5 割増える
fn smoothed_position(samples: &[Sample], index: usize, half_window_s: f64) -> Xy {
    let center = samples[index].time;
    let (mut sum, mut count) = (Xy::default(), 0.0);
    for sample in samples[..index]
        .iter()
        .rev()
        .take_while(|s| center - s.time <= half_window_s)
        .chain(samples[index..].iter().take_while(|s| s.time - center <= half_window_s))
    {
        sum = sum + sample.position;
        count += 1.0;
    }
    sum.scale(1.0 / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(time: f64, x: f64) -> Sample {
        Sample { time, position: Xy::new(x, 0.0), elevation: Some(time), heart_rate: None, cadence: None }
    }

    fn wave(i: usize) -> f64 {
        100.0 + 8.0 * (i as f64 / 40.0).sin()
    }

    fn jitter(i: usize) -> f64 {
        ((i as u64).wrapping_mul(6_364_136_223_846_793_005) >> 33) as f64 % 9.0 - 4.0
    }

    #[test]
    fn smooth_finely_stepped_elevation_looks_barometric() {
        let smooth: Vec<f64> = (0..200).map(|i| (wave(i) * 10.0).round() / 10.0).collect();
        assert!(looks_barometric(&smooth, &BarometricSettings::default()));
    }

    #[test]
    fn jumpy_or_whole_metre_elevation_does_not_look_barometric() {
        let settings = BarometricSettings::default();
        let jumpy: Vec<f64> = (0..200).map(|i| wave(i) + 0.37 * jitter(i)).collect();
        assert!(!looks_barometric(&jumpy, &settings));
        let whole_metres: Vec<f64> = (0..200).map(|i| (wave(i) * 3.0).round()).collect();
        assert!(!looks_barometric(&whole_metres, &settings));
        assert!(!looks_barometric(&[100.0; 200], &settings));
        assert!(!looks_barometric(&[100.0, 100.1, 100.2], &settings));
    }

    #[test]
    fn sparse_points_are_filled_in_every_second() {
        let filled = every_second(&[sample(10.0, 0.0), sample(14.0, 8.0), sample(15.5, 11.0)]);
        assert_eq!(filled.len(), 6);
        assert_eq!(filled[2].time, 12.0);
        assert!((filled[2].position.x - 4.0).abs() < 1e-9);
        assert!((filled[5].position.x - 10.0).abs() < 1e-9);
        assert_eq!(filled[5].elevation, Some(15.0));
    }
}
