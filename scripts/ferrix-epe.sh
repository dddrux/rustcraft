#!/usr/bin/env bash
# Gera dist/rustcraft.epe (instalador do Ferrix OS). Uso: scripts/ferrix-epe.sh [versão]
# Precisa: rustup target add i586-unknown-linux-musl · linker (gcc -m32 / musl-tools).
set -euo pipefail
cd "$(dirname "$0")/.."
V="${1:-0.1.0}"; T=i586-unknown-linux-musl   # i586 = sem SSE/CMOV: o kernel do Ferrix não habilita SSE (usar i686 dá "opcode inválido")
cargo run -q --release -p rc-soundgen; cargo run -q --release -p rc-texgen      # assets procedurais (no host)
# estático (ELF32 i386 sem libc dinâmica), como o Ferrix exige; X11/GL/Vulkan via dlopen falham limpo e o jogo cai no fbdev + soft
RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static ${RUSTFLAGS:-}" cargo build --release --target "$T" -p rc-client
B="target/$T/release/rc-client"
if command -v objdump >/dev/null; then n=$(objdump -d "$B" | grep -cE '\b(xmm[0-7]|mm[0-7])\b' || true); [ "${n:-0}" -eq 0 ] || echo "AVISO: $n instruções SSE/MMX no binário; o Ferrix vai dar opcode inválido" >&2; fi
S=dist/ferrix-pkg; rm -rf "$S"; mkdir -p "$S/bin"
cp "target/$T/release/rc-client" "$S/bin/rustcraft"; cp -r assets "$S/assets"
cargo run -q --release -p rc-mkepe -- rustcraft "$V" "$S" --exec bin/rustcraft -o dist/rustcraft.epe
echo "Copie dist/rustcraft.epe para o pendrive e dê duplo clique no Ferrix (ou: epe install /mnt/<rótulo>/rustcraft.epe)."
