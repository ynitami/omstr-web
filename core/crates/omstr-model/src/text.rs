pub(crate) fn is_whitespace_without_newlines(c: char) -> bool {
    matches!(
        c,
        '\t' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200B}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

pub(crate) fn trimming_whitespaces(text: &str) -> &str {
    text.trim_matches(is_whitespace_without_newlines)
}

pub(crate) fn lowercased(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

pub(crate) fn is_whitespace_or_newline(c: char) -> bool {
    c.is_whitespace() || is_whitespace_without_newlines(c)
}
