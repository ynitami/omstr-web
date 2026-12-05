use omstr_model::event::{PurpleBlend, Underlay, UnderlayID, UnderlayKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PurpleMode {
    Insert { split: i64 },
    MultiplyOnTop,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnderlayLayerOrder {
    pub mode: PurpleMode,
    pub ids: Vec<UnderlayID>,
}

fn supports_purple_insertion(underlay: &Underlay) -> bool {
    underlay.kind == UnderlayKind::Ocad
}

pub fn purple_mode<'a>(underlays: impl IntoIterator<Item = &'a Underlay>) -> PurpleMode {
    underlays
        .into_iter()
        .find(|u| supports_purple_insertion(u) && u.purple_blend == PurpleBlend::Insert)
        .map_or(PurpleMode::MultiplyOnTop, |u| PurpleMode::Insert { split: u.lower_purple_position.unwrap_or(0) })
}

pub fn underlay_layer_order(underlays: &[Underlay], registering: Option<&UnderlayID>) -> UnderlayLayerOrder {
    let base: Vec<&Underlay> = underlays.iter().filter(|u| Some(&u.id) != registering).collect();
    let mode = purple_mode(base.iter().copied());
    let ids = match mode {
        PurpleMode::Insert { .. } => {
            let (inserted, others): (Vec<&Underlay>, Vec<&Underlay>) = base.iter().partition(|u| supports_purple_insertion(u));
            others.into_iter().chain(inserted).map(|u| u.id.clone()).collect()
        }
        PurpleMode::MultiplyOnTop => base.iter().map(|u| u.id.clone()).collect(),
    };
    UnderlayLayerOrder { mode, ids }
}
