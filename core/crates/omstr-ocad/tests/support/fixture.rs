use omstr_ocad::{OcadCoordinate, OcadHeader, OcadIndexEntry, OcadObjectType};

#[derive(Default)]
pub struct ByteWriter {
    pub bytes: Vec<u8>,
}

impl ByteWriter {
    pub fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    pub fn u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn i16(&mut self, v: i64) {
        self.bytes.extend_from_slice(&i16::try_from(v).expect("fits in i16").to_le_bytes());
    }

    pub fn i32(&mut self, v: i64) {
        self.bytes.extend_from_slice(&i32::try_from(v).expect("fits in i32").to_le_bytes());
    }

    pub fn zeros(&mut self, n: usize) {
        self.bytes.resize(self.bytes.len() + n, 0);
    }

    pub fn coordinate(&mut self, c: OcadCoordinate) {
        self.i32(c.raw_x as i64);
        self.i32(c.raw_y as i64);
    }

    pub fn short_string_bytes(&mut self, body: &[u8], capacity: usize) {
        self.u8(body.len() as u8);
        self.bytes.extend_from_slice(body);
        self.zeros(capacity - body.len());
    }

    pub fn utf16(&mut self, s: &str, units: usize) {
        let encoded: Vec<u16> = s.encode_utf16().take(units - 1).collect();
        for &u in &encoded {
            self.u16(u);
        }
        self.zeros((units - encoded.len()) * 2);
    }

    pub fn patch_i32(&mut self, v: i64, offset: usize) {
        self.bytes[offset..offset + 4].copy_from_slice(&i32::try_from(v).expect("fits in i32").to_le_bytes());
    }

    pub fn count(&self) -> usize {
        self.bytes.len()
    }
}

pub fn coordinate(x: i32, y: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths(x, y, 0, 0)
}

pub fn coordinate_with_flags(x: i32, y: i32, x_flags: i32, y_flags: i32) -> OcadCoordinate {
    OcadCoordinate::from_hundredths(x, y, x_flags, y_flags)
}

#[derive(Clone)]
pub struct FixtureObject {
    pub symbol: i64,
    pub object_type: OcadObjectType,
    pub coordinates: Vec<OcadCoordinate>,
    pub text: String,
    pub status: u8,
}

impl FixtureObject {
    pub fn new(symbol: i64, object_type: OcadObjectType, coordinates: Vec<OcadCoordinate>) -> Self {
        FixtureObject { symbol, object_type, coordinates, text: String::new(), status: 1 }
    }
}

pub struct FixtureSymbol {
    pub number: i64,
    pub otp: u8,
    pub description: String,
    pub body: Box<dyn Fn(&mut ByteWriter)>,
}

impl FixtureSymbol {
    pub fn new(number: i64, otp: u8, description: &str, body: impl Fn(&mut ByteWriter) + 'static) -> Self {
        FixtureSymbol { number, otp, description: description.to_string(), body: Box::new(body) }
    }
}

pub struct FixtureColor {
    pub name: &'static str,
    pub number: i64,
    pub cmyk: (i64, i64, i64, i64),
}

pub fn element(w: &mut ByteWriter, kind: i16, color: i64, line_width: i64, diameter: i64, coords: &[OcadCoordinate]) -> u16 {
    w.i16(kind as i64);
    w.u16(0);
    w.i16(color);
    w.i16(line_width);
    w.i16(diameter);
    w.i16(coords.len() as i64);
    w.zeros(4);
    for &c in coords {
        w.coordinate(c);
    }
    2 + coords.len() as u16
}

pub fn point_symbol(number: i64, color: i64, diameter: i64) -> FixtureSymbol {
    FixtureSymbol::new(number, 1, "Dot", move |w| {
        let mut elements = ByteWriter::default();
        let units = element(&mut elements, 4, color, 0, diameter, &[coordinate(0, 0)]);
        w.u16(units);
        w.u16(0);
        w.bytes.extend_from_slice(&elements.bytes);
    })
}

pub fn line_symbol(number: i64, color: i64, width: i64) -> FixtureSymbol {
    FixtureSymbol::new(number, 2, "Line", move |w| {
        w.i16(color);
        w.i16(width);
        w.u16(0);
        w.zeros(2 * 10);
        w.zeros(2 * 2);
        w.zeros(2 * 8);
        w.zeros(6);
        w.zeros(2 + 2 + 2);
        w.zeros(2 * 3);
        w.zeros(2 * 5);
        w.u8(0);
        w.u8(0);
    })
}

pub fn area_symbol(number: i64, color: i64) -> FixtureSymbol {
    FixtureSymbol::new(number, 3, "Area", move |w| {
        w.i32(0);
        w.i16(color);
        w.zeros(2 * 6);
        w.u8(1);
        w.u8(0);
        w.u8(0);
        w.u8(0);
        w.zeros(2 * 3);
        w.u8(0);
        w.u8(0);
        w.i16(0);
        w.i16(0);
        w.u16(0);
    })
}

pub struct OcadFixture {
    pub version: i64,
    pub file_type: u8,
    pub colors: Vec<FixtureColor>,
    pub symbols: Vec<FixtureSymbol>,
    pub objects: Vec<FixtureObject>,
    pub scale: i64,
    pub opacity: Vec<(i64, i64)>,
}

