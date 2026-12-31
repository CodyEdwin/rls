//! Terminal detection and dimensions.

use std::io::IsTerminal;

use crate::sys;

/// Whether stdout is attached to a terminal.
pub fn stdout_is_tty() -> bool {
    std::io::stdout().is_terminal()
}

/// Terminal width, honoring `$COLUMNS`, then `ioctl`, then 80.
pub fn terminal_width() -> usize {
    if let Some(cols) = std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&v| v > 0)
    {
        return cols;
    }
    sys::terminal_columns().unwrap_or(80)
}
