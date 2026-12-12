#![cfg(feature = "ocad")]

use omstr_track::geo::{LocalFrame, Xy};
use omstr_track::ocad_map::{terrain_from_ocad, write_synthetic_map};
use omstr_track::synth;
use omstr_track::terrain::Vegetation;

#[test]
fn synthetic_map_round_trips_through_ocad() {
    let frame = LocalFrame::new(synth::ORIGIN);
    let bytes = write_synthetic_map(&frame, &synth::contours(), &[(Vegetation::Walk, synth::thicket())]).unwrap();
    let terrain = terrain_from_ocad(&bytes, &frame, 5.0).unwrap();
    assert_eq!(terrain.contour_count(), 2);
    assert_eq!(terrain.area_count(), 1);
    assert_eq!(terrain.vegetation_at(Xy::new(385.0, 120.0)), Vegetation::Walk);
    assert_eq!(terrain.vegetation_at(Xy::new(385.0, 200.0)), Vegetation::Forest);
    let across_the_hill = terrain.contour_crossings(synth::HILL.add(Xy::new(-150.0, 0.0)), synth::HILL.add(Xy::new(150.0, 0.0)));
    assert_eq!(across_the_hill, 4);
    let crossings_at = |x: f64| terrain.contour_crossings(synth::HILL.add(Xy::new(x, -40.0)), synth::HILL.add(Xy::new(x, 40.0)));
    assert_eq!(crossings_at(-98.0), 2, "just inside the 100m contour");
    assert_eq!(crossings_at(-102.0), 0, "just outside the 100m contour");
}
