use omstr_export::notice_tag_placement::NoticeTagPlacement;
use omstr_path::Rect;

const WINDOW: Rect = Rect { x: 100.0, y: 100.0, width: 80.0, height: 80.0 };
const WIDTH: f64 = 60.0;
const HEIGHT: f64 = 16.0;

fn inset(rect: Rect, dx: f64, dy: f64) -> Rect {
    Rect::new(rect.x + dx, rect.y + dy, rect.width - 2.0 * dx, rect.height - 2.0 * dy)
}

#[test]
fn the_tag_goes_right_top_then_left_top_then_below() {
    let right_top = NoticeTagPlacement::RightTop.rect(&WINDOW, WIDTH, HEIGHT);
    let left_top = NoticeTagPlacement::LeftTop.rect(&WINDOW, WIDTH, HEIGHT);
    let rows: [(&str, Vec<Rect>, NoticeTagPlacement); 6] = [
        ("nothing in the way", vec![], NoticeTagPlacement::RightTop),
        ("the title on the right", vec![inset(right_top, 10.0, 2.0)], NoticeTagPlacement::LeftTop),
        ("a badge on each side", vec![inset(right_top, 20.0, 4.0), inset(left_top, 20.0, 4.0)], NoticeTagPlacement::Below),
        ("every side taken", vec![inset(WINDOW, -200.0, -200.0)], NoticeTagPlacement::Below),
        ("an obstacle far away", vec![Rect::new(500.0, 500.0, 30.0, 30.0)], NoticeTagPlacement::RightTop),
        ("an obstacle touching only the left", vec![left_top], NoticeTagPlacement::RightTop),
    ];
    for (name, obstacles, expected) in rows {
        assert_eq!(NoticeTagPlacement::choose(&WINDOW, WIDTH, HEIGHT, &obstacles), expected, "{name}");
    }
}

#[test]
fn each_placement_keeps_the_gap_from_the_window() {
    let gap = NoticeTagPlacement::GAP;
    assert_eq!(gap, 4.0);
    assert_eq!(NoticeTagPlacement::RightTop.rect(&WINDOW, WIDTH, HEIGHT), Rect::new(180.0 + gap, 164.0, 60.0, 16.0));
    assert_eq!(NoticeTagPlacement::LeftTop.rect(&WINDOW, WIDTH, HEIGHT), Rect::new(100.0 - gap - 60.0, 164.0, 60.0, 16.0));
    assert_eq!(NoticeTagPlacement::Below.rect(&WINDOW, WIDTH, HEIGHT), Rect::new(110.0, 100.0 - gap - 16.0, 60.0, 16.0));
}

#[test]
fn an_obstacle_that_only_touches_the_right_top_tag_leaves_it_there() {
    let right_top = NoticeTagPlacement::RightTop.rect(&WINDOW, WIDTH, HEIGHT);
    let touching_above = Rect::new(right_top.x, right_top.max_y(), 10.0, 10.0);
    let touching_right = Rect::new(right_top.max_x(), right_top.y, 10.0, 10.0);
    assert_eq!(NoticeTagPlacement::choose(&WINDOW, WIDTH, HEIGHT, &[touching_above, touching_right]), NoticeTagPlacement::RightTop);
    let overlapping = Rect::new(right_top.max_x() - 0.001, right_top.y, 10.0, 10.0);
    assert_eq!(NoticeTagPlacement::choose(&WINDOW, WIDTH, HEIGHT, &[overlapping]), NoticeTagPlacement::LeftTop);
}
