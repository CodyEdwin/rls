//! Top-level listing orchestration.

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

        if !is_dir || is_link {
            let entry = Entry::from_argument(path);
            let _ = writeln!(out, "{}", name::visible_name(&entry, icons, color));
            continue;
        }

        if multi {
            let label = paint(&path.to_string_lossy(), Some("dir"), color);
            let _ = writeln!(out, "{}:", label);
        }

        if options.tree {
            let _ = tree::render(path, options, icons, color, "", 0, &mut out);
        } else {
            match fs::entries_of(path, options) {
                Ok(items) => {
                    if options.long {
                        let _ = long::render(&items, icons, color, &mut out);
                    } else if options.one_per_line || !stdout_tty {
                        for entry in &items {
                            let _ = writeln!(out, "{}", name::visible_name(entry, icons, color));
                        }
                    } else {
                        let width = term::terminal_width();
                        let rendered = grid::render(&items, icons, color, width);
                        let _ = out.write_all(rendered.as_bytes());
                    }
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
