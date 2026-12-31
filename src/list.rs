//! Top-level listing orchestration.

use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::entry::Entry;
use crate::format::color::paint;
use crate::format::{grid, long, name, tree};
use crate::options::{Options, ToggleMode};
use crate::{fs, term};

fn is_tty() -> bool {
    term::stdout_is_tty()
}

/// Resolve whether colors/icons should be emitted.
pub fn resolve_color(mode: ToggleMode, tty: bool) -> bool {
    mode.resolve(tty)
}

/// Resolve whether icons should be emitted.
pub fn resolve_icons(mode: ToggleMode, tty: bool) -> bool {
    mode.resolve(tty)
}

fn write_contents<W: Write>(
    items: &[Entry],
    options: &Options,
    icons: bool,
    color: bool,
    stdout_tty: bool,
    out: &mut W,
) -> io::Result<()> {
    if options.long {
        long::render(items, icons, color, out)
    } else if options.one_per_line || !stdout_tty {
        for entry in items {
            writeln!(out, "{}", name::visible_name(entry, icons, color))?;
        }
        Ok(())
    } else {
        let width = term::terminal_width();
        let rendered = grid::render(items, icons, color, width);
        out.write_all(rendered.as_bytes())
    }
}

#[allow(clippy::too_many_arguments)]
fn render_recursive<W: Write>(
    path: &Path,
    options: &Options,
    icons: bool,
    color: bool,
    stdout_tty: bool,
    remaining_depth: Option<usize>,
    ancestors: &mut HashSet<PathBuf>,
    out: &mut W,
    status: &mut i32,
) -> io::Result<()> {
    let items = match fs::entries_of(path, options) {
        Ok(items) => items,
        Err(err) => {
            let _ = writeln!(
                io::stderr(),
                "rls: cannot open directory '{}': {}",
                path.display(),
                err
            );
            *status = 1;
            return Ok(());
        }
    };
    write_contents(&items, options, icons, color, stdout_tty, out)?;

    let can_recurse = match remaining_depth {
        Some(depth) => depth > 1,
        None => true,
    };
    if !can_recurse {
        return Ok(());
    }

    for entry in &items {
        if !entry.is_dir_no_follow {
            continue;
        }
        let canonical = std::fs::canonicalize(&entry.path).ok();
        let inserted = match &canonical {
            Some(c) => ancestors.insert(c.clone()),
            None => true,
        };
        if !inserted {
            continue;
        }
        writeln!(out)?;
        let label = paint(&entry.path.to_string_lossy(), Some("dir"), color);
        writeln!(out, "{}:", label)?;
        let next_depth = remaining_depth.map(|d| d.saturating_sub(1));
        render_recursive(
            &entry.path,
            options,
            icons,
            color,
            stdout_tty,
            next_depth,
            ancestors,
            out,
            status,
        )?;
        if let Some(c) = canonical {
            ancestors.remove(&c);
        }
    }
    Ok(())
}

/// Run a listing and return the process exit status.
pub fn run(options: &Options, paths: &[String]) -> i32 {
    let stdout_tty = is_tty();
    let color = resolve_color(options.color, stdout_tty);
    let icons = resolve_icons(options.icons, stdout_tty);

    let requested: Vec<PathBuf> = if paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        paths.iter().map(PathBuf::from).collect()
    };
    let multi = requested.len() > 1;

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut status = 0;

    for path in &requested {
        if std::fs::symlink_metadata(path).is_err() {
            let _ = writeln!(
                io::stderr(),
                "rls: cannot access '{}': No such file or directory",
                path.display()
            );
            status = 1;
            continue;
        }

        let is_link = std::fs::symlink_metadata(path)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        let is_dir = std::fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false);
        let effective_link = is_link && !options.dereference;

        if !is_dir || effective_link {
            let entry = Entry::from_argument_with(path, options.dereference);
            let _ = writeln!(out, "{}", name::visible_name(&entry, icons, color));
            continue;
        }

        if options.dirs_only && !options.tree {
            let entry = Entry::from_argument_with(path, options.dereference);
            let _ = writeln!(out, "{}", name::visible_name(&entry, icons, color));
            continue;
        }

        if multi && !options.tree {
            let label = paint(&path.to_string_lossy(), Some("dir"), color);
            let _ = writeln!(out, "{}:", label);
        }

        if options.tree {
            if tree::render(path, options, icons, color, &mut out).is_err() {
                status = 1;
            }
        } else if options.recursive {
            let mut ancestors = HashSet::new();
            if let Ok(canonical) = std::fs::canonicalize(path) {
                ancestors.insert(canonical);
            }
            let _ = render_recursive(
                path,
                options,
                icons,
                color,
                stdout_tty,
                options.depth,
                &mut ancestors,
                &mut out,
                &mut status,
            );
        } else {
            match fs::entries_of(path, options) {
                Ok(items) => {
                    let _ = write_contents(&items, options, icons, color, stdout_tty, &mut out);
                }
                Err(err) => {
                    let _ = writeln!(
                        io::stderr(),
                        "rls: cannot open directory '{}': {}",
                        path.display(),
                        err
                    );
                    status = 1;
                }
            }
        }

        if multi {
            let _ = writeln!(out);
        }
    }

    let _ = out.flush();
    status
}

/// Helper for tests and callers that need a `Path`.
pub fn run_paths(options: &Options, paths: &[&Path]) -> i32 {
    let owned: Vec<String> = paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    run(options, &owned)
}
