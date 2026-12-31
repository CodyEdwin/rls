#!/bin/sh
# Smoke test: build (if needed) and run rls against this repo.
set -eu
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi

cargo build --release --quiet
RLS=${RLS_BIN:-target/release/rls}

"$RLS" -1 . | grep -q README.md
"$RLS" -l . | grep -q README.md
"$RLS" --tree --depth 1 . | grep -q README.md
"$RLS" --tree --depth=1 --no-icons --color=never . | grep -q '^\.$'
"$RLS" --tree -d --no-icons --color=never . | grep -q src
"$RLS" --tree -l --no-icons --color=never . | grep -q '^drwx'
"$RLS" -R --depth=1 --no-icons --color=never . | grep -q README.md
"$RLS" --icons --color=always . | grep -q "$(printf '\033')"
"$RLS" --no-icons --color=never . | grep -q README.md
"$RLS" --version | grep -q '^rls 0\.3\.0$'
"$RLS" --help | grep -q 'rls'
if "$RLS" --no-icons --color=never . | grep -q "$(printf '\033')"; then
    echo "rls smoke: unexpected ANSI escape in plain output" >&2
    exit 1
fi

echo "rls smoke: ok"
