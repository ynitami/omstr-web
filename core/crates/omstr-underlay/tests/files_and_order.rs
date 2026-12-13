use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};
use omstr_model::primitives::MapRect;
use omstr_underlay::layer_order::{underlay_layer_order, PurpleMode};
use omstr_underlay::status::UnderlayLoadOutcome;
use omstr_underlay::{kind_of, native_bounds, relative_path, same_extent, FileChange, NativeSize, UnderlayFileState, UnderlayLoadError, UnderlayStatus};

fn underlay(id: &str, kind: UnderlayKind, blend: PurpleBlend) -> Underlay {
    let mut underlay = Underlay::new(UnderlayID::new(id), kind, format!("{id}.file"));
    underlay.purple_blend = blend;
    underlay
}

#[test]
fn the_kind_follows_the_extension_whatever_its_case() {
    assert_eq!(kind_of("/maps/area.OCD"), Some(UnderlayKind::Ocad));
    assert_eq!(kind_of("area.pdf"), Some(UnderlayKind::Pdf));
    for name in ["a.png", "a.JPG", "a.jpeg", "a.Tif", "a.TIFF"] {
        assert_eq!(kind_of(name), Some(UnderlayKind::Image), "{name}");
    }
    for name in ["a.gif", "a.omstr", "png", "/maps/.png", "a"] {
        assert_eq!(kind_of(name), None, "{name}");
    }
}

#[test]
fn the_stored_path_climbs_out_of_the_project_folder_and_is_absolute_when_only_the_root_is_shared() {
    assert_eq!(relative_path("/Users/me/maps/area.png", "/Users/me/events"), "../maps/area.png");
    assert_eq!(relative_path("/Users/me/events/maps/area.png", "/Users/me/events"), "maps/area.png");
    assert_eq!(relative_path("/Users/me/events/./maps/../area.png", "/Users/me/events/"), "area.png");
    assert_eq!(relative_path("/Volumes/card/area.png", "/Users/me/events"), "/Volumes/card/area.png");
}

#[test]
fn an_extent_within_a_hundredth_of_a_millimetre_is_the_same_and_no_stored_extent_always_is() {
    let stored = MapRect::new(0.0, -76.2, 101.6, 0.0);
    assert!(same_extent(Some(stored), MapRect::new(0.009, -76.195, 101.595, 0.0)));
    assert!(!same_extent(Some(stored), MapRect::new(0.0, -76.2, 101.62, 0.0)));
    assert!(same_extent(None, MapRect::new(5.0, 5.0, 6.0, 6.0)));
}

#[test]
fn an_image_placed_without_a_resolution_is_three_hundred_dpi_and_a_wider_file_changes_the_extent() {
    let width = |pixels: u32| native_bounds(NativeSize::Image { width: pixels, height: 900 }, None).width();
    assert!((width(1200) - 1200.0 / (300.0 / 25.4)).abs() < 1e-9);
    assert!((width(1400) - 1400.0 / (300.0 / 25.4)).abs() < 0.001);
}

fn loaded(underlay: &Underlay, bounds: MapRect, hash: &str) -> UnderlayLoadOutcome {
    UnderlayStatus::after_load(underlay, &UnderlayFileState::Read { native_bounds: bounds, hash: hash.to_string() })
}

#[test]
fn loading_decides_the_status_from_the_stored_extent_and_hash() {
    let bounds = native_bounds(NativeSize::Image { width: 1200, height: 900 }, None);
    let mut placed = underlay("reference", UnderlayKind::Image, PurpleBlend::Multiply);
    placed.extent = Some(bounds);
    placed.content_hash = Some("sha256:first".into());

    assert_eq!(loaded(&placed, bounds, "sha256:first"), UnderlayLoadOutcome { status: UnderlayStatus::Loaded, stored_extent: None });
    assert_eq!(loaded(&placed, bounds, "sha256:second").status, UnderlayStatus::Loaded);

    let wider = native_bounds(NativeSize::Image { width: 1400, height: 900 }, None);
    assert_eq!(loaded(&placed, wider, "sha256:second"), UnderlayLoadOutcome { status: UnderlayStatus::ChangedExtent, stored_extent: None });

    let mut recalculated = placed.clone();
    recalculated.extent = Some(MapRect::new(bounds.min_x - 200.0, bounds.min_y, bounds.max_x, bounds.max_y + 150.0));
    assert_eq!(
        loaded(&recalculated, bounds, "sha256:first"),
        UnderlayLoadOutcome { status: UnderlayStatus::Loaded, stored_extent: Some(bounds) }
    );

    assert_eq!(UnderlayStatus::after_load(&placed, &UnderlayFileState::Missing).status, UnderlayStatus::Missing("reference.file".into()));
    assert!(matches!(
        UnderlayStatus::after_load(&placed, &UnderlayFileState::Failed(UnderlayLoadError::NoPage(2))).status,
        UnderlayStatus::Unreadable(_)
    ));
}

