//! Entry name rendering: icon + painted name + symlink target.

use std::fs;

use crate::entry::{kind_of, Entry};
use crate::format::color::paint;
use crate::theme;

/// Icon prefix (with trailing space) for an entry.
pub fn icon(entry: &Entry, icons: bool) -> String {
    if !icons {
        return String::new();
    }
    if entry.is_symlink {
        return format!("{} ", theme::ICON_LINK);
    }
    if entry.is_dir_no_follow {
        return format!("{} ", theme::ICON_DIR);
    }
    if let Some((icon, _)) = theme::name_icon(&entry.name) {
        return format!("{} ", icon);
    }
    if let Some(ext) = theme::extension(&entry.name) {
        if let Some((icon, _)) = theme::ext_icon(&ext) {
            return format!("{} ", icon);
        }
    }
    format!("{} ", theme::ICON_FILE)
}

/// Color key for an entry: file kind first, then name/extension tables.
pub fn color_key(entry: &Entry, kind: Option<&'static str>) -> Option<&'static str> {
    if kind.is_some() {
        return kind;
    }
    if let Some((_, key)) = theme::name_icon(&entry.name) {
        return key;
    }
    theme::extension(&entry.name)
        .and_then(|ext| theme::ext_icon(&ext))
        .and_then(|(_, key)| key)
}

/// Render the full visible name (icon, painted name, symlink arrow + target).
pub fn visible_name(entry: &Entry, icons: bool, color: bool) -> String {
    let mut kind = kind_of(entry);
    if entry.is_symlink {
        kind = Some("link");
    }
    let key = color_key(entry, kind);
    let mut painted = paint(&entry.name, key, color);
    if entry.is_symlink {
        if let Ok(target) = fs::read_link(&entry.path) {
            painted.push(' ');
            let arrow = format!("→ {}", target.to_string_lossy());
            painted.push_str(&paint(&arrow, Some("link"), color));
        }
    }
    format!("{}{}", icon(entry, icons), painted)
}
