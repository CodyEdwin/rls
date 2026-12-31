//! Parsed command-line configuration.

/// Auto/always/never toggle used for color and icon output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleMode {
    Auto,
    Always,
    Never,
}

impl ToggleMode {
    /// Parse a `--color=...` value; unknown values behave like `auto`.
    pub fn from_color_value(value: &str) -> Self {
        match value {
            "always" => ToggleMode::Always,
            "never" => ToggleMode::Never,
            _ => ToggleMode::Auto,
        }
    }

    /// Resolve the mode against whether stdout is a terminal.
    pub fn resolve(self, is_tty: bool) -> bool {
        match self {
            ToggleMode::Always => true,
            ToggleMode::Never => false,
            ToggleMode::Auto => is_tty,
        }
    }
}

/// All options understood by `rls`. Unknown flags are ignored for `ls`
/// compatibility.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub all: bool,
    pub almost: bool,
    pub long: bool,
    pub tree: bool,
    pub depth: Option<usize>,
    pub icons: ToggleMode,
    pub color: ToggleMode,
    pub dirs_only: bool,
    pub recursive: bool,
    pub dereference: bool,
    pub one_per_line: bool,
    pub reverse: bool,
    pub sort_time: bool,
    pub sort_size: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            all: false,
            almost: false,
            long: false,
            tree: false,
            depth: None,
            icons: ToggleMode::Auto,
            color: ToggleMode::Auto,
            dirs_only: false,
            recursive: false,
            dereference: false,
            one_per_line: false,
            reverse: false,
            sort_time: false,
            sort_size: false,
        }
    }
}

impl Options {
    /// Whether dot-prefixed entries are shown.
    pub fn show_hidden(&self) -> bool {
        self.all || self.almost
    }
}
