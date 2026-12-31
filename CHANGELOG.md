# Changelog — rls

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
