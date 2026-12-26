#!/usr/bin/env bash
# Versão web (celulares na mesma rede). Uso: ./scripts/web.sh [porta]
set -e
cd "$(dirname "$0")/.."
rustup target add wasm32-wasip1 2>/dev/null || true
b="cargo build --release -p rc-client --lib --target wasm32-wasip1"
$b || $b --features pthread-stubs
cargo run --release -p webserve -- "${1:-8080}"
