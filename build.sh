#!/usr/bin/env bash
# Uso: ./build.sh   -> exporta para Raspberry Pi 3B, 32 bits (Pi OS armhf). É o único alvo.
# Roda no próprio Pi ou em um PC Linux (sudo apt install gcc-arm-linux-gnueabihf). Saída: dist/pi3-32/
set -euo pipefail
cd "$(dirname "$0")"
(( $# == 0 )) || { echo "uso: ./build.sh (só Raspberry Pi 3B 32 bits)" >&2; exit 2; }
T=armv7-unknown-linux-gnueabihf
HOST=$(rustc -vV | sed -n 's/^host: //p')
if [[ $HOST != "$T" ]]; then
  command -v arm-linux-gnueabihf-gcc >/dev/null || { echo "falta: sudo apt install gcc-arm-linux-gnueabihf" >&2; exit 1; }
  export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=${CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER:-arm-linux-gnueabihf-gcc}
  if command -v rustup >/dev/null; then rustup target add $T >/dev/null 2>&1 || true; fi
fi
cargo run -q --release -p rc-soundgen; cargo run -q --release -p rc-texgen
find crates bins tools -name '*.rs' -exec touch {} +
RUSTFLAGS="--cfg pi3 -C target-cpu=cortex-a53 -C target-feature=+neon" cargo build --release --target $T -p rc-client -p rc-server
out=dist/pi3-32; rm -rf "$out"; mkdir -p "$out"
cp target/$T/release/rc-client target/$T/release/rc-server scripts/pi3/rustcraft.sh scripts/pi3/otimizar-pi.sh "$out/"
cp -r assets "$out/"; chmod +x "$out"/*.sh
echo "ok -> $out/  (no Pi: ./rustcraft.sh)"
./autocommit.sh "build pi3-32 $(date '+%F %T')" || true
