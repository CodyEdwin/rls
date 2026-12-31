//! rls — ReichArch `ls` with Nerd Font icons, colors, grid/long/tree output.
//!
//! The crate is split by concern:
//! - [`cli`] / [`options`]: command-line parsing and configuration
//! - [`term`] / [`sys`]: TTY detection, terminal width, libc bindings
//! - [`entry`] / [`fs`]: filesystem entries, directory reading, sorting
//! - [`theme`]: color and icon tables
//! - [`format`]: output rendering (name, color, permissions, human, long, grid, tree)
//! - [`passwd`]: user/group name lookup
//! - [`list`]: top-level listing orchestration

pub mod cli;
pub mod entry;
pub mod format;
pub mod fs;
pub mod list;
pub mod options;
pub mod passwd;
pub mod sys;
pub mod term;
pub mod theme;
