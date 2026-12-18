# Regra: o código é 100% Rust

**Todo código do projeto (jogo, engine, ferramentas, mods compilados, backends gráficos, glue de plataforma) é escrito em Rust. Nenhuma exceção.**

## Proibido
C, C++, Java, Kotlin, JavaScript, TypeScript, Python, Go, C#, Swift, Obj-C, Lua, GLSL/HLSL escritos à mão, CMake, scripts de build não-Rust no código do jogo.

## Permitido (não é "código do jogo")
- `build.sh`, `teste.sh`, `run.sh`, `patch.sh`: só orquestram o `cargo`.
- Dados: `.toml`, `.json`, `.md`, `.wav` gerado.
- Shaders: gerados a partir do `Pipeline` em Rust (ex.: SPIR-V/GLSL emitido por código Rust), nunca mantidos à mão.

## Como cumprir por plataforma
- **Android:** `NativeActivity` em Rust puro (sem Java/Kotlin). Empacotar com `cargo-apk`/`cargo-ndk`.
- **Web/ChromeOS:** wasm via `wasm32-unknown-unknown`, sem JS próprio (apenas o bootstrap gerado pela toolchain).
- **Vulkan/GL:** chamadas via FFI declaradas em Rust (`extern "C"` / `libloading`). O driver do sistema não conta como código do projeto.
- **TinyGL:** reimplementado em Rust (backend `soft`); não linkar a versão em C.
- **Mods:** Rust (trait `Mod`) ou dados; no futuro WASM compilado a partir de Rust.

## Fiscalização
O teste `rust_only` (crates/tests) varre o repositório e **falha** se achar arquivo de outra linguagem.
Se uma dependência de terceiros exigir C, prefira reimplementar em Rust (`unsafe` mínimo e isolado em `platform`/`gfx`).
