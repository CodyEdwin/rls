use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

const BIN: &str = env!("CARGO_BIN_EXE_rls");

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "rls-it-{}-{}-{}-{}",
            label,
            std::process::id(),
            nanos,
            n
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, name: &str, contents: &[u8]) -> PathBuf {
        let p = self.path.join(name);
        fs::write(&p, contents).unwrap();
        p
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(dir)
        .args(args)
        .env_remove("COLUMNS")
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn version_and_help() {
    let out = Command::new(BIN).arg("--version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(stdout(&out).trim(), "rls 0.3.0");

    let out = Command::new(BIN).arg("-v").output().unwrap();
    assert_eq!(stdout(&out).trim(), "rls 0.3.0");

    for flag in ["-h", "--help"] {
        let out = Command::new(BIN).arg(flag).output().unwrap();
        assert!(out.status.success());
        assert!(stdout(&out).contains("Usage") || stdout(&out).contains("rls ["));
    }
}

#[test]
fn piped_output_is_plain_one_per_line_sorted() {
    let dir = TempDir::new("plain");
    dir.write("b.txt", b"b");
    dir.write("A.txt", b"a");
    dir.write(".hidden", b"h");

    let out = run_in(dir.path(), &[]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert_eq!(text, "A.txt\nb.txt\n");
    assert!(!text.contains('\x1b'));
}

#[test]
fn hidden_files_with_a_and_capital_a() {
    let dir = TempDir::new("hidden");
    dir.write("visible", b"v");
    dir.write(".hidden", b"h");

    let out = run_in(dir.path(), &["-a"]);
    assert_eq!(stdout(&out), ".hidden\nvisible\n");

    let out = run_in(dir.path(), &["-A"]);
    assert_eq!(stdout(&out), ".hidden\nvisible\n");
}

#[test]
fn one_per_line_and_reverse() {
    let dir = TempDir::new("reverse");
    dir.write("a", b"");
    dir.write("b", b"");
    dir.write("c", b"");

    let out = run_in(dir.path(), &["-1", "-r"]);
    assert_eq!(stdout(&out), "c\nb\na\n");
}

#[test]
fn sort_by_size_largest_first() {
    let dir = TempDir::new("size");
    dir.write("small", &[0u8; 10]);
    dir.write("large", &[0u8; 100]);
    dir.write("medium", &[0u8; 50]);

    let out = run_in(dir.path(), &["-S"]);
    assert_eq!(stdout(&out), "large\nmedium\nsmall\n");
}

#[test]
fn sort_by_time_runs() {
    let dir = TempDir::new("time");
    dir.write("a", b"");
    dir.write("b", b"");

    let out = run_in(dir.path(), &["-t"]);
    let text = stdout(&out);
    assert!(text.contains("a\n"));
    assert!(text.contains("b\n"));
}

#[test]
fn long_format_with_total_permissions_and_link_target() {
    let dir = TempDir::new("long");
    dir.write("file.txt", b"hello");
    dir.write("run.sh", b"#!/bin/sh\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(dir.path().join("run.sh"))
            .unwrap()
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(dir.path().join("run.sh"), perms).unwrap();
        std::os::unix::fs::symlink("file.txt", dir.path().join("link")).unwrap();
    }
    fs::create_dir(dir.path().join("sub")).unwrap();

    let out = run_in(dir.path(), &["-l"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.starts_with("total "));
    // Empty file has size 0B; file.txt is 5B; directories show '-'.
    assert!(text
        .lines()
        .any(|l| l.starts_with("-rw-r--r--") && l.contains("file.txt")));
    assert!(text
        .lines()
        .any(|l| l.starts_with("-rwxr-xr-x") && l.contains("run.sh")));
    assert!(text
        .lines()
        .any(|l| l.starts_with("drwxr-xr-x") && l.contains("sub")));
    assert!(text.contains("link → file.txt"));
}

#[test]
fn tree_and_depth() {
    let dir = TempDir::new("tree");
    dir.write("top.txt", b"");
    fs::create_dir(dir.path().join("sub")).unwrap();
    dir.write("sub/nested.txt", b"");

    let out = run_in(dir.path(), &["--tree", "--depth", "1"]);
    let text = stdout(&out);
    assert!(text.starts_with(".\n"));
    assert!(text.contains("├── sub") || text.contains("└── sub"));
    assert!(text.contains("top.txt"));
    assert!(!text.contains("nested.txt"));

    let out = run_in(dir.path(), &["--tree"]);
    let text = stdout(&out);
    assert!(text.contains("nested.txt"));
}

#[test]
fn tree_prints_lsd_root_and_branches() {
    let dir = TempDir::new("lsd-tree");
    dir.write("one", b"");
    fs::create_dir(dir.path().join("one.d")).unwrap();
    dir.write("one.d/two", b"");

    let out = run_in(dir.path(), &["--tree", "--no-icons", "--color=never"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), ".\n├── one\n└── one.d\n    └── two\n");
}

#[test]
fn tree_depth_zero_equals_and_nested() {
    let dir = TempDir::new("lsd-depth");
    dir.write("top", b"");
    fs::create_dir(dir.path().join("sub")).unwrap();
    dir.write("sub/nested", b"");

    let out = run_in(
        dir.path(),
        &["--tree", "--depth", "0", "--no-icons", "--color=never"],
    );
    assert_eq!(stdout(&out), ".\n");

    let out = run_in(
        dir.path(),
        &["--tree", "--depth=1", "--no-icons", "--color=never"],
    );
    let text = stdout(&out);
    assert!(text.contains("├── sub") || text.contains("└── sub"));
    assert!(!text.contains("nested"));

    let out = run_in(
        dir.path(),
        &["--tree", "--depth=2", "--no-icons", "--color=never"],
    );
    let text = stdout(&out);
    assert!(text.contains("nested"));
}

#[test]
fn tree_directory_only_recurses_directories() {
    let dir = TempDir::new("lsd-tree-d");
    dir.write("one", b"");
    dir.write("two", b"");
    fs::create_dir(dir.path().join("one.d")).unwrap();
    dir.write("one.d/one", b"");
    fs::create_dir(dir.path().join("one.d/one.d")).unwrap();
    fs::create_dir(dir.path().join("two.d")).unwrap();

    let out = run_in(dir.path(), &["--tree", "-d", "--no-icons", "--color=never"]);
    assert_eq!(stdout(&out), ".\n├── one.d\n│   └── one.d\n└── two.d\n");

    let out = run_in(
        dir.path(),
        &["--tree", "--directory-only", "--no-icons", "--color=never"],
    );
    assert_eq!(stdout(&out), ".\n├── one.d\n│   └── one.d\n└── two.d\n");

    let out = run_in(dir.path(), &["-d", "--no-icons", "--color=never", "one.d"]);
    assert_eq!(stdout(&out), "one.d\n");
    let out = run_in(dir.path(), &["-d", "--no-icons", "--color=never"]);
    assert_eq!(stdout(&out), ".\n");
}

#[cfg(unix)]
#[test]
fn tree_dereference_follows_directory_symlinks() {
    let dir = TempDir::new("lsd-deref");
    fs::create_dir(dir.path().join("one.d")).unwrap();
    dir.write("one.d/samplefile", b"");
    std::os::unix::fs::symlink("one.d", dir.path().join("link")).unwrap();

    let out = run_in(dir.path(), &["--tree", "--no-icons", "--color=never"]);
    assert_eq!(
        stdout(&out),
        ".\n├── link → one.d\n└── one.d\n    └── samplefile\n"
    );

    let out = run_in(dir.path(), &["--tree", "-L", "--no-icons", "--color=never"]);
    assert_eq!(
        stdout(&out),
        ".\n├── link\n│   └── samplefile\n└── one.d\n    └── samplefile\n"
    );

    let out = run_in(
        dir.path(),
        &["--tree", "--dereference", "--no-icons", "--color=never"],
    );
    assert_eq!(
        stdout(&out),
        ".\n├── link\n│   └── samplefile\n└── one.d\n    └── samplefile\n"
    );
}

#[cfg(unix)]
#[test]
fn tree_dereference_stops_at_symlink_cycle() {
    let dir = TempDir::new("lsd-loop");
    fs::create_dir(dir.path().join("sub")).unwrap();
    std::os::unix::fs::symlink("..", dir.path().join("sub/up")).unwrap();
    std::os::unix::fs::symlink(".", dir.path().join("self")).unwrap();

    let out = run_in(dir.path(), &["--tree", "-L", "--no-icons", "--color=never"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert_eq!(text, ".\n├── self\n└── sub\n    └── up\n");
}

#[test]
fn tree_long_format_aligned_with_prefix() {
    let dir = TempDir::new("lsd-long-tree");
    dir.write("file.txt", b"hello");
    fs::create_dir(dir.path().join("sub")).unwrap();
    dir.write("sub/nested.txt", b"");

    let out = run_in(dir.path(), &["--tree", "-l", "--no-icons", "--color=never"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(!text.contains("total "));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with("drwxr-xr-x"));
    assert!(lines[0].ends_with(" ."));
    assert!(lines[1].starts_with("-rw-r--r--"));
    assert!(lines[1].contains("5B"));
    assert!(lines[1].contains("├── file.txt"));
    assert!(lines[2].contains("└── sub"));
    assert!(lines[3].contains("    └── nested.txt"));
}

#[test]
fn recursive_listing_and_depth() {
    let dir = TempDir::new("lsd-recursive");
    dir.write("a.txt", b"a");
    fs::create_dir(dir.path().join("sub")).unwrap();
    dir.write("sub/b.txt", b"b");
    fs::create_dir(dir.path().join("sub/deep")).unwrap();
    dir.write("sub/deep/c.txt", b"c");
    dir.write(".hidden", b"h");

    let out = run_in(dir.path(), &["-R", "--no-icons", "--color=never"]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&out),
        "a.txt\nsub\n\n./sub:\nb.txt\ndeep\n\n./sub/deep:\nc.txt\n"
    );

    let out = run_in(
        dir.path(),
        &["--recursive", "--depth=2", "--no-icons", "--color=never"],
    );
    assert_eq!(stdout(&out), "a.txt\nsub\n\n./sub:\nb.txt\ndeep\n");

    let out = run_in(dir.path(), &["-R", "-a", "--no-icons", "--color=never"]);
    let text = stdout(&out);
    let root_lines: Vec<&str> = text.lines().take_while(|l| !l.is_empty()).collect();
    assert_eq!(root_lines, vec![".hidden", "a.txt", "sub"]);

    let out = run_in(
        dir.path(),
        &["-R", "-a", "-r", "--no-icons", "--color=never"],
    );
    let text = stdout(&out);
    let root_lines: Vec<&str> = text.lines().take_while(|l| !l.is_empty()).collect();
    assert_eq!(root_lines, vec!["sub", "a.txt", ".hidden"]);

    let out = run_in(dir.path(), &["-R", "-l", "--no-icons", "--color=never"]);
    let text = stdout(&out);
    assert!(text.starts_with("total "));
    assert!(text.contains("./sub:\n"));
}

#[test]
fn icons_and_color_modes() {
    let dir = TempDir::new("theme");
    dir.write("file.txt", b"");
    fs::create_dir(dir.path().join("folder")).unwrap();

    let out = run_in(dir.path(), &["--icons", "--color=always"]);
    let text = stdout(&out);
    assert!(text.contains('\x1b'));
    assert!(text.contains('\u{f15c}')); // txt icon
    assert!(text.contains('\u{f07b}')); // directory icon

    let out = run_in(dir.path(), &["--no-icons", "--color=never"]);
    let text = stdout(&out);
    assert!(!text.contains('\x1b'));
    assert!(!text.contains('\u{f07b}'));

    let out = run_in(dir.path(), &["--color=auto"]);
    assert!(!stdout(&out).contains('\x1b'));
}

#[test]
fn multiple_paths_headers_and_single_file_argument() {
    let dir = TempDir::new("multi");
    dir.write("one.txt", b"1");
    dir.write("two.txt", b"2");
    fs::create_dir(dir.path().join("sub")).unwrap();
    dir.write("sub/three.txt", b"3");

    let out = run_in(dir.path(), &["one.txt"]);
    assert_eq!(stdout(&out), "one.txt\n");

    let out = run_in(dir.path(), &["sub", "one.txt"]);
    let text = stdout(&out);
    assert!(text.contains("sub:\n"));
    assert!(text.contains("three.txt"));
    assert!(text.ends_with("one.txt\n"));

    let out = run_in(
        dir.path(),
        &[
            "--tree",
            "--depth",
            "1",
            "--no-icons",
            "--color=never",
            "sub",
        ],
    );
    assert!(stdout(&out).contains("└── three.txt"));
}

#[test]
fn missing_path_errors_and_exit_code() {
    let dir = TempDir::new("missing");
    let out = run_in(dir.path(), &["does-not-exist"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("rls: cannot access 'does-not-exist': No such file or directory"));
}

#[test]
fn unknown_flags_are_accepted() {
    let dir = TempDir::new("flags");
    dir.write("a", b"");

    let out = run_in(dir.path(), &["--unknown-flag", "-Z"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "a\n");
}

#[cfg(unix)]
#[test]
fn dereference_lists_symlinked_directory_contents() {
    let dir = TempDir::new("lsd-deref-arg");
    fs::create_dir(dir.path().join("target")).unwrap();
    dir.write("target/inside.txt", b"x");
    std::os::unix::fs::symlink("target", dir.path().join("link")).unwrap();

    let out = run_in(dir.path(), &["link", "--no-icons", "--color=never"]);
    assert_eq!(stdout(&out), "link → target\n");
    let out = run_in(dir.path(), &["-L", "link", "--no-icons", "--color=never"]);
    assert_eq!(stdout(&out), "inside.txt\n");
    let out = run_in(
        dir.path(),
        &["--tree", "-L", "--no-icons", "--color=never", "link"],
    );
    assert_eq!(stdout(&out), "link\n└── inside.txt\n");
}

#[test]
fn broken_symlink_is_rendered_as_link() {
    let dir = TempDir::new("broken-link");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("nowhere", dir.path().join("broken")).unwrap();
        let out = run_in(dir.path(), &["broken"]);
        assert!(out.status.success());
        assert_eq!(stdout(&out), "broken → nowhere\n");
    }
}
