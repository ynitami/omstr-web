use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use miniz_oxide::deflate::compress_to_vec_zlib;
use omstr_path::{AffineTransform, LineCap, LineJoin, Path, PathElement, Point, Rect};
use omstr_text::{BundledFace, FontLibrary};
use pdf_writer::types::{BlendMode, CidFontType, FontFlags, LineCapStyle, LineJoinStyle, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Obj, Pdf, Ref, Str, TextStr};

use crate::pdf_import::{ImportedPage, PdfObject};
use subsetter::GlyphRemapper;

pub const POINTS_PER_MILLIMETRE: f64 = 72.0 / 25.4;
const COMPRESSION_LEVEL: u8 = 6;
const IDENTITY_ORDERING: &[u8] = b"Identity";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
}

impl Rgb {
    pub const WHITE: Rgb = Rgb { red: 1.0, green: 1.0, blue: 1.0 };

    pub fn new(red: f64, green: f64, blue: f64) -> Rgb {
        Rgb { red, green, blue }
    }

    pub fn from_array(rgb: [f64; 3]) -> Rgb {
        Rgb::new(rgb[0], rgb[1], rgb[2])
    }

    fn components(self) -> [f32; 3] {
        [self.red, self.green, self.blue].map(|component| component.clamp(0.0, 1.0) as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Blend {
    Normal,
    Multiply,
    Saturation,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FillRule {
    Winding,
    EvenOdd,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub width: f64,
    pub cap: LineCap,
    pub join: LineJoin,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RgbImage {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
    pub alpha: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedGlyph {
    pub glyph: u16,
    pub x: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlyphRun {
    pub face: BundledFace,
    pub size: f64,
    pub glyphs: Vec<PlacedGlyph>,
    pub text: Vec<Option<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StateKey {
    blend: Blend,
    alpha_millis: u32,
}

#[derive(Default)]
struct FontUse {
    remapper: GlyphRemapper,
    text: BTreeMap<u16, String>,
}

#[derive(Default)]
struct Resources {
    states: Vec<StateKey>,
    images: Vec<Arc<RgbImage>>,
    forms: Vec<(Rect, Vec<u8>)>,
    imported: Vec<Arc<ImportedPage>>,
    fonts: BTreeMap<BundledFace, FontUse>,
}

impl Resources {
    fn state(&mut self, blend: Blend, alpha: f64) -> String {
        let key = StateKey { blend, alpha_millis: (alpha.clamp(0.0, 1.0) * 1000.0).round() as u32 };
        let index = match self.states.iter().position(|known| *known == key) {
            Some(index) => index,
            None => {
                self.states.push(key);
                self.states.len() - 1
            }
        };
        format!("Gs{index}")
    }
}

pub struct Canvas<'d> {
    content: Content,
    resources: &'d mut Resources,
    fonts: &'d FontLibrary,
}

fn point(transform: Option<&AffineTransform>, p: Point) -> (f32, f32) {
    let q = transform.map_or(p, |t| t.apply(p));
    (q.x as f32, q.y as f32)
}

impl Canvas<'_> {
    pub fn save(&mut self) {
        self.content.save_state();
    }

    pub fn restore(&mut self) {
        self.content.restore_state();
    }

    pub fn concat(&mut self, t: &AffineTransform) {
        self.content.transform([t.a, t.b, t.c, t.d, t.tx, t.ty].map(|value| value as f32));
    }

    fn add_path(&mut self, path: &Path) -> bool {
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        let mut any = false;
        for element in path.elements() {
            match *element {
                PathElement::MoveTo(p) => {
                    let (x, y) = point(None, p);
                    self.content.move_to(x, y);
                    current = p;
                    start = p;
                    any = true;
                }
                PathElement::LineTo(p) => {
                    let (x, y) = point(None, p);
                    self.content.line_to(x, y);
                    current = p;
                }
                PathElement::QuadTo(control, p) => {
                    let first = Point::new(current.x + (control.x - current.x) * 2.0 / 3.0, current.y + (control.y - current.y) * 2.0 / 3.0);
                    let second = Point::new(p.x + (control.x - p.x) * 2.0 / 3.0, p.y + (control.y - p.y) * 2.0 / 3.0);
                    let (x1, y1) = point(None, first);
                    let (x2, y2) = point(None, second);
                    let (x3, y3) = point(None, p);
                    self.content.cubic_to(x1, y1, x2, y2, x3, y3);
                    current = p;
                }
                PathElement::CubicTo(first, second, p) => {
                    let (x1, y1) = point(None, first);
                    let (x2, y2) = point(None, second);
                    let (x3, y3) = point(None, p);
                    self.content.cubic_to(x1, y1, x2, y2, x3, y3);
                    current = p;
                }
                PathElement::Close => {
                    self.content.close_path();
                    current = start;
                }
            }
        }
        any
    }

    pub fn clip(&mut self, path: &Path, rule: FillRule) {
        if !self.add_path(path) {
            self.content.rect(0.0, 0.0, 0.0, 0.0);
        }
        match rule {
            FillRule::Winding => self.content.clip_nonzero(),
            FillRule::EvenOdd => self.content.clip_even_odd(),
        };
        self.content.end_path();
    }

    pub fn clip_rect(&mut self, rect: Rect) {
        self.content.rect(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);
        self.content.clip_nonzero();
        self.content.end_path();
    }

    pub fn set_state(&mut self, blend: Blend, alpha: f64) {
        let name = self.resources.state(blend, alpha);
        self.content.set_parameters(Name(name.as_bytes()));
    }

    pub fn fill(&mut self, path: &Path, color: Rgb, rule: FillRule) {
        if !self.add_path(path) {
            return;
        }
        let [r, g, b] = color.components();
        self.content.set_fill_rgb(r, g, b);
        match rule {
            FillRule::Winding => self.content.fill_nonzero(),
            FillRule::EvenOdd => self.content.fill_even_odd(),
        };
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Rgb) {
        let [r, g, b] = color.components();
        self.content.set_fill_rgb(r, g, b);
        self.content.rect(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32);
        self.content.fill_nonzero();
    }

    pub fn stroke(&mut self, path: &Path, color: Rgb, stroke: &Stroke) {
        if !(stroke.width > 0.0) {
            return;
        }
        let [r, g, b] = color.components();
        self.content.set_stroke_rgb(r, g, b);
        self.content.set_line_width(stroke.width as f32);
        self.content.set_line_cap(match stroke.cap {
            LineCap::Butt => LineCapStyle::ButtCap,
            LineCap::Round => LineCapStyle::RoundCap,
            LineCap::Square => LineCapStyle::ProjectingSquareCap,
        });
        self.content.set_line_join(match stroke.join {
            LineJoin::Miter => LineJoinStyle::MiterJoin,
            LineJoin::Round => LineJoinStyle::RoundJoin,
            LineJoin::Bevel => LineJoinStyle::BevelJoin,
        });
        self.content.set_miter_limit(stroke.miter_limit as f32);
        self.content.set_dash_pattern(stroke.dash.iter().map(|length| *length as f32), 0.0);
        if self.add_path(path) {
            self.content.stroke();
        } else {
            self.content.end_path();
        }
    }

    pub fn image(&mut self, image: &Arc<RgbImage>, bounds: Rect) {
        let index = match self.resources.images.iter().position(|known| Arc::ptr_eq(known, image)) {
            Some(index) => index,
            None => {
                self.resources.images.push(Arc::clone(image));
                self.resources.images.len() - 1
            }
        };
        let name = format!("Im{index}");
        self.content.save_state();
        self.content.transform([bounds.width as f32, 0.0, 0.0, bounds.height as f32, bounds.x as f32, bounds.y as f32]);
        self.content.x_object(Name(name.as_bytes()));
        self.content.restore_state();
    }

    pub fn imported_page(&mut self, page: &Arc<ImportedPage>) {
        let index = match self.resources.imported.iter().position(|known| Arc::ptr_eq(known, page)) {
            Some(index) => index,
            None => {
                self.resources.imported.push(Arc::clone(page));
                self.resources.imported.len() - 1
            }
        };
        let name = format!("Pg{index}");
        self.content.save_state();
        self.content.x_object(Name(name.as_bytes()));
        self.content.restore_state();
    }

    pub fn group(&mut self, bounds: Rect, alpha: f64, body: impl FnOnce(&mut Canvas<'_>)) {
        let mut inner = Canvas { content: Content::new(), resources: &mut *self.resources, fonts: self.fonts };
        body(&mut inner);
        let bytes = inner.content.finish().into_vec();
        self.resources.forms.push((bounds, bytes));
        let name = format!("Fm{}", self.resources.forms.len() - 1);
        self.content.save_state();
        self.set_state(Blend::Normal, alpha);
        self.content.x_object(Name(name.as_bytes()));
        self.content.restore_state();
    }

    pub fn text(&mut self, run: &GlyphRun, placement: &AffineTransform, color: Rgb, outline_width: Option<f64>) {
        let Some(font) = self.fonts.font(run.face) else { return };
        if run.glyphs.is_empty() {
            return;
        }
        let advances: Vec<f64> = run.glyphs.iter().map(|placed| font.advance(placed.glyph) * run.size).collect();
        let use_of = self.resources.fonts.entry(run.face).or_default();
        let mut codes = Vec::with_capacity(run.glyphs.len());
        for (index, placed) in run.glyphs.iter().enumerate() {
            let code = use_of.remapper.remap(placed.glyph);
            if let Some(Some(text)) = run.text.get(index) {
                use_of.text.entry(code).or_insert_with(|| text.clone());
            }
            codes.push(code);
        }
        let [r, g, b] = color.components();
        self.content.save_state();
        self.concat(placement);
        self.content.begin_text();
        match outline_width {
            Some(width) => {
                self.content.set_stroke_rgb(r, g, b);
                self.content.set_line_width(width as f32);
                self.content.set_line_join(LineJoinStyle::RoundJoin);
                self.content.set_text_rendering_mode(pdf_writer::types::TextRenderingMode::Stroke);
            }
            None => {
                self.content.set_fill_rgb(r, g, b);
            }
        }
        let name = font_name(run.face);
        self.content.set_font(Name(name.as_bytes()), run.size as f32);
        self.content.set_text_matrix([1.0, 0.0, 0.0, 1.0, run.glyphs[0].x as f32, 0.0]);
        {
            let mut shown = self.content.show_positioned();
            let mut items = shown.items();
            let mut pen = run.glyphs[0].x;
            for (index, placed) in run.glyphs.iter().enumerate() {
                let gap = placed.x - pen;
                if gap.abs() > 1e-6 {
                    items.adjust((-gap / run.size * 1000.0) as f32);
                }
                let code = codes[index];
                items.show(Str(&code.to_be_bytes()));
                pen = placed.x + advances[index];
            }
        }
        self.content.end_text();
        self.content.restore_state();
    }
}

fn font_name(face: BundledFace) -> String {
    format!("F{}", BundledFace::ALL.iter().position(|known| *known == face).unwrap_or(0))
}

pub struct PdfPage {
    pub size: (f64, f64),
    content: Vec<u8>,
}

pub struct PdfDocument<'f> {
    fonts: &'f FontLibrary,
    resources: Resources,
    pages: Vec<PdfPage>,
    title: String,
}

impl<'f> PdfDocument<'f> {
    pub fn new(title: &str, fonts: &'f FontLibrary) -> PdfDocument<'f> {
        PdfDocument { fonts, resources: Resources::default(), pages: Vec::new(), title: title.to_owned() }
    }

    pub fn page(&mut self, paper_millimetres: (f64, f64), body: impl FnOnce(&mut Canvas<'_>)) {
        let mut canvas = Canvas { content: Content::new(), resources: &mut self.resources, fonts: self.fonts };
        canvas.content.save_state();
        canvas.content.transform([POINTS_PER_MILLIMETRE as f32, 0.0, 0.0, POINTS_PER_MILLIMETRE as f32, 0.0, 0.0]);
        body(&mut canvas);
        canvas.content.restore_state();
        let content = canvas.content.finish().into_vec();
        self.pages.push(PdfPage { size: paper_millimetres, content });
    }

    pub fn finish(self) -> Vec<u8> {
        let PdfDocument { fonts, resources, pages, title } = self;
        let mut pdf = Pdf::new();
        let mut next = Ref::new(1);
        let mut alloc = || next.bump();
        let catalog = alloc();
        let tree = alloc();
        let info = alloc();
        let state_refs: Vec<Ref> = resources.states.iter().map(|_| alloc()).collect();
        let image_refs: Vec<(Ref, Option<Ref>)> = resources.images.iter().map(|image| (alloc(), image.alpha.as_ref().map(|_| alloc()))).collect();
        let form_refs: Vec<Ref> = resources.forms.iter().map(|_| alloc()).collect();
        let imported_refs: Vec<(Ref, Renumbering)> =
            resources.imported.iter().map(|page| (alloc(), page.objects.keys().map(|key| (*key, alloc())).collect())).collect();
        let font_refs: Vec<(BundledFace, [Ref; 5])> = resources.fonts.keys().map(|face| (*face, [alloc(), alloc(), alloc(), alloc(), alloc()])).collect();
        let page_refs: Vec<(Ref, Ref)> = pages.iter().map(|_| (alloc(), alloc())).collect();

        pdf.catalog(catalog).pages(tree);
        pdf.pages(tree).kids(page_refs.iter().map(|(page, _)| *page)).count(pages.len() as i32);
        pdf.document_info(info).title(TextStr(&title)).creator(TextStr("omstr"));

        let write_resources = |resources_dict: &mut pdf_writer::writers::Resources<'_>| {
            {
                let mut states = resources_dict.ext_g_states();
                for (index, reference) in state_refs.iter().enumerate() {
                    states.pair(Name(format!("Gs{index}").as_bytes()), *reference);
                }
            }
            {
                let mut objects = resources_dict.x_objects();
                for (index, (reference, _)) in image_refs.iter().enumerate() {
                    objects.pair(Name(format!("Im{index}").as_bytes()), *reference);
                }
                for (index, reference) in form_refs.iter().enumerate() {
                    objects.pair(Name(format!("Fm{index}").as_bytes()), *reference);
                }
                for (index, (reference, _)) in imported_refs.iter().enumerate() {
                    objects.pair(Name(format!("Pg{index}").as_bytes()), *reference);
                }
            }
            let mut font_dict = resources_dict.fonts();
            for (face, refs) in &font_refs {
                font_dict.pair(Name(font_name(*face).as_bytes()), refs[0]);
            }
        };

        for (page, (page_ref, content_ref)) in pages.iter().zip(&page_refs) {
            let mut writer = pdf.page(*page_ref);
            writer.parent(tree);
            writer.media_box(pdf_writer::Rect::new(0.0, 0.0, (page.size.0 * POINTS_PER_MILLIMETRE) as f32, (page.size.1 * POINTS_PER_MILLIMETRE) as f32));
            writer.contents(*content_ref);
            write_resources(&mut writer.resources());
            writer.finish();
            let compressed = compress_to_vec_zlib(&page.content, COMPRESSION_LEVEL);
            pdf.stream(*content_ref, &compressed).filter(Filter::FlateDecode);
        }

        for (key, reference) in resources.states.iter().zip(&state_refs) {
            let mut state = pdf.ext_graphics(*reference);
            match key.blend {
                Blend::Normal => {}
                Blend::Multiply => {
                    state.blend_mode(BlendMode::Multiply);
                }
                Blend::Saturation => {
                    state.blend_mode(BlendMode::Saturation);
                }
            }
            if key.alpha_millis != 1000 {
                let alpha = key.alpha_millis as f32 / 1000.0;
                state.non_stroking_alpha(alpha);
            }
        }

        for (image, (reference, mask)) in resources.images.iter().zip(&image_refs) {
            let compressed = compress_to_vec_zlib(&image.rgb, COMPRESSION_LEVEL);
            let mut writer = pdf.image_xobject(*reference, &compressed);
            writer.filter(Filter::FlateDecode);
            writer.width(image.width as i32).height(image.height as i32);
            writer.color_space().device_rgb();
            writer.bits_per_component(8);
            writer.interpolate(true);
            if let Some(mask) = mask {
                writer.s_mask(*mask);
            }
            writer.finish();
            if let (Some(mask), Some(alpha)) = (mask, &image.alpha) {
                let compressed = compress_to_vec_zlib(alpha, COMPRESSION_LEVEL);
                let mut writer = pdf.image_xobject(*mask, &compressed);
                writer.filter(Filter::FlateDecode);
                writer.width(image.width as i32).height(image.height as i32);
                writer.color_space().device_gray();
                writer.bits_per_component(8);
            }
        }

        for ((bounds, content), reference) in resources.forms.iter().zip(&form_refs) {
            let compressed = compress_to_vec_zlib(content, COMPRESSION_LEVEL);
            let mut form = pdf.form_xobject(*reference, &compressed);
            form.filter(Filter::FlateDecode);
            form.bbox(pdf_writer::Rect::new(bounds.x as f32, bounds.y as f32, (bounds.x + bounds.width) as f32, (bounds.y + bounds.height) as f32));
            form.group().transparency().isolated(true).knockout(false);
            write_resources(&mut form.resources());
        }

        for (page, (reference, renumbered)) in resources.imported.iter().zip(&imported_refs) {
            let compressed = compress_to_vec_zlib(&page.content, COMPRESSION_LEVEL);
            let mut form = pdf.stream(*reference, &compressed);
            form.filter(Filter::FlateDecode);
            form.pair(Name(b"Type"), Name(b"XObject"));
            form.pair(Name(b"Subtype"), Name(b"Form"));
            let [x0, y0, x1, y1] = page.media_box;
            form.pair(Name(b"BBox"), pdf_writer::Rect::new(x0 as f32, y0 as f32, x1 as f32, y1 as f32));
            write_imported(form.insert(Name(b"Resources")), &page.resources, renumbered);
            drop(form);
            for (key, object) in &page.objects {
                let Some(target) = renumbered.get(key) else { continue };
                match object {
                    PdfObject::Stream { dictionary, data } => {
                        let mut stream = pdf.stream(*target, data);
                        for (name, value) in dictionary.iter().filter(|(name, _)| name.as_slice() != b"Length") {
                            write_imported(stream.insert(Name(name)), value, renumbered);
                        }
                    }
                    other => write_imported(pdf.indirect(*target), other, renumbered),
                }
            }
        }

        for (face, refs) in &font_refs {
            let Some(use_of) = resources.fonts.get(face) else { continue };
            let Some(data) = fonts.font(*face) else { continue };
            write_font(&mut pdf, *face, data, use_of, *refs);
        }

        pdf.finish()
    }
}

type Renumbering = BTreeMap<(u32, u16), Ref>;

fn write_imported(obj: Obj<'_>, object: &PdfObject, renumbered: &Renumbering) {
    match object {
        PdfObject::Null | PdfObject::Stream { .. } => obj.primitive(pdf_writer::Null),
        PdfObject::Bool(value) => obj.primitive(*value),
        PdfObject::Integer(value) => obj.primitive(i32::try_from(*value).unwrap_or(if *value < 0 { i32::MIN } else { i32::MAX })),
        PdfObject::Real(value) => obj.primitive(*value as f32),
        PdfObject::String(bytes) => obj.primitive(Str(bytes)),
        PdfObject::Name(bytes) => obj.primitive(Name(bytes)),
        PdfObject::Reference(number, generation) => match renumbered.get(&(*number, *generation)) {
            Some(target) => obj.primitive(*target),
            None => obj.primitive(pdf_writer::Null),
        },
        PdfObject::Array(items) => {
            let mut array = obj.array();
            for item in items {
                write_imported(array.push(), item, renumbered);
            }
        }
        PdfObject::Dictionary(pairs) => {
            let mut dict = obj.dict();
            for (name, value) in pairs {
                write_imported(dict.insert(Name(name)), value, renumbered);
            }
        }
    }
}

fn subset_tag(face_name: &str, glyphs: &[u16]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in face_name.bytes().chain(glyphs.iter().flat_map(|glyph| glyph.to_be_bytes())) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (0..6)
        .map(|index| {
            let letter = ((hash >> (index * 5)) % 26) as u8;
            char::from(b'A' + letter)
        })
        .collect()
}

fn base_font_name(face: BundledFace) -> String {
    face.file_name().trim_end_matches(".ttf").to_owned()
}

fn write_font(pdf: &mut Pdf, bundled: BundledFace, data: &omstr_text::FontData, use_of: &FontUse, refs: [Ref; 5]) {
    let [type0, cid, descriptor, file, to_unicode] = refs;
    let face = data.face();
    let units = data.units_per_em();
    let scale = |value: f64| (value * 1000.0 / units) as f32;
    let old_glyphs: Vec<u16> = use_of.remapper.remapped_gids().collect();
    let base = base_font_name(bundled);
    let name = format!("{}+{}", subset_tag(&base, &old_glyphs), base);
    let subset = subsetter::subset(data.bytes(), 0, &use_of.remapper).unwrap_or_else(|_| data.bytes().to_vec());

    pdf.type0_font(type0)
        .base_font(Name(name.as_bytes()))
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(cid)
        .to_unicode(to_unicode);

    let mut cid_font = pdf.cid_font(cid);
    cid_font.subtype(CidFontType::Type2);
    cid_font.base_font(Name(name.as_bytes()));
    cid_font.system_info(SystemInfo { registry: Str(b"Adobe"), ordering: Str(IDENTITY_ORDERING), supplement: 0 });
    cid_font.font_descriptor(descriptor);
    cid_font.default_width(0.0);
    cid_font.cid_to_gid_map_predefined(Name(b"Identity"));
    {
        let mut widths = cid_font.widths();
        for (new, old) in old_glyphs.iter().enumerate() {
            let advance = f64::from(face.glyph_hor_advance(ttf_parser::GlyphId(*old)).unwrap_or(0));
            widths.consecutive(new as u16, [scale(advance)]);
        }
    }
    cid_font.finish();

    let bbox = face.global_bounding_box();
    let mut flags = FontFlags::NON_SYMBOLIC;
    if face.is_italic() {
        flags |= FontFlags::ITALIC;
    }
    pdf.font_descriptor(descriptor)
        .name(Name(name.as_bytes()))
        .flags(flags)
        .bbox(pdf_writer::Rect::new(scale(f64::from(bbox.x_min)), scale(f64::from(bbox.y_min)), scale(f64::from(bbox.x_max)), scale(f64::from(bbox.y_max))))
        .italic_angle(face.italic_angle())
        .ascent(scale(f64::from(face.ascender())))
        .descent(scale(f64::from(face.descender())))
        .cap_height(scale(f64::from(face.capital_height().unwrap_or(face.ascender()))))
        .stem_v(80.0)
        .font_file2(file);

    let compressed = compress_to_vec_zlib(&subset, COMPRESSION_LEVEL);
    pdf.stream(file, &compressed).filter(Filter::FlateDecode).pair(Name(b"Length1"), subset.len() as i32);

    let mut cmap = UnicodeCmap::new(Name(b"Custom"), SystemInfo { registry: Str(b"Adobe"), ordering: Str(b"UCS"), supplement: 0 });
    let mut reverse: BTreeMap<u16, char> = BTreeMap::new();
    if let Some(table) = face.tables().cmap {
        for subtable in table.subtables.into_iter().filter(|subtable| subtable.is_unicode()) {
            subtable.codepoints(|codepoint| {
                if let (Some(character), Some(glyph)) = (char::from_u32(codepoint), subtable.glyph_index(codepoint)) {
                    reverse.entry(glyph.0).or_insert(character);
                }
            });
        }
    }
    let known: BTreeSet<u16> = use_of.text.keys().copied().collect();
    for (new, old) in old_glyphs.iter().enumerate() {
        let new = new as u16;
        if let Some(text) = use_of.text.get(&new) {
            cmap.pair_with_multiple(new, text.chars());
        } else if !known.contains(&new) {
            if let Some(character) = reverse.get(old) {
                cmap.pair(new, *character);
            }
        }
    }
    let cmap = cmap.finish();
    pdf.cmap(to_unicode, &cmap);
}
