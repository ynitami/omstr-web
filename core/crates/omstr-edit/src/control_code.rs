use omstr_model::event::{ControlID, Event};
use omstr_model::text::is_whitespace_or_newline;
use unicode_normalization::UnicodeNormalization;

use crate::event_editing::EditError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CodeRefusal {
    Empty,
    UsedBy(String),
}

impl CodeRefusal {
    pub fn reason(&self) -> String {
        match self {
            CodeRefusal::Empty => "コードを空にはできません".to_string(),
            CodeRefusal::UsedBy(code) => format!("コード {code} はほかのコントロールで使っています"),
        }
    }
}

pub fn normalized_code(text: &str) -> String {
    text.trim_matches(is_whitespace_or_newline).to_string()
}

fn canonical(text: &str) -> String {
    text.nfc().collect()
}

pub fn code_refusal(event: &Event, text: &str, control: &ControlID) -> Option<CodeRefusal> {
    let code = normalized_code(text);
    if code.is_empty() {
        return Some(CodeRefusal::Empty);
    }
    let wanted = canonical(&code);
    if event.controls.iter().any(|other| &other.id != control && canonical(&other.code) == wanted) {
        return Some(CodeRefusal::UsedBy(code));
    }
    None
}

pub fn set_code(event: &mut Event, text: &str, control: &ControlID) -> Result<(), EditError> {
    let index = event.controls.iter().position(|found| &found.id == control).ok_or(EditError::NoSuchControl)?;
    if let Some(refusal) = code_refusal(event, text, control) {
        return Err(EditError::RefusedCode(refusal));
    }
    event.controls[index].code = normalized_code(text);
    Ok(())
}
