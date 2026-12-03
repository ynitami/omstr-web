mod support;

use omstr_ocad::OcadFile;
use omstr_path::Rect;
use omstr_symbolize::raster_frame::RasterFrame;
use omstr_symbolize::symbolizer::Symbolizer;
use support::fixture::OcadFixture;
use support::maps::fixture_bytes;
use support::rng::SplitMix64;

fn truncations(seed: &[u8], count: usize, rng: &mut SplitMix64) -> Vec<Vec<u8>> {
    (0..count).map(|_| seed[..rng.below(seed.len())].to_vec()).collect()
}

fn mutation(seed: &[u8], rng: &mut SplitMix64) -> Vec<u8> {
    let mut bytes = seed.to_vec();
    let edits = rng.in_closed(1, 16);
    for _ in 0..edits {
        let offset = rng.below(bytes.len());
        match rng.below(4) {
            0 => bytes[offset] = rng.byte(),
            1 => bytes[offset] ^= 1u8 << rng.below(8),
            _ => {
                let aligned = offset & !3;
                if aligned + 4 > bytes.len() {
                    continue;
                }
                let extremes = [
                    0,
                    0xFFFF_FFFF,
                    0x7FFF_FFFF,
                    0x8000_0000,
                    bytes.len() as u32,
                    aligned as u32,
                    rng.u32_through(bytes.len() as u32),
                ];
                let v: u32 = extremes[rng.below(extremes.len())];
                bytes[aligned..aligned + 4].copy_from_slice(&v.to_le_bytes());
            }
        }
    }
    if rng.below(4) == 0 {
        let length = rng.below(bytes.len());
        bytes.truncate(length);
    }
    bytes
}

fn symbolize_triangulate_and_draw(file: &OcadFile) {
    let scene = Symbolizer::scene(file);
    let mesh = scene.triangulate();
    assert_eq!(mesh.layers.len(), file.colors.len());
    assert!(mesh.vertices.iter().all(|v| v.is_finite()));
    let region = Rect::new(scene.extent.min_x(), scene.extent.min_y(), scene.extent.width.min(200.0), scene.extent.height.min(200.0));
    let svg = scene.svg(&RasterFrame::new(region, 1.0), |_| true);
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
}

#[test]
fn mutated_synthetic_maps_that_still_parse_symbolize_triangulate_and_draw_without_panicking() {
    let mut parsed = 0;
    for (i, seed) in ["ocad/synthetic-without-text.ocd", "ocad-read/fixture-rich-symbols.ocd", "render-check/translucent-overlap.ocd"].iter().enumerate() {
        let seed = fixture_bytes(seed);
        let mut rng = SplitMix64::new(0x5EED_u64.wrapping_add(i as u64));
        for _ in 0..60 {
            if let Ok(file) = OcadFile::parse(&mutation(&seed, &mut rng)) {
                symbolize_triangulate_and_draw(&file);
                parsed += 1;
            }
        }
    }
    assert!(parsed > 0);
}

#[test]
fn every_parsed_input_of_the_ocad_fuzz_corpus_symbolizes_triangulates_and_draws_without_panicking() {
    let seed = OcadFixture::build_default();
    let mut rng = SplitMix64::new(0xC0FFEE);
    let mut corpus = truncations(&seed, 2500, &mut rng);
    corpus.extend((0..2500).map(|_| mutation(&seed, &mut rng)));

    let parsed: Vec<OcadFile> = corpus.iter().filter_map(|bytes| OcadFile::parse(bytes).ok()).collect();
    for file in &parsed {
        symbolize_triangulate_and_draw(file);
    }

    assert_eq!(corpus.len(), 5000);
    assert!(!parsed.is_empty() && parsed.len() < corpus.len());
}
