use crate::geo::LatLon;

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
        let last = rows.len() - 1;
        let controls = rows
            .into_iter()
            .enumerate()
            .map(|(index, (code, position))| {
                let role = match index {
                    0 => ControlRole::Start,
                    i if i == last => ControlRole::Finish,
                    _ => ControlRole::Control,
                };
                CourseControl { code, role, position }
            })
            .collect();
        Ok(CourseDefinition { name: name.into(), controls })
    }

    pub fn positions(&self) -> Vec<LatLon> {
        self.controls.iter().map(|control| control.position).collect()
    }
}
