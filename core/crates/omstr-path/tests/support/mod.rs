#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

pub mod circle_holes;
pub mod hausdorff;
pub mod json;
pub mod measure;
pub mod oracle;
pub mod rng;
pub mod scene;

use omstr_path::Point;

pub fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

pub fn assert_close(actual: f64, expected: f64, accuracy: f64) {
    assert!((actual - expected).abs() <= accuracy, "{actual} is not within {accuracy} of {expected}");
}
