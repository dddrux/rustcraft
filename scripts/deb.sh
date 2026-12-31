#!/usr/bin/env bash
# Uso: ./scripts/deb.sh <pasta com rc-client, rc-server e assets> <id>  -> <pasta>/rustcraft-<id>.deb
set -euo pipefail
cd "$(dirname "$0")/.."
out=$1; id=$2
case $id in
  linux64) arch=amd64 ;; linux32) arch=i386 ;; linux-arm32|pi3-32) arch=armhf ;; linux-arm64|pi3-64) arch=arm64 ;;
  *) echo "  sem .deb para $id" >&2; exit 1 ;;
esac
command -v dpkg-deb >/dev/null || { echo "  falta dpkg-deb (sudo apt install dpkg)" >&2; exit 1; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT; chmod 755 "$tmp"
mkdir -p "$tmp/DEBIAN" "$tmp/usr/bin" "$tmp/usr/lib/rustcraft" "$tmp/usr/share/rustcraft" "$tmp/usr/share/applications"
install -m755 "$out/rc-client" "$out/rc-server" "$tmp/usr/lib/rustcraft/"
cp -r "$out/assets" "$tmp/usr/share/rustcraft/"
if [[ -f $out/ffmpeg ]]; then install -m755 "$out/ffmpeg" "$tmp/usr/lib/rustcraft/"; fi   # o jogo procura ao lado do binário
# o jogo grava mundo e opções no diretório atual: usa a pasta do usuário
cat > "$tmp/usr/bin/rustcraft" <<'X'
#!/bin/sh
d="${XDG_DATA_HOME:-$HOME/.local/share}/rustcraft"
mkdir -p "$d" && cd "$d" || exit 1
ln -sfn /usr/share/rustcraft/assets assets
exec /usr/lib/rustcraft/rc-client "$@" 2>"$d/rustcraft.log"   # diz se caiu no render por software
X
chmod 755 "$tmp/usr/bin/rustcraft"
install -Dm644 assets/icon/icon.png "$tmp/usr/share/icons/hicolor/256x256/apps/rustcraft.png"
printf '[Desktop Entry]\nType=Application\nName=Rustcraft\nExec=rustcraft\nIcon=rustcraft\nCategories=Game;\nTerminal=false\nPrefersNonDefaultGPU=true\nX-KDE-RunOnDiscreteGpu=true\n' > "$tmp/usr/share/applications/rustcraft.desktop"
printf 'Package: rustcraft\nVersion: 0.1.%s\nArchitecture: %s\nMaintainer: dddrux <auto@rustcraft.local>\nSection: games\nPriority: optional\nDepends: libc6, curl, libgl1, libgl1-mesa-dri, libx11-6\nRecommends: pkexec | policykit-1\nDescription: Rustcraft, jogo de blocos em Rust\n' "${RC_VERSION:-0}" "$arch" > "$tmp/DEBIAN/control"
dpkg-deb --root-owner-group -Zxz --build "$tmp" "$out/rustcraft-$id.deb" >/dev/null
echo "  deb: $out/rustcraft-$id.deb"
