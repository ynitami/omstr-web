use std::path::PathBuf;

use omstr_model::symbology::DescriptionSymbolCatalog;
use omstr_path::{LineCap, LineJoin, Path, PathElement, Point};
use omstr_pdf::description::{description_symbol_marks, DescriptionMark, DescriptionSymbolSheet, DescriptionTableMetrics};
use serde_json::{json, Value};

const CELL: f64 = DescriptionTableMetrics::DEFAULT_CELL_MILLIMETRES;

fn elements(path: &Path) -> Value {
    let point = |point: &Point| json!([point.x, point.y]);
    path.elements()
        .iter()
        .map(|element| match element {
            PathElement::MoveTo(to) => json!({ "op": "M", "points": [point(to)] }),
            PathElement::LineTo(to) => json!({ "op": "L", "points": [point(to)] }),
            PathElement::QuadTo(control, to) => json!({ "op": "Q", "points": [point(control), point(to)] }),
            PathElement::CubicTo(first, second, to) => json!({ "op": "C", "points": [point(first), point(second), point(to)] }),
            PathElement::Close => json!({ "op": "Z", "points": [] }),
        })
        .collect()
}

fn cap(cap: LineCap) -> &'static str {
    match cap {
        LineCap::Butt => "butt",
        LineCap::Round => "round",
        LineCap::Square => "square",
    }
}

fn join(join: LineJoin) -> &'static str {
    match join {
        LineJoin::Miter => "miter",
        LineJoin::Round => "round",
        LineJoin::Bevel => "bevel",
    }
}

fn mark(mark: &DescriptionMark) -> Value {
    match mark {
        DescriptionMark::Fill(path) => json!({ "fill": true, "elements": elements(path) }),
        DescriptionMark::Stroke { path, width, cap: line_cap, join: line_join } => {
            json!({ "fill": false, "elements": elements(path), "width": width, "cap": cap(*line_cap), "join": join(*line_join) })
        }
    }
}

fn painter_output() -> Value {
    let catalog = DescriptionSymbolCatalog::control_descriptions_2024();
    let symbols: Vec<Value> = catalog
        .symbols
        .iter()
        .map(|symbol| {
            json!({
                "id": symbol.id,
                "wide": symbol.is_instruction_wide(),
                "marks": description_symbol_marks(symbol, Point::new(0.0, 0.0), CELL).iter().map(mark).collect::<Vec<_>>(),
            })
        })
        .collect();
    let slots: Vec<Value> = DescriptionSymbolSheet::slots(catalog, DescriptionSymbolSheet::CELL)
        .iter()
        .map(|slot| json!({ "id": catalog.symbols[slot.symbol].id, "page": slot.page, "frame": [slot.frame.x, slot.frame.y, slot.frame.width, slot.frame.height] }))
        .collect();
    json!({
        "cell": CELL,
        "ids": catalog.symbols.iter().map(|symbol| symbol.id.clone()).collect::<Vec<_>>(),
        "symbols": symbols,
        "sheet": { "cell": DescriptionSymbolSheet::CELL, "paper": [DescriptionSymbolSheet::PAPER.0, DescriptionSymbolSheet::PAPER.1], "slots": slots },
    })
}

#[test]
fn the_painter_writes_every_catalog_symbol_for_the_screen_to_be_compared_with() {
    let output = painter_output();
    let ids = output["ids"].as_array().expect("ids");
    let symbols = output["symbols"].as_array().expect("symbols");
    assert_eq!(ids.len(), symbols.len());
    assert!(symbols.iter().all(|symbol| !symbol["marks"].as_array().expect("marks").is_empty()), "every symbol has marks");
    let Some(root) = std::env::var_os("OMSTR_TEST_OUT") else { return };
    let dir = PathBuf::from(root).join("description-symbols");
    std::fs::create_dir_all(&dir).expect("出力のフォルダを作る");
    std::fs::write(dir.join("painter.json"), serde_json::to_string(&output).expect("JSON にする")).expect("書く");
}
