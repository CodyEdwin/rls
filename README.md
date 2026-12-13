# rls

`ls` with Nerd Font icons, colors, a terminal-width grid, long format, and a
tree view. Written in Python, no dependencies.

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
- `--tree [--depth N]`
- symlink targets (`name -> target`)
- clean, one-name-per-line output when piped
- zero dependencies beyond Python 3

## Install

```sh
git clone https://github.com/CodyEdwin/rls
cd rls
sudo ./install.sh
```

Or manually:

```sh
install -Dm755 rls /usr/local/bin/rls
```

Arch Linux:

```sh
makepkg -si
```

## Use

```sh
rls                 # grid + icons + colors
rls -l              # long format
rls -la             # include dotfiles
rls --tree --depth 2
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
```

## Compatibility

`rls` implements the common `ls` surface, not every flag. Unsupported flags are
ignored rather than fatal. It is a display tool: scripts that parse `ls` output
should keep using coreutils `ls`.

## License

MIT — see [LICENSE](LICENSE).
