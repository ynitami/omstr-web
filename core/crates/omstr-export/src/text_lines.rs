use omstr_edit::swift_text::is_newline;

pub fn text_lines(text: &str) -> Vec<&str> {
    text.split(is_newline).collect()
}
