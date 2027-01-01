#!/usr/bin/env bash
# Uso: ./build.sh               abre o menu (escolha 1 número, vários: "1 7 9", faixa: "9-12", ou 0 = todas)
#      ./build.sh win64 pi3-32  direto pelo nome ou número   |  --all  |  --list
# Toda build que der certo publica a release no GitHub; RC_PUBLISH=0 não publica (docs/UPDATE.md). Linux também gera .deb.
# Saída: dist/<id>/ . Um alvo que falha não interrompe os outros; o resumo sai no final.
set -uo pipefail
cd "$(dirname "$0")"

# id|alvo do Rust|descrição
ALVOS=(
  "linux64|x86_64-unknown-linux-gnu|Linux x86 64 bits"
  "linux32|i686-unknown-linux-gnu|Linux x86 32 bits"
  "linux-arm32|armv7-unknown-linux-gnueabihf|Linux ARM 32 bits"
  "linux-arm64|aarch64-unknown-linux-gnu|Linux ARM 64 bits"
  "pi3-32|armv7-unknown-linux-gnueabihf|Raspberry Pi 3B 32 bits"
  "pi3-64|aarch64-unknown-linux-gnu|Raspberry Pi 3B 64 bits"
  "win64|x86_64-pc-windows-gnu|Windows 64 bits"
  "win32|i686-pc-windows-gnu|Windows 32 bits"
  "android-arm64|aarch64-linux-android|Android ARM 64 bits (APK)"
  "android-arm32|armv7-linux-androideabi|Android ARM 32 bits (APK)"
  "android-x86|i686-linux-android|Android x86 (APK)"
  "android-x64|x86_64-linux-android|Android x86_64 (APK)"
  "web|wasm32-wasip1|Web (navegador na LAN)"
  "ferrix|i586-unknown-linux-musl|Ferrix OS (.epe)"
  "ios|aarch64-apple-ios|iPhone/iPad (só num Mac com Xcode)"
)
N=${#ALVOS[@]}

lista() {
  local i id t d
  for i in "${!ALVOS[@]}"; do IFS='|' read -r id t d <<<"${ALVOS[i]}"; printf '  %2d) %-14s %s\n' $((i + 1)) "$id" "$d"; done
  echo "   0) todas"
}

SEL=()
escolher() {   # aceita número, faixa a-b, nome, 0/todas
  local a i ok
  for a in "$@"; do
    if [[ $a == 0 || $a == todas || $a == --all ]]; then for ((i = 0; i < N; i++)); do SEL+=("$i"); done
    elif [[ $a =~ ^([0-9]{1,3})(-([0-9]{1,3}))?$ ]]; then
      local de=$((10#${BASH_REMATCH[1]})) ate=$((10#${BASH_REMATCH[3]:-${BASH_REMATCH[1]}}))
      (( de >= 1 && ate <= N && de <= ate )) || { echo "fora da faixa 1-$N: $a" >&2; return 1; }
      for ((i = de; i <= ate; i++)); do SEL+=($((i - 1))); done
    else
      ok=
      for i in "${!ALVOS[@]}"; do [[ ${ALVOS[i]%%|*} == "$a" ]] && { SEL+=("$i"); ok=1; }; done
      [[ -n $ok ]] || { echo "alvo desconhecido: $a (veja ./build.sh --list)" >&2; return 1; }
    fi
  done
}

[[ ${1:-} == --list ]] && { lista; exit 0; }
if (( $# == 0 )); then
  echo "Plataforma:"; lista
  read -r -p "Escolha (1-$N, 0 = todas): " linha || exit 2
  read -r -a args <<<"${linha//,/ }"
  (( ${#args[@]} )) || { echo "nada escolhido" >&2; exit 2; }
  set -- "${args[@]}"
fi
escolher "$@" || exit 2

command -v cargo >/dev/null && command -v rustc >/dev/null || { echo "falta o Rust: https://rustup.rs" >&2; exit 1; }
HOST=$(rustc -vV | sed -n 's/^host: //p')

die() { echo "  $1" >&2; exit 1; }

garante_std() {   # std do alvo: rustup baixa; sem rustup, confere se já existe
  command -v rustup >/dev/null && rustup target add "$1" >/dev/null 2>&1
  compgen -G "$(rustc --print target-libdir --target "$1" 2>/dev/null)/libstd-*" >/dev/null \
    || die "falta a std do alvo: rustup target add $1"
}

linker() {   # alvo, compilador, pacote -> exporta CARGO_TARGET_<ALVO>_LINKER
  local var; var=CARGO_TARGET_$(echo "$1" | tr 'a-z-' 'A-Z_')_LINKER
  [[ -n ${!var:-} ]] && return 0
  command -v "$2" >/dev/null || die "falta $2 (sudo apt install $3)"
  export "$var=$2"
}

ndk_linker() {   # alvo do Rust
  local clang=$1 ndk=${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}} d bin
  [[ $1 == armv7-* ]] && clang=armv7a-linux-androideabi
  if [[ -z $ndk ]]; then
    for d in "${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"/ndk/* /opt/android-ndk; do [[ -d $d ]] && ndk=$d; done
  fi
  bin=$(compgen -G "$ndk/toolchains/llvm/prebuilt/*/bin/${clang}23-clang" | head -1)
  [[ -n $ndk && -n $bin ]] || die "falta o Android NDK (instale e defina ANDROID_NDK_HOME)"
  linker "$1" "$bin" ndk
}

# versão web que o "Abrir para LAN" serve a quem não tem o jogo (vai dentro dos assets)
web_amigos() {
  local w=wasm32-wasip1
  command -v rustup >/dev/null && rustup target add $w >/dev/null 2>&1
  if RC_ALVO=web RUSTFLAGS="-C target-feature=+simd128" cargo build --release -p rc-client --lib --target $w \
     || RC_ALVO=web RUSTFLAGS="-C target-feature=+simd128" cargo build --release -p rc-client --lib --target $w --features pthread-stubs; then
    mkdir -p assets/web && cp target/$w/release/rc_client.wasm assets/web/game.wasm
  else
    echo "  aviso: sem a versão web (rustup target add $w); o LAN fica só para quem tem o jogo"
  fi
}

compila() {   # alvo, args do cargo...
  local t=$1; shift
  cargo build --release --target "$t" "$@" || die "cargo falhou"
}

um() {   # índice
  local id t d out bin ext=
  IFS='|' read -r id t d <<<"${ALVOS[$1]}"
  out=dist/$id
  export RC_ALVO=$id   # gravado no binário (atualização automática)
  echo; echo "== $id: $d =="
  if [[ $id == ios ]]; then [[ $(uname -s) == Darwin ]] || die "iOS só compila no macOS com Xcode"; fi
  if [[ $id != ferrix ]]; then garante_std "$t"; fi
  if [[ $t != "$HOST" ]]; then
    case $t in
      i686-unknown-linux-gnu) if command -v i686-linux-gnu-gcc >/dev/null; then linker $t i686-linux-gnu-gcc gcc-i686-linux-gnu
          else echo 'int main(){return 0;}' | gcc -m32 -x c - -o /dev/null 2>/dev/null || die "falta suporte 32 bits (sudo apt install gcc-multilib)"; fi ;;
      x86_64-unknown-linux-gnu) linker $t x86_64-linux-gnu-gcc gcc-x86-64-linux-gnu ;;
      armv7-unknown-linux-gnueabihf) linker $t arm-linux-gnueabihf-gcc gcc-arm-linux-gnueabihf ;;
      aarch64-unknown-linux-gnu) linker $t aarch64-linux-gnu-gcc gcc-aarch64-linux-gnu ;;
      x86_64-pc-windows-gnu) linker $t x86_64-w64-mingw32-gcc gcc-mingw-w64-x86-64 ;;
      i686-pc-windows-gnu) linker $t i686-w64-mingw32-gcc gcc-mingw-w64-i686 ;;
      *-android*) ndk_linker $t ;;
    esac
  fi

  case $t in *linux*|*windows*) web_amigos ;; esac   # linux-android também cai em *linux*

  case $id in
    ferrix) ./scripts/ferrix-epe.sh || die "ferrix-epe.sh falhou"
            rm -rf "$out"; mkdir -p "$out"; cp dist/rustcraft.epe "$out/rustcraft-ferrix.epe" ;;
    web)    cargo build --release -p rc-client --lib --target $t || compila $t -p rc-client --lib --features pthread-stubs
            rm -rf "$out"; mkdir -p "$out"; cp target/$t/release/rc_client.wasm "$out/"
            cp "$out/rc_client.wasm" "$out/rustcraft-web.wasm"
            echo "  para jogar: ./scripts/web.sh" ;;
    android-*)
            compila $t -p rc-client --lib
            rm -rf "$out"; mkdir -p "$out"; cp target/$t/release/librc_client.so "$out/"
            local abi
            case $id in android-arm64) abi=arm64-v8a ;; android-arm32) abi=armeabi-v7a ;; android-x86) abi=x86 ;; *) abi=x86_64 ;; esac
            ./scripts/ffmpeg.sh "$id" "$out/libffmpeg.so" || { rm -f "$out/libffmpeg.so"; echo "  aviso: APK sem FFmpeg"; }
            ./scripts/apk.sh "$out" $abi || die "APK não gerado (o .so está em $out/)"
            cp "$out/rustcraft.apk" "$out/rustcraft-$id.apk" ;;
    ios)    compila $t -p rc-client --bin rc-client
            local app=$out/Rustcraft.app; rm -rf "$out"; mkdir -p "$app"
            cp target/$t/release/rc-client "$app/rustcraft"; cp ios/Info.plist "$app/"; cp -r assets mods "$app/"
            (cd "$out" && zip -qr "rustcraft-$id.zip" Rustcraft.app) || die "zip falhou"
            echo "  falta assinar (codesign) para instalar no aparelho" ;;
    *)      if [[ $id == pi3-* ]]; then
              export RUSTFLAGS="--cfg pi3 -C target-cpu=cortex-a53"
              [[ $id == pi3-32 ]] && RUSTFLAGS+=" -C target-feature=+neon"
            fi
            compila $t -p rc-client -p rc-server
            [[ $t == *windows* ]] && ext=.exe
            rm -rf "$out"; mkdir -p "$out"
            for bin in rc-client rc-server; do cp "target/$t/release/$bin$ext" "$out/" || die "não achei $bin$ext"; done
            cp -r assets mods "$out/"
            ./scripts/ffmpeg.sh "$id" "$out/ffmpeg$ext" || { rm -f "$out/ffmpeg$ext"; echo "  aviso: pacote sem FFmpeg"; }
            if [[ $id == pi3-* ]]; then cp scripts/pi3/*.sh "$out/"; chmod +x "$out"/*.sh; fi
            if [[ $t == *windows* ]]; then
              command -v zip >/dev/null || die "falta zip (sudo apt install zip)"
              (cd "$out" && zip -qr "rustcraft-$id.zip" .) || die "zip falhou"
            else
              tar -czf "target/rustcraft-$id.tar.gz" -C "$out" . && mv "target/rustcraft-$id.tar.gz" "$out/" || die "tar falhou"
              ./scripts/deb.sh "$out" "$id" || die ".deb não gerado"
            fi ;;
  esac
  echo "  ok -> $out/"
}

# versão desta build: vai no binário, no .deb, no APK e na tag da release
export RC_VERSION=${RC_VERSION:-$(( $(date +%s) / 60 ))}

# assets gerados uma vez, no host
cargo run -q --release -p rc-soundgen && cargo run -q --release -p rc-texgen || { echo "falhou ao gerar os assets" >&2; exit 1; }
find crates bins tools -name '*.rs' -exec touch {} +

OK=(); RUIM=()
for i in $(printf '%s\n' "${SEL[@]}" | sort -nu); do
  if (um "$i"); then OK+=("${ALVOS[i]%%|*}"); else RUIM+=("${ALVOS[i]%%|*}"); fi
done
echo
echo "prontos: ${OK[*]:-nenhum}"
(( ${#OK[@]} )) && ./autocommit.sh "build ${OK[*]} $(date '+%F %T')"
# publica o que compilou, seja 1 plataforma ou todas (RC_PUBLISH=0 impede)
if (( ${#OK[@]} )) && [[ ${RC_PUBLISH:-1} == 1 ]]; then
  ./scripts/release.sh "${OK[@]}" || { echo "release não publicada (motivo acima)" >&2; exit 1; }
fi
(( ${#RUIM[@]} )) && { echo "falharam: ${RUIM[*]} (motivo acima)" >&2; exit 1; }
exit 0
