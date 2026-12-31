#!/bin/sh
# Build and install rls into $PREFIX (default /usr/local).
set -eu
prefix=${PREFIX:-/usr/local}
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if ! command -v cargo >/dev/null 2>&1; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi

cd "$here"
cargo build --release --locked

install -Dm755 "$here/target/release/rls" "$prefix/bin/rls"
if [ -f "$here/rls.1" ]; then
    install -Dm644 "$here/rls.1" "$prefix/share/man/man1/rls.1"
fi
echo "installed rls -> $prefix/bin/rls"
echo "add: alias ls='rls'  (or 'rls' from your shell)"