impl Default for OcadFixture {
    fn default() -> Self {
        OcadFixture {
            version: 2018,
            file_type: 0,
            colors: vec![
                FixtureColor { name: "Purple", number: 50, cmyk: (35, 85, 0, 0) },
                FixtureColor { name: "Black", number: 1, cmyk: (0, 0, 0, 100) },
                FixtureColor { name: "Yellow", number: 2, cmyk: (0, 27, 79, 0) },
            ],
            symbols: vec![point_symbol(109_000, 1, 50), line_symbol(505_000, 1, 25), area_symbol(403_000, 2)],
            objects: vec![
                FixtureObject::new(109_000, OcadObjectType::Point, vec![coordinate(-1000, 2000)]),
                FixtureObject::new(
                    505_000,
                    OcadObjectType::Line,
                    vec![
                        coordinate(0, 0),
                        coordinate_with_flags(100, 0, 1, 0),
                        coordinate_with_flags(200, 100, 2, 0),
                        coordinate(300, 100),
                    ],
                ),
                FixtureObject::new(
                    403_000,
                    OcadObjectType::Area,
                    vec![
                        coordinate(0, 0),
                        coordinate(1000, 0),
                        coordinate(1000, 1000),
                        coordinate(0, 1000),
                        coordinate_with_flags(200, 200, 0, 2),
                        coordinate(400, 200),
                        coordinate(400, 400),
                    ],
                ),
            ],
            scale: 15000,
            opacity: Vec::new(),
        }
    }
}

impl OcadFixture {
    pub fn build_default() -> Vec<u8> {
        OcadFixture::default().build()
    }

    pub fn build(&self) -> Vec<u8> {
        let mut w = ByteWriter::default();
        w.u16(0x0CAD);
        w.u8(self.file_type);
        w.u8(0);
        w.i16(self.version);
        w.u8(7);
        w.u8(11);
        let symbol_block_field = w.count();
        w.i32(0);
        let index_block_field = w.count();
        w.i32(0);
        w.zeros(16);
        let string_block_field = w.count();
        w.i32(0);
        w.zeros(OcadHeader::BYTE_SIZE as usize - w.count());

        let mut strings: Vec<(i64, String)> = self
            .colors
            .iter()
            .map(|c| {
                let opacity = self
                    .opacity
                    .iter()
                    .find(|(number, _)| *number == c.number)
                    .map_or(String::new(), |(_, t)| format!("\tt{t}"));
                (
                    9,
                    format!(
                        "{}\tn{}\tc{}\tm{}\ty{}\tk{}\to0{}",
                        c.name, c.number, c.cmyk.0, c.cmyk.1, c.cmyk.2, c.cmyk.3, opacity
                    ),
                )
            })
            .collect();
        strings.push((1039, format!("\tm{}.000000\tg50.0000", self.scale)));
        strings.push((1026, format!("\ta{}.00\tL-10.0\tB-20.0\tR30.0\tT40.0", self.scale)));
        let mut string_positions = Vec::new();
        for (string_type, text) in &strings {
            let mut body = text.as_bytes().to_vec();
            body.push(0);
            string_positions.push((w.count(), body.len(), *string_type));
            w.bytes.extend_from_slice(&body);
        }
        w.patch_i32(w.count() as i64, string_block_field);
        w.i32(0);
        for slot in 0..256 {
            match string_positions.get(slot) {
                Some(&(position, length, string_type)) => {
                    w.i32(position as i64);
                    w.i32(length as i64);
                    w.i32(string_type);
                    w.i32(0);
                }
                None => w.zeros(16),
            }
        }

        let mut symbol_positions = Vec::new();
        for s in &self.symbols {
            let start = w.count();
            symbol_positions.push(start);
            w.i32(0);
            w.i32(s.number);
            w.u8(s.otp);
            w.u8(0);
            w.u8(0);
            w.u8(0);
            w.zeros(4 + 4 + 4 + 2);
            w.i16(0);
            w.zeros(28);
            w.utf16(&s.description, 64);
            w.zeros(484 + 128);
            (s.body)(&mut w);
            w.patch_i32((w.count() - start) as i64, start);
        }
        w.patch_i32(w.count() as i64, symbol_block_field);
        w.i32(0);
        for slot in 0..256 {
            w.i32(symbol_positions.get(slot).map_or(0, |&p| p as i64));
        }

        let mut object_positions = Vec::new();
        for o in &self.objects {
            object_positions.push(w.count());
            w.i32(o.symbol);
            w.u8(o.object_type.raw() as u8);
            w.u8(0);
            w.i16(0);
            w.zeros(4 + 2 + 2 + 4 + 4 + 8 + 4 + 8);
            let text_units = if o.text.is_empty() { 0 } else { (o.text.encode_utf16().count() + 1).div_ceil(4) };
            w.i32(o.coordinates.len() as i64);
            w.u16(text_units as u16);
            w.u16(0);
            w.u16(0);
            w.u8(0);
            w.u8(0);
            for &c in &o.coordinates {
                w.coordinate(c);
            }
            if text_units > 0 {
                w.utf16(&o.text, text_units * 4);
            }
        }
        w.patch_i32(w.count() as i64, index_block_field);
        w.i32(0);
        let mut entries = self.objects.iter().zip(&object_positions);
        for _ in 0..256 {
            let Some((o, &position)) = entries.next() else {
                w.zeros(OcadIndexEntry::BYTE_SIZE as usize);
                continue;
            };
            let xs = o.coordinates.iter().map(|c| c.x_hundredths());
            let ys = o.coordinates.iter().map(|c| c.y_hundredths());
            w.coordinate(coordinate(xs.clone().min().unwrap_or(0), ys.clone().min().unwrap_or(0)));
            w.coordinate(coordinate(xs.max().unwrap_or(0), ys.max().unwrap_or(0)));
            w.i32(position as i64);
            w.i32(o.coordinates.len() as i64);
            w.i32(o.symbol);
            w.u8(o.object_type.raw() as u8);
            w.u8(0);
            w.u8(o.status);
            w.u8(0);
            w.zeros(2 + 2 + 2 + 1 + 1);
        }
        w.bytes
    }
}
