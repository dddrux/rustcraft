#!/usr/bin/env bash
# Uso: ./build.sh                  -> menu de seleção (marque vários alvos)
#      ./build.sh <id|triple>...   -> direto, ex.: ./build.sh pi3-64 win64 android-arm64 x86_64-pc-windows-gnu
#      ./build.sh --all | --list | --debug
#      ./build.sh windows|linux|android|pi -> a plataforma inteira (32 e 64 bits); no menu: 1 a 5
#      ./build.sh 32|64             -> só os alvos desses bits, de todos os sistemas
#      ./build.sh windows 64        -> combina: sistema + bits (também linux 32, android 64, pi 32...); no menu: "1 64"
# Compila, gera assets, copia o resultado para dist/<id>/ e faz commit+push (autocommit.sh).
set -euo pipefail
cd "$(dirname "$0")"

API=23   # min_sdk do Android (bins/client/Cargo.toml)
# id | target triple (vazio = este computador) | rótulo | RUSTFLAGS extras
T=(
"native||Nativo (este computador)|"
"pi3-64|aarch64-unknown-linux-gnu|Raspberry Pi 3B - 64 bits (Pi OS 64)|-C target-cpu=cortex-a53"
"pi3-32|armv7-unknown-linux-gnueabihf|Raspberry Pi 3B - 32 bits (Pi OS 32)|-C target-cpu=cortex-a53"
"win64|x86_64-pc-windows-gnu|Windows x64|"
"win32|i686-pc-windows-gnu|Windows x86 (32 bits)|"
"linux64|x86_64-unknown-linux-gnu|Linux x86_64|"
"linux32|i686-unknown-linux-gnu|Linux x86 (32 bits)|"
"linux-arm64|aarch64-unknown-linux-gnu|Linux ARM64 (aarch64)|"
"linux-arm32|armv7-unknown-linux-gnueabihf|Linux ARM32 (armv7 hf)|"
"android-arm64|aarch64-linux-android|Android ARM64 (arm64-v8a)|"
"android-arm32|armv7-linux-androideabi|Android ARM32 (armeabi-v7a)|"
"android-x64|x86_64-linux-android|Android x86_64|"
"android-x86|i686-linux-android|Android x86 (32 bits)|"
)

HOST=$(rustc -vV | sed -n 's/^host: //p')
P="--release"; D=release; ALL=0; LIST=0; SEL=(); IDX=(); BITS=""
for a in "$@"; do case $a in
  --debug) P=""; D=debug;; --all) ALL=1;; --list) LIST=1;;
  -h|--help) sed -n 2,8p "$0"; exit 0;;
  32|--32) if [[ $BITS == 64 ]]; then BITS=""; ALL=1; else BITS=32; fi;;   # 32 e 64 juntos = os dois
  64|--64) if [[ $BITS == 32 ]]; then BITS=""; ALL=1; else BITS=64; fi;;
  *) SEL+=("$a");; esac; done

list() { local i id tr label fl; for i in "${!T[@]}"; do IFS='|' read -r id tr label fl <<<"${T[$i]}"; printf "  %-13s %s\n" "$id" "$label"; done; }
add() { if [[ " ${IDX[*]-} " != *" $1 "* ]]; then IDX+=("$1"); fi; }
find_idx() {   # id ou triple (triple só casa com a entrada genérica, não com a do Pi)
  local k=$1 i id tr fl
  for i in "${!T[@]}"; do IFS='|' read -r id tr _ fl <<<"${T[$i]}"
    if [[ $k == "$id" ]] || [[ -n $tr && -z $fl && $k == "$tr" ]]; then echo "$i"; return 0; fi
  done; return 1
}
bits_of() {   # 32 ou 64 do alvo de índice $1 (native = o deste computador)
  local id tr; IFS='|' read -r id tr _ <<<"${T[$1]}"
  if [[ $id == native ]]; then case $HOST in x86_64*|aarch64*) echo 64;; *) echo 32;; esac
  elif [[ $id == *64* ]]; then echo 64; else echo 32; fi
}
filter() {   # tira de IDX o que não tem os bits pedidos
  if [[ -z $BITS ]]; then return 0; fi
  local j keep=(); for j in ${IDX[@]+"${IDX[@]}"}; do if [[ $(bits_of "$j") == "$BITS" ]]; then keep+=("$j"); fi; done
  IDX=(${keep[@]+"${keep[@]}"})
}
group() {   # windows|linux|android|pi|all -> alvos 32 e 64 bits (pelo começo do id)
  local pre j id; case $1 in windows) pre=win;; linux) pre=linux;; android) pre=android;; pi) pre=pi3;; all) pre="";; *) return 1;; esac
  for j in "${!T[@]}"; do IFS='|' read -r id _ <<<"${T[$j]}"; if [[ $id == "$pre"* ]]; then add "$j"; fi; done
}
menu() {
  cat <<'M'
O que compilar?
  1) Windows       (32 e 64 bits)
  2) Linux         (32 e 64 bits, x86 e ARM)
  3) Android       (32 e 64 bits, ARM e x86)
  4) Raspberry Pi  (32 e 64 bits)
  5) Tudo
