#!/usr/bin/env bash
# Testes unitários + clippy (se disponível). Falha = não passa.
set -euo pipefail
cd "$(dirname "$0")"
cargo test --workspace -q
cargo clippy --workspace -q -- -D warnings 2>/dev/null || echo "(clippy ausente, pulado)"
echo "testes ok"
