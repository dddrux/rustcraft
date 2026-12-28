#!/usr/bin/env bash
# Ajuste permanente (opcional), 1 vez: liga o driver 3D VC4 e reserva memória p/ a GPU. Guarda backup.
# Uso: sudo ./otimizar-pi.sh          aplica (reinicie depois)
#      sudo ./otimizar-pi.sh desfazer restaura o backup
set -euo pipefail
CFG=${CFG:-/boot/firmware/config.txt}; [[ -f $CFG ]] || CFG=/boot/config.txt
[[ -w $CFG ]] || { echo "rode com sudo ($CFG)" >&2; exit 1; }
BK=$CFG.rustcraft.bak
if [[ ${1:-} == desfazer ]]; then cp "$BK" "$CFG"; rm "$BK"; echo "restaurado; reinicie"; exit 0; fi
[[ -f $BK ]] || cp "$CFG" "$BK"
sed -i '/# rustcraft-inicio/,/# rustcraft-fim/d' "$CFG"
{ echo "# rustcraft-inicio"; echo "[all]"
  grep -qE '^dtoverlay=vc4-(f)?kms-v3d' "$CFG" || echo "dtoverlay=vc4-kms-v3d,cma-256"
  echo "gpu_mem=128"; echo "# rustcraft-fim"; } >> "$CFG"
echo "aplicado em $CFG (backup: $BK); reinicie o Pi"