#[test]
fn a_changed_file_is_read_again_only_when_its_hash_differs() {
    assert!(UnderlayStatus::needs_reload("sha256:first", Some("sha256:second")));
    assert!(!UnderlayStatus::needs_reload("sha256:first", Some("sha256:first")));
    assert!(!UnderlayStatus::needs_reload("sha256:first", None));
}

#[test]
fn raster_underlays_always_take_the_purple_by_multiplying() {
    let hundred_dpi = native_bounds(NativeSize::Image { width: 394, height: 394 }, Some(100.0 / 25.4));
    assert!((hundred_dpi.width() - 100.0).abs() < 0.5);
    let image = underlay("image", UnderlayKind::Image, PurpleBlend::Insert);
    let ocad = underlay("ocad", UnderlayKind::Ocad, PurpleBlend::Multiply);
    let order = underlay_layer_order(std::slice::from_ref(&image), None);
    assert_eq!(order.mode, PurpleMode::MultiplyOnTop);
    let order = underlay_layer_order(&[ocad.clone(), image.clone()], None);
    assert_eq!(order.mode, PurpleMode::MultiplyOnTop);
    assert_eq!(order.ids, vec![ocad.id.clone(), image.id.clone()]);
}

#[test]
fn inserting_purple_puts_the_ocad_underlays_above_the_others_and_splits_at_the_first_inserting_ocad() {
    let mut first = underlay("first", UnderlayKind::Ocad, PurpleBlend::Insert);
    first.lower_purple_position = Some(4);
    let pdf = underlay("pdf", UnderlayKind::Pdf, PurpleBlend::Multiply);
    let second = underlay("second", UnderlayKind::Ocad, PurpleBlend::Insert);
    let image = underlay("image", UnderlayKind::Image, PurpleBlend::Multiply);
    let order = underlay_layer_order(&[first.clone(), pdf.clone(), second.clone(), image.clone()], None);
    assert_eq!(order.mode, PurpleMode::Insert { split: 4 });
    assert_eq!(order.ids, vec![pdf.id, image.id, first.id, second.id]);
}

#[test]
fn the_underlay_being_registered_is_left_out_of_the_layers() {
    let ocad = underlay("ocad", UnderlayKind::Ocad, PurpleBlend::Insert);
    let image = underlay("image", UnderlayKind::Image, PurpleBlend::Multiply);
    let order = underlay_layer_order(&[ocad.clone(), image.clone()], Some(&ocad.id));
    assert_eq!(order, omstr_underlay::UnderlayLayerOrder { mode: PurpleMode::MultiplyOnTop, ids: vec![image.id] });
}

#[test]
fn a_file_read_with_another_hash_is_reloaded_or_asks_about_its_extent() {
    let mut placed = underlay("map", UnderlayKind::Ocad, PurpleBlend::Multiply);
    let extent = MapRect::new(0.0, 0.0, 100.0, 80.0);
    placed.content_hash = Some("sha256:stored".into());
    placed.extent = Some(extent);
    let read = |hash: &str, bounds: MapRect| UnderlayFileState::Read { native_bounds: bounds, hash: hash.into() };
    assert_eq!(UnderlayStatus::file_change(&placed, &read("sha256:stored", extent)), None);
    assert_eq!(UnderlayStatus::file_change(&placed, &read("sha256:new", extent)), Some(FileChange::Reloaded));
    let moved = MapRect::new(5.0, 0.0, 105.0, 80.0);
    assert_eq!(UnderlayStatus::file_change(&placed, &read("sha256:new", moved)), Some(FileChange::ChangedExtent));
    assert_eq!(UnderlayStatus::file_change(&placed, &UnderlayFileState::Missing), None);
    placed.content_hash = None;
    assert_eq!(UnderlayStatus::file_change(&placed, &read("sha256:new", moved)), None);
}
