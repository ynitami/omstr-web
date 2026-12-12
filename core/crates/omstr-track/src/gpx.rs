use omstr_model::geodesy::GeographicCoordinate;

use crate::time::parse_iso8601;

#[derive(Clone, Debug, PartialEq)]
pub struct TrackPoint {
    pub position: GeographicCoordinate,
    pub time: Option<f64>,
    pub elevation: Option<f64>,
    pub heart_rate: Option<f64>,
    pub cadence: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpxTrack {
    pub name: Option<String>,
    pub points: Vec<TrackPoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GpxError {
    NoPoints,
    BadPoint { index: usize },
    NoTimes,
}

impl std::fmt::Display for GpxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GpxError::NoPoints => write!(f, "GPX に軌跡の点（trkpt）がありません"),
            GpxError::BadPoint { index } => write!(f, "{index} 番目の点の緯度経度が読めません"),
            GpxError::NoTimes => write!(f, "GPX の点に時刻がありません"),
        }
    }
}

pub fn parse_gpx(text: &str) -> Result<GpxTrack, GpxError> {
    let mut points = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("<trkpt") {
        rest = &rest[start..];
        let tag_end = rest.find('>').ok_or(GpxError::BadPoint { index: points.len() })?;
        let opening = &rest[..tag_end];
        let (body, consumed) = if opening.ends_with('/') {
            ("", tag_end + 1)
        } else {
            let close = rest.find("</trkpt>").ok_or(GpxError::BadPoint { index: points.len() })?;
            (&rest[tag_end + 1..close], close + "</trkpt>".len())
        };
        let lat = attribute(opening, "lat").and_then(|v| v.parse().ok());
        let lon = attribute(opening, "lon").and_then(|v| v.parse().ok());
        let (Some(lat), Some(lon)) = (lat.filter(|v: &f64| v.abs() <= 90.0), lon.filter(|v: &f64| v.abs() <= 180.0)) else {
            return Err(GpxError::BadPoint { index: points.len() });
        };
        points.push(TrackPoint {
            position: GeographicCoordinate::new(lat, lon),
            time: child_text(body, "time").and_then(parse_iso8601),
            elevation: child_text(body, "ele").and_then(|v| v.trim().parse().ok()),
            heart_rate: child_text(body, "hr").and_then(|v| v.trim().parse().ok()),
            cadence: child_text(body, "cad").and_then(|v| v.trim().parse().ok()),
        });
        rest = &rest[consumed..];
    }
    if points.is_empty() {
        return Err(GpxError::NoPoints);
    }
    let name = child_text(text, "name").map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    Ok(GpxTrack { name, points })
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    for quote in ['"', '\''] {
        let pattern = format!(" {name}={quote}");
        if let Some(start) = tag.find(&pattern) {
            let value = &tag[start + pattern.len()..];
            return value.find(quote).map(|end| &value[..end]);
        }
    }
    None
}

fn child_text<'a>(body: &'a str, local_name: &str) -> Option<&'a str> {
    let mut offset = 0;
    while let Some(relative) = body[offset..].find('<') {
        let start = offset + relative + 1;
        let tag = &body[start..];
        let name_end = tag.find(|c: char| c == '>' || c.is_whitespace() || c == '/')?;
        let name = &tag[..name_end];
        let matches = name == local_name || name.rsplit_once(':').is_some_and(|(_, local)| local == local_name);
        if matches {
            let content_start = start + tag.find('>')? + 1;
            let content_end = content_start + body[content_start..].find('<')?;
            return Some(&body[content_start..content_end]);
        }
        offset = start;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_points_with_elevation_time_and_heart_rate() {
        let gpx = r#"<?xml version="1.0"?>
<gpx xmlns:gpxtpx="http://www.garmin.com/xmlschemas/TrackPointExtension/v1">
<trk><name>朝練</name><trkseg>
<trkpt lat="35.1" lon="135.2"><ele>52.5</ele><time>2026-11-08T01:00:00Z</time>
<extensions><gpxtpx:TrackPointExtension><gpxtpx:hr>142</gpxtpx:hr><gpxtpx:cad>88</gpxtpx:cad></gpxtpx:TrackPointExtension></extensions></trkpt>
<trkpt lon='135.3' lat='35.2'/>
</trkseg></trk></gpx>"#;
        let track = parse_gpx(gpx).unwrap();
        assert_eq!(track.name.as_deref(), Some("朝練"));
        assert_eq!(track.points.len(), 2);
        assert_eq!(track.points[0].elevation, Some(52.5));
        assert_eq!(track.points[0].heart_rate, Some(142.0));
        assert_eq!(track.points[0].cadence, Some(88.0));
        assert!(track.points[0].time.is_some());
        assert_eq!(track.points[1].position, GeographicCoordinate::new(35.2, 135.3));
        assert_eq!(track.points[1].time, None);
    }

    #[test]
    fn rejects_files_without_points() {
        assert_eq!(parse_gpx("<gpx></gpx>"), Err(GpxError::NoPoints));
    }

    #[test]
    fn segments_are_joined_into_one_track() {
        let gpx = r#"<gpx><trk><trkseg><trkpt lat="1" lon="2"/></trkseg><trkseg><trkpt lat="3" lon="4"/></trkseg></trk></gpx>"#;
        assert_eq!(parse_gpx(gpx).unwrap().points.len(), 2);
    }

    #[test]
    fn a_point_off_the_globe_is_refused() {
        assert_eq!(parse_gpx(r#"<gpx><trkpt lat="95" lon="2"/></gpx>"#), Err(GpxError::BadPoint { index: 0 }));
    }
}
