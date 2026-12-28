#!/usr/bin/env bash
# Abre o jogo no Pi 3B: CPU em "performance", tela em 480p; tudo volta ao normal ao sair.
cd "$(dirname "$(readlink -f "$0")")" || exit 1
SYS=${SYS:-/sys}
GOV=("$SYS"/devices/system/cpu/cpu*/cpufreq/scaling_governor)
OLD=$(cat "${GOV[0]}" 2>/dev/null)
OUT= MODE= KIND= PAUSED=()
setgov() { local f; for f in "${GOV[@]}"; do if [[ -w $f ]]; then echo "$1" > "$f"; else echo "$1" | sudo -n tee "$f" >/dev/null 2>&1; fi; done; }
screen480() {
  local tool m
  if [[ -n ${WAYLAND_DISPLAY:-} ]] && command -v wlr-randr >/dev/null; then tool=wlr-randr; KIND=wl
  elif command -v xrandr >/dev/null; then tool=xrandr; KIND=x
  else return; fi
  local info; info=$($tool 2>/dev/null)
  if [[ $KIND == x ]]; then
    OUT=$(awk '/ connected/{print $1; exit}' <<<"$info"); MODE=$(awk '/\*/{print $1; exit}' <<<"$info")
  else
    OUT=$(awk 'NR==1{print $1}' <<<"$info"); MODE=$(awk '/current/{print $1; exit}' <<<"$info")
  fi
  for m in 854x480 848x480 720x480 640x480; do
    if grep -qE "^ +$m([ ,]|$)" <<<"$info"; then
      if [[ $KIND == x ]]; then xrandr --output "$OUT" --mode "$m"; else wlr-randr --output "$OUT" --mode "$m"; fi
      return
    fi
  done
  echo "tela sem modo 480p: o mundo 3D será reduzido dentro do jogo" >&2; MODE=
}
restore() {
  [[ -n $OLD ]] && setgov "$OLD"
  if [[ -n $MODE ]]; then
    if [[ $KIND == x ]]; then xrandr --output "$OUT" --mode "$MODE"; else wlr-randr --output "$OUT" --mode "$MODE"; fi
  fi
  (( ${#PAUSED[@]} )) && sudo -n systemctl start "${PAUSED[@]}" 2>/dev/null
}
trap restore EXIT
trap 'exit 130' INT TERM HUP
setgov performance
[[ $(cat "${GOV[0]}" 2>/dev/null) == performance ]] || echo "aviso: não foi possível usar o modo performance (precisa de sudo)" >&2
for u in packagekit.service apt-daily.timer apt-daily-upgrade.timer man-db.timer; do
  systemctl is-active -q "$u" 2>/dev/null && sudo -n systemctl stop "$u" 2>/dev/null && PAUSED+=("$u")
done
screen480
vblank_mode=0 MESA_NO_ERROR=1 ./rc-client "$@"
