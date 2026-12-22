#!/usr/bin/env bash
# Uso: ./run.sh [--debug] [client|server]  | Compila e roda (padrão: release + client). Faz commit automático ao iniciar e ao sair.
set -uo pipefail
cd "$(dirname "$0")"
P="--release"; B="client"
for a in "$@"; do case $a in --debug) P="";; client|server) B=$a;; esac; done
./autocommit.sh "run: início $(date '+%F %T')"
cargo run -q $P -p "rc-$B"; rc=$?
./autocommit.sh "run: fim $(date '+%F %T')"
exit $rc
