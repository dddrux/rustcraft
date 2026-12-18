#!/usr/bin/env bash
# Testes compactos: imprime só o resumo (e erros). Use -v para saída completa.
set -uo pipefail
cd "$(dirname "$0")"
if [ "${1:-}" = "-v" ]; then cargo test --workspace; exit $?; fi
out=$(cargo test --workspace -q 2>&1); rc=$?
echo "$out" | grep -E "^error|panicked|FAILED|[1-9][0-9]* failed|código não-Rust" | head -20
echo "$out" | grep -E "test result" | awk '{p+=$4; f+=$6} END {print "passou:", p, "| falhou:", f+0}'
[ $rc -eq 0 ] && echo "TESTES OK" || { echo "TESTES FALHARAM"; exit 1; }
