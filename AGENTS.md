# AGENTS — rls

Binding instructions for any human or AI working on `rls`.

## What this is

`rls` is the ReichArch `ls`: Nerd Font icons, colors, grid/long/tree output.
It is vendored into [ReichArch](https://github.com/CodyEdwin/ReichArch) at
`app/src/main/assets/bootstrap/rls`; this repository is the upstream.

## Design rules

- **Rust only, zero external crates.** Use the standard library and minimal
  `extern "C"` libc bindings. No Python in the shipped product; Python may
  only be used for build/debug scripts if needed. No runtime dependencies
  beyond libc.
- The code lives under `src/`, organised by concern (cli, options, terminal,
  sys/FFI, entries/fs, theme, formatting, listing) with comments.
- **Never break piped output.** Icons/colors are TTY-only by default; plain
  mode is one name per line.
- **Ignore unknown flags** instead of failing; `ls` compatibility is best-effort.
- Aliases (`ls`, `ll`, `la`, `lt`) are set by the shell profile, not here.

## Build / test

```sh
cargo build --release
cargo test
sh tests/smoke.sh      # builds and runs rls against this repo
./target/release/rls -l   # manual check
```

## Release / history

- Semver-ish: `0.1.0`, `0.1.1`, …, `0.2.0`, … Tag releases as `vX.Y.Z`.
- 0.1.0 — first standalone release (Python; icons, colors, grid, long, tree,
  PKGBUILD).
- 0.2.0 — complete Rust rewrite with modular source layout; no Python.
- 0.3.0 — lsd-style tree (root line, depth, -d, -L, -l --tree, -R recursive).
- Update `CHANGELOG.md` for every user-visible change.

## Future

- Config file / themes (`~/.config/rls/config.toml`).
- Git status column, permission colors, `--group-directories-first`.
- More file-type icons and a Nerd Font fallback mode.
- More edge-case and parity coverage in the test suite.

## Sync into ReichArch

Build the release binary (`cargo build --release`), copy it into
`ReichArch/app/src/main/assets/bootstrap/rls`, bump the ReichArch ledger, and
keep behaviour identical.

## Language policy

- **Product code: Rust only.** Python is permitted only for build/debug scripts.
- **JVM/Android code: Java only. Never Kotlin.**
