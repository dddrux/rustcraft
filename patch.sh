#!/usr/bin/env bash
# Uso: ./patch.sh patch-NN.zip  | Aplica o patch por cima do projeto, testa e commita "patch-NN".
set -euo pipefail
cd "$(dirname "$0")"
Z=${1:?uso: ./patch.sh patch-NN.zip}; N=$(basename "$Z" .zip)
grep -qx "$N" patches/applied.txt 2>/dev/null && { echo "$N já aplicado"; exit 0; }
unzip -oq "$Z"
./teste.sh
mkdir -p patches; echo "$N" >> patches/applied.txt
git add -A; git commit -qm "$N" && echo "aplicado: $N"
