#!/usr/bin/env bash
# Uso: ./build.sh [target-triple] [--debug]   | Compila, gera sons e commita automaticamente.
set -euo pipefail
cd "$(dirname "$0")"
T=""; P="--release"
for a in "$@"; do case $a in --debug) P="";; *) T="--target $a";; esac; done
cargo build $P $T --workspace
cargo run -q $P -p rc-soundgen; cargo run -q $P -p rc-texgen   # assets procedurais
git add -A
git diff --cached --quiet || git commit -qm "build $(date '+%F %T') ${T:+[${T#--target }]}"
echo "ok: $(git log -1 --format=%h)"
