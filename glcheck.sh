#!/usr/bin/env bash
# Paridade GL x soft (precisa de DISPLAY ou xvfb-run). Imprime driver e % de pixels diferentes; acima de ~2% = regressão em um dos backends.
cd "$(dirname "$0")"
R="cargo run -q --release -p rc-game --example glcmp -- /tmp/glcmp"
if [ -n "${DISPLAY:-}" ]; then $R 2>&1 | tail -2; elif command -v xvfb-run >/dev/null; then xvfb-run -a $R 2>&1 | tail -2; else echo "sem DISPLAY/xvfb-run: pule (VIS)"; fi
