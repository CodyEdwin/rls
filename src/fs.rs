//! Directory reading, filtering and sorting.

use std::cmp::Reverse;
use std::io;
use std::path::Path;

use crate::entry::Entry;
use crate::options::Options;

/// Read entries from `path`, apply hidden-entry filtering and sort them
/// according to `options`.
pub fn entries_of(path: &Path, options: &Options) -> io::Result<Vec<Entry>> {
    let mut items = Vec::new();
    for dir_entry in std::fs::read_dir(path)? {
        let dir_entry = match dir_entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let name = dir_entry.file_name().to_string_lossy().into_owned();
        if !options.show_hidden() && name.starts_with('.') {
            continue;
        }
        items.push(Entry::from_path_with(
            name,
            dir_entry.path(),
            options.dereference,
        ));
    }
    sort_entries(&mut items, options);
    Ok(items)
}

/// Sort entries in place: time desc, size desc, or case-insensitive name;
/// then reverse when `-r` is set.
pub fn sort_entries(items: &mut [Entry], options: &Options) {
    if options.sort_time {
        items.sort_by_key(|e| Reverse(e.mtime()));
    } else if options.sort_size {
        items.sort_by_key(|e| Reverse(e.size()));
    } else {
        items.sort_by_cached_key(|e| e.name.to_lowercase());
    }
    if options.reverse {
        items.reverse();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "rls-test-{}-{}-{}",
            label,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn hides_dotfiles_by_default_and_shows_with_a() {
        let dir = temp_dir("hidden");
        fs::write(dir.join("visible"), b"x").unwrap();
        fs::write(dir.join(".hidden"), b"x").unwrap();

        let names = |o: &Options| -> Vec<String> {
            entries_of(&dir, o)
                .unwrap()
                .into_iter()
                .map(|e| e.name)
                .collect()
        };

        let o = Options::default();
        assert_eq!(names(&o), vec!["visible"]);
        let o = Options {
            all: true,
            ..Options::default()
        };
        assert_eq!(names(&o), vec![".hidden", "visible"]);
        let o = Options {
            almost: true,
            ..Options::default()
        };
        assert_eq!(names(&o), vec![".hidden", "visible"]);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sorts_by_name_size_and_time_with_reverse() {
        let dir = temp_dir("sort");
        fs::write(dir.join("b.txt"), vec![0u8; 50]).unwrap();
        fs::write(dir.join("A.txt"), vec![0u8; 10]).unwrap();
        fs::write(dir.join("c.txt"), vec![0u8; 90]).unwrap();

        let list = |o: &Options| -> Vec<String> {
            entries_of(&dir, o)
                .unwrap()
                .into_iter()
                .map(|e| e.name)
                .collect()
        };

        let o = Options::default();
        assert_eq!(list(&o), vec!["A.txt", "b.txt", "c.txt"]);

        let o = Options {
            sort_size: true,
            ..Options::default()
        };
        assert_eq!(list(&o), vec!["c.txt", "b.txt", "A.txt"]);

        let o = Options {
            reverse: true,
            ..Options::default()
        };
        assert_eq!(list(&o), vec!["c.txt", "b.txt", "A.txt"]);

        fs::remove_dir_all(&dir).unwrap();
    }
}
