#!/usr/bin/env bash
# Contexto barato: ./scripts/ctx.sh <regex> [N=12] -> até N ocorrências arquivo:linha (código+docs+PENDENCIAS), 110 colunas. Use ANTES de abrir qualquer arquivo.
cd "$(dirname "$0")/.."
grep -rnIE -m3 "${1:?uso: ./scripts/ctx.sh <regex> [N]}" crates bins tools docs PENDENCIAS.md --include='*.rs' --include='*.md' --exclude-dir=target 2>/dev/null | cut -c1-110 | head -"${2:-12}"
