//! Color palette and Nerd Font icon tables.

pub const RESET: &str = "\x1b[0m";

pub const ICON_FILE: &str = "\u{f15b}";
pub const ICON_DIR: &str = "\u{f07b}";
pub const ICON_LINK: &str = "\u{f0c1}";

/// ANSI SGR codes indexed by semantic color key.
pub fn color_code(key: &str) -> Option<&'static str> {
    match key {
        "dir" => Some("34;1"),
        "exec" => Some("32;1"),
        "link" => Some("36"),
        "archive" => Some("31"),
        "image" => Some("35"),
        "code" => Some("33"),
        "config" => Some("33"),
        "media" => Some("35"),
        "hidden" => Some("2"),
        "dev" => Some("33;1"),
        "tree" => Some("38;5;245"),
        _ => None,
    }
}

/// Extension table: (icon, color key).
pub fn ext_icon(ext: &str) -> Option<(&'static str, Option<&'static str>)> {
    let entry = match ext {
        "md" => ("\u{f48a}", Some("code")),
        "txt" => ("\u{f15c}", None),
        "py" | "sh" | "rs" | "go" | "c" | "h" | "cpp" | "java" | "js" | "ts" => {
            let icon = if ext == "sh" { "\u{f120}" } else { "\u{f121}" };
            (icon, Some("code"))
        }
        "json" | "toml" | "yaml" | "yml" | "ini" | "conf" => ("\u{f013}", Some("config")),
        "lock" => ("\u{f023}", Some("config")),
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" => ("\u{f1c5}", Some("image")),
        "mp3" | "flac" => ("\u{f1c7}", Some("media")),
        "mp4" | "mkv" => ("\u{f1c8}", Some("media")),
        "zip" | "gz" | "xz" | "zst" | "tar" | "7z" => ("\u{f1c6}", Some("archive")),
        "pdf" => ("\u{f1c1}", Some("archive")),
        _ => return None,
    };
    Some(entry)
}

/// Name table: (icon, color key).
pub fn name_icon(name: &str) -> Option<(&'static str, Option<&'static str>)> {
    match name {
        ".git" | "Makefile" | "Dockerfile" | "PKGBUILD" => Some(("\u{f013}", Some("config"))),
        ".bashrc" | ".zshrc" => Some(("\u{f120}", Some("config"))),
        _ => None,
    }
}

/// Extract the lowercased extension after the final dot, if any.
pub fn extension(name: &str) -> Option<String> {
    name.rsplit_once('.').map(|(_, ext)| ext.to_lowercase())
}
