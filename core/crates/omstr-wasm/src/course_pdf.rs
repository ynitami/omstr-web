use omstr_model::competition_class::CompetitionClassID;
use omstr_model::event::{CourseID, Event, UnderlayID};
use omstr_model::sheet::SheetID;
use omstr_model::project_format::ProjectFormat;
use omstr_pdf::course_map::PdfUnderlay;
use omstr_pdf::export::{
    assignment_pdf, course_pdf, course_pdf_name, descriptions_pdf, every_course_zip, export_notice, sheet_courses, sheet_pdf_name, sheets_zip, DESCRIPTIONS_PDF_NAME,
};
use omstr_pdf::sheet_pdf::SheetPdf;
use omstr_pdf::writer::RgbImage;
use omstr_text::FontLibrary;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct CoursePdfWork {
    event: Event,
    fonts: FontLibrary,
    underlays: Vec<PdfUnderlay>,
    rasterized_pdfs: Vec<String>,
}

pub const PDF_RASTER_PIXELS_PER_MILLIMETRE: f64 = 12.0;

fn joined_notice(parts: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let found: Vec<String> = parts.into_iter().flatten().filter(|part| !part.is_empty()).collect();
    (!found.is_empty()).then(|| found.join("\n"))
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
        Ok(CoursePdfWork { event, fonts, underlays: Vec::new(), rasterized_pdfs: Vec::new() })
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

    pub fn add_pdf(&mut self, id: &str, bytes: &[u8]) -> Result<bool, JsError> {
        match PdfUnderlay::pdf(self.underlay(id)?, bytes) {
            Ok(underlay) => {
                self.underlays.push(underlay);
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    }

    pub fn pdf_page_index(&self, id: &str) -> Result<i32, JsError> {
        Ok(i32::try_from(self.underlay(id)?.pdf_page.unwrap_or(0)).unwrap_or(0))
    }

    pub fn pdf_raster_pixels_per_millimetre() -> f64 {
        PDF_RASTER_PIXELS_PER_MILLIMETRE
    }

    pub fn add_pdf_raster(&mut self, id: &str, width: u32, height: u32, rgba: &[u8], media_box_points: &[f64]) -> Result<(), JsError> {
        let underlay = self.underlay(id)?.clone();
        let [x0, y0, x1, y1] = <[f64; 4]>::try_from(media_box_points).map_err(|_| JsError::new("PDF の頁の大きさが 4 つの数ではありません"))?;
        let rgb: Vec<u8> = rgba.as_chunks::<4>().0.iter().flat_map(|pixel| pixel[..3].iter().copied()).collect();
        let alpha: Vec<u8> = rgba.as_chunks::<4>().0.iter().map(|pixel| pixel[3]).collect();
        let opaque = alpha.iter().all(|value| *value == 255);
        self.underlays.push(PdfUnderlay::pdf_raster(&underlay, RgbImage { width, height, rgb, alpha: (!opaque).then_some(alpha) }, [x0, y0, x1, y1]));
        self.rasterized_pdfs.push(underlay.relative_path.clone());
        Ok(())
    }

    fn raster_notice(&self) -> Option<String> {
        (!self.rasterized_pdfs.is_empty()).then(|| {
            format!(
                "下絵の PDF をそのまま取り込めなかったので、{} px/mm の画像にして書き出しました（{}）",
                PDF_RASTER_PIXELS_PER_MILLIMETRE,
                self.rasterized_pdfs.join("、")
            )
        })
    }

    fn ordered(&mut self) {
        let order: Vec<UnderlayID> = self.event.underlays.iter().map(|underlay| underlay.id.clone()).collect();
        self.underlays.sort_by_key(|underlay| order.iter().position(|id| *id == underlay.underlay.id));
    }

    pub fn course_pdf(&mut self, course_id: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let course = self.event.course(&CourseID::new(course_id)).ok_or_else(|| JsError::new("コースを選んでから書き出してください"))?.clone();
        let bytes = course_pdf(&self.event, &course, &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        Ok(WrittenPdf { bytes, name: course_pdf_name(&course), notice: joined_notice([export_notice(std::slice::from_ref(&course)), self.raster_notice()]) })
    }

    pub fn every_course_zip(&mut self, name: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let bytes = every_course_zip(&self.event, &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        Ok(WrittenPdf { bytes, name: format!("{name}.zip"), notice: joined_notice([export_notice(&self.event.courses), self.raster_notice()]) })
    }

    pub fn sheet_pdf(&mut self, sheet_id: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let sheet = self.event.sheet(&SheetID::new(sheet_id)).ok_or_else(|| JsError::new("書き出す紙を選んでください"))?;
        let bytes = SheetPdf::write(&self.event, sheet, &self.underlays, &self.fonts);
        let omission = export_notice(&sheet_courses(&self.event, &[sheet]));
        Ok(WrittenPdf { bytes, name: sheet_pdf_name(sheet), notice: joined_notice([omission, self.raster_notice()]) })
    }

    pub fn sheets_zip(&mut self, sheet_ids: Vec<String>, name: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let sheets: Vec<&omstr_model::sheet::PrintSheet> = self.event.sheets.iter().filter(|sheet| sheet_ids.contains(&sheet.id.raw_value().to_owned())).collect();
        if sheets.is_empty() {
            return Err(JsError::new("書き出す紙を選んでください"));
        }
        let bytes = sheets_zip(&self.event, &sheets, &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        let written = format!("シートの PDF を {} 個書き出しました", sheets.len());
        let omission = export_notice(&sheet_courses(&self.event, &sheets));
        Ok(WrittenPdf { bytes, name: format!("{name}.zip"), notice: joined_notice([Some(written), omission, self.raster_notice()]) })
    }

    pub fn descriptions_pdf(&mut self) -> WrittenPdf {
        let (bytes, notices) = descriptions_pdf(&self.event, &self.fonts);
        WrittenPdf { bytes, name: DESCRIPTIONS_PDF_NAME.to_owned(), notice: joined_notice(notices.into_iter().map(Some)) }
    }

    pub fn assignment_pdf(&mut self, class_id: &str) -> Result<WrittenPdf, JsError> {
        self.ordered();
        let written = assignment_pdf(&self.event, &CompetitionClassID::new(class_id), &self.underlays, &self.fonts).map_err(|error| JsError::new(&error.message()))?;
        let pages = format!("地図 PDF に {} ページを書き出しました", written.pages);
        let omission = export_notice(&written.courses);
        Ok(WrittenPdf { bytes: written.bytes, name: written.name, notice: joined_notice(written.notices.into_iter().map(Some).chain([Some(pages), omission, self.raster_notice()])) })
    }
}
