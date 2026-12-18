# SKILL — Rustcraft (leia SÓ este arquivo; abra outros docs apenas se a tarefa pedir)

## 1. Economia de tokens (regras do dono do projeto)
**Ordem fixa de busca (barata → cara):** `./ctx.sh <regex>` (arquivo:linha, ≤12 linhas) → `./mapa.sh <crate|arquivo>` (API pública) → `sed -n 'A,Bp' arq` só do intervalo. Nunca `cat`/`view` de arquivo inteiro; arquivo > 150 linhas só por intervalo.
1. **Não releia** o que acabou de escrever nem arquivo já visto no turno; confie no `grep -c`/`sed -n` pontual. Não imprima diff: `git diff --stat | tail -5`.
2. **Edite em lote:** várias trocas num único comando (`sed -i`, ou 1 script python com asserts), não 1 chamada por troca. Arquivo novo: 1 `cat > f <<'E'`. Nunca reescreva arquivo grande p/ mexer em 3 linhas.
3. **Saída sempre filtrada:** `./teste.sh` (2–3 linhas), `./build.sh`, `cargo ... 2>&1 | grep -E "^error|-->|Finished" | head`. Nunca `cargo` cru nem `cat` de log.
4. Antes de mexer: backup (`tar --exclude=target -czf ../bk.tgz .`). Faltou arquivo/pasta? Peça, não invente.
5. Um patch por vez, 2–4 itens relacionados; espere aprovação. Zip só com o que mudou (`diff -rq` contra o original; exclua `target/`, `Cargo.lock` local); testar antes de zipar.
6. **Imagem só se for o ponto:** no máx. 1 por patch, pequena (≤ 480 px de largura) e só p/ conferir visual; p/ paridade use número (`./glcheck.sh`), não olhe as duas.
7. Resposta final ~8 linhas: **Mudou / Testado / Conferir no app (VIS) / AINDA FALTA / Zip**. Nunca "funciona no app": diga "compila e passa nos testes" e marque (VIS) o que só ele vê. Sem recapitular o código.
8. `PENDENCIAS.md` = fila (fonte da verdade); `patches/INDEX.md` = histórico. 1 linha por patch em cada; edite a linha, não reescreva o arquivo.
9. Meça antes de otimizar: `cargo run --release -p rc-game --example bench [W H]` (FPS + hash; `RC_THREADS=1`). Imagem não pode mudar sem motivo.
10. Pesquisa/instalação (apt, rustup) é cara: faça 1 vez, num comando só, saída em `| tail -2`.

## 2. Regras de ouro
100% Rust (`docs/RUST_ONLY.md`) · clean-room (zero código/asset da Mojang) · dependências só descem (`game→…→core`) · SO/GPU só atrás de `Platform`/`Backend` · código curto e comentado, dados > código · pendência = `TODO(patch)`.

## 3. Gráficos: GL e Soft andam juntos
- **Vulkan** (`vulkan.rs` + `spirv.rs`, SPIR-V gerado em Rust) é opt-in: `RC_GFX=vulkan` (`RC_VK_VALIDATE=1` liga a camada de validação). Tem a mesma semântica de `Pipeline` do GL; falhou = soft.
- **GL** (`gl.rs`) é o padrão em Linux (GLX, `glx.rs`) e Windows (WGL, `win32.rs`); contexto criado pelo `Platform`, funções por `gl_proc` (dlopen/wglGetProcAddress, sem linkar libGL). **Soft** (`soft.rs`) = portátil e **referência de imagem**: Pi 3, headless, `ffi::Bridge`, Android (até ter EGL) e reserva se o GL falhar. `RC_GFX=soft|gl` força; `RC_VSYNC=0|1`.
- O soft **continua sendo desenvolvido**: toda feature visual nasce em `DrawList`/`Pipeline` (jogo não sabe qual backend roda) e é feita nos **dois**; nunca só no GL. Mudou `Pipeline`/`Vertex`? Atualize soft, gl (`VERTEX_LAYOUT`, `sources`), vulkan (`spirv.rs`, atributos/pipelines) e os testes `gfx_gl_layout`/`gfx_spirv_wellformed` (`RC_SPV_OUT=dir` + `spirv-val`).
- Conferir paridade: `./glcheck.sh` (GL e Vulkan; usa Xvfb se não houver DISPLAY; esperado < 2% de pixels diferentes cada).

