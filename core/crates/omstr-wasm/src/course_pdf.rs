use omstr_model::event::{CourseID, Event, UnderlayID};
use omstr_model::project_format::ProjectFormat;
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::export::{course_pdf, course_pdf_name, every_course_zip, export_notice};
use omstr_pdf::writer::RgbImage;
use omstr_text::FontLibrary;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct CoursePdfWork {
    event: Event,
    fonts: FontLibrary,
    underlays: Vec<PdfUnderlay>,
}

#[wasm_bindgen]
pub struct WrittenPdf {
    bytes: Vec<u8>,
    name: String,
    notice: Option<String>,
}

#[wasm_bindgen]
impl WrittenPdf {
    pub fn take_bytes(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes)
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn notice(&self) -> Option<String> {
        self.notice.clone()
    }
}

#[wasm_bindgen]
impl CoursePdfWork {
    #[wasm_bindgen(constructor)]
    pub fn new(project_json: &[u8], regular: Option<Vec<u8>>, bold: Option<Vec<u8>>) -> Result<CoursePdfWork, JsError> {
        let event = ProjectFormat::decode(project_json).map_err(|error| JsError::new(&format!("文書を読めない: {error:?}")))?;
        let fonts = match (regular, bold) {
            (Some(regular), Some(bold)) => FontLibrary::with_japanese(regular, bold).map_err(|error| JsError::new(&format!("{error:?}")))?,
            _ => FontLibrary::latin_only(),
        };
        Ok(CoursePdfWork { event, fonts, underlays: Vec::new() })
    }

    fn underlay(&self, id: &str) -> Result<&omstr_model::event::Underlay, JsError> {
        self.event.underlay(&UnderlayID::new(id)).ok_or_else(|| JsError::new(&format!("下絵が文書に無い: {id}")))
    }

    pub fn add_ocad(&mut self, id: &str, bytes: &[u8]) -> Result<(), JsError> {
        let underlay = PdfUnderlay::ocad(self.underlay(id)?, bytes).map_err(|error| JsError::new(&format!("下絵を読めない: {error:?}")))?;
        self.underlays.push(underlay);
        Ok(())
    }

    pub fn add_png(&mut self, id: &str, bytes: &[u8]) -> Result<(), JsError> {
        let underlay = PdfUnderlay::png(self.underlay(id)?, bytes).map_err(|error| JsError::new(&format!("下絵を読めない: {error:?}")))?;
        self.underlays.push(underlay);
        Ok(())
    }

    pub fn add_rgba(&mut self, id: &str, width: u32, height: u32, rgba: &[u8]) -> Result<(), JsError> {
        let underlay = self.underlay(id)?.clone();
        let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
        let mut alpha = Vec::with_capacity(rgba.len() / 4);
        for pixel in rgba.as_chunks::<4>().0 {
            rgb.extend_from_slice(&pixel[..3]);
            alpha.push(pixel[3]);
        }
        let opaque = alpha.iter().all(|value| *value == 255);
        self.underlays.push(PdfUnderlay::image(&underlay, RgbImage { width, height, rgb, alpha: (!opaque).then_some(alpha) }));
        Ok(())
    }

    fn ordered(&mut self) {
        let order: Vec<UnderlayID> = self.event.underlays.iter().map(|underlay| underlay.id.clone()).collect();
        self.underlays.sort_by_key(|underlay| order.iter().position(|id| *id == underlay.underlay.id));
    }

    pub fn course_pdf(&mut self, course_id: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let course = self.event.course(&CourseID::new(course_id)).ok_or_else(|| JsError::new("コースを選んでから書き出してください"))?.clone();
        let bytes = course_pdf(&self.event, &course, &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        Ok(WrittenPdf { bytes, name: course_pdf_name(&course), notice: export_notice(std::slice::from_ref(&course)) })
    }

    pub fn every_course_zip(&mut self, name: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let bytes = every_course_zip(&self.event, &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        Ok(WrittenPdf { bytes, name: format!("{name}.zip"), notice: export_notice(&self.event.courses) })
    }
}
