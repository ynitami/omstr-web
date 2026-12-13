use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::geodesy::GridReference;
use omstr_ocad::OcadFile;
use omstr_model::primitives::{AffineTransform2D, MapRect};
use omstr_underlay::dpi::pixels_per_millimetre;
use omstr_underlay::jpeg_orientation::without_orientation;
use omstr_underlay::layer_order::{underlay_layer_order, PurpleMode};
use omstr_underlay::{kind_of, native_bounds, pdf_page_box, reference_bounds, NativeSize, UnderlayLoadError};
use wasm_bindgen::prelude::*;

pub fn ocad_grid_reference(file: &OcadFile) -> Option<GridReference> {
    let parameters = file.real_world_scale_parameters()?;
    Some(GridReference {
        origin_easting: parameters.real_world_offset_x,
        origin_northing: parameters.real_world_offset_y,
        rotation_degrees: parameters.angle_degrees,
        map_scale: parameters.map_scale,
        epsg: parameters.epsg,
        ocad_grid: parameters.grid_and_zone,
        local_offset_easting: parameters.local_easting_offset.unwrap_or(0.0),
        local_offset_northing: parameters.local_northing_offset.unwrap_or(0.0),
    })
}

fn rect_fields(rect: MapRect) -> Vec<f64> {
    vec![rect.min_x, rect.min_y, rect.max_x, rect.max_y]
}

fn rect_of(fields: &[f64]) -> Result<MapRect, JsError> {
    match fields {
        [min_x, min_y, max_x, max_y] => Ok(MapRect::new(*min_x, *min_y, *max_x, *max_y)),
        _ => Err(JsError::new("範囲は 4 つの数で渡す")),
    }
}

fn kind_name(kind: UnderlayKind) -> &'static str {
    match kind {
        UnderlayKind::Ocad => "ocad",
        UnderlayKind::Pdf => "pdf",
        UnderlayKind::Image => "image",
    }
}

fn kind_named(name: &str) -> Result<UnderlayKind, JsError> {
    match name {
        "ocad" => Ok(UnderlayKind::Ocad),
        "pdf" => Ok(UnderlayKind::Pdf),
        "image" => Ok(UnderlayKind::Image),
        _ => Err(JsError::new(&format!("下絵の種類 {name} を知らない"))),
    }
}

#[wasm_bindgen]
pub fn underlay_kind_of(path: &str) -> Option<String> {
    kind_of(path).map(|kind| kind_name(kind).to_string())
}

#[wasm_bindgen]
pub fn underlay_image_pixels_per_millimetre(bytes: &[u8]) -> Option<f64> {
    pixels_per_millimetre(bytes)
}

#[wasm_bindgen]
pub fn underlay_jpeg_without_orientation(bytes: &[u8]) -> Vec<u8> {
    without_orientation(bytes).into_owned()
}

#[wasm_bindgen]
pub fn underlay_pdf_page_box(bytes: &[u8], page: i32) -> Result<Vec<f64>, JsError> {
    match pdf_page_box(bytes, i64::from(page)) {
        Ok(found) => {
            let mut fields = rect_fields(found.media_box);
            fields.extend([found.rotate as f64, found.page_count as f64]);
            Ok(fields)
        }
        Err(UnderlayLoadError::NoPage(index)) => Err(JsError::new(&format!("PDF に {} 頁目が無い", index + 1))),
        Err(UnderlayLoadError::Unreadable(reason)) => Err(JsError::new(&reason)),
    }
}

#[wasm_bindgen]
pub fn underlay_pdf_native_bounds(media_box_pt: &[f64]) -> Result<Vec<f64>, JsError> {
    Ok(rect_fields(native_bounds(NativeSize::PdfMediaBox(rect_of(media_box_pt)?), None)))
}

#[wasm_bindgen]
pub fn underlay_image_native_bounds(width: u32, height: u32, pixels_per_millimetre: Option<f64>) -> Vec<f64> {
    rect_fields(native_bounds(NativeSize::Image { width, height }, pixels_per_millimetre))
}

#[wasm_bindgen]
pub fn underlay_reference_bounds(native: &[f64], to_reference: &[f64]) -> Result<Vec<f64>, JsError> {
    let [a, b, c, d, tx, ty] = to_reference[..] else { return Err(JsError::new("変換は 6 つの数で渡す")) };
    Ok(rect_fields(reference_bounds(rect_of(native)?, &AffineTransform2D { a, b, c, d, tx, ty })))
}

#[wasm_bindgen]
pub struct UnderlayOrder {
    inserts_purple: bool,
    ids: Vec<String>,
}

#[wasm_bindgen]
impl UnderlayOrder {
    pub fn inserts_purple(&self) -> bool {
        self.inserts_purple
    }

    pub fn ids(&self) -> Vec<String> {
        self.ids.clone()
    }
}

#[wasm_bindgen]
pub fn underlay_order(ids: Vec<String>, kinds: Vec<String>, inserts_purple: Vec<u8>) -> Result<UnderlayOrder, JsError> {
    if ids.len() != kinds.len() || ids.len() != inserts_purple.len() {
        return Err(JsError::new("下絵の id・種類・紫の重ね方の数が合わない"));
    }
    let underlays = ids
        .iter()
        .zip(&kinds)
        .zip(&inserts_purple)
        .map(|((id, kind), insert)| {
            let mut underlay = Underlay::new(UnderlayID::new(id.clone()), kind_named(kind)?, "");
            underlay.purple_blend = if *insert != 0 { PurpleBlend::Insert } else { PurpleBlend::Multiply };
            Ok(underlay)
        })
        .collect::<Result<Vec<_>, JsError>>()?;
    let order = underlay_layer_order(&underlays, None);
    Ok(UnderlayOrder {
        inserts_purple: matches!(order.mode, PurpleMode::Insert { .. }),
        ids: order.ids.iter().map(|id| id.raw_value().to_string()).collect(),
    })
}
