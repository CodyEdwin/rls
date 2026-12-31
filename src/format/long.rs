//! Long-listing renderer.

use std::io::{self, Write};

use crate::entry::Entry;
use crate::format::{human, name, permissions};
use crate::passwd;
use crate::sys;

/// Format one aligned long-listing line, optionally prefixed (used by tree).
/// Returns `None` when entry metadata is unavailable.
pub fn format_line(entry: &Entry, icons: bool, color: bool, name_prefix: &str) -> Option<String> {
    let mode = entry.mode()?;
    let mode_str = permissions::filemode(mode);
    let user = passwd::user_name(entry.uid())
        .map(str::to_string)
        .unwrap_or_else(|| entry.uid().to_string());
    let group = passwd::group_name(entry.gid())
        .map(str::to_string)
        .unwrap_or_else(|| entry.gid().to_string());
    let size = if mode & 0o170000 == 0o040000 {
        "-".to_string()
    } else {
        human::human(entry.size())
    };
    let when = sys::format_mtime(entry.mtime());
    let display = name::visible_name(entry, icons, color);
    Some(format!(
        "{} {:3} {:<8} {:<8} {:>6} {} {}{}",
        mode_str,
        entry.nlink(),
        user,
        group,
        size,
        when,
        name_prefix,
        display
    ))
}

/// Print the `total` line and one line per entry.
pub fn render<W: Write>(items: &[Entry], icons: bool, color: bool, out: &mut W) -> io::Result<()> {
    let total: u64 = items.iter().map(|e| e.blocks()).sum();
    writeln!(out, "total {}", total / 2)?;

    for entry in items {
        if let Some(line) = format_line(entry, icons, color, "") {
            writeln!(out, "{}", line)?;
        }
    }
    Ok(())
}
