//! Terminal-width column-major grid renderer.

use crate::entry::Entry;
use crate::format::name::visible_name;

/// Render entries into a column-major grid sized to `term_width`.
pub fn render(items: &[Entry], icons: bool, color: bool, term_width: usize) -> String {
    if items.is_empty() {
        return String::new();
    }

    let cells: Vec<String> = items
        .iter()
        .map(|e| visible_name(e, icons, color))
        .collect();
    let plain: Vec<usize> = items
        .iter()
        .map(|e| visible_name(e, false, false).chars().count())
        .collect();

    let max_plain = plain.iter().copied().max().unwrap_or(0);
    let width = max_plain + 2;
    let cols = (term_width / width).max(1);
    let rows = items.len().div_ceil(cols);

    let mut output = String::new();
    for r in 0..rows {
        let mut line = String::new();
        for c in 0..cols {
            let i = c * rows + r;
            if i >= cells.len() {
                continue;
            }
            line.push_str(&cells[i]);
            if c < cols - 1 {
                let pad = width.saturating_sub(plain[i]);
                line.push_str(&" ".repeat(pad));
            }
        }
        output.push_str(line.trim_end());
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn file(name: &str) -> Entry {
        Entry {
            name: name.to_string(),
            path: PathBuf::from(name),
            metadata: None,
            is_symlink: false,
            is_dir_no_follow: false,
        }
    }

    #[test]
    fn empty_grid_is_empty() {
        assert_eq!(render(&[], false, false, 80), "");
    }

    #[test]
    fn column_major_layout() {
        let items = vec![file("a"), file("bb"), file("c")];
        // width = 2 + 2 = 4; 80 / 4 = 20 cols; rows = 1 -> single row.
        assert_eq!(render(&items, false, false, 80), "a   bb  c\n");
        // width 4 -> cols = 1 -> three rows.
        assert_eq!(render(&items, false, false, 4), "a\nbb\nc\n");
    }

    #[test]
    fn fills_columns_top_to_bottom() {
        let items = vec![file("a"), file("bb"), file("c"), file("dd")];
        // cols = 2 (term width 8 / width 4), rows = 2:
        // col 0: a, bb; col 1: c, dd
        assert_eq!(render(&items, false, false, 8), "a   c\nbb  dd\n");
    }
}
