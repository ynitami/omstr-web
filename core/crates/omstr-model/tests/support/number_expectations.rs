#![allow(dead_code, reason = "テストの束ごとに使う関数が違う共有のテスト部品")]

pub const NUMBER_MARGIN: f64 = 0.005;
pub const SYMMETRIC_MARGIN: f64 = 0.005;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpectedDifference {
    pub character: char,
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub top: f64,
    pub hausdorff: f64,
    pub symmetric: f64,
    pub area: f64,
}

pub const EXPECTED_NUMBER_DIFFERENCES: &[ExpectedDifference] = &[
    ExpectedDifference { character: '0', left: 0.003338, right: 0.012016, bottom: 0.003338, top: 0.028037, hausdorff: 0.028541, symmetric: 0.140936, area: 0.266784 },
    ExpectedDifference { character: '1', left: 0.044726, right: 0.184246, bottom: 0.0, top: 0.042056, hausdorff: 0.285047, symmetric: 1.039387, area: 0.147859 },
    ExpectedDifference { character: '2', left: 0.028705, right: 0.003338, bottom: 0.0, top: 0.028037, hausdorff: 0.028109, symmetric: 0.19816, area: 0.251008 },
    ExpectedDifference { character: '3', left: 0.00534, right: 0.002003, bottom: 0.004005, top: 0.028037, hausdorff: 0.051834, symmetric: 0.339152, area: 0.239951 },
    ExpectedDifference { character: '4', left: 0.014019, right: 0.026035, bottom: 0.0, top: 0.038051, hausdorff: 0.049173, symmetric: 0.461162, area: 0.238955 },
    ExpectedDifference { character: '5', left: 0.002003, right: 0.00267, bottom: 0.003338, top: 0.0247, hausdorff: 0.053446, symmetric: 0.332283, area: 0.265976 },
    ExpectedDifference { character: '6', left: 0.018024, right: 0.00267, bottom: 0.003338, top: 0.028037, hausdorff: 0.029258, symmetric: 0.239888, area: 0.292636 },
    ExpectedDifference { character: '7', left: 0.00534, right: 0.006676, bottom: 0.0, top: 0.025367, hausdorff: 0.044806, symmetric: 0.477753, area: 0.183721 },
    ExpectedDifference { character: '8', left: 0.004005, right: 0.000668, bottom: 0.003338, top: 0.028037, hausdorff: 0.041673, symmetric: 0.256518, area: 0.29972 },
    ExpectedDifference { character: '9', left: 0.007343, right: 0.004673, bottom: 0.003338, top: 0.028037, hausdorff: 0.044039, symmetric: 0.179728, area: 0.290239 },
    ExpectedDifference { character: '/', left: 0.0, right: 0.0, bottom: 0.003338, top: 0.004673, hausdorff: 0.010102, symmetric: 0.114249, area: 0.097623 },
    ExpectedDifference { character: 'A', left: 0.004673, right: 0.004673, bottom: 0.0, top: 0.038051, hausdorff: 0.040109, symmetric: 0.194854, area: 0.287898 },
    ExpectedDifference { character: 'a', left: 0.008678, right: 0.058077, bottom: 0.00267, top: 0.010681, hausdorff: 0.08444, symmetric: 0.247749, area: 0.246357 },
    ExpectedDifference { character: 'S', left: 0.000668, right: 0.008678, bottom: 0.003338, top: 0.040721, hausdorff: 0.086936, symmetric: 0.282263, area: 0.31937 },
    ExpectedDifference { character: '-', left: 0.017356, right: 0.018024, bottom: 0.016021, top: 0.002003, hausdorff: 0.024115, symmetric: 0.230715, area: 0.044605 },
    ExpectedDifference { character: '.', left: 0.000668, right: 0.006008, bottom: 0.0, top: 0.009346, hausdorff: 0.009346, symmetric: 0.113742, area: 0.018728 },
    ExpectedDifference { character: ' ', left: 0.0, right: 0.0, bottom: 0.0, top: 0.0, hausdorff: 0.0, symmetric: 0.0, area: 0.0 },
];

pub fn expected_for(character: char) -> ExpectedDifference {
    *EXPECTED_NUMBER_DIFFERENCES
        .iter()
        .find(|expected| expected.character == character)
        .unwrap_or_else(|| panic!("no expected number difference for {character:?}"))
}

pub fn expected_for_text(text: &str) -> ExpectedDifference {
    let inked: Vec<ExpectedDifference> = text.chars().map(expected_for).filter(|expected| expected.area > 0.0).collect();
    let (Some(first), Some(last)) = (inked.first(), inked.last()) else {
        return ExpectedDifference { character: ' ', left: 0.0, right: 0.0, bottom: 0.0, top: 0.0, hausdorff: 0.0, symmetric: 0.0, area: 0.0 };
    };
    let area: f64 = inked.iter().map(|expected| expected.area).sum();
    ExpectedDifference {
        character: first.character,
        left: first.left,
        right: last.right,
        bottom: inked.iter().map(|expected| expected.bottom).fold(0.0, f64::max),
        top: inked.iter().map(|expected| expected.top).fold(0.0, f64::max),
        hausdorff: inked.iter().map(|expected| expected.hausdorff).fold(0.0, f64::max),
        symmetric: inked.iter().map(|expected| expected.symmetric * expected.area).sum::<f64>() / area,
        area,
    }
}

pub fn box_limits(text: &str, digit_height: f64) -> [f64; 4] {
    let expected = expected_for_text(text);
    [expected.left, expected.bottom, expected.right, expected.top].map(|side| (side + NUMBER_MARGIN) * digit_height)
}
