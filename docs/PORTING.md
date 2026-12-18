# Portar para um novo SO/kernel
Contrato único: `rc_platform::Platform` — mínimo `poll` (eventos), `now` (relógio) e `blit` (mostrar `w*h` pixels `0xAARRGGBB`).
O backend `soft` só precisa disso. Códigos de tecla: `rc_platform::keys` (ASCII p/ letras/dígitos, resto = VK do Windows).

## Portas prontas (crate `platform`, Rust puro, sem crates externas)
| Alvo | Arquivo | Como |
|---|---|---|
| Linux/BSD | `x11.rs` | protocolo X11 falado direto no socket Unix (sem libX11/xcb). Display local; PutImage em tiras. |
| Windows | `win32.rs` | FFI manual user32/gdi32; `SetDIBitsToDevice`. |
| Android | `android.rs` | NativeActivity sem Java; `ANativeWindow` soft 854x480 escalado; toque: arrastar=olhar, tap=colocar, segurar=quebrar. |
| qualquer outro | `ffi.rs` | `Host{user,poll,now,blit}` (3 callbacks C) -> `Bridge`; o host chama `rc_run(host)` exportado pelo `rc-client`. |

## Escolhendo a porta
`rc_platform::native(titulo, w, h)` escolhe X11 ou Win32 por `cfg`; sem janela, o `main` cai em `Headless`. Android entra pelo SO: `rc_platform::android_entry!(fn)`.

## Android (cargo-apk, só Rust)
`rustup target add aarch64-linux-android; cargo install cargo-apk; cargo apk build -p rc-client --target aarch64-linux-android --lib` (precisa SDK/NDK; metadata em `bins/client/Cargo.toml`).

## Porta nova em 3 passos
1. Implemente `Platform` (ou preencha `ffi::Host`). 2. Traduza teclas com `keys`. 3. Adicione 1 linha na tabela acima e em `scripts/targets.txt`.

## Pendências (TODO(patch))
X11: captura do mouse (grab+XInput2 raw), Wayland. Win32: loop durante arraste da borda, DPI. Android: HUD de toque, aspecto do buffer. macOS/iOS/Web via `ffi::Bridge`.
