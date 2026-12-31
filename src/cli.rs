//! Command-line argument parsing and help/version text.

use crate::options::{Options, ToggleMode};

pub const HELP: &str = "\
rls — ReichArch ls with Nerd Font icons and colors (lsd-flavoured).

  rls [-l] [-a] [-A] [-1] [-r] [-t] [-S] [-d] [-R] [-L]
      [--tree] [--depth N] [--icons|--no-icons]
      [--color=auto|always|never] [PATH...]

Defaults: grid + icons + colors on a TTY; one name per line otherwise.
";

/// Result of parsing the argument list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Run {
        options: Options,
        paths: Vec<String>,
    },
}

/// `rls <version>` line.
pub fn version_line() -> String {
    format!("rls {}", env!("CARGO_PKG_VERSION"))
}

/// Parse arguments (excluding argv[0]).
pub fn parse<I>(args: I) -> Command
where
    I: IntoIterator<Item = String>,
{
    let args: Vec<String> = args.into_iter().collect();
    let mut options = Options::default();
    let mut paths = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();

        if arg == "-h" || arg == "--help" {
            return Command::Help;
        }
        if arg == "-v" || arg == "--version" {
            return Command::Version;
        }

        if arg == "--icons" {
            options.icons = ToggleMode::Always;
        } else if arg == "--no-icons" {
            options.icons = ToggleMode::Never;
        } else if arg.starts_with("--color") {
            let value = arg.split_once('=').map(|(_, v)| v).unwrap_or("always");
            options.color = ToggleMode::from_color_value(value);
        } else if arg == "--tree" {
            options.tree = true;
        } else if arg == "--recursive" {
            options.recursive = true;
        } else if arg == "--dereference" {
            options.dereference = true;
        } else if arg == "--directory-only" {
            options.dirs_only = true;
        } else if arg == "--depth" {
            i += 1;
            options.depth = Some(
                args.get(i)
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(3),
            );
        } else if let Some(value) = arg.strip_prefix("--depth=") {
            options.depth = Some(value.parse::<usize>().unwrap_or(3));
        } else if arg.starts_with("--") {
            // Unknown long options are ignored for ls compatibility.
        } else if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg[1..].chars() {
                match ch {
                    '1' => options.one_per_line = true,
                    'd' => options.dirs_only = true,
                    'R' => options.recursive = true,
                    'L' => options.dereference = true,
                    'a' => options.all = true,
                    'A' => options.almost = true,
                    'l' => options.long = true,
                    'r' => options.reverse = true,
                    't' => options.sort_time = true,
                    'S' => options.sort_size = true,
                    // Unknown flags are ignored for ls compatibility.
                    _ => {}
                }
            }
        } else {
            paths.push(args[i].clone());
        }

        i += 1;
    }

    Command::Run { options, paths }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(args: &[&str]) -> (Options, Vec<String>) {
        match parse(args.iter().map(|s| s.to_string())) {
            Command::Run { options, paths } => (options, paths),
            other => panic!("expected Run, got {:?}", other),
        }
    }

    #[test]
    fn defaults() {
        let (o, p) = opts(&[]);
        assert_eq!(o, Options::default());
        assert!(p.is_empty());
    }

    #[test]
    fn bundled_short_flags() {
        let (o, p) = opts(&["-la1", "-rtS", "dir"]);
        assert!(o.all && o.long && o.one_per_line);
        assert!(o.reverse && o.sort_time && o.sort_size);
        assert_eq!(p, vec!["dir"]);
    }

    #[test]
    fn hides_and_files() {
        let (o, _) = opts(&["-aA"]);
        assert!(o.all && o.almost && o.show_hidden());
    }

    #[test]
    fn long_options() {
        let (o, p) = opts(&[
            "--icons",
            "--no-icons",
            "--color=never",
            "--tree",
            "--depth",
            "2",
            "x",
        ]);
        assert_eq!(o.icons, ToggleMode::Never);
        assert_eq!(o.color, ToggleMode::Never);
        assert!(o.tree);
        assert_eq!(o.depth, Some(2));
        assert_eq!(p, vec!["x"]);
    }

    #[test]
    fn color_without_value_means_always() {
        let (o, _) = opts(&["--color"]);
        assert_eq!(o.color, ToggleMode::Always);
        let (o, _) = opts(&["--color=always"]);
        assert_eq!(o.color, ToggleMode::Always);
        let (o, _) = opts(&["--color=bogus"]);
        assert_eq!(o.color, ToggleMode::Auto);
    }

    #[test]
    fn depth_without_value_defaults_to_three() {
        let (o, _) = opts(&["--depth"]);
        assert_eq!(o.depth, Some(3));
    }

    #[test]
    fn depth_equals_form() {
        let (o, _) = opts(&["--depth=2"]);
        assert_eq!(o.depth, Some(2));
        let (o, _) = opts(&["--depth=0"]);
        assert_eq!(o.depth, Some(0));
    }

    #[test]
    fn lsd_tree_related_flags() {
        let (o, _) = opts(&["-R", "-L", "-d"]);
        assert!(o.recursive && o.dereference && o.dirs_only);
        let (o, _) = opts(&["--recursive", "--dereference", "--directory-only"]);
        assert!(o.recursive && o.dereference && o.dirs_only);
    }

    #[test]
    fn help_and_version() {
        assert_eq!(parse(vec!["--help".into()]), Command::Help);
        assert_eq!(parse(vec!["-h".into()]), Command::Help);
        assert_eq!(parse(vec!["-v".into()]), Command::Version);
        assert_eq!(parse(vec!["--version".into()]), Command::Version);
    }

    #[test]
    fn unknown_flags_ignored() {
        let (o, p) = opts(&["-Z", "--bogus", "file"]);
        assert_eq!(o, Options::default());
        assert_eq!(p, vec!["file"]);
    }

    #[test]
    fn dash_alone_is_path() {
        let (_, p) = opts(&["-"]);
        assert_eq!(p, vec!["-"]);
    }
}
