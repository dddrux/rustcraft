#!/usr/bin/env bash
# Uso: ./run.sh [--debug] [client|server]  | Compila (sem commit) e roda. Padrão: release + client.
set -euo pipefail
cd "$(dirname "$0")"
P="--release"; B="client"
for a in "$@"; do case $a in --debug) P="";; client|server) B=$a;; esac; done
exec cargo run -q $P -p "rc-$B"
