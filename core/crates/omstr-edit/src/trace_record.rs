use std::fmt;
use std::io;

use omstr_model::primitives::MapPoint;
use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::ser::{Formatter, PrettyFormatter};

use crate::leg_trace::{ControlCircle, LegTrace, TraceTolerance};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BendCountRange {
    pub max: i64,
    pub min: i64,
}

impl BendCountRange {
    pub fn new(min: i64, max: i64) -> BendCountRange {
        BendCountRange { max, min }
    }

    pub fn contains(&self, count: i64) -> bool {
        (self.min..=self.max).contains(&count)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct RecordedAt {
    pub seconds_since_1970: f64,
}

impl RecordedAt {
    pub fn from_seconds_since_1970(seconds_since_1970: f64) -> RecordedAt {
        RecordedAt { seconds_since_1970 }
    }

    fn utc_fields(self) -> UtcFields {
        let whole = self.seconds_since_1970.floor();
        let milliseconds = ((self.seconds_since_1970 - whole) * 1000.0).floor() as u32;
        let whole = whole as i64;
        let days = whole.div_euclid(86_400);
        let second_of_day = whole.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        UtcFields {
            year,
            month,
            day,
            hour: (second_of_day / 3600) as u32,
            minute: (second_of_day % 3600 / 60) as u32,
            second: (second_of_day % 60) as u32,
            milliseconds,
        }
    }

    fn internet_date_time(self) -> String {
        let f = self.utc_fields();
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", f.year, f.month, f.day, f.hour, f.minute, f.second)
    }

    fn parse_internet_date_time(text: &str) -> Option<RecordedAt> {
        let bytes = text.as_bytes();
        if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b':' {
            return None;
        }
        let number = |range: std::ops::Range<usize>| -> Option<i64> {
            let part = text.get(range)?;
            part.bytes().all(|byte| byte.is_ascii_digit()).then(|| part.parse().ok()).flatten()
        };
        let year = number(0..4)?;
        let month = number(5..7)?;
        let day = number(8..10)?;
        let hour = number(11..13)?;
        let minute = number(14..16)?;
        let second = number(17..19)?;
        if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
            return None;
        }
        let offset_seconds = match &text[19..] {
            "Z" => 0,
            zone if zone.len() == 6 && (zone.starts_with('+') || zone.starts_with('-')) && zone.as_bytes()[3] == b':' => {
                let hours = number(20..22)?;
                let minutes = number(23..25)?;
                let sign = if zone.starts_with('-') { -1 } else { 1 };
                sign * (hours * 3600 + minutes * 60)
            }
            _ => return None,
        };
        let days = days_from_civil(year, month as u32, day as u32);
        let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset_seconds;
        Some(RecordedAt::from_seconds_since_1970(seconds as f64))
    }
}

struct UtcFields {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    milliseconds: u32,
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 } as u32;
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    (year, month, day)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 } as i64;
    let day_of_year = (153 * shifted_month + 2) / 5 + day as i64 - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

impl Serialize for RecordedAt {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.internet_date_time())
    }
}

impl<'de> Deserialize<'de> for RecordedAt {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        RecordedAt::parse_internet_date_time(&text)
            .ok_or_else(|| de::Error::custom(format!("Expected date string to be ISO8601-formatted: {text}")))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceRecord {
    pub end: ControlCircle,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expected_bends: Option<BendCountRange>,
    pub map_per_point: f64,
    pub points: Vec<MapPoint>,
    pub recorded_at: RecordedAt,
    pub start: ControlCircle,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tolerance: Option<TraceTolerance>,
    pub zoom_percent: f64,
}

#[derive(Debug)]
pub struct TraceRecordError(serde_json::Error);

impl fmt::Display for TraceRecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for TraceRecordError {}

impl TraceRecord {
    pub fn new(points: Vec<MapPoint>, map_per_point: f64, zoom_percent: f64, recorded_at: RecordedAt, start: ControlCircle, end: ControlCircle) -> TraceRecord {
        TraceRecord { end, expected_bends: None, map_per_point, points, recorded_at, start, tolerance: None, zoom_percent }
    }

    pub fn of_trace(trace: &LegTrace, zoom_percent: f64, recorded_at: RecordedAt) -> TraceRecord {
        TraceRecord::new(trace.points.clone(), trace.map_per_point, zoom_percent, recorded_at, trace.start, trace.end)
    }

    pub fn trace(&self) -> LegTrace {
        LegTrace::new(self.points.clone(), self.map_per_point, self.start, self.end)
    }

    pub fn trace_between(&self, start: ControlCircle, end: ControlCircle) -> LegTrace {
        let dx = start.center.x - self.start.center.x;
        let dy = start.center.y - self.start.center.y;
        let points = self.points.iter().map(|point| MapPoint::new(point.x + dx, point.y + dy)).collect();
        LegTrace::new(points, self.map_per_point, start, end)
    }

    pub fn decode(data: &[u8]) -> Result<TraceRecord, TraceRecordError> {
        serde_json::from_slice(data).map_err(TraceRecordError)
    }

    pub fn encoded(&self) -> Result<Vec<u8>, TraceRecordError> {
        let mut output = Vec::new();
        let mut serializer = serde_json::Serializer::with_formatter(&mut output, FoundationFormatter::new());
        self.serialize(&mut serializer).map_err(TraceRecordError)?;
        Ok(output)
    }

    pub fn file_name(&self) -> String {
        let f = self.recorded_at.utc_fields();
        format!(
            "trace-{:04}-{:02}-{:02}T{:02}{:02}{:02}-{:03}.json",
            f.year, f.month, f.day, f.hour, f.minute, f.second, f.milliseconds
        )
    }
}

struct FoundationFormatter {
    pretty: PrettyFormatter<'static>,
}

impl FoundationFormatter {
    fn new() -> FoundationFormatter {
        FoundationFormatter { pretty: PrettyFormatter::with_indent(b"  ") }
    }
}

impl Formatter for FoundationFormatter {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        if value.fract() == 0.0 && value.abs() < 1e15 {
            write!(writer, "{}", value as i64)
        } else {
            self.pretty.write_f64(writer, value)
        }
    }

    fn begin_array<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.begin_array(writer)
    }

    fn end_array<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_array(writer)
    }

    fn begin_array_value<W: ?Sized + io::Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.pretty.begin_array_value(writer, first)
    }

    fn end_array_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_array_value(writer)
    }

    fn begin_object<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.begin_object(writer)
    }

    fn end_object<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_object(writer)
    }

    fn begin_object_key<W: ?Sized + io::Write>(&mut self, writer: &mut W, first: bool) -> io::Result<()> {
        self.pretty.begin_object_key(writer, first)
    }

    fn begin_object_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        writer.write_all(b" : ")
    }

    fn end_object_value<W: ?Sized + io::Write>(&mut self, writer: &mut W) -> io::Result<()> {
        self.pretty.end_object_value(writer)
    }
}
