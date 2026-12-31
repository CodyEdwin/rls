# rls

`ls` with Nerd Font icons, colors, a terminal-width grid, long format, and a
tree view. Written in Rust with zero runtime dependencies.

Part of [ReichArch](https://github.com/CodyEdwin/ReichArch), now its own thing.

```
󰉋 bin    󰉋 boot   󰉋 dev    󰉋 etc    󰉋 home   󰉋 root   󰉋 usr
󰈔 LICENSE  󰈔 README.md  󰈔 rls
```

## Features

- Nerd Font icons by file type/extension (folders, code, configs, images,
  archives, links, …)
- 256-color output (directories, executables, symlinks, archives, images)
- grid layout that fits your terminal width
- `-l` long format (permissions, links, owner, group, size, date)
- `-a` / `-A` hidden files, `-t` / `-S` sorting, `-r` reverse, `-1` one per line
- lsd-style `--tree`: root node line, `├──`/`└──` branches, `--depth N` /
  `--depth=N`, `-d` directory-only trees, `-L` symlink dereferencing, and
  `-l --tree` aligned long metadata
- `-R` / `--recursive` standard recursive listing with `path:` headers
- `-d` / `--directory-only` (directories themselves, or directory trees with
  `--tree`)
- symlink targets (`name → target`)
- clean, one-name-per-line output when piped
- zero runtime dependencies beyond libc; no external crates

## Install

Build requirements: a Rust toolchain (`cargo`).

```sh
git clone https://github.com/CodyEdwin/rls
cd rls
sudo ./install.sh
```

`install.sh` runs `cargo build --release` and installs `target/release/rls`.

Or manually:

```sh
cargo build --release --locked
install -Dm755 target/release/rls /usr/local/bin/rls
```

Arch Linux:

```sh
makepkg -si
```

## Use

```sh
rls                     # grid + icons + colors
rls -l                  # long format
rls -la                 # include dotfiles
rls --tree --depth=2    # lsd-style tree, root line + depth limit
rls --tree -d           # directory-only tree
rls --tree -L           # follow symlinked directories
rls --tree -l           # long metadata in tree layout
rls -R --depth 2        # recursive listing with path headers
rls -S -r ~/Downloads
```

Alias it like a civilized person:

```sh
alias ls='rls'
alias ll='rls -l'
alias la='rls -la'
alias lt='rls --tree'
```

`rls` only enables icons/colors on a TTY; add `--icons --color=always` to force
them in pipes or scripts.

## Output

```
$ rls -l
total 789
-rw-r--r--   1 root  root     541B Sep 22 06:54 anacrontab
-rw-r--r--   1 root  root       1B Oct 19 09:40 arch-release
drwxr-xr-x   5 root  root      4.0K Dec 13 08:20 cron.d
lrwxrwxrwx   1 root  root        13 Dec 13 08:20 localtime → /usr/share/zoneinfo/UTC

$ rls --tree --depth=2 --no-icons --color=never
.
├── Cargo.toml
├── src
│   ├── cli.rs
│   └── ...
└── tests
```

## Source layout

```
src/
  main.rs          entry point
  cli.rs           argument parsing, help/version
  options.rs       parsed options and toggle modes
  term.rs          TTY detection and terminal width
  sys.rs           minimal libc FFI (ioctl, localtime_r)
  entry.rs         entry model and file-kind classification
  fs.rs            directory reading, filtering, sorting
  theme.rs         color and icon tables
  passwd.rs        user/group name lookup
  list.rs          listing orchestration
  format/
    color.rs       ANSI painting
    name.rs        icons, names, symlink targets
    permissions.rs ls-style mode strings
    human.rs       human-readable sizes
    long.rs        long listing
    grid.rs        column-major grid
    tree.rs        recursive tree
```

## Compatibility

`rls` implements the common `ls` surface, not every flag. Unsupported flags are
ignored rather than fatal. It is a display tool: scripts that parse `ls` output
should keep using coreutils `ls`.

## License

MIT — see [LICENSE](LICENSE).
