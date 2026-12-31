//! Directory entry model and file-kind classification.

use std::fs::{self, Metadata};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// A filesystem entry with cached `lstat` metadata.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub metadata: Option<Metadata>,
    pub is_symlink: bool,
    pub is_dir_no_follow: bool,
}

impl Entry {
    /// Build an entry from a display name and filesystem path.
    pub fn from_path(name: String, path: PathBuf) -> Self {
        Self::from_path_with(name, path, false)
    }

    /// Build an entry, optionally dereferencing symlinks (like `ls -L`).
    pub fn from_path_with(name: String, path: PathBuf, dereference: bool) -> Self {
        let symlink_meta = fs::symlink_metadata(&path).ok();
        let is_symlink = symlink_meta
            .as_ref()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);

        let (metadata, is_symlink) = if dereference && is_symlink {
            match fs::metadata(&path) {
                Ok(followed) => (Some(followed), false),
                // Broken symlink: keep link metadata/arrow.
                Err(_) => (symlink_meta, true),
            }
        } else {
            (symlink_meta, is_symlink)
        };

        let is_dir_no_follow = metadata
            .as_ref()
            .map(|m| m.file_type().is_dir())
            .unwrap_or(false);
        Self {
            name,
            path,
            metadata,
            is_symlink,
            is_dir_no_follow,
        }
    }

    /// Build an entry for a path argument (name is the final component).
    pub fn from_argument(path: &Path) -> Self {
        Self::from_argument_with(path, false)
    }

    /// Build an entry for a path argument, optionally dereferencing symlinks.
    pub fn from_argument_with(path: &Path, dereference: bool) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        Self::from_path_with(name, path.to_path_buf(), dereference)
    }

    pub fn mode(&self) -> Option<u32> {
        self.metadata.as_ref().map(|m| m.mode())
    }

    pub fn mtime(&self) -> i64 {
        self.metadata.as_ref().map(|m| m.mtime()).unwrap_or(0)
    }

    pub fn size(&self) -> u64 {
        self.metadata.as_ref().map(|m| m.size()).unwrap_or(0)
    }

    pub fn blocks(&self) -> u64 {
        self.metadata.as_ref().map(|m| m.blocks()).unwrap_or(0)
    }

    pub fn nlink(&self) -> u64 {
        self.metadata.as_ref().map(|m| m.nlink()).unwrap_or(0)
    }

    pub fn uid(&self) -> u32 {
        self.metadata.as_ref().map(|m| m.uid()).unwrap_or(0)
    }

    pub fn gid(&self) -> u32 {
        self.metadata.as_ref().map(|m| m.gid()).unwrap_or(0)
    }
}

/// Semantic color key derived from file mode bits.
pub fn kind_of(entry: &Entry) -> Option<&'static str> {
    let mode = entry.mode()?;
    let file_type = mode & 0o170000;
    if file_type == 0o120000 {
        return Some("link");
    }
    if file_type == 0o040000 {
        return Some("dir");
    }
    if file_type == 0o020000 || file_type == 0o060000 {
        return Some("dev");
    }
    if mode & 0o111 != 0 {
        return Some("exec");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_falls_back_on_missing_metadata() {
        let e = Entry {
            name: "ghost".into(),
            path: PathBuf::from("/nonexistent/ghost"),
            metadata: None,
            is_symlink: false,
            is_dir_no_follow: false,
        };
        assert_eq!(kind_of(&e), None);
        assert_eq!(e.size(), 0);
        assert_eq!(e.mtime(), 0);
    }
}
