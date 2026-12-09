use omstr_path::Rect;

use crate::core_graphics_rect::intersects;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTagPlacement {
    RightTop,
    LeftTop,
    Below,
}

impl NoticeTagPlacement {
    pub const GAP: f64 = 4.0;
    pub const TRIED_IN_ORDER: [NoticeTagPlacement; 2] = [NoticeTagPlacement::RightTop, NoticeTagPlacement::LeftTop];

    pub fn rect(self, window: &Rect, width: f64, height: f64) -> Rect {
        match self {
            NoticeTagPlacement::RightTop => Rect::new(window.max_x() + Self::GAP, window.max_y() - height, width, height),
            NoticeTagPlacement::LeftTop => Rect::new(window.min_x() - Self::GAP - width, window.max_y() - height, width, height),
            NoticeTagPlacement::Below => Rect::new(window.mid_x() - width / 2.0, window.min_y() - Self::GAP - height, width, height),
        }
    }

    pub fn choose(window: &Rect, width: f64, height: f64, obstacles: &[Rect]) -> NoticeTagPlacement {
        Self::TRIED_IN_ORDER
            .into_iter()
            .find(|placement| {
                let tag = placement.rect(window, width, height);
                !obstacles.iter().any(|obstacle| intersects(obstacle, &tag))
            })
            .unwrap_or(NoticeTagPlacement::Below)
    }
}
