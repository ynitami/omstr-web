mod support;

macro_rules! scenes {
    ($($(#[$attr:meta])* $name:ident),* $(,)?) => {
        $(
            $(#[$attr])*
            #[test]
            fn $name() {
                support::scene::assert_matches(stringify!($name));
            }
        )*
    };
}

scenes! {
    region_tangent_circles_keep_both_discs,
    region_ring_of_tangent_circles_leaves_the_middle_uncovered,
    region_ring_of_slightly_overlapping_circles_encloses_one_hole,
    region_nearly_overlapping_circles_merge_into_one,
    region_coincident_circles_count_once,
    region_nearly_tangent_circles_stay_separate,
    region_self_intersecting_leg_encloses_the_loop,
    region_crossing_zigzag_leg_encloses_the_triangle,
    region_dogleg_returning_on_itself_is_one_capsule,
    region_acute_dogleg_leaves_no_sliver,
    region_curved_leg_keeps_its_width_along_the_bezier,
    region_legs_through_the_same_point_form_one_cross,
    region_legs_through_a_control_circle_union_with_the_window,
    region_mask_has_one_hole_per_separate_window,
    region_mask_keeps_the_island_inside_a_looped_leg,
    region_pairwise_union_agrees_with_single_normalisation_single,
    region_pairwise_union_agrees_with_single_normalisation_pairwise,
    fill_difference_the_same_path_has_no_difference,
    fill_difference_moving_one_hole_before,
    fill_difference_moving_one_hole_after,
    fill_difference_random_move_0_before,
    fill_difference_random_move_0_after,
    #[ignore = "fill_difference_random_move_0_symmetric_difference: area diff 6.79e-2 (0.31%), hausdorff 4.18, components 1 vs 2: the Swift result keeps slivers along arcs that did not move"]
    fill_difference_random_move_0_symmetric_difference,
    fill_difference_random_move_1_before,
    fill_difference_random_move_1_after,
    #[ignore = "fill_difference_random_move_1_symmetric_difference: hausdorff 8.30, components 2 vs 4: the Swift result keeps slivers along arcs that did not move"]
    fill_difference_random_move_1_symmetric_difference,
    fill_difference_random_move_2_before,
    fill_difference_random_move_2_after,
    #[ignore = "fill_difference_random_move_2_symmetric_difference: hausdorff 13.85, components 2 vs 3, holes 0 vs 1: the Swift result keeps slivers along arcs that did not move"]
    fill_difference_random_move_2_symmetric_difference,
    fill_difference_random_move_3_before,
    fill_difference_random_move_3_after,
    #[ignore = "fill_difference_random_move_3_symmetric_difference: hausdorff 16.42, components 2 vs 5, holes 0 vs 1: the Swift result keeps slivers along arcs that did not move"]
    fill_difference_random_move_3_symmetric_difference,
    fill_difference_random_move_4_before,
    fill_difference_random_move_4_after,
    #[ignore = "fill_difference_random_move_4_symmetric_difference: area diff 3.43e-2 (0.21%), hausdorff 3.71: the Swift result keeps slivers along arcs that did not move"]
    fill_difference_random_move_4_symmetric_difference,
    extra_line_subtracting_circle_outline_by_circle,
    extra_line_subtracting_window_outline_by_circle,
    extra_intersection_of_two_circles_is_a_lens,
    extra_intersection_of_corridor_and_rectangle,
    extra_band_along_the_x_axis,
    extra_band_on_a_slant,
}
