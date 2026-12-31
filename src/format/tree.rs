//! lsd-style tree renderer: root node line, branches, depth limits,
//! directory-only, dereferenced traversal and optional long metadata.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::entry::Entry;
use crate::format::color::paint;
use crate::format::long;
use crate::format::name::visible_name;
use crate::fs;
use crate::options::Options;

/// Root node label: final component, or the path string itself when there is
/// no file name (`.`, `..`, `/`), mirroring lsd.
fn root_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

fn paint_prefix(raw: &str, color: bool) -> String {
    if raw.is_empty() {
        String::new()
    } else {
        paint(raw, Some("tree"), color)
    }
}

fn write_node<W: Write>(
    out: &mut W,
    entry: &Entry,
    options: &Options,
    icons: bool,
    color: bool,
    indent: &str,
    branch: &str,
) -> io::Result<()> {
    let raw_prefix = format!("{}{}", indent, branch);
    let prefix = paint_prefix(&raw_prefix, color);
    if options.long {
        if let Some(line) = long::format_line(entry, icons, color, &prefix) {
            return writeln!(out, "{}", line);
        }
    }
    writeln!(out, "{}{}", prefix, visible_name(entry, icons, color))
}

/// Render `path` as an lsd-style tree.
pub fn render<W: Write>(
    path: &Path,
    options: &Options,
    icons: bool,
    color: bool,
    out: &mut W,
) -> io::Result<()> {
    let root = Entry::from_path_with(root_name(path), path.to_path_buf(), options.dereference);
    write_node(out, &root, options, icons, color, "", "")?;

    let mut ancestors = HashSet::new();
    if let Ok(canonical) = std::fs::canonicalize(path) {
        ancestors.insert(canonical);
    }
    render_children(
        path,
        options,
        icons,
        color,
        "",
        options.depth,
        &mut ancestors,
        out,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_children<W: Write>(
    dir: &Path,
    options: &Options,
    icons: bool,
    color: bool,
    indent: &str,
    remaining_depth: Option<usize>,
    ancestors: &mut HashSet<PathBuf>,
    out: &mut W,
) -> io::Result<()> {
    if remaining_depth == Some(0) {
        return Ok(());
    }

    let mut items = match fs::entries_of(dir, options) {
        Ok(items) => items,
        Err(_) => return Ok(()),
    };
    if options.dirs_only {
        items.retain(|entry| entry.is_dir_no_follow);
    }

    for (i, entry) in items.iter().enumerate() {
        let last = i + 1 == items.len();
        let branch = if last { "└── " } else { "├── " };
        write_node(out, entry, options, icons, color, indent, branch)?;

        if entry.is_dir_no_follow {
            let canonical = std::fs::canonicalize(&entry.path).ok();
            let inserted = match &canonical {
                Some(c) => ancestors.insert(c.clone()),
                None => true,
            };
            if inserted {
                let child_indent = format!("{}{}", indent, if last { "    " } else { "│   " });
                let next_depth = remaining_depth.map(|d| d.saturating_sub(1));
                render_children(
                    &entry.path,
                    options,
                    icons,
                    color,
                    &child_indent,
                    next_depth,
                    ancestors,
                    out,
                )?;
                if let Some(c) = canonical {
                    ancestors.remove(&c);
                }
            }
        }
    }
    Ok(())
}
