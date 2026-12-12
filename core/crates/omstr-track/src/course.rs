use crate::geo::{LatLon, LocalFrame, Xy};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlRole {
    Start,
    Control,
    Finish,
}

impl ControlRole {
    pub fn name(self) -> &'static str {
        match self {
            ControlRole::Start => "start",
            ControlRole::Control => "control",
            ControlRole::Finish => "finish",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CourseControl {
    pub code: String,
    pub role: ControlRole,
    pub position: LatLon,
}

/// omstr-model の Course と Event::geographic_position から作る想定。スパイクでは CSV から読む
#[derive(Clone, Debug, PartialEq)]
pub struct CourseDefinition {
    pub name: String,
    pub controls: Vec<CourseControl>,
}

impl CourseDefinition {
    /// 1 行に `記号,緯度,経度`。最初の行がスタート、最後の行がフィニッシュ
    pub fn parse_csv(name: impl Into<String>, text: &str) -> Result<CourseDefinition, String> {
        let rows: Vec<(String, LatLon)> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .enumerate()
            .map(|(index, line)| {
                let cells: Vec<&str> = line.split(',').map(str::trim).collect();
                let [code, lat, lon] = cells[..] else {
                    return Err(format!("{} 行目は `記号,緯度,経度` の形にしてください", index + 1));
                };
                let lat = lat.parse().map_err(|_| format!("{} 行目の緯度が読めません", index + 1))?;
                let lon = lon.parse().map_err(|_| format!("{} 行目の経度が読めません", index + 1))?;
                Ok((code.to_string(), LatLon::new(lat, lon)))
            })
            .collect::<Result<_, _>>()?;
        if rows.len() < 2 {
            return Err("スタートとフィニッシュの 2 行以上が要ります".to_string());
        }
        let controls = rows.into_iter().map(|(code, position)| CourseControl { code, role: ControlRole::Control, position }).collect();
        Ok(CourseDefinition::with_ends(name, controls))
    }

    /// 最初をスタート、最後をフィニッシュとして扱う
    pub fn with_ends(name: impl Into<String>, mut controls: Vec<CourseControl>) -> CourseDefinition {
        let last = controls.len().saturating_sub(1);
        for (index, control) in controls.iter_mut().enumerate() {
            control.role = match index {
                0 => ControlRole::Start,
                i if i == last => ControlRole::Finish,
                _ => ControlRole::Control,
            };
        }
        CourseDefinition { name: name.into(), controls }
    }

    /// 決まったコースを走っていない軌跡（練習など）向け。半径内に入ったコントロールを、最も近づいた順に並べる
    pub fn visited(name: impl Into<String>, candidates: &[CourseControl], track: &[LatLon], radius_m: f64) -> CourseDefinition {
        let frame = LocalFrame::centered_on(track);
        let path: Vec<Xy> = track.iter().map(|p| frame.to_xy(*p)).collect();
        let mut visits: Vec<(usize, CourseControl)> = candidates
            .iter()
            .filter_map(|control| {
                let at = frame.to_xy(control.position);
                let (index, distance) =
                    path.iter().enumerate().map(|(i, p)| (i, p.distance(at))).min_by(|a, b| a.1.total_cmp(&b.1))?;
                (distance <= radius_m).then(|| (index, control.clone()))
            })
            .collect();
        visits.sort_by_key(|(index, _)| *index);
        CourseDefinition::with_ends(name, visits.into_iter().map(|(_, control)| control).collect())
    }

    pub fn positions(&self) -> Vec<LatLon> {
        self.controls.iter().map(|control| control.position).collect()
    }
}
