//! ANSI painting helper.

use crate::theme;

/// Wrap `text` in an ANSI color when `color` is enabled and `key` maps to a
/// known palette entry.
pub fn paint(text: &str, key: Option<&str>, color: bool) -> String {
    if color {
        if let Some(code) = key.and_then(theme::color_code) {
            return format!("\x1b[{}m{}{}", code, text, theme::RESET);
        }
    }
    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paints_only_when_enabled_and_known() {
        assert_eq!(paint("x", Some("dir"), false), "x");
        assert_eq!(paint("x", None, true), "x");
        assert_eq!(paint("x", Some("unknown"), true), "x");
        assert_eq!(paint("x", Some("dir"), true), "\x1b[34;1mx\x1b[0m");
    }
}
