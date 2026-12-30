#!/usr/bin/env bash
# Uso: ./scripts/release.sh <id>...   publica os pacotes de dist/<id>/ como release v$RC_VERSION.
# Credencial: a do seu `gh auth login`. Nenhum token fica no repositório.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${RC_VERSION:?RC_VERSION ausente (use ./build.sh --all)}"
command -v gh >/dev/null || { echo "falta o GitHub CLI: sudo apt install gh && gh auth login" >&2; exit 1; }
files=()
for id in "$@"; do
  for f in dist/"$id"/rustcraft-"$id".*; do [[ -f $f ]] && files+=("$f"); done
done
(( ${#files[@]} )) || { echo "nada para publicar" >&2; exit 1; }
gh release create "v$RC_VERSION" "${files[@]}" --repo dddrux/rustcraft --latest \
  --title "Rustcraft v$RC_VERSION" --notes "Plataformas: $*"
