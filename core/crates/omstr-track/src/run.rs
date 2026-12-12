use crate::geo::{LocalFrame, Xy};
use crate::gpx::{GpxError, GpxTrack};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub time: f64,
    pub position: Xy,
    pub elevation: Option<f64>,
    pub heart_rate: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub name: String,
    pub samples: Vec<Sample>,
}

impl Run {
    pub fn from_gpx(fallback_name: &str, track: &GpxTrack, frame: &LocalFrame) -> Result<Run, GpxError> {
        let mut samples: Vec<Sample> = track
            .points
            .iter()
            .filter_map(|point| {
                Some(Sample {
                    time: point.time?,
                    position: frame.to_xy(point.position),
                    elevation: point.elevation,
                    heart_rate: point.heart_rate,
                })
            })
            .collect();
        if samples.len() < 2 {
            return Err(GpxError::NoTimes);
        }
        samples.sort_by(|a, b| a.time.total_cmp(&b.time));
        samples.dedup_by(|later, earlier| later.time <= earlier.time);
        Ok(Run { name: track.name.clone().unwrap_or_else(|| fallback_name.to_string()), samples })
    }

    pub fn shifted(&self, offset: Xy) -> Vec<Sample> {
        self.samples.iter().map(|s| Sample { position: s.position.add(offset), ..*s }).collect()
    }
}

pub fn index_at_or_after(samples: &[Sample], time: f64) -> usize {
    samples.partition_point(|s| s.time < time).min(samples.len().saturating_sub(1))
}

pub fn position_at(samples: &[Sample], time: f64) -> Xy {
    let after = samples.partition_point(|s| s.time < time);
    if after == 0 {
        return samples[0].position;
    }
    if after >= samples.len() {
        return samples[samples.len() - 1].position;
    }
    let (a, b) = (samples[after - 1], samples[after]);
    let t = (time - a.time) / (b.time - a.time);
    a.position.add(b.position.sub(a.position).scale(t))
}
