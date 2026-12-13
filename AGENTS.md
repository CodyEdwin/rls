# AGENTS — rls

Binding instructions for any human or AI working on `rls`.

## What this is

`rls` is the ReichArch `ls`: Nerd Font icons, colors, grid/long/tree output.
It is vendored into [ReichArch](https://github.com/CodyEdwin/ReichArch) at
`app/src/main/assets/bootstrap/rls`; this repository is the upstream.

## Design rules

- **Zero runtime dependencies** beyond Python 3 (stdlib only). Keep it a
  single installable file unless there is a strong reason not to; the code is
  organised by concern (icons, colours, layout, formatting, CLI) with comments.
- **Never break piped output.** Icons/colors are TTY-only by default; plain
  mode is one name per line.
- **Ignore unknown flags** instead of failing; `ls` compatibility is best-effort.
- Aliases (`ls`, `ll`, `la`, `lt`) are set by the shell profile, not here.

## Build / test

```sh
sh tests/smoke.sh      # runs rls against this repo
./rls -l               # manual check
```

## Release / history

- Semver-ish: `0.1.0`, `0.1.1`, … Tag releases as `vX.Y.Z`.
- 0.1.0 — first standalone release (icons, colors, grid, long, tree, PKGBUILD).
- Update `CHANGELOG.md` for every user-visible change.

## Future

- Config file / themes (`~/.config/rls/config.toml`).
- Git status column, permission colors, `--group-directories-first`.
- More file-type icons and a Nerd Font fallback mode.
- Real test suite (unittest) alongside the smoke test.

## Sync into ReichArch

Copy `rls` to `ReichArch/app/src/main/assets/bootstrap/rls`, bump the
ReichArch ledger, and keep behaviour identical.

## Language policy

- **JVM/Android code: Java only. Never Kotlin.**
