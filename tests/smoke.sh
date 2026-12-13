#!/bin/sh
# Smoke test: run from anywhere.
set -eu
cd "$(dirname "$0")/.."

./rls -1 . | grep -q README.md
./rls -l . | grep -q README.md
./rls --tree --depth 1 . | grep -q README.md
./rls --icons --color=always . | grep -q "$(printf '\033')"
./rls --version | grep -q '^rls '

echo "rls smoke: ok"