## 4. Patch
Nome `patch-NN.zip` (NN = último do INDEX + 1), só arquivos novos/alterados, caminhos relativos à raiz. `./patch.sh patch-NN.zip` descompacta, testa, registra e commita. Todo patch ajusta testes da área (1 função por área, casos em tabela: `crates/tests/tests/all.rs`) e `INDEX.md`. Nenhum patch quebra `./teste.sh`.

## 5. Onde mexer
| Assunto | Arquivo |
|---|---|
| render soft (raster, mip, threads) | `crates/gfx/src/soft.rs`, `pool.rs` |
| render GL (shaders gerados, estados por pipeline) | `crates/gfx/src/gl.rs` |
| render Vulkan / SPIR-V gerado | `crates/gfx/src/vulkan.rs` / `spirv.rs` |
| contexto GL: Linux / Windows | `crates/platform/src/glx.rs` (+`x11.rs`) / `win32.rs` · superfície Vulkan: `vkx.rs` / `win32.rs` |
| escolha de backend | `rc_gfx::create` (`lib.rs`) |
| texturas/atlas (pixel-art 16x, gerado por código) | `crates/gfx/src/atlas.rs` (+ `tools/texgen`) |
| malha (greedy, UV, tile) | `crates/game/src/mesh.rs` |
| loop, ticks, câmera, culling | `crates/game/src/lib.rs` |
| física/jogador/quebrar/colocar | `crates/game/src/player.rs` |
| blocos/chunks/mundo/raycast | `crates/world/src/` |
| janela/input | `crates/platform/src/` |
| mods | `crates/modapi` · mobs `crates/entity` · som `crates/audio` |

## 6. Fatos que evitam reler código
- Lógica 20 TPS fixo; render livre; câmera interpolada (`Player::set_cam(alpha)`). Física em ticks, constantes vanilla 1.12.2 (andar 4.317 b/s, correr 5.612, pulo 1.25, degrau 0.6).
- `Vertex{pos,uv,rgba,tile}` (24 bytes): `tile`≠0 = atlas (`atlas::tile(nome, nível)`), uv em 1/16 texel (256 = 1 bloco, repete). `rgba` = 0xRRGGBBAA. Atlas pré-sombreado em 4 níveis (+ mipmaps no soft; GL usa só mip 0, NEAREST).
- Pipelines: Opaque/Cutout/Hand = z-test+z-write+cull de trás (CCW = frente); Translucent = z-test, sem z-write, blend, sem textura; Ui = pixels (y p/ baixo), só blend. Matrizes em linhas (`clip[r]=Σm[r][j]p[j]`); GL sobe com `gl::colmajor`.
- Soft: transforma por vértice → bins por faixa de linhas → faixas em paralelo (pool persistente, `RC_THREADS`, `RC_FPS` limita). Vulkan: NDC y p/ baixo (matriz com y invertido), z 0..1 (igual ao jogo), viewport dinâmico, frente = CCW. GL: 1 draw por lote, índices u16 (u32 só se couber/for suportado), `RC_SCALE` ignorado.
- Teclas: WASD, Espaço, Shift, Ctrl corre, F voa, F3 debug, F5 3ª pessoa, F11 tela cheia, 1–9/scroll hotbar, ESC solta o mouse.
- Cargo.lock novo (v4) não abre em cargo < 1.78: troque `version = 4` por `3` só localmente (não entre no patch).