Digite um ou mais números (ex.: 1 3). Acrescente 32 ou 64 para compilar só esses bits (ex.: 1 64, ou só 32).
Enter = este computador, q = sair.
M
  local s k; read -r -p "> " s || s=""
  case $s in q|Q) exit 0;; "") add 0; return;; esac
  local only=() sys=0
  for k in $s; do
    case $k in 32|64) only+=("$k");; *) sys=1;; esac
  done
  if (( ${#only[@]} == 1 )); then BITS=${only[0]}; fi
  if (( ! sys )); then group all; return; fi
  for k in $s; do
    case $k in 32|64) ;; 1) group windows;; 2) group linux;; 3) group android;; 4) group pi;; 5) group all;;
      *) echo "opção inválida: $k (use 1 a 5, 32 ou 64)" >&2; exit 2;; esac
  done
}

# Linker/cross-compilador do alvo. Seta CARGO_TARGET_*_LINKER e LF; retorna 1 (com dica de instalação) se faltar algo.
setup_toolchain() {
  local t=$1 gcc="" pkg="" pre ndk var; LF=""
  if [[ $t == "$HOST" ]]; then return 0; fi
  case $t in
    *android*)
      ndk=${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}
      if [[ -z $ndk && -n ${ANDROID_HOME:-} ]]; then ndk=$(ls -d "$ANDROID_HOME"/ndk/* 2>/dev/null | sort -V | tail -1 || true); fi
      if [[ ! -d $ndk ]]; then echo "  falta o Android NDK: instale e defina ANDROID_NDK_HOME" >&2; return 1; fi
      case $t in aarch64*) pre=aarch64-linux-android;; armv7*) pre=armv7a-linux-androideabi;; i686*) pre=i686-linux-android;; *) pre=x86_64-linux-android;; esac
      gcc=$(ls "$ndk"/toolchains/llvm/prebuilt/*/bin/"$pre$API"-clang 2>/dev/null | head -1 || true)
      if [[ ! -x $gcc ]]; then echo "  NDK sem $pre$API-clang (NDK r23+ recomendado)" >&2; return 1; fi;;
    x86_64-pc-windows-gnu) gcc=x86_64-w64-mingw32-gcc; pkg=mingw-w64;;
    i686-pc-windows-gnu) gcc=i686-w64-mingw32-gcc; pkg=mingw-w64;;
    aarch64-unknown-linux-gnu) gcc=aarch64-linux-gnu-gcc; pkg=gcc-aarch64-linux-gnu;;
    armv7-unknown-linux-gnueabihf) gcc=arm-linux-gnueabihf-gcc; pkg=gcc-arm-linux-gnueabihf;;
    i686-unknown-linux-gnu) gcc=gcc; LF="-C link-arg=-m32"; pkg=gcc-multilib;;
    x86_64-unknown-linux-gnu) gcc=gcc; pkg=gcc;;
  esac
  if [[ -n $gcc ]] && ! command -v "$gcc" >/dev/null 2>&1 && [[ ! -x $gcc ]]; then
    echo "  falta o linker '$gcc'${pkg:+ (Debian/Ubuntu: sudo apt install $pkg)}" >&2; return 1
  fi
  if [[ -n $gcc ]]; then var="CARGO_TARGET_$(echo "$t" | tr 'a-z-' 'A-Z_')_LINKER"; export "$var=$gcc"; fi
  return 0
}

