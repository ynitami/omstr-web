#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricsSource {
    Hhea,
    Typo,
    Win,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontMetrics {
    pub ascent: f64,
    pub descent: f64,
    pub leading: f64,
    pub cap_height: f64,
    pub x_height: f64,
}

impl FontMetrics {
    pub fn read(face: &ttf_parser::Face<'_>, source: MetricsSource) -> FontMetrics {
        let units = f64::from(face.units_per_em());
        let hhea = face.tables().hhea;
        let os2 = face.tables().os2;
        let (ascent, descent, leading) = match (source, os2) {
            (MetricsSource::Typo, Some(os2)) => (os2.typographic_ascender(), -os2.typographic_descender(), os2.typographic_line_gap()),
            (MetricsSource::Win, Some(os2)) => (os2.windows_ascender(), -os2.windows_descender(), 0),
            _ => (hhea.ascender, -hhea.descender, hhea.line_gap),
        };
        let cap_height = os2.and_then(|os2| os2.capital_height()).unwrap_or(0);
        let x_height = os2.and_then(|os2| os2.x_height()).unwrap_or(0);
        FontMetrics {
            ascent: f64::from(ascent) / units,
            descent: f64::from(descent) / units,
            leading: f64::from(leading) / units,
            cap_height: f64::from(cap_height) / units,
            x_height: f64::from(x_height) / units,
        }
    }

    pub fn scaled(&self, size: f64) -> FontMetrics {
        FontMetrics {
            ascent: self.ascent * size,
            descent: self.descent * size,
            leading: self.leading * size,
            cap_height: self.cap_height * size,
            x_height: self.x_height * size,
        }
    }
}
