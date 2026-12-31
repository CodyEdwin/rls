//! Recursive tree renderer.

use std::io::{self, Write};
use std::path::Path;

use crate::format::name::visible_name;
use crate::fs;
use crate::options::Options;

/// Render `path` as a tree. `depth` is the current recursion depth (root 0).
pub fn render<W: Write>(
    path: &Path,
    options: &Options,
    icons: bool,
    color: bool,
    prefix: &str,
    depth: usize,
    out: &mut W,
) -> io::Result<()> {
    if let Some(max_depth) = options.depth {
        if depth >= max_depth {
            return Ok(());
        }
    }

    let items = match fs::entries_of(path, options) {
        Ok(items) => items,
        Err(_) => return Ok(()),
    };

    for (i, entry) in items.iter().enumerate() {
        let last = i + 1 == items.len();
        let branch = if last { "└── " } else { "├── " };
        writeln!(
            out,
            "{}{}{}",
            prefix,
            branch,
            visible_name(entry, icons, color)
        )?;
        if entry.is_dir_no_follow && !entry.is_symlink {
            let next_prefix = format!("{}{}", prefix, if last { "    " } else { "│   " });
            render(
                &entry.path,
                options,
                icons,
                color,
                &next_prefix,
                depth + 1,
                out,
            )?;
        }
    }
    Ok(())
}
