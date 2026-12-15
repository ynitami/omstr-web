use super::DocumentState;
use crate::map_press::PageMessage;

pub struct MapScaleText;

impl MapScaleText {
    pub const NOT_POSITIVE: &'static str = "地図の縮尺は 1 以上の整数で入れてください";

    pub fn disagreement(reference_scale: i64, map_scale: i64) -> String {
        format!("基準の下絵は 1:{reference_scale} ですが、地図の縮尺は 1:{map_scale} です。距離とコース記号の大きさが狂います")
    }

    pub fn announcement(reference_scale: i64, map_scale: i64) -> String {
        format!("{}。下絵のページで合わせられます", MapScaleText::disagreement(reference_scale, map_scale))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperMapChoice {
    pub map_scale: i64,
    pub dots_per_inch: Option<f64>,
}

impl PaperMapChoice {
    pub fn pixels_per_millimetre(&self) -> Option<f64> {
        self.dots_per_inch.map(|dots| dots / 25.4)
    }

    pub fn parse(is_image: bool, scale: &str, dpi: &str) -> Option<PaperMapChoice> {
        let map_scale = scale.trim().parse::<i64>().ok().filter(|scale| *scale > 0)?;
        if !is_image {
            return Some(PaperMapChoice { map_scale, dots_per_inch: None });
        }
        let dots_per_inch = dpi.trim().parse::<f64>().ok().filter(|dots| dots.is_finite() && *dots > 0.0)?;
        Some(PaperMapChoice { map_scale, dots_per_inch: Some(dots_per_inch) })
    }
}

pub struct PaperMapText;

impl PaperMapText {
    pub fn title(file_name: &str) -> String {
        format!("{file_name} の縮尺")
    }

    pub fn explanation(is_image: bool) -> &'static str {
        if is_image {
            "画像には縮尺が入っていません。地図の縮尺と、画像を書き出したときの解像度を選んでください。距離とコース記号の大きさがこれで決まります"
        } else {
            "PDF には縮尺が入っていません。PDF を 100 % で印刷したときの縮尺を選んでください。距離とコース記号の大きさがこれで決まります"
        }
    }

    pub fn refusal(is_image: bool) -> &'static str {
        if is_image {
            "縮尺は 1 以上の整数、解像度は 0 より大きい数で入れてください"
        } else {
            "縮尺は 1 以上の整数で入れてください"
        }
    }

    pub fn dots_per_inch(pixels_per_millimetre: Option<f64>) -> String {
        let Some(dots) = pixels_per_millimetre.map(|pixels| pixels * 25.4) else { return "300".to_string() };
        if dots.round() == dots {
            format!("{}", dots as i64)
        } else {
            format!("{dots:.1}")
        }
    }
}

impl DocumentState {
    pub fn disagreeing_reference_map_scale(&self, reference_scale: Option<i64>) -> Option<i64> {
        reference_scale.filter(|scale| *scale != self.event.map_scale)
    }

    pub fn set_map_scale(&mut self, scale: i64) {
        if scale <= 0 {
            self.message = Some(PageMessage::Failure(MapScaleText::NOT_POSITIVE.to_string()));
            return;
        }
        if scale == self.event.map_scale {
            return;
        }
        self.perform("地図の縮尺を変える", |event, _| {
            event.map_scale = scale;
            Ok(())
        });
    }

    pub fn adopt_reference_map_scale(&mut self, reference_scale: Option<i64>) {
        if let Some(scale) = self.disagreeing_reference_map_scale(reference_scale) {
            self.set_map_scale(scale);
        }
    }

    pub fn announce_map_scale_disagreement(&mut self, reference_scale: Option<i64>) {
        if let Some(scale) = self.disagreeing_reference_map_scale(reference_scale) {
            self.message = Some(PageMessage::Info(MapScaleText::announcement(scale, self.event.map_scale)));
        }
    }
}
