#!/bin/sh
# Install rls into $PREFIX (default /usr/local).
set -eu
prefix=${PREFIX:-/usr/local}
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

install -Dm755 "$here/rls" "$prefix/bin/rls"
if [ -f "$here/rls.1" ]; then
    install -Dm644 "$here/rls.1" "$prefix/share/man/man1/rls.1"
fi
echo "installed rls -> $prefix/bin/rls"
echo "add: alias ls='rls'  (or 'rls' from your shell)"
