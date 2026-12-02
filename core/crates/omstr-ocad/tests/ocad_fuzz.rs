mod support;

use std::collections::HashMap;

use omstr_ocad::OcadFile;
use support::fixture::OcadFixture;
use support::rng::SplitMix64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum FuzzOutcome {
    Parsed,
    Rejected,
}

fn outcome(bytes: &[u8]) -> FuzzOutcome {
    match OcadFile::parse(bytes) {
        Ok(file) => {
            let _ = OcadFile::extent(file.visible_objects());
            let _ = file.symbols_by_number();
            FuzzOutcome::Parsed
        }
        Err(_) => FuzzOutcome::Rejected,
    }
}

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

fn run(seed: &[u8], iterations: usize, rng_seed: u64) -> HashMap<FuzzOutcome, usize> {
    let mut rng = SplitMix64::new(rng_seed);
    let mut tally = HashMap::new();
    for bytes in truncations(seed, iterations / 2, &mut rng) {
        *tally.entry(outcome(&bytes)).or_insert(0) += 1;
    }
    for _ in 0..(iterations - iterations / 2) {
        let bytes = mutation(seed, &mut rng);
        *tally.entry(outcome(&bytes)).or_insert(0) += 1;
    }
    tally
}

#[test]
fn every_prefix_of_a_synthetic_file_is_read_or_rejected_without_crashing() {
    let seed = OcadFixture::build_default();

    let rejected = (0..seed.len()).filter(|&length| outcome(&seed[..length]) == FuzzOutcome::Rejected).count();

    assert!(rejected > 0);
}

#[test]
fn thousands_of_random_truncations_and_mutations_of_a_synthetic_file_never_crash() {
    let tally = run(&OcadFixture::build_default(), 5000, 0xC0FFEE);

    assert_eq!(tally.values().sum::<usize>(), 5000);
    assert!(tally.get(&FuzzOutcome::Rejected).copied().unwrap_or(0) > 0);
    assert!(tally.get(&FuzzOutcome::Parsed).copied().unwrap_or(0) > 0);
}

#[test]
#[ignore = "needs OCAD_FUZZ_FILES with real maps"]
fn random_truncations_and_mutations_of_real_files_never_crash() {
    let Ok(paths) = std::env::var("OCAD_FUZZ_FILES") else {
        return;
    };
    let iterations = std::env::var("OCAD_FUZZ_ITERATIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000);
    for (i, path) in paths.split(':').enumerate() {
        let seed = std::fs::read(path).expect("readable map");
        let tally = run(&seed, iterations, 0xBEEFu64.wrapping_add(i as u64));
        println!(
            "fuzz file {}: {iterations} runs, parsed {}, rejected {}",
            i + 1,
            tally.get(&FuzzOutcome::Parsed).copied().unwrap_or(0),
            tally.get(&FuzzOutcome::Rejected).copied().unwrap_or(0)
        );
        assert_eq!(tally.values().sum::<usize>(), iterations);
    }
}
