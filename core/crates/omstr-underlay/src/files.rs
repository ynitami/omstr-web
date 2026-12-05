use omstr_model::event::UnderlayKind;
use omstr_model::primitives::MapRect;

pub const EXTENT_TOLERANCE: f64 = 0.01;

pub fn kind_of(path: &str) -> Option<UnderlayKind> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let (stem, extension) = name.rsplit_once('.')?;
    if stem.is_empty() {
        return None;
    }
    match extension.to_ascii_lowercase().as_str() {
        "ocd" => Some(UnderlayKind::Ocad),
        "pdf" => Some(UnderlayKind::Pdf),
        "png" | "jpg" | "jpeg" | "tif" | "tiff" => Some(UnderlayKind::Image),
        _ => None,
    }
}

fn standardized_components(path: &str) -> Vec<&str> {
    let mut components = vec!["/"];
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if components.len() > 1 {
                    components.pop();
                }
            }
            _ => components.push(part),
        }
    }
    components
}

fn standardized_path(components: &[&str]) -> String {
    format!("/{}", components[1..].join("/"))
}

pub fn relative_path(target: &str, directory: &str) -> String {
    let a = standardized_components(directory);
    let b = standardized_components(target);
    let common = a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count();
    if common <= 1 {
        return standardized_path(&b);
    }
    let ups = std::iter::repeat_n("..", a.len() - common);
    ups.chain(b[common..].iter().copied()).collect::<Vec<_>>().join("/")
}

pub fn same_extent(stored: Option<MapRect>, loaded: MapRect) -> bool {
    let Some(a) = stored else { return true };
    (a.min_x - loaded.min_x).abs() <= EXTENT_TOLERANCE
        && (a.min_y - loaded.min_y).abs() <= EXTENT_TOLERANCE
        && (a.max_x - loaded.max_x).abs() <= EXTENT_TOLERANCE
        && (a.max_y - loaded.max_y).abs() <= EXTENT_TOLERANCE
}
