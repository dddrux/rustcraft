#!/usr/bin/env bash
# Uso: ./scripts/ffmpeg.sh <id do alvo> <arquivo de destino>   — baixa o FFmpeg (GPL) que vai dentro do jogo.
# Sai com 3 quando não há binário para o alvo. Cache em target/ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
id=$1; dst=$2; cache=target/ffmpeg; mkdir -p "$cache"
baixa() { [[ -f $cache/$2 ]] || { curl -fsSL --retry 3 -o "$cache/$2.tmp" "$1/$2" && mv "$cache/$2.tmp" "$cache/$2"; }; }
# Linux e Windows: BtbN (só precisa de glibc 2.28). Android: vidra-ffmpeg em versão fixa.
btbn=https://github.com/BtbN/FFmpeg-Builds/releases/download/latest
vidra=https://github.com/chomusuke-mk/vidra-ffmpeg/releases/download/n8.1.2.4
case $id in
  linux64) f=ffmpeg-n8.1-latest-linux64-gpl-8.1.tar.xz ;;
  linux-arm64|pi3-64) f=ffmpeg-n8.1-latest-linuxarm64-gpl-8.1.tar.xz ;;
  win64) f=ffmpeg-n8.1-latest-win64-gpl-8.1.zip ;;
  android-arm64) f=ffmpeg-android-arm64-v8a.zip; sum=2ab7a5346bb17fc668de7475a6cd9342fb3490483ca45826329fa23be37056fd ;;
  android-arm32) f=ffmpeg-android-armeabi-v7a.zip; sum=b794255325e5a58a7455a6f9f5923dcb4e43249777b9572ce29859b4c4ff02fa ;;
  android-x86) f=ffmpeg-android-x86.zip; sum=0d9367802de01068d55661c40397a10ae1dc387b8a4749640ef2f20afc5a9888 ;;
  android-x64|android-x86_64) f=ffmpeg-android-x86_64.zip; sum=0adc290535c62a8bc0ff4afa25adafbae39f62dd53ae0c8177ff723791fe30ef ;;
  *) echo "  sem FFmpeg embutido para $id" >&2; exit 3 ;;
esac
if [[ $id == android-* ]]; then baixa $vidra "$f"
else
  baixa $btbn "$f"
  sum=$(curl -fsSL $btbn/checksums.sha256 | awk -v f="$f" '$2 == f { print $1 }')
fi
echo "$sum  $cache/$f" | sha256sum -c --quiet || { rm -f "$cache/$f"; echo "  checksum do FFmpeg não confere; rode de novo" >&2; exit 1; }
case $f in
  *.tar.xz) tar -xJOf "$cache/$f" --wildcards '*/bin/ffmpeg' > "$dst" ;;
  *) if [[ $id == win64 ]]; then unzip -p "$cache/$f" '*/bin/ffmpeg.exe' > "$dst"; else unzip -p "$cache/$f" ffmpeg > "$dst"; fi ;;
esac
chmod 755 "$dst"
