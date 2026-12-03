mod support;

use omstr_model::event::{ControlID, Event};
use omstr_model::georeferencing::{GeoreferencePoint, GeoreferencePointID};
use omstr_model::primitives::MapPoint;
use support::*;

fn event_shifting_latitude_by(shift: f64) -> Event {
    let mut event = current_sample();
    let automatic = event.automatic_georeferencer().unwrap();
    event.georeferencing.manual_points = [MapPoint::new(0.0, 0.0), MapPoint::new(300.0, 0.0), MapPoint::new(150.0, -200.0)]
        .into_iter()
        .enumerate()
        .map(|(index, map)| {
            let g = automatic.geographic(map.point());
            GeoreferencePoint {
                id: GeoreferencePointID::new(format!("point-{index}")),
                map,
                latitude: g.latitude + shift,
                longitude: g.longitude,
            }
        })
        .collect();
    event
}

#[test]
fn manual_points_taken_from_the_automatic_positions_agree_on_every_control() {
    let comparison = event_shifting_latitude_by(0.0).compare_automatic_with_manual().unwrap();
    let controls: Vec<ControlID> = comparison.differences.iter().map(|(control, _)| control.clone()).collect();
    let expected: Vec<ControlID> = current_sample().controls.iter().map(|control| control.id.clone()).collect();
    assert_eq!(controls, expected);
    assert!(comparison.maximum_metres() < 0.01);
}

#[test]
fn a_shifted_manual_registration_shows_as_the_same_distance_on_every_control() {
    let comparison = event_shifting_latitude_by(0.0001).compare_automatic_with_manual().unwrap();
    for (control, metres) in &comparison.differences {
        assert!((metres - 11.14).abs() <= 0.05, "{control:?}: {metres}");
    }
    assert!((comparison.root_mean_square_metres() - comparison.maximum_metres()).abs() <= 0.05);
}

#[test]
fn comparing_needs_both_registrations() {
    let mut event = current_sample();
    event.georeferencing.manual_points.clear();
    assert!(event.compare_automatic_with_manual().is_err());
}
