# Changelog — rls

## 0.3.0 — 2026-12-31

- lsd-style tree output: prints the root node line (`.` or directory name)
  followed by `├──`/`└──` branches and indentation, with gray tree edges when
  colored.
- `--depth N` and `--depth=N` limit tree recursion (depth 0 shows only root,
  depth 1 shows root plus immediate children).
- `-d`/`--directory-only`: with `--tree`, lists directories recursively only;
  without tree, prints directory arguments themselves instead of their contents.
- `-L`/`--dereference`: resolves symlink metadata, shows symlink targets as
  their real type without arrows, and traverses symlinked directories in tree
  (with ancestor cycle protection).
- `-l --tree`: aligned long metadata (permissions, links, owner, group, size,
  date, name) for the root and every tree node, with tree prefixes before the
  name and no `total` line.
- `-R`/`--recursive`: standard recursive listing with `path:` headers and blank
  separators; respects `--depth`, sorting, hidden files, and long/icon/color
  options.
- Version bump to 0.3.0.

## 0.2.0 — 2026-12-31

- Complete rewrite in Rust (removed the Python implementation).
- Modular source layout: CLI, options, terminal, sys/FFI, entries/fs, theme,
  passwd, listing, and per-concern formatters (color, name, permissions,
  human, long, grid, tree).
- Zero external crates; standard library plus minimal libc bindings only.
- Behavior preserved: icons/colors on TTY by default, plain piped output,
  `-l`, `-a`/`-A`, `-1`, `-r`, `-t`, `-S`, `-d`, `--tree`, `--depth`,
  `--icons`/`--no-icons`, `--color=auto|always|never`, multiple paths,
  symlink targets, and missing-path exit status.
- `-A` now shows hidden entries (like `-a`, without `.`/`..`).
- Unknown `--long` options are ignored as whole flags.
- Build tooling: Cargo project, updated `install.sh`, `PKGBUILD`, man page,
  README, and tests (`cargo test` + `tests/smoke.sh`).

## 0.1.0 — 2026-12-13

- First standalone release.
- Nerd Font icons by extension/name; colors by file type.
- Grid layout sized to the terminal; one name per line when piped.
- `-l` long format, `-a`/`-A`, `-t`/`-S` sorting, `-r`, `-1`.
- `--tree [--depth N]`, symlink targets.
- `--icons/--no-icons`, `--color=auto|always|never`.
- `install.sh`, man page, `PKGBUILD`, smoke test.