build_one() {   # $1 = índice em T; roda em subshell (não vaza env)
  local id tr label fl; IFS='|' read -r id tr label fl <<<"${T[$1]}"
  local t=${tr:-$HOST} out=dist/$id dir f n=0 rf e=() tflag=() pk=(--workspace)
  echo "==> $label [$t]"
  if [[ $t != "$HOST" ]]; then
    tflag=(--target "$t"); pk=(-p rc-client -p rc-server)
    if command -v rustup >/dev/null 2>&1; then rustup target add "$t" >/dev/null 2>&1 || echo "  (rustup target add $t falhou; seguindo)" >&2; fi
  elif [[ -n $fl ]]; then pk=(-p rc-client -p rc-server); fi
  if [[ $t == *android* ]]; then pk=(-p rc-client --lib); fi   # Android: só a .so (cdylib)
  setup_toolchain "$t" || return 1
  if [[ $t == aarch64-linux-android ]]; then LF="-C link-arg=-Wl,-z,max-page-size=16384"; fi   # Android 15+: páginas de 16 KB
  rf="$fl $LF"; if [[ -n ${rf// /} ]]; then e=(RUSTFLAGS="$rf"); fi
  # patches extraídos podem chegar com data antiga e o cargo reaproveita crates velhos (E0432 "no X in block")
  find crates bins tools -name '*.rs' -exec touch {} +
  env ${e[@]+"${e[@]}"} cargo build $P ${tflag[@]+"${tflag[@]}"} "${pk[@]}" || return 1
  if (( ${#tflag[@]} )); then dir=target/$t/$D; else dir=target/$D; fi
  rm -rf "$out"; mkdir -p "$out"
  for f in rc-client rc-client.exe rc-server rc-server.exe librc_client.so; do
    if [[ -f $dir/$f ]]; then cp "$dir/$f" "$out/"; n=$((n+1)); fi
  done
  if [[ -d assets ]]; then cp -r assets "$out/"; fi
  if (( n == 0 )); then echo "  nada gerado em $dir" >&2; return 1; fi
  if [[ $t == *android* ]]; then
    local abi; case $t in aarch64*) abi=arm64-v8a;; armv7*) abi=armeabi-v7a;; i686*) abi=x86;; *) abi=x86_64;; esac
    ./scripts/apk.sh "$out" "$abi" || return 1
  fi
  echo "  ok -> $out/"
}

if (( LIST )); then list; exit 0; fi
if (( ALL )); then for j in "${!T[@]}"; do add "$j"; done
elif (( ${#SEL[@]} )); then
  for k in "${SEL[@]}"; do if group "$k"; then :; elif i=$(find_idx "$k"); then add "$i"; else echo "alvo desconhecido: $k (veja ./build.sh --list)" >&2; exit 2; fi; done
elif [[ -n $BITS ]]; then group all
elif [[ -t 0 ]]; then menu
else add 0; fi
filter
if (( ! ${#IDX[@]} )); then echo "nenhum alvo de $BITS bits na seleção (veja ./build.sh --list)" >&2; exit 2; fi

cargo run -q $P -p rc-soundgen; cargo run -q $P -p rc-texgen   # assets procedurais (no host, antes de copiar)
OK=(); FAIL=()
for i in "${IDX[@]}"; do
  IFS='|' read -r id _ _ _ <<<"${T[$i]}"
  if ( build_one "$i" ); then OK+=("$id"); else FAIL+=("$id"); fi
done
echo; echo "Resumo: ok [${OK[*]-}]  falhou [${FAIL[*]-}]"
./autocommit.sh "build $(date '+%F %T') [${OK[*]-}]" || true
echo "ok: $(git log -1 --format=%h 2>/dev/null || true)"
if (( ${#FAIL[@]} )); then exit 1; fi
